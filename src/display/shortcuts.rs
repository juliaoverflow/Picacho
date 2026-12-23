//! Keyboard shortcuts the person can change: a text file in Picacho's
//! settings folder, a line per action (`reply = secondary-shift-r`), read
//! when Picacho starts and reloaded automatically whenever the file changes.
//! `secondary` is ⌘ on macOS and iPadOS and Ctrl elsewhere; several shortcuts for one
//! action are separated by commas, and `none` takes an action's shortcut away.
//! Lines that don't parse keep the default. A `preset = gmail` line starts
//! from another app's shortcuts (`Preset`) instead of Picacho's own.
use super::*;

#[path = "shortcut_presets.rs"]
mod presets;
pub(super) use presets::Preset;

const FILE: &str = "shortcuts.txt";

/// The line naming the preset the file starts from; not an action.
const PRESET: &str = "preset";

/// The most of the shortcuts file read: far more than every action's
/// line, commented, takes. A larger file is read only this far.
const MAX_FILE: u64 = 256 * 1024;

/// The most shortcuts one action takes; any after them are left out.
const MAX_SHORTCUTS: usize = 8;

/// The most keys pressed one after another in a shortcut read.
const MAX_STROKES: usize = 4;

/// Whether shortcuts are written and shown as on a Mac, `secondary` being
/// ⌘: on macOS, and on an iPad's keyboard, whose shortcuts are ⌘'s too
/// (GPUI takes `secondary` for Ctrl everywhere but macOS: see `for_gpui`).
pub(super) const MAC_KEYS: bool = cfg!(any(target_os = "macos", target_os = "ios"));

/// A shortcut as GPUI is to read it: on iPadOS, where GPUI would take
/// `secondary` for Ctrl, with ⌘ spelled out. Elsewhere it is unchanged.
/// The keys the file spells out are GPUI's own characters (`hash`, `#`).
pub(super) fn for_gpui(keys: &str) -> std::borrow::Cow<'_, str> {
    let keys = unalias(keys);
    if cfg!(target_os = "ios") {
        std::borrow::Cow::Owned(secondary_as_cmd(&keys))
    } else {
        keys
    }
}

/// Keys the shortcuts file spells out, as the characters they are: `#`
/// would begin a comment there, and a comma would separate shortcuts.
const ALIASES: [(&str, &str); 2] = [("hash", "#"), ("comma", ",")];

/// `keys` with each keystroke's spelled-out key (`secondary-hash`) as its
/// character (`secondary-#`).
fn unalias(keys: &str) -> std::borrow::Cow<'_, str> {
    let alias_of = |stroke: &str| {
        let (mods, key) = match stroke.rfind('-') {
            // `secondary--`: the minus key, not an alias.
            Some(i) if i + 1 < stroke.len() => stroke.split_at(i + 1),
            Some(_) => return None,
            None => ("", stroke),
        };
        ALIASES
            .iter()
            .find(|(name, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, char)| format!("{mods}{char}"))
    };
    if !keys.split_whitespace().any(|s| alias_of(s).is_some()) {
        return std::borrow::Cow::Borrowed(keys);
    }
    std::borrow::Cow::Owned(
        keys.split_whitespace()
            .map(|s| alias_of(s).unwrap_or_else(|| s.to_owned()))
            .collect::<Vec<_>>()
            .join(" "),
    )
}

/// `keys` with each `secondary` modifier written `cmd`. Only modifiers
/// are matched: `secondary--` (⌘ and the minus key) keeps its key.
fn secondary_as_cmd(keys: &str) -> String {
    keys.split(' ')
        .map(|stroke| {
            stroke
                .split('-')
                .map(|part| {
                    if part.eq_ignore_ascii_case("secondary") {
                        "cmd"
                    } else {
                        part
                    }
                })
                .collect::<Vec<_>>()
                .join("-")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Key bindings registered by GPUI components before Picacho adds its own,
/// kept so reloading `shortcuts.txt` clears and rebuilds Picacho's bindings
/// without losing text-input or component bindings.
struct BaseBindings(Vec<KeyBinding>);
impl Global for BaseBindings {}

/// Snapshots the keymap right after `gpui_component::init` and `prompt::install`
/// so [`reload`] can rebuild Picacho's bindings cleanly.
pub(super) fn save_base(cx: &mut App) {
    let base: Vec<KeyBinding> = cx.key_bindings().borrow().bindings().cloned().collect();
    cx.set_global(BaseBindings(base));
}

/// Where the shortcuts file is.
pub(super) fn file_path() -> std::path::PathBuf {
    // Tests keep away from the person's own shortcuts.
    #[cfg(test)]
    return crate::sys::temp_dir()
        .join(format!("picacho-test-shortcuts-{}", std::process::id()))
        .join(FILE);
    #[allow(unreachable_code)]
    crate::manage::paths::config_dir()
        .map(|dir| dir.join(FILE))
        .unwrap_or_else(|| crate::sys::temp_dir().join(FILE))
}

/// Which part of Settings → Keyboard Shortcuts an action is listed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Group {
    Messages,
    Mailbox,
    Writing,
    App,
}
impl Group {
    pub(super) const ALL: [Self; 4] = [Self::Messages, Self::Mailbox, Self::Writing, Self::App];
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::Messages => t!("shortcuts-messages"),
            Self::Mailbox => t!("shortcuts-mailbox"),
            Self::Writing => t!("shortcuts-writing"),
            Self::App => t!("shortcuts-window-app"),
        }
    }
}

/// An action a shortcut can be given to.
pub(super) struct Bindable {
    /// Its name in `shortcuts.txt`.
    pub(super) name: &'static str,
    /// Its name in Settings.
    pub(super) label: &'static str,
    pub(super) group: Group,
    /// Its keys unless the file changes them.
    pub(super) default: String,
    /// What the keys do, and where (key context): an action may be one
    /// command in the main window and another in the composer.
    pub(super) targets: Vec<(Box<dyn gpui::Action>, &'static str)>,
}

/// Every action shortcuts can be given to, in the order Settings lists them.
pub(super) fn bindable() -> Vec<Bindable> {
    use Group::*;
    use composer::{
        Bold, Bullets, Dictate, FindInDraft, Heading, InlineCode, InsertLink, Italic, Numbers,
        QuoteLines, SaveDraft, SendDraft, Strike, TogglePreview, Underline,
    };
    fn b(
        group: Group,
        name: &'static str,
        label: &'static str,
        keys: &str,
        action: impl gpui::Action,
    ) -> Bindable {
        entry(group, name, label, keys, vec![(Box::new(action), "Mail")])
    }
    fn composing(
        name: &'static str,
        label: &'static str,
        keys: &str,
        action: impl gpui::Action,
    ) -> Bindable {
        entry(
            Writing,
            name,
            label,
            keys,
            vec![(Box::new(action), "Composer")],
        )
    }
    fn entry(
        group: Group,
        name: &'static str,
        label: &'static str,
        keys: &str,
        targets: Vec<(Box<dyn gpui::Action>, &'static str)>,
    ) -> Bindable {
        Bindable {
            name,
            label,
            group,
            default: keys.to_owned(),
            targets,
        }
    }
    // Send in the main window (its menu) and in a composer is one shortcut.
    let send = entry(
        Writing,
        "send",
        t!("shortcuts-send"),
        "secondary-enter",
        vec![
            (Box::new(SendMail), "Mail"),
            (Box::new(SendDraft), "Composer"),
        ],
    );
    vec![
        b(
            Messages,
            "reply",
            t!("shortcuts-reply"),
            "secondary-shift-r",
            Reply,
        ),
        b(
            Messages,
            "reply-all",
            t!("shortcuts-reply-all"),
            "secondary-alt-r",
            ReplyAll,
        ),
        b(
            Messages,
            "reply-list",
            t!("shortcuts-reply-list"),
            "secondary-alt-p",
            ReplyList,
        ),
        b(
            Messages,
            "forward",
            t!("shortcuts-forward"),
            "secondary-shift-f",
            ForwardMail,
        ),
        b(
            Messages,
            "redirect",
            t!("shortcuts-redirect"),
            "secondary-alt-e",
            RedirectMail,
        ),
        b(
            Messages,
            "edit-as-new",
            t!("shortcuts-edit-as-new"),
            "secondary-shift-e",
            EditAsNew,
        ),
        b(
            Messages,
            "archive",
            t!("shortcuts-archive"),
            "secondary-shift-a",
            Archive,
        ),
        b(
            Messages,
            "delete",
            t!("shortcuts-move-to-trash"),
            "secondary-backspace",
            DeleteMail,
        ),
        b(
            Messages,
            "move-to-spam",
            t!("shortcuts-move-to-spam"),
            "secondary-shift-j",
            MoveToSpam,
        ),
        b(
            Messages,
            "toggle-read",
            t!("shortcuts-mark-as-read-unread"),
            "secondary-shift-u",
            ToggleRead,
        ),
        b(
            Messages,
            "toggle-star",
            t!("shortcuts-star-unstar"),
            "secondary-shift-s",
            ToggleStar,
        ),
        b(
            Messages,
            "next-message",
            t!("shortcuts-next-message"),
            "alt-down",
            Next,
        ),
        b(
            Messages,
            "previous-message",
            t!("shortcuts-previous-message"),
            "alt-up",
            Previous,
        ),
        b(
            Messages,
            "open-in-window",
            t!("shortcuts-open-in-new-window"),
            "secondary-o",
            OpenInWindow,
        ),
        b(
            Messages,
            "find-in-message",
            t!("shortcuts-find-in-message"),
            "secondary-f",
            FindInMessage,
        ),
        b(
            Messages,
            "print",
            t!("shortcuts-print"),
            "secondary-p",
            PrintMessage,
        ),
        // None unless given one: the File menu and the message's menus
        // offer them.
        b(
            Messages,
            "print-conversation",
            t!("print-print-conversation"),
            "",
            PrintConversation,
        ),
        b(
            Messages,
            "save-conversation-as-pdf",
            t!("print-save-conversation-as-pdf"),
            "",
            SaveConversationAsPdf,
        ),
        b(
            Messages,
            "read-aloud",
            t!("read-aloud-shortcut-read"),
            "secondary-alt-u",
            ReadAloud,
        ),
        // None unless given one: the player's close button stops it.
        b(
            Messages,
            "stop-reading-aloud",
            t!("read-aloud-shortcut-stop"),
            "",
            StopReadingAloud,
        ),
        b(
            Messages,
            "read-aloud-faster",
            t!("read-aloud-shortcut-faster"),
            "",
            ReadAloudFaster,
        ),
        b(
            Messages,
            "read-aloud-slower",
            t!("read-aloud-shortcut-slower"),
            "",
            ReadAloudSlower,
        ),
        b(
            Messages,
            "toggle-contact-panel",
            t!("shortcuts-show-hide-contact-panel"),
            "secondary-alt-i",
            ToggleContactPanel,
        ),
        b(
            Mailbox,
            "refresh",
            t!("shortcuts-refresh"),
            "secondary-r",
            Refresh,
        ),
        b(
            Mailbox,
            "search-mailbox",
            t!("shortcuts-search-mailbox"),
            "secondary-alt-f",
            Search,
        ),
        b(
            Mailbox,
            "quick-filter",
            t!("shortcuts-quick-filter"),
            "secondary-shift-k",
            ToggleQuickFilter,
        ),
        b(
            Mailbox,
            "select-all",
            t!("shortcuts-select-all-messages"),
            "secondary-a",
            SelectAllMail,
        ),
        b(
            Mailbox,
            "attachments",
            t!("shortcuts-browse-attachments"),
            "secondary-alt-a",
            ShowAttachmentBrowser,
        ),
        b(
            Mailbox,
            "group-by-conversation",
            t!("shortcuts-group-by-conversation"),
            "secondary-shift-t",
            ToggleThreads,
        ),
        b(
            Mailbox,
            "go-inbox",
            t!("shortcuts-go-to-inbox"),
            "secondary-1",
            GoInbox,
        ),
        b(
            Mailbox,
            "go-starred",
            t!("shortcuts-go-to-starred"),
            "secondary-2",
            GoStarred,
        ),
        b(
            Mailbox,
            "go-sent",
            t!("shortcuts-go-to-sent"),
            "secondary-3",
            GoSent,
        ),
        b(
            Mailbox,
            "go-drafts",
            t!("shortcuts-go-to-drafts"),
            "secondary-4",
            GoDrafts,
        ),
        b(
            Mailbox,
            "go-archive",
            t!("shortcuts-go-to-archive"),
            "secondary-5",
            GoArchive,
        ),
        b(
            Mailbox,
            "go-spam",
            t!("shortcuts-go-to-spam"),
            "secondary-6",
            GoSpam,
        ),
        b(
            Mailbox,
            "go-trash",
            t!("shortcuts-go-to-trash"),
            "secondary-7",
            GoTrash,
        ),
        b(
            Mailbox,
            "go-all-mail",
            t!("shortcuts-go-to-all-mail"),
            "secondary-8",
            GoAllMail,
        ),
        b(
            Mailbox,
            "new-tab",
            t!("tabs-new-tab"),
            "secondary-t",
            NewTab,
        ),
        b(
            Mailbox,
            "close-tab",
            t!("tabs-close-tab"),
            "secondary-shift-w",
            CloseTab,
        ),
        b(
            Mailbox,
            "next-tab",
            t!("tabs-next-tab"),
            "ctrl-tab",
            NextTab,
        ),
        b(
            Mailbox,
            "previous-tab",
            t!("tabs-previous-tab"),
            "ctrl-shift-tab",
            PreviousTab,
        ),
        b(
            Mailbox,
            "next-workspace",
            t!("workspaces-next-workspace"),
            "secondary-alt-]",
            NextWorkspace,
        ),
        b(
            Mailbox,
            "previous-workspace",
            t!("workspaces-previous-workspace"),
            "secondary-alt-[",
            PreviousWorkspace,
        ),
        b(
            Writing,
            "new-message",
            t!("shortcuts-new-message"),
            "secondary-n",
            Compose,
        ),
        send,
        composing(
            "save-draft",
            t!("shortcuts-save-draft"),
            "secondary-s",
            SaveDraft,
        ),
        composing("bold", t!("shortcuts-bold"), "secondary-b", Bold),
        composing("italic", t!("shortcuts-italic"), "secondary-i", Italic),
        composing(
            "underline",
            t!("shortcuts-underline"),
            "secondary-u",
            Underline,
        ),
        composing(
            "strikethrough",
            t!("shortcuts-strikethrough"),
            "secondary-shift-x",
            Strike,
        ),
        composing("code", t!("shortcuts-code"), "secondary-e", InlineCode),
        composing(
            "link",
            t!("shortcuts-insert-link"),
            "secondary-k",
            InsertLink,
        ),
        composing(
            "bulleted-list",
            t!("shortcuts-bulleted-list"),
            "secondary-shift-8",
            Bullets,
        ),
        composing(
            "numbered-list",
            t!("shortcuts-numbered-list"),
            "secondary-shift-7",
            Numbers,
        ),
        composing(
            "quote",
            t!("shortcuts-quote"),
            "secondary-shift-9",
            QuoteLines,
        ),
        composing(
            "heading",
            t!("shortcuts-heading"),
            "secondary-alt-1",
            Heading,
        ),
        composing(
            "preview-formatting",
            t!("shortcuts-preview-formatting"),
            "secondary-shift-p",
            TogglePreview,
        ),
        composing(
            "find-in-draft",
            t!("shortcuts-find-in-draft"),
            "secondary-f",
            FindInDraft,
        ),
        composing(
            "dictate",
            t!("dictation-shortcut"),
            "secondary-alt-d",
            Dictate,
        ),
        b(
            Writing,
            "undo",
            t!("shortcuts-undo"),
            "secondary-z",
            gpui_component::input::Undo,
        ),
        // In the window; a composer's own ⌘K (Insert Link) wins inside it.
        b(
            App,
            "command-palette",
            t!("shortcuts-command-palette"),
            "secondary-k",
            ShowCommandPalette,
        ),
        b(
            App,
            "settings",
            t!("shortcuts-settings"),
            "secondary-,",
            ShowAccounts,
        ),
        b(
            App,
            "toggle-sidebar",
            t!("shortcuts-show-hide-sidebar"),
            if MAC_KEYS { "ctrl-cmd-s" } else { "ctrl-alt-s" },
            ToggleSidebar,
        ),
        b(
            App,
            "toggle-dark-mode",
            t!("shortcuts-light-dark-appearance"),
            "secondary-shift-l",
            ToggleTheme,
        ),
        b(
            App,
            "zoom-in",
            t!("shortcuts-zoom-in"),
            "secondary-=, secondary-+",
            ZoomIn,
        ),
        b(
            App,
            "zoom-out",
            t!("shortcuts-zoom-out"),
            "secondary--",
            ZoomOut,
        ),
        b(
            App,
            "actual-size",
            t!("shortcuts-actual-size"),
            "secondary-0",
            ActualSize,
        ),
        b(App, "close", t!("shortcuts-close-cancel"), "escape", Close),
        b(
            App,
            "minimize",
            t!("shortcuts-minimize"),
            "secondary-m",
            Minimize,
        ),
        b(
            App,
            "close-window",
            t!("shortcuts-close-window"),
            "secondary-w",
            CloseWindow,
        ),
        b(
            App,
            "lock",
            t!("shortcuts-lock-picacho"),
            "secondary-alt-l",
            LockApp,
        ),
        b(
            App,
            "quit",
            t!("shortcuts-quit-picacho"),
            "secondary-q",
            Quit,
        ),
    ]
}

/// What the mouse does that isn't a shortcut to change, shown with them.
pub(super) fn gestures() -> [(&'static str, String); 2] {
    let secondary = if MAC_KEYS {
        "⌘"
    } else {
        t!("shortcuts-ctrl")
    };
    let shift = if MAC_KEYS {
        "⇧"
    } else {
        t!("shortcuts-shift")
    };
    [
        (
            t!("shortcuts-select-a-range-of-messages"),
            format!("{shift}Click"),
        ),
        (
            t!("shortcuts-add-to-or-take-from-the"),
            format!("{secondary}Click"),
        ),
    ]
}

/// The file's changes: action name → keys.
fn parse(text: &str) -> HashMap<String, String> {
    text.lines()
        .map(|l| l.split('#').next().unwrap_or("").trim())
        .filter_map(|l| l.split_once('='))
        .map(|(name, keys)| (name.trim().to_lowercase(), keys.trim().to_lowercase()))
        .filter(|(name, _)| !name.is_empty())
        .collect()
}

/// The file at `path` as text, at most `MAX_FILE` bytes of it (a line cut
/// off there is left out), bytes that aren't UTF-8 replaced. Empty when
/// there's no file.
fn read_bounded(path: &std::path::Path) -> std::io::Result<String> {
    use std::io::Read as _;
    let mut bytes = Vec::new();
    crate::sys::fs::File::open(path)?
        .take(MAX_FILE + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_FILE {
        bytes.truncate(MAX_FILE as usize);
        let end = bytes.iter().rposition(|&b| b == b'\n').map_or(0, |i| i + 1);
        bytes.truncate(end);
    }
    Ok(match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(e) => String::from_utf8_lossy(e.as_bytes()).into_owned(),
    })
}

/// The shortcuts as the file at `path` changes them.
pub(super) fn overrides_from(path: &std::path::Path) -> HashMap<String, String> {
    read_bounded(path).map(|t| parse(&t)).unwrap_or_default()
}

/// The preset the file's changes start from: Picacho's own when it names
/// none, or one that isn't known.
pub(super) fn preset_of(custom: &HashMap<String, String>) -> Preset {
    custom
        .get(PRESET)
        .and_then(|id| Preset::from_id(id))
        .unwrap_or_default()
}

/// An action's keys before the file changes them: its preset's, or
/// Picacho's default.
pub(super) fn base(b: &Bindable, custom: &HashMap<String, String>) -> String {
    match preset_of(custom).keys(b.name) {
        Some(keys) => keys.to_owned(),
        None => b.default.clone(),
    }
}

/// The file's header, above a line per action.
const HEADER: &str = "# Picacho's keyboard shortcuts, also changed in Settings → Keyboard Shortcuts.\n\
     # Take the # off a line and change its keys; changes apply without restarting.\n\
     # `secondary` is Cmd on macOS and iPadOS and Ctrl elsewhere; other\n\
     # modifiers are ctrl, alt, shift and cmd. Separate several shortcuts\n\
     # with commas; `none` takes an action's shortcut away. A key without\n\
     # Cmd, Ctrl or Alt (`e`, `g i`) works while no text field is being typed in.\n\
     # `preset` starts from another app's shortcuts: picacho, gmail,\n\
     # apple-mail, thunderbird or vim. The lines below are its keys.\n";

/// The file's text for `preset` without changes: its line, then every
/// action with its keys commented out.
fn preset_text(preset: Preset) -> String {
    let custom = HashMap::from([(PRESET.to_owned(), preset.id().to_owned())]);
    let mut text = String::from(HEADER);
    text.push_str(&format!("\n{PRESET} = {}\n", preset.id()));
    let all = bindable();
    for group in Group::ALL {
        text.push_str(&format!("\n# {}\n", group.title()));
        for b in all.iter().filter(|b| b.group == group) {
            text.push_str(&format!("# {} = {}\n", b.name, base(b, &custom)));
        }
    }
    text
}

/// Writes `text` to `path` whole or not at all: to a file beside it,
/// then moved over it, so the watcher never reads half a file.
fn write_atomic(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        crate::sys::fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = std::path::PathBuf::from(tmp);
    crate::sys::fs::write(&tmp, text)?;
    crate::sys::fs::rename(&tmp, path).inspect_err(|_| {
        let _ = crate::sys::fs::remove_file(&tmp);
    })
}

/// Starts the file at `path` over from `preset`, every change gone.
fn apply_preset_at(path: &std::path::Path, preset: Preset) -> std::io::Result<()> {
    write_atomic(path, &preset_text(preset))
}

/// The file, written with every action and its default (commented out)
/// if there is none yet.
pub(super) fn ensure_file() -> std::io::Result<std::path::PathBuf> {
    let path = file_path();
    ensure_file_at(&path)?;
    Ok(path)
}

fn ensure_file_at(path: &std::path::Path) -> std::io::Result<()> {
    if path.exists() {
        return Ok(());
    }
    write_atomic(path, &preset_text(Preset::Picacho))
}

/// `text` with `name`'s line, set or commented out, replaced by `line`: in
/// the same place, or at the end when the file doesn't have one.
fn with_line(text: &str, name: &str, line: &str) -> String {
    let names = |l: &str| {
        let l = l.trim_start().trim_start_matches('#');
        l.split('#')
            .next()
            .and_then(|l| l.split_once('='))
            .is_some_and(|(n, _)| n.trim().eq_ignore_ascii_case(name))
    };
    let mut out: Vec<&str> = Vec::new();
    let mut placed = false;
    for l in text.lines() {
        if names(l) {
            if !placed {
                out.push(line);
                placed = true;
            }
        } else {
            out.push(l);
        }
    }
    if !placed {
        out.push(line);
    }
    let mut out = out.join("\n");
    out.push('\n');
    out
}

/// Gives `name` these keys in the file at `path` (`none` for no shortcut),
/// or its preset's (or default) again with `None`.
fn set_at(path: &std::path::Path, name: &str, keys: Option<&str>) -> std::io::Result<()> {
    set_many_at(path, &[(name, keys)])
}

/// [`set_at`] for several actions, the file written once.
fn set_many_at(path: &std::path::Path, changes: &[(&str, Option<&str>)]) -> std::io::Result<()> {
    ensure_file_at(path)?;
    let mut text = read_bounded(path)?;
    let custom = parse(&text);
    let all = bindable();
    for &(name, keys) in changes {
        // A line is written for actions there are, never for `preset`.
        let Some(b) = all.iter().find(|b| b.name == name) else {
            continue;
        };
        let line = match keys {
            Some(keys) => format!("{name} = {keys}"),
            None => format!("# {name} = {}", base(b, &custom)),
        };
        text = with_line(&text, name, &line);
    }
    write_atomic(path, &text)
}

/// The host's operating system, for reading `secondary`: an iPad's
/// shortcuts are read as a Mac's.
fn os() -> gpui::OperatingSystem {
    if MAC_KEYS {
        gpui::OperatingSystem::Mac
    } else if cfg!(windows) {
        gpui::OperatingSystem::Windows
    } else {
        gpui::OperatingSystem::Linux
    }
}

/// One shortcut as its keystrokes: one (`secondary-shift-r`), or several
/// pressed one after another (`secondary-k secondary-s`).
/// Several keys or more than `MAX_STROKES`, and keys GPUI would take for
/// something else (a lone modifier, an empty key), aren't read.
fn strokes(keys: &str) -> Option<Vec<Keystroke>> {
    let keys = unalias(keys);
    let strokes = keys
        .split_whitespace()
        .map(|k| {
            Keystroke::parse_with_os(k, os())
                .ok()
                .filter(|s| !s.key.is_empty())
        })
        .collect::<Option<Vec<_>>>()?;
    (!strokes.is_empty() && strokes.len() <= MAX_STROKES).then_some(strokes)
}

/// The shortcuts in a comma-separated list, each as written, at most
/// `MAX_SHORTCUTS` of them. A comma right after a modifier
/// (`secondary-,`, not `secondary--,`) is the comma key, not a separator.
fn split(keys: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut start = 0;
    // Where the keystroke being read began.
    let mut stroke = 0;
    for (i, ch) in keys.char_indices() {
        if ch.is_whitespace() {
            stroke = i + ch.len_utf8();
        } else if ch == ',' {
            let so_far = &keys[stroke..i];
            let after_modifier = so_far.len() > 1
                && so_far.ends_with('-')
                && !so_far[..so_far.len() - 1].ends_with('-');
            if !after_modifier {
                out.push(&keys[start..i]);
                start = i + 1;
                stroke = i + 1;
            }
        }
    }
    out.push(&keys[start..]);
    out.into_iter()
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .take(MAX_SHORTCUTS)
        .map(str::to_owned)
        .collect()
}

/// The shortcuts in `keys` if every one can be read and there is one.
fn readable(keys: &str) -> Option<Vec<String>> {
    let keys = split(keys);
    (!keys.is_empty() && keys.iter().all(|k| strokes(k).is_some())).then_some(keys)
}

/// The shortcuts an action has: the file's when they can be read, its
/// preset's (or default) otherwise, none for `none`.
pub(super) fn effective(b: &Bindable, custom: &HashMap<String, String>) -> Vec<String> {
    match custom.get(b.name).map(String::as_str) {
        Some("none") => Vec::new(),
        Some(keys) => readable(keys).unwrap_or_else(|| split(&base(b, custom))),
        None => split(&base(b, custom)),
    }
}

/// Two shortcuts' keystrokes, when both can be read.
fn both(a: &str, b: &str) -> Option<(Vec<Keystroke>, Vec<Keystroke>)> {
    Some((strokes(a)?, strokes(b)?))
}

fn one(a: &Keystroke, b: &Keystroke) -> bool {
    a.modifiers == b.modifiers && a.key == b.key
}

/// Whether two shortcuts are the same keys, however they're written.
fn same(a: &str, b: &str) -> bool {
    match both(a, b) {
        Some((a, b)) => a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| one(a, b)),
        None => a.eq_ignore_ascii_case(b),
    }
}

/// Whether one shortcut begins the other (`secondary-k` and
/// `secondary-k secondary-s`), or they're the same: pressing the shorter
/// waits to see whether the longer is coming.
#[cfg(test)]
fn competes(a: &str, b: &str) -> bool {
    Parsed::new(a).competes(&Parsed::new(b))
}

/// A shortcut with its keystrokes read once, for comparing it with many.
struct Parsed {
    text: String,
    strokes: Option<Vec<Keystroke>>,
}
impl Parsed {
    fn new(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            strokes: strokes(text),
        }
    }
    fn all(keys: &[String]) -> Vec<Self> {
        keys.iter().map(|k| Self::new(k)).collect()
    }
    /// [`competes`].
    fn competes(&self, other: &Self) -> bool {
        match (&self.strokes, &other.strokes) {
            (Some(a), Some(b)) => a.iter().zip(b).all(|(a, b)| one(a, b)),
            _ => self.text.eq_ignore_ascii_case(&other.text),
        }
    }
}

/// Whether an action has its preset's shortcuts (Picacho's default
/// without one).
pub(super) fn is_default(b: &Bindable, custom: &HashMap<String, String>) -> bool {
    let now = effective(b, custom);
    let default = split(&base(b, custom));
    now.len() == default.len() && now.iter().zip(&default).all(|(a, b)| same(a, b))
}

/// Whether two actions' shortcuts would be pressed in the same place.
fn overlap(a: &Bindable, b: &Bindable) -> bool {
    a.targets
        .iter()
        .any(|(_, ca)| b.targets.iter().any(|(_, cb)| ca == cb))
}

/// The other actions given one of `keys`, or one beginning or begun by
/// one of them, where they'd compete.
pub(super) fn clashes<'a>(
    b: &Bindable,
    keys: &[String],
    all: &'a [Bindable],
    custom: &HashMap<String, String>,
) -> Vec<&'a Bindable> {
    let theirs: Vec<Vec<Parsed>> = all
        .iter()
        .map(|o| Parsed::all(&effective(o, custom)))
        .collect();
    clashes_among(b, &Parsed::all(keys), all, &theirs)
}

/// [`clashes`] with every action's shortcuts (`theirs`, in `all`'s order)
/// read already: Settings finds each action's clashes on every frame.
fn clashes_among<'a>(
    b: &Bindable,
    mine: &[Parsed],
    all: &'a [Bindable],
    theirs: &[Vec<Parsed>],
) -> Vec<&'a Bindable> {
    all.iter()
        .zip(theirs)
        .filter(|(o, _)| o.name != b.name && overlap(b, o))
        .filter(|(_, keys)| keys.iter().any(|k| mine.iter().any(|m| k.competes(m))))
        .map(|(o, _)| o)
        .collect()
}

/// Keystrokes pressed one after another as the file writes them.
pub(super) fn written(strokes: &[Keystroke]) -> String {
    strokes
        .iter()
        .map(written_one)
        .collect::<Vec<_>>()
        .join(" ")
}

/// A pressed keystroke as the file writes it, `secondary` for ⌘ on macOS
/// and Ctrl elsewhere.
fn written_one(k: &Keystroke) -> String {
    let m = &k.modifiers;
    let mac = MAC_KEYS;
    let mut out = String::new();
    if (mac && m.platform) || (!mac && m.control) {
        out.push_str("secondary-");
    }
    if mac && m.control {
        out.push_str("ctrl-");
    }
    if !mac && m.platform {
        out.push_str("super-");
    }
    if m.alt {
        out.push_str("alt-");
    }
    if m.shift {
        out.push_str("shift-");
    }
    if m.function {
        out.push_str("fn-");
    }
    // Spelled out where the file would read the character as syntax.
    match ALIASES.iter().find(|(_, char)| *char == k.key) {
        Some((name, _)) => out.push_str(name),
        None => out.push_str(&k.key),
    }
    out
}

/// A shortcut as Settings shows it: ⌃⌥⇧⌘R on macOS, Ctrl+Shift+R
/// elsewhere, keystrokes pressed one after another apart.
pub(super) fn shown(keys: &str) -> String {
    match strokes(keys) {
        Some(strokes) => shown_strokes(&strokes),
        None => keys.to_owned(),
    }
}

/// Keystrokes as Settings shows them.
pub(super) fn shown_strokes(strokes: &[Keystroke]) -> String {
    strokes.iter().map(shown_one).collect::<Vec<_>>().join(" ")
}

fn shown_one(k: &Keystroke) -> String {
    let m = &k.modifiers;
    let mac = MAC_KEYS;
    let key = match k.key.as_str() {
        "enter" if mac => "↩".to_owned(),
        "enter" => t!("shortcuts-enter").to_owned(),
        "backspace" if mac => "⌫".to_owned(),
        "delete" if mac => "⌦".to_owned(),
        "tab" if mac => "⇥".to_owned(),
        "escape" => t!("shortcuts-esc").to_owned(),
        "up" => "↑".to_owned(),
        "down" => "↓".to_owned(),
        "left" => "←".to_owned(),
        "right" => "→".to_owned(),
        "pageup" => t!("shortcuts-page-up").to_owned(),
        "pagedown" => t!("shortcuts-page-down").to_owned(),
        "space" => t!("shortcuts-space").to_owned(),
        key if key.chars().count() == 1
            || key.starts_with('f') && key[1..].parse::<u8>().is_ok() =>
        {
            key.to_uppercase()
        }
        key => {
            let mut c = key.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect())
                .unwrap_or_default()
        }
    };
    if mac {
        let mut out = String::new();
        for (on, sign) in [
            (m.function, t!("shortcuts-fn")),
            (m.control, "⌃"),
            (m.alt, "⌥"),
            (m.shift, "⇧"),
            (m.platform, "⌘"),
        ] {
            if on {
                out.push_str(sign);
            }
        }
        out + &key
    } else {
        let super_key = if cfg!(windows) {
            t!("shortcuts-win")
        } else {
            t!("shortcuts-super")
        };
        [
            (m.control, t!("shortcuts-ctrl-2")),
            (m.platform, super_key),
            (m.alt, t!("shortcuts-alt")),
            (m.shift, t!("shortcuts-shift-2")),
            (m.function, t!("shortcuts-fn-2")),
        ]
        .into_iter()
        .filter(|(on, _)| *on)
        .map(|(_, name)| name.to_owned())
        .chain([key])
        .collect::<Vec<_>>()
        .join("+")
    }
}

/// The file's changes as last loaded, for Settings to show, and each
/// action's shortcuts with them, for tooltips.
struct Custom {
    changes: HashMap<String, String>,
    current: HashMap<&'static str, Vec<String>>,
}
impl Global for Custom {}
impl Custom {
    fn new(changes: HashMap<String, String>) -> Self {
        let current = bindable()
            .iter()
            .map(|b| (b.name, effective(b, &changes)))
            .collect();
        Self { changes, current }
    }
}

/// The file's changes as last loaded.
pub(super) fn custom(cx: &App) -> HashMap<String, String> {
    cx.try_global::<Custom>()
        .map(|c| c.changes.clone())
        .unwrap_or_default()
}

/// The first shortcut `name` has now, as shown, if it has one.
pub(super) fn current(name: &str, cx: &App) -> Option<String> {
    let first = match cx.try_global::<Custom>() {
        Some(c) => c.current.get(name)?.first().cloned(),
        // Not loaded yet (tests): the default.
        None => bindable()
            .into_iter()
            .find(|b| b.name == name)
            .and_then(|b| split(&b.default).into_iter().next()),
    };
    first.map(|k| shown(&k))
}

/// A tooltip naming `name`'s shortcut as it is now ("Reply · ⇧⌘R"), or
/// just the label when it has none.
pub(super) fn tip(label: &str, name: &str, cx: &App) -> String {
    tip_then(label, name, |keys| keys.to_owned(), cx)
}

/// [`tip`], saying what the shortcut does ("Select · ⌘A selects all"):
/// `said` words the keys.
pub(super) fn tip_then(
    label: &str,
    name: &str,
    said: impl FnOnce(&str) -> String,
    cx: &App,
) -> String {
    match current(name, cx) {
        Some(keys) => format!("{label} · {}", said(&keys)),
        None => label.to_owned(),
    }
}

/// The key bindings of the actions above, as the file at `path` changes them,
/// along with any lines that could not be parsed.
pub(super) fn bindings_from(path: &std::path::Path, cx: &App) -> (Vec<KeyBinding>, Vec<String>) {
    bindings_for(&overrides_from(path), cx)
}

fn bindings_for(custom: &HashMap<String, String>, cx: &App) -> (Vec<KeyBinding>, Vec<String>) {
    let mut out = Vec::new();
    let mut warnings = Vec::new();
    let preset = preset_of(custom);
    if let Some(id) = custom.get(PRESET)
        && Preset::from_id(id).is_none()
    {
        let msg = t!(
            "shortcuts-the-preset-isnt-known",
            preset = id.as_str(),
            default = Preset::Picacho.label()
        );
        eprintln!("Picacho: {msg}");
        warnings.push(msg);
    }
    for b in bindable() {
        let load = |keys: &str| -> Option<Vec<KeyBinding>> {
            let mut bindings = Vec::new();
            for k in readable(keys)? {
                for (action, context) in &b.targets {
                    let context = if guarded(&k) {
                        format!("({context}) && {GUARD}")
                    } else {
                        (*context).to_owned()
                    };
                    let context = Some(std::rc::Rc::new(
                        KeyBindingContextPredicate::parse(&context).ok()?,
                    ));
                    bindings.push(
                        KeyBinding::load(
                            &for_gpui(&k),
                            action.boxed_clone(),
                            context,
                            false,
                            None,
                            cx,
                        )
                        .ok()?,
                    );
                }
            }
            Some(bindings)
        };
        let base = preset.keys(b.name).unwrap_or(&b.default);
        match custom.get(b.name).map(String::as_str) {
            Some("none") => {}
            Some(keys) => match load(keys) {
                Some(bindings) => out.extend(bindings),
                None => {
                    let msg = t!(
                        "shortcuts-the-shortcut-for-isnt-understood-keeping",
                        keys = keys,
                        name = b.name,
                        default = base
                    );
                    eprintln!("Picacho: {msg}");
                    warnings.push(msg);
                    out.extend(load(base).unwrap_or_default());
                }
            },
            None => out.extend(load(base).unwrap_or_default()),
        }
    }
    (out, warnings)
}

/// Where a shortcut [`guarded`] works besides its own place: while
/// Picacho's window isn't showing a dialog (`Browse`, which the main
/// window's root adds then; see `ui::MailApp::root`), and while neither a
/// text field (`Input`, the rich editor's too) nor a menu has the keyboard.
pub(super) const GUARD: &str = "Browse && !Input && !PopupMenu";

/// Whether a shortcut starts with a key typed as is, without ⌘, Ctrl,
/// Alt or Fn: a letter (`e`), a symbol (`#`, `shift-3`), an arrow or
/// Backspace, which a text field would take for itself. Those shortcuts
/// only work outside text fields and menus (`GUARD`). Escape and the
/// function keys aren't typed, and work everywhere.
fn guarded(keys: &str) -> bool {
    strokes(keys)
        .and_then(|s| s.into_iter().next())
        .is_some_and(|first| typed_alone(&first))
}

/// Whether a keystroke is one a text field takes: [`guarded`]'s first key.
fn typed_alone(k: &Keystroke) -> bool {
    let m = &k.modifiers;
    let function_key = k
        .key
        .strip_prefix('f')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    !(m.control || m.alt || m.platform || m.function || k.key == "escape" || function_key)
}

/// Every action's default keys are bound, in every place they work.
#[cfg(test)]
pub(super) fn defaults_all_load(cx: &App) {
    let (bindings, warnings) = bindings_for(&HashMap::new(), cx);
    assert!(warnings.is_empty());
    let expected: usize = bindable()
        .iter()
        .map(|b| split(&b.default).len() * b.targets.len())
        .sum();
    assert_eq!(bindings.len(), expected, "a default shortcut didn't load");
}

/// Clears and rebuilds the active keymap from `path`, preserving the base
/// component bindings snapshotted at startup. Returns any parse warnings.
pub(super) fn reload_from(path: &std::path::Path, cx: &mut App) -> Vec<String> {
    let base = cx
        .try_global::<BaseBindings>()
        .map(|b| b.0.clone())
        .unwrap_or_default();
    cx.clear_key_bindings();
    if !base.is_empty() {
        cx.bind_keys(base);
    }
    let (app, warnings) = app_bindings_from(path, cx);
    cx.bind_keys(app);
    cx.set_global(Custom::new(overrides_from(path)));
    warnings
}

/// Reloads `shortcuts.txt` into the live keymap without restarting.
pub(super) fn reload(cx: &mut App) -> Vec<String> {
    reload_from(&file_path(), cx)
}

/// Watches `shortcuts.txt` for edits (mtime/size changes) and reloads it
/// automatically while Picacho runs.
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
pub(super) fn watch(cx: &mut App) {
    type Stamp = Option<(Option<web_time::SystemTime>, u64)>;
    fn stamp(path: &std::path::Path) -> Stamp {
        let meta = crate::sys::fs::metadata(path).ok()?;
        Some((meta.modified().ok(), meta.len()))
    }
    let path = file_path();
    let mut last = stamp(&path);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor()
                .timer(Duration::from_millis(1500))
                .await;
            let now = stamp(&path);
            if now != last {
                last = now;
                cx.update(|cx| {
                    reload(cx);
                    cx.refresh_windows();
                });
            }
        }
    })
    .detach();
}

/// Settings → Keyboard Shortcuts: the action waiting for keys, if any.
#[derive(Default)]
pub(super) struct KeysUi {
    recording: Option<&'static str>,
    /// Takes every keystroke while recording, before shortcuts see it.
    intercept: Option<Subscription>,
    /// Why the last keys pressed weren't taken.
    hint: Option<String>,
    /// Keys pressed so far: another may follow, for a sequence.
    pressed: Vec<Keystroke>,
    /// Counts keys pressed, so a pause saves only after the last.
    presses: u64,
    /// A preset chosen while shortcuts were changed from the current one,
    /// waiting to be confirmed: it replaces those changes.
    pending_preset: Option<Preset>,
}

/// How long recording waits for another key of a sequence, as long as
/// pressing a sequence waits between its keys.
const SEQUENCE_PAUSE: Duration = Duration::from_millis(1000);
/// The most keys in a sequence recorded.
const SEQUENCE_MAX: usize = 3;

#[derive(Clone)]
pub(super) enum KeyAction {
    /// Waits for keys to give this action.
    Record(&'static str),
    /// Stops waiting for keys.
    Cancel,
    /// Gives this action its default shortcut again.
    Reset(&'static str),
    /// Takes this action's shortcut away.
    Remove(&'static str),
    /// Every action's preset (or default) shortcut again.
    ResetAll,
    /// Opens `shortcuts.txt` in the system's text editor.
    OpenFile,
    /// Starts over from this preset's shortcuts; asks first when
    /// shortcuts were changed, which it would replace.
    Preset(Preset),
    /// Starts over from the preset waiting to be confirmed.
    ConfirmPreset,
    /// Keeps the shortcuts as they are instead.
    CancelPreset,
}

impl MailApp {
    pub(super) fn key_action(&mut self, action: KeyAction, cx: &mut Context<Self>) {
        match action {
            KeyAction::Record(name) => {
                let this = cx.weak_entity();
                let intercept = cx.intercept_keystrokes(move |e, _, cx| {
                    let k = e.keystroke.clone();
                    let taken = this
                        .update(cx, |this, cx| {
                            // Settings closed or went to another page meanwhile.
                            let open = this.modal == Some(Modal::Settings)
                                || this.settings_window.is_some();
                            if !open || this.page != Page::Shortcuts {
                                this.stop_recording(cx);
                                return false;
                            }
                            // Modifiers alone are waited past, for the key they go with.
                            if !k.is_modifier_key() {
                                this.recorded(k, cx);
                            }
                            true
                        })
                        .unwrap_or(false);
                    if taken {
                        cx.stop_propagation();
                    }
                });
                self.keys_ui = KeysUi {
                    recording: Some(name),
                    intercept: Some(intercept),
                    ..Default::default()
                };
            }
            KeyAction::Cancel => self.stop_recording(cx),
            KeyAction::Reset(name) => {
                self.stop_recording(cx);
                self.save_shortcut(name, None, cx);
            }
            KeyAction::Remove(name) => {
                self.stop_recording(cx);
                self.save_shortcut(name, Some("none"), cx);
            }
            KeyAction::ResetAll => {
                self.stop_recording(cx);
                let preset = preset_of(&custom(cx));
                match apply_preset_at(&file_path(), preset) {
                    Ok(()) => {
                        self.apply_shortcuts(cx);
                        let said = if preset == Preset::Picacho {
                            t!("shortcuts-every-shortcut-is-back-to-its").to_owned()
                        } else {
                            t!(
                                "shortcuts-every-shortcut-is-back-to-preset",
                                preset = preset.label()
                            )
                        };
                        self.notice(said, false, cx);
                    }
                    Err(e) => {
                        self.notice(t!("shortcuts-couldnt-save-the-shortcuts", e = e), true, cx)
                    }
                }
            }
            KeyAction::Preset(preset) => {
                self.stop_recording(cx);
                let custom = custom(cx);
                let changed = bindable().iter().any(|b| !is_default(b, &custom));
                if changed {
                    // Asked on the page, beside the presets.
                    self.keys_ui.pending_preset = Some(preset);
                } else if preset != preset_of(&custom) {
                    self.use_preset(preset, cx);
                }
            }
            KeyAction::ConfirmPreset => {
                let pending = self.keys_ui.pending_preset.take();
                self.stop_recording(cx);
                if let Some(preset) = pending {
                    self.use_preset(preset, cx);
                }
            }
            KeyAction::CancelPreset => self.keys_ui.pending_preset = None,
            KeyAction::OpenFile => match ensure_file() {
                Ok(path) => cx.open_with_system(&path),
                Err(e) => self.notice(
                    t!("shortcuts-couldnt-write-the-shortcuts-file", e = e),
                    true,
                    cx,
                ),
            },
        }
        cx.notify();
    }

    /// Whether the main window shows mail, calendars and the like without
    /// a dialog over them, so its root adds the `Browse` key context
    /// ([`GUARD`]) for shortcuts of keys typed as they are.
    pub(super) fn browsing(&self) -> bool {
        self.modal.is_none() && !self.onboarding && self.closing.is_none()
    }

    /// Starts the shortcuts over from `preset`.
    fn use_preset(&mut self, preset: Preset, cx: &mut Context<Self>) {
        match apply_preset_at(&file_path(), preset) {
            Ok(()) => {
                self.apply_shortcuts(cx);
                self.notice(
                    t!("shortcuts-now-using-preset", preset = preset.label()),
                    false,
                    cx,
                );
            }
            Err(e) => self.notice(t!("shortcuts-couldnt-save-the-shortcuts", e = e), true, cx),
        }
    }

    fn stop_recording(&mut self, cx: &mut Context<Self>) {
        let ui = std::mem::take(&mut self.keys_ui);
        // Dropped once the keystroke that ended it is through.
        if let Some(intercept) = ui.intercept {
            cx.defer(move |_| drop(intercept));
        }
    }

    /// Keys pressed while an action waits for them. They're saved after
    /// a pause, unless another follows to make a sequence.
    fn recorded(&mut self, k: Keystroke, cx: &mut Context<Self>) {
        if self.keys_ui.recording.is_none() {
            return;
        }
        let m = &k.modifiers;
        if k.key == "escape" && !m.modified() {
            self.stop_recording(cx);
            cx.notify();
            return;
        }
        // Space, Enter and Tab alone press buttons and move between them;
        // a letter, symbol, arrow or Backspace alone works only outside
        // text fields (`guarded`), which writing never is. After the first
        // key of a sequence, any key is fine.
        let activates = matches!(k.key.as_str(), "space" | "enter" | "tab");
        let outside_text = self.keys_ui.recording.is_some_and(|name| {
            bindable()
                .iter()
                .find(|b| b.name == name)
                .is_some_and(|b| b.targets.iter().all(|(_, context)| *context == "Mail"))
        });
        if self.keys_ui.pressed.is_empty()
            && !(m.control || m.alt || m.platform || m.function)
            && (activates || (typed_alone(&k) && !outside_text))
        {
            self.keys_ui.hint = Some(if MAC_KEYS {
                t!("shortcuts-add-or-to-that-key").into()
            } else {
                t!("shortcuts-add-ctrl-or-alt-to-that").into()
            });
            cx.notify();
            return;
        }
        self.keys_ui.hint = None;
        self.keys_ui.pressed.push(k);
        self.keys_ui.presses += 1;
        if self.keys_ui.pressed.len() >= SEQUENCE_MAX {
            self.save_recorded(cx);
            return;
        }
        let presses = self.keys_ui.presses;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SEQUENCE_PAUSE).await;
            let _ = this.update(cx, |this, cx| {
                if this.keys_ui.presses == presses && this.keys_ui.recording.is_some() {
                    this.save_recorded(cx);
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// Gives the keys recorded to the action waiting for them.
    fn save_recorded(&mut self, cx: &mut Context<Self>) {
        let Some(name) = self.keys_ui.recording else {
            return;
        };
        let keys = written(&self.keys_ui.pressed);
        self.stop_recording(cx);
        if keys.is_empty() {
            return;
        }
        // The keys are this action's now; others with the very same keys
        // where they'd compete give them up.
        let all = bindable();
        let custom = custom(cx);
        let mut taken = Vec::new();
        if let Some(me) = all.iter().find(|b| b.name == name) {
            for other in clashes(me, std::slice::from_ref(&keys), &all, &custom) {
                let theirs = effective(other, &custom);
                if !theirs.iter().any(|o| same(o, &keys)) {
                    // Only begins or is begun by them: both keep theirs.
                    continue;
                }
                let left: Vec<String> = theirs.into_iter().filter(|o| !same(o, &keys)).collect();
                let left = if left.is_empty() {
                    "none".to_owned()
                } else {
                    left.join(", ")
                };
                if let Err(e) = set_at(&file_path(), other.name, Some(&left)) {
                    self.notice(t!("shortcuts-couldnt-save-the-shortcuts", e = e), true, cx);
                    return;
                }
                taken.push(other.label);
            }
        }
        self.save_shortcut(name, Some(&keys), cx);
        if !taken.is_empty() {
            self.notice(
                t!(
                    "shortcuts-no-longer-has",
                    actions = taken.join(", "),
                    keys = shown(&keys)
                ),
                false,
                cx,
            );
        }
        cx.notify();
    }

    fn save_shortcut(&mut self, name: &str, keys: Option<&str>, cx: &mut Context<Self>) {
        match set_at(&file_path(), name, keys) {
            Ok(()) => self.apply_shortcuts(cx),
            Err(e) => self.notice(t!("shortcuts-couldnt-save-the-shortcuts", e = e), true, cx),
        }
    }

    fn apply_shortcuts(&mut self, cx: &mut Context<Self>) {
        reload(cx);
        cx.refresh_windows();
    }

    /// Settings → Keyboard Shortcuts' presets: a card for each, the one
    /// the shortcuts start from chosen, chosen with one click (asking first
    /// when that would replace changed shortcuts).
    fn presets_section(
        &self,
        all: &[Bindable],
        custom: &HashMap<String, String>,
        cx: &Context<Self>,
    ) -> Div {
        let c = self.colors();
        let touch = self.mobile.on;
        let current = preset_of(custom);
        let changed = all.iter().filter(|b| !is_default(b, custom)).count();
        let cards = Preset::ALL.iter().map(|&preset| {
            let selected = preset == current;
            let id = format!("shortcut-preset-{}", preset.id());
            let selector = id.clone();
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector)
                .role(Role::RadioButton)
                .aria_label(preset.label())
                .aria_selected(selected)
                .aria_toggled(if selected {
                    Toggled::True
                } else {
                    Toggled::False
                })
                .focusable()
                .tab_stop(true)
                .w(px(if touch { 200. } else { 172. }))
                .min_h(px(if touch { mobile::TOUCH } else { 56. }))
                .flex()
                .flex_col()
                .gap(px(2.))
                .px_3()
                .py_2()
                .rounded(px(radius_lg()))
                .border_2()
                .border_color(rgb(if selected { c.accent } else { c.border }))
                .bg(rgb(c.raised))
                .cursor_pointer()
                .when(!selected, |d| {
                    d.hover(move |s| s.border_color(rgb(c.muted)))
                })
                .focus_visible(move |s| s.border_color(rgb(c.accent)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(c.ts(13.))
                                .font_weight(FontWeight::MEDIUM)
                                .child(preset.label()),
                        )
                        .when(selected, |d| d.child(icon_el("check", 13., c.accent))),
                )
                .child(
                    div()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(preset.about()),
                )
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Keys(KeyAction::Preset(preset)), w, cx)
                }))
        });
        let gallery = div()
            .id("shortcut-presets")
            .debug_selector(|| "shortcut-presets".into())
            .role(Role::RadioGroup)
            .aria_label(t!("shortcuts-presets"))
            .flex()
            .flex_wrap()
            .gap_2()
            .children(cards);
        let mut section = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.section(t!("shortcuts-presets")))
            .child(
                div()
                    .px_1()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("shortcuts-presets-explained")),
            )
            .child(gallery);
        if let Some(pending) = self.keys_ui.pending_preset {
            section = section.child(
                div()
                    .id("shortcut-preset-confirm")
                    .debug_selector(|| "shortcut-preset-confirm".into())
                    .role(Role::Alert)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .rounded(px(radius_lg()))
                    .border_1()
                    .border_color(rgb(c.warning))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(160.))
                            .text_size(c.ts(12.))
                            .child(t!(
                                "shortcuts-preset-replaces-changes",
                                preset = pending.label(),
                                count = changed
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(self.button(
                                "shortcut-preset-cancel",
                                t!("shortcuts-keep-my-shortcuts"),
                                "close",
                                Action::Keys(KeyAction::CancelPreset),
                                false,
                                cx,
                            ))
                            .child(self.button(
                                "shortcut-preset-apply",
                                &t!("shortcuts-use-preset", preset = pending.label()),
                                "keyboard",
                                Action::Keys(KeyAction::ConfirmPreset),
                                true,
                                cx,
                            )),
                    ),
            );
        } else if changed > 0 {
            section = section.child(
                div()
                    .px_1()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!(
                        "shortcuts-changed-from-preset",
                        preset = current.label(),
                        count = changed
                    )),
            );
        }
        section
    }

    /// Settings → Keyboard Shortcuts.
    pub(super) fn shortcuts_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let all = bindable();
        let custom = custom(cx);
        let changed = all.iter().any(|b| !is_default(b, &custom));
        // Each action's shortcuts, read once for this frame's clashes.
        let effective_all: Vec<Vec<String>> = all.iter().map(|b| effective(b, &custom)).collect();
        let parsed_all: Vec<Vec<Parsed>> = effective_all.iter().map(|k| Parsed::all(k)).collect();
        // On a tablet, every control takes a fingertip.
        let touch = self.mobile.on;
        let button_size = if touch { mobile::TOUCH } else { 24. };
        let chip = move |text: String| {
            div()
                .px_2()
                .py(px(3.))
                .rounded(px(radius_sm()))
                .bg(rgb(c.bg))
                .border_1()
                .border_color(rgb(c.border))
                .text_size(px(12.))
                .text_color(rgb(c.text))
                .child(text)
        };
        let icon_button =
            move |id: String, icon: &'static str, tip: &'static str, action: KeyAction| {
                div()
                    .id(SharedString::from(id.clone()))
                    .debug_selector(move || id)
                    .role(Role::Button)
                    .aria_label(tip)
                    .focusable()
                    .tab_stop(true)
                    .size(px(button_size))
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius_sm()))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.raised)))
                    .child(icon_el(icon, 13., c.muted))
                    .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(Action::Keys(action.clone()), w, cx)
                    }))
            };
        let mut page = self.settings_column().child(
            div()
                .px_1()
                .text_size(px(12.))
                .text_color(rgb(c.muted))
                .child(if touch {
                    t!("shortcuts-tap-a-shortcut-and-press-the")
                } else {
                    t!("shortcuts-click-a-shortcut-and-press-the")
                }),
        );
        page = page.child(self.presets_section(&all, &custom, cx));
        for group in Group::ALL {
            let mut rows = div()
                .flex()
                .flex_col()
                .px_4()
                .py_2()
                .rounded(px(radius_lg()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised));
            for (i, b) in all.iter().enumerate().filter(|(_, b)| b.group == group) {
                let keys = &effective_all[i];
                let recording = self.keys_ui.recording == Some(b.name);
                let clash = clashes_among(b, &parsed_all[i], &all, &parsed_all);
                let name = b.name;
                let label = b.label;
                let id = format!("shortcut-{name}");
                let keys_el = div()
                    .id(SharedString::from(id.clone()))
                    .debug_selector(move || id)
                    .role(Role::Button)
                    .aria_label(t!("shortcuts-change-the-shortcut-for", label = label))
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_color(rgb(c.accent)))
                    .min_w(px(120.))
                    .min_h(px(if touch { mobile::TOUCH } else { 30. }))
                    .px_1()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_end()
                    .gap_1()
                    .rounded(px(radius_sm()))
                    .border_1()
                    .cursor_pointer()
                    .map(|d| {
                        if recording {
                            let pressed = &self.keys_ui.pressed;
                            let note = match &self.keys_ui.hint {
                                Some(hint) => hint.clone(),
                                None if pressed.is_empty() => {
                                    t!("shortcuts-press-keys-esc-cancels").into()
                                }
                                // A pause saves them; another key makes a sequence.
                                None => "…".into(),
                            };
                            d.border_color(rgb(c.accent))
                                .bg(rgb(c.soft))
                                .when(!pressed.is_empty(), |d| {
                                    d.child(chip(shown_strokes(pressed)))
                                })
                                .child(
                                    div()
                                        .px_1()
                                        .text_size(px(12.))
                                        .text_color(rgb(c.accent))
                                        .child(note),
                                )
                        } else if keys.is_empty() {
                            d.border_color(rgb(c.surface))
                                .hover(move |s| s.border_color(rgb(c.border)))
                                .child(
                                    div()
                                        .px_1()
                                        .text_size(px(12.))
                                        .text_color(rgb(c.muted))
                                        .child(t!("shortcuts-none")),
                                )
                        } else {
                            d.border_color(rgb(c.surface))
                                .hover(move |s| s.border_color(rgb(c.border)))
                                .children(keys.iter().map(|k| chip(shown(k))))
                        }
                    })
                    .on_click(cx.listener(move |this, _, w, cx| {
                        let action = if recording {
                            KeyAction::Cancel
                        } else {
                            KeyAction::Record(name)
                        };
                        this.handle(Action::Keys(action), w, cx)
                    }));
                let row = div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .py_1()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().text_size(px(13.)).child(label))
                            .when(!clash.is_empty(), |d| {
                                let names: Vec<&str> = clash.iter().map(|o| o.label).collect();
                                d.child(div().text_size(px(11.)).text_color(rgb(c.warning)).child(
                                    t!("shortcuts-also-used-by", actions = names.join(", ")),
                                ))
                            }),
                    )
                    .child(keys_el)
                    // Kept in place when hidden, so the shortcuts line up.
                    .child(div().size(px(button_size)).flex_shrink_0().when(
                        !is_default(b, &custom),
                        |d| {
                            d.child(icon_button(
                                format!("shortcut-reset-{name}"),
                                "undo",
                                t!("shortcuts-use-the-default-shortcut"),
                                KeyAction::Reset(name),
                            ))
                        },
                    ))
                    .child(div().size(px(button_size)).flex_shrink_0().when(
                        !keys.is_empty(),
                        |d| {
                            d.child(icon_button(
                                format!("shortcut-remove-{name}"),
                                "close",
                                t!("shortcuts-no-shortcut"),
                                KeyAction::Remove(name),
                            ))
                        },
                    ));
                rows = rows.child(row);
            }
            // What a mouse does, which a touch screen doesn't have.
            if group == Group::Mailbox && !touch {
                for (label, keys) in gestures() {
                    rows = rows.child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .py_1()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(px(13.))
                                    .text_color(rgb(c.muted))
                                    .child(label),
                            )
                            .child(
                                div()
                                    .min_w(px(120.))
                                    .px_1()
                                    .flex()
                                    .justify_end()
                                    .child(chip(keys).text_color(rgb(c.muted))),
                            )
                            .child(div().w(px(56.)).flex_shrink_0()),
                    );
                }
            }
            page = page.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(self.section(group.title()))
                    .child(rows),
            );
        }
        // A tablet has no text editor to open the file in: only resetting.
        if touch {
            return page
                .when(changed, |page| {
                    page.child(div().flex().child(self.button(
                        "reset-shortcuts",
                        t!("shortcuts-reset-all-shortcuts"),
                        "undo",
                        Action::Keys(KeyAction::ResetAll),
                        false,
                        cx,
                    )))
                })
                .into_any_element();
        }
        page.child(
            self.settings_group(
                t!("shortcuts-shortcuts-file"),
                Rows::new().row(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(160.))
                                .truncate()
                                .text_size(px(12.))
                                .text_color(rgb(c.muted))
                                .child(file_path().display().to_string()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .child(self.button(
                                    "open-shortcuts",
                                    t!("shortcuts-edit-as-text"),
                                    "external",
                                    Action::Keys(KeyAction::OpenFile),
                                    false,
                                    cx,
                                ))
                                .when(changed, |d| {
                                    d.child(self.button(
                                        "reset-shortcuts",
                                        t!("shortcuts-reset-all-shortcuts"),
                                        "undo",
                                        Action::Keys(KeyAction::ResetAll),
                                        false,
                                        cx,
                                    ))
                                }),
                        ),
                ),
            ),
        )
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Action as _;
    use std::prelude::v1::test;

    #[test]
    fn lines_name_actions_and_keys() {
        let m = parse("# comment\nreply = Ctrl-R # mine\n  archive=none\nbad line\n");
        assert_eq!(m.get("reply").map(String::as_str), Some("ctrl-r"));
        assert_eq!(m.get("archive").map(String::as_str), Some("none"));
        assert_eq!(m.len(), 2);
    }

    #[test]
    fn a_changed_shortcut_takes_the_place_of_its_line() {
        let text = "# header\n# reply = secondary-shift-r\n# archive = secondary-shift-a\n";
        let text = with_line(text, "reply", "reply = ctrl-y");
        assert_eq!(
            text,
            "# header\nreply = ctrl-y\n# archive = secondary-shift-a\n"
        );
        // Set again, and back to the default: still one line, in place.
        let text = with_line(&text, "reply", "# reply = secondary-shift-r");
        assert_eq!(
            text,
            "# header\n# reply = secondary-shift-r\n# archive = secondary-shift-a\n"
        );
        // An action the file doesn't list yet goes at the end.
        let text = with_line(&text, "bold", "bold = none");
        assert!(text.ends_with("# archive = secondary-shift-a\nbold = none\n"));
    }

    #[test]
    fn settings_saves_shortcuts_to_the_file() {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-shortcuts-{}", uuid::Uuid::new_v4()));
        let path = dir.join("shortcuts.txt");
        set_at(&path, "reply", Some("secondary-y")).unwrap();
        set_at(&path, "archive", Some("none")).unwrap();
        let custom = overrides_from(&path);
        assert_eq!(custom.get("reply").map(String::as_str), Some("secondary-y"));
        assert_eq!(custom.get("archive").map(String::as_str), Some("none"));
        let all = bindable();
        let reply = all.iter().find(|b| b.name == "reply").unwrap();
        let archive = all.iter().find(|b| b.name == "archive").unwrap();
        assert!(!is_default(reply, &custom));
        assert!(effective(archive, &custom).is_empty());
        set_at(&path, "reply", None).unwrap();
        let custom = overrides_from(&path);
        assert!(is_default(reply, &custom));
        // The file still lists every action once.
        let text = crate::sys::fs::read_to_string(&path).unwrap();
        assert_eq!(text.matches("reply =").count(), 1);
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_ipads_secondary_key_is_command() {
        assert_eq!(secondary_as_cmd("secondary-shift-r"), "cmd-shift-r");
        assert_eq!(secondary_as_cmd("secondary--"), "cmd--");
        assert_eq!(secondary_as_cmd("Secondary-k secondary-s"), "cmd-k cmd-s");
        assert_eq!(secondary_as_cmd("ctrl-alt-s"), "ctrl-alt-s");
        assert_eq!(secondary_as_cmd("escape"), "escape");
        // Read as GPUI reads it: ⌘, whatever the host.
        let k =
            Keystroke::parse_with_os(&secondary_as_cmd("secondary-k"), gpui::OperatingSystem::Ios)
                .unwrap();
        assert!(k.modifiers.platform && !k.modifiers.control);
        // Elsewhere the shortcut goes to GPUI as written.
        if !cfg!(target_os = "ios") {
            assert_eq!(for_gpui("secondary-k"), "secondary-k");
        }
    }

    #[test]
    fn pressed_keys_are_written_and_shown_for_this_platform() {
        let k = Keystroke::parse_with_os("secondary-shift-r", os()).unwrap();
        assert_eq!(written(std::slice::from_ref(&k)), "secondary-shift-r");
        let shown = shown("secondary-shift-r");
        if MAC_KEYS {
            assert_eq!(shown, "⇧⌘R");
        } else {
            assert_eq!(shown, "Ctrl+Shift+R");
        }
        assert!(same(
            "secondary-alt-r",
            &written(&[Keystroke::parse_with_os("secondary-alt-r", os()).unwrap()])
        ));
    }

    #[test]
    fn sequences_are_read_shown_and_compete_with_what_begins_them() {
        let all = bindable();
        let mut custom = HashMap::new();
        custom.insert("archive".to_owned(), "secondary-k secondary-a".to_owned());
        let archive = all.iter().find(|b| b.name == "archive").unwrap();
        assert_eq!(effective(archive, &custom), vec!["secondary-k secondary-a"]);
        assert!(same("secondary-k secondary-a", "SECONDARY-k   secondary-a"));
        assert!(!same("secondary-k", "secondary-k secondary-a"));
        assert!(competes("secondary-k", "secondary-k secondary-a"));
        assert!(!competes("secondary-j", "secondary-k secondary-a"));
        let both = shown("secondary-k secondary-a");
        assert_eq!(
            both,
            format!("{} {}", shown("secondary-k"), shown("secondary-a"))
        );
        // Code (⌘E) doesn't compete; Insert Link (⌘K) waits on it, but
        // that's the composer, not the main window. The command palette's
        // ⌘K is the main window's, so it does.
        let names = |found: Vec<&Bindable>| found.iter().map(|b| b.name).collect::<Vec<_>>();
        assert_eq!(
            names(clashes(
                archive,
                &effective(archive, &custom),
                &all,
                &custom
            )),
            vec!["command-palette"]
        );
        let refresh = all.iter().find(|b| b.name == "refresh").unwrap();
        let clash = names(clashes(refresh, &["secondary-k".into()], &all, &custom));
        assert_eq!(clash, vec!["archive", "command-palette"]);
    }

    #[test]
    fn shortcuts_clash_only_where_both_work() {
        let all = bindable();
        let custom = HashMap::new();
        let find = |n: &str| all.iter().find(|b| b.name == n).unwrap();
        // Save Draft (composer) and Star (main window) don't compete...
        let star = find("toggle-star");
        assert!(clashes(star, &["secondary-s".into()], &all, &custom).is_empty());
        // ...but Reply's keys given to Forward do.
        let forward = find("forward");
        let clash: Vec<_> = clashes(forward, &["secondary-shift-r".into()], &all, &custom)
            .iter()
            .map(|b| b.name)
            .collect();
        assert_eq!(clash, vec!["reply"]);
        // No default competes with another.
        for b in &all {
            assert!(
                clashes(b, &effective(b, &custom), &all, &custom).is_empty(),
                "{}",
                b.name
            );
        }
    }

    #[gpui::test]
    fn keys_pressed_in_settings_become_the_shortcut(cx: &mut gpui::TestAppContext) {
        use super::super::tests::{act, center, frame, open, store};
        let (view, cx) = open(store(), cx);
        // Help → Keyboard Shortcuts is Settings' page.
        act(&view, Action::Help, cx);
        frame(cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.page, Page::Shortcuts);
            assert!(this.modal == Some(Modal::Settings) || this.settings_window.is_some());
        });
        assert!(cx.debug_bounds("shortcut-forward").is_some());

        // Escape stops waiting without changing anything.
        act(&view, Action::Keys(KeyAction::Record("forward")), cx);
        cx.simulate_keystrokes("escape");
        view.read_with(cx, |this, _| assert!(this.keys_ui.recording.is_none()));
        assert!(!overrides_from(&file_path()).contains_key("forward"));

        // Space alone isn't taken (it presses buttons); with the secondary
        // key a letter is, and Reply, which had it, gives it up.
        act(&view, Action::Keys(KeyAction::Record("forward")), cx);
        cx.simulate_keystrokes("space");
        view.read_with(cx, |this, _| {
            assert_eq!(this.keys_ui.recording, Some("forward"));
            assert!(this.keys_ui.pressed.is_empty());
            assert!(this.keys_ui.hint.is_some());
        });
        let secondary = if MAC_KEYS { "cmd" } else { "ctrl" };
        cx.simulate_keystrokes(&format!("{secondary}-shift-r"));
        // Waiting for another key of a sequence, until a pause.
        view.read_with(cx, |this, _| assert_eq!(this.keys_ui.pressed.len(), 1));
        assert!(!overrides_from(&file_path()).contains_key("forward"));
        cx.executor().advance_clock(SEQUENCE_PAUSE);
        cx.run_until_parked();
        frame(cx);
        let custom = overrides_from(&file_path());
        assert_eq!(
            custom.get("forward").map(String::as_str),
            Some("secondary-shift-r")
        );
        assert_eq!(custom.get("reply").map(String::as_str), Some("none"));
        view.read_with(cx, |this, cx| {
            assert!(this.keys_ui.recording.is_none());
            assert_eq!(super::custom(cx), custom);
        });

        // Tooltips name the shortcut as it is now.
        view.read_with(cx, |_, cx| {
            assert_eq!(tip("@Reply", "reply", cx), "@Reply");
            assert_eq!(
                tip("@Forward", "forward", cx),
                format!("@Forward · {}", shown("secondary-shift-r"))
            );
        });

        // Keys pressed one after another make a sequence; a plain letter is
        // fine after the first.
        act(&view, Action::Keys(KeyAction::Record("archive")), cx);
        cx.simulate_keystrokes(&format!("{secondary}-k"));
        cx.simulate_keystrokes("a");
        cx.executor().advance_clock(SEQUENCE_PAUSE);
        cx.run_until_parked();
        let custom = overrides_from(&file_path());
        assert_eq!(
            custom.get("archive").map(String::as_str),
            Some("secondary-k a")
        );
        cx.update(|_, cx| {
            let keymap = cx.key_bindings();
            let keymap = keymap.borrow();
            let archive: Vec<usize> = keymap
                .bindings()
                .filter(|b| b.action().name() == Archive.name())
                .map(|b| b.keystrokes().len())
                .collect();
            assert_eq!(archive, vec![2], "the sequence is bound");
        });
        view.read_with(cx, |_, cx| {
            assert_eq!(
                tip("@Archive", "archive", cx),
                format!("@Archive · {}", shown("secondary-k a"))
            );
        });

        // A preset chosen with shortcuts changed asks first, and keeping
        // them changes nothing.
        let before = crate::sys::fs::read_to_string(file_path()).unwrap();
        act(&view, Action::Keys(KeyAction::Preset(Preset::Gmail)), cx);
        frame(cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.keys_ui.pending_preset, Some(Preset::Gmail))
        });
        assert!(cx.debug_bounds("shortcut-preset-confirm").is_some());
        act(&view, Action::Keys(KeyAction::CancelPreset), cx);
        view.read_with(cx, |this, _| assert!(this.keys_ui.pending_preset.is_none()));
        assert_eq!(crate::sys::fs::read_to_string(file_path()).unwrap(), before);

        // Confirmed, the file starts over from Gmail's keys.
        act(&view, Action::Keys(KeyAction::Preset(Preset::Gmail)), cx);
        let apply = center(cx, "shortcut-preset-apply");
        cx.simulate_click(apply, Modifiers::none());
        cx.run_until_parked();
        let custom = overrides_from(&file_path());
        assert_eq!(preset_of(&custom), Preset::Gmail);
        assert!(!custom.contains_key("forward"), "the changes are gone");
        let all = bindable();
        let find = |n: &str| all.iter().find(|b| b.name == n).unwrap();
        assert_eq!(effective(find("archive"), &custom), vec!["e"]);
        assert!(all.iter().all(|b| is_default(b, &custom)));
        view.read_with(cx, |this, cx| {
            assert!(this.keys_ui.pending_preset.is_none());
            assert_eq!(tip("@Archive", "archive", cx), "@Archive · E");
        });
        // Bound outside text fields and dialogs only.
        cx.update(|_, cx| {
            let keymap = cx.key_bindings();
            let keymap = keymap.borrow();
            let archive: Vec<String> = keymap
                .bindings()
                .filter(|b| b.action().name() == Archive.name())
                .map(|b| b.predicate().map(|p| p.to_string()).unwrap_or_default())
                .collect();
            assert_eq!(archive.len(), 1);
            assert!(archive[0].contains("Browse") && archive[0].contains("!Input"));
        });
        // Settings is a dialog: no single-key shortcuts behind it.
        view.read_with(cx, |this, _| {
            assert_eq!(this.browsing(), this.modal.is_none() && !this.onboarding)
        });

        // On a preset, an action of the mail list takes a key alone...
        act(&view, Action::Keys(KeyAction::Record("archive")), cx);
        cx.simulate_keystrokes("y");
        cx.executor().advance_clock(SEQUENCE_PAUSE);
        cx.run_until_parked();
        let custom = overrides_from(&file_path());
        assert_eq!(custom.get("archive").map(String::as_str), Some("y"));
        assert_eq!(preset_of(&custom), Preset::Gmail, "the preset stays");
        // ...but writing, always in a text field, doesn't.
        act(&view, Action::Keys(KeyAction::Record("bold")), cx);
        cx.simulate_keystrokes("y");
        view.read_with(cx, |this, _| {
            assert_eq!(this.keys_ui.recording, Some("bold"));
            assert!(this.keys_ui.pressed.is_empty());
        });
        act(&view, Action::Keys(KeyAction::Cancel), cx);
        // An action's own reset goes back to the preset's keys.
        act(&view, Action::Keys(KeyAction::Reset("archive")), cx);
        let custom = overrides_from(&file_path());
        assert_eq!(effective(find("archive"), &custom), vec!["e"]);
        // So does Reset All, keeping the preset.
        act(&view, Action::Keys(KeyAction::Remove("reply")), cx);
        act(&view, Action::Keys(KeyAction::ResetAll), cx);
        let custom = overrides_from(&file_path());
        assert_eq!(preset_of(&custom), Preset::Gmail);
        assert_eq!(effective(find("reply"), &custom), vec!["r"]);
        // With nothing changed, another preset is used at once.
        act(&view, Action::Keys(KeyAction::Preset(Preset::Picacho)), cx);
        view.read_with(cx, |this, _| assert!(this.keys_ui.pending_preset.is_none()));
        let custom = overrides_from(&file_path());
        assert_eq!(preset_of(&custom), Preset::Picacho);

        act(&view, Action::Keys(KeyAction::ResetAll), cx);
        let custom = overrides_from(&file_path());
        assert!(bindable().iter().all(|b| is_default(b, &custom)));
        assert!(
            bindable()
                .iter()
                .all(|b| effective(b, &custom) == split(&b.default))
        );
        let _ = crate::sys::fs::remove_dir_all(file_path().parent().unwrap());
    }

    #[gpui::test]
    fn the_main_window_says_when_keys_alone_are_shortcuts(cx: &mut gpui::TestAppContext) {
        use super::super::tests::{frame, open, store};
        let (view, cx) = open(store(), cx);
        let browsing = |cx: &mut gpui::VisualTestContext| {
            frame(cx);
            cx.update(|w, _| {
                w.context_stack()
                    .iter()
                    .any(|c| c.contains("Browse") && c.contains("Mail"))
            })
        };
        view.update_in(cx, |this, w, cx| {
            this.onboarding = false;
            this.modal = None;
            w.focus(&this.focus, cx);
            cx.notify();
        });
        assert!(browsing(cx));
        // A dialog over the mail: keys alone are typed, not shortcuts.
        view.update(cx, |this, cx| {
            this.modal = Some(Modal::About);
            cx.notify();
        });
        assert!(!browsing(cx));
        view.update(cx, |this, cx| {
            this.modal = None;
            this.onboarding = true;
            cx.notify();
        });
        assert!(!browsing(cx));
    }

    fn temp_file() -> (std::path::PathBuf, std::path::PathBuf) {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-shortcuts-{}", uuid::Uuid::new_v4()));
        let path = dir.join("shortcuts.txt");
        (dir, path)
    }

    #[test]
    fn presets_are_named_and_found_by_name() {
        for preset in Preset::ALL {
            assert_eq!(Preset::from_id(preset.id()), Some(preset));
            assert_eq!(
                Preset::from_id(&preset.id().to_uppercase()),
                Some(preset),
                "names are matched ignoring case"
            );
            assert!(!preset.label().is_empty() && !preset.about().is_empty());
        }
        assert_eq!(Preset::from_id(" superhuman "), Some(Preset::Gmail));
        assert_eq!(Preset::from_id("mutt"), Some(Preset::Vim));
        assert_eq!(Preset::from_id("outlook"), None);
        assert_eq!(Preset::default(), Preset::Picacho);
    }

    #[test]
    fn every_presets_keys_are_read_and_dont_compete() {
        let all = bindable();
        for preset in Preset::ALL {
            let custom = HashMap::from([(PRESET.to_owned(), preset.id().to_owned())]);
            for b in &all {
                if let Some(keys) = preset.keys(b.name) {
                    let read = readable(keys)
                        .unwrap_or_else(|| panic!("{}: {} = {keys}", preset.id(), b.name));
                    assert_eq!(effective(b, &custom), read);
                    // Different from the default, or it needn't be listed.
                    assert!(
                        !(read.len() == split(&b.default).len()
                            && read.iter().zip(split(&b.default)).all(|(a, d)| same(a, &d))),
                        "{}: {} is Picacho's default",
                        preset.id(),
                        b.name
                    );
                    // A key alone works only outside text fields: never
                    // in a composer.
                    if b.targets.iter().any(|(_, c)| *c != "Mail") {
                        assert!(
                            read.iter().all(|k| !guarded(k)),
                            "{}: {} can't work while writing",
                            preset.id(),
                            b.name
                        );
                    }
                }
                assert!(
                    clashes(b, &effective(b, &custom), &all, &custom).is_empty(),
                    "{}: {} competes with {:?}",
                    preset.id(),
                    b.name,
                    clashes(b, &effective(b, &custom), &all, &custom)
                        .iter()
                        .map(|o| o.name)
                        .collect::<Vec<_>>()
                );
                assert!(is_default(b, &custom));
            }
        }
        for name in all.iter().map(|b| b.name) {
            assert_ne!(name, PRESET, "`preset` is the file's, not an action's");
        }
    }

    #[test]
    fn preset_names_in_the_table_are_actions() {
        // Every name a preset lists is one `bindable` has, so a renamed
        // action doesn't silently drop out of a preset.
        let all = bindable();
        let names: Vec<&str> = all.iter().map(|b| b.name).collect();
        let text = include_str!("shortcut_presets.rs");
        for line in text.lines() {
            let line = line.trim();
            let Some(rest) = line.strip_prefix('"') else {
                continue;
            };
            let Some((name, tail)) = rest.split_once('"') else {
                continue;
            };
            if tail.trim_start().starts_with("=>") || tail.trim_start().starts_with("if MAC_KEYS") {
                assert!(names.contains(&name), "shortcut_presets.rs names {name}");
            }
        }
    }

    #[test]
    fn commas_and_hashes_are_keys_where_written_so() {
        assert_eq!(split("secondary-,"), vec!["secondary-,"]);
        assert_eq!(
            split("secondary-,, secondary-x"),
            vec!["secondary-,", "secondary-x"]
        );
        // Without a second comma, the comma key begins a sequence.
        assert_eq!(
            split("secondary-, secondary-x"),
            vec!["secondary-, secondary-x"]
        );
        assert_eq!(
            split("secondary--, secondary-x"),
            vec!["secondary--", "secondary-x"]
        );
        assert_eq!(
            split("secondary-=,secondary-+"),
            vec!["secondary-=", "secondary-+"]
        );
        assert_eq!(split(" a , , b "), vec!["a", "b"]);
        assert_eq!(split(&"a,".repeat(100)).len(), MAX_SHORTCUTS);
        assert_eq!(unalias("g hash"), "g #");
        assert_eq!(unalias("secondary-HASH"), "secondary-#");
        assert_eq!(unalias("comma"), ",");
        assert_eq!(unalias("secondary--"), "secondary--");
        assert_eq!(unalias("shift-r"), "shift-r");
        // Settings' ⌘, is read as the comma key.
        let settings = strokes("secondary-,").unwrap();
        assert_eq!(settings[0].key, ",");
        assert!(same("secondary-,", "secondary-comma"));
        // Pressed, they're written spelled out, which reads back the same.
        let hash = Keystroke::parse_with_os("#", os()).unwrap();
        assert_eq!(written(std::slice::from_ref(&hash)), "hash");
        let comma = Keystroke::parse_with_os("secondary-,", os()).unwrap();
        assert_eq!(written(std::slice::from_ref(&comma)), "secondary-comma");
        // A lone modifier, an empty key or too long a sequence isn't read.
        assert!(strokes("secondary-").is_none());
        assert!(strokes("a b c d e").is_none());
        assert!(strokes("a b c d").is_some());
        // Parsed, a `#` stays out of the comment.
        let m = parse("delete = hash # Gmail's\ngo-trash = g hash\n");
        assert_eq!(m.get("delete").map(String::as_str), Some("hash"));
        assert_eq!(m.get("go-trash").map(String::as_str), Some("g hash"));
    }

    #[test]
    fn keys_typed_alone_work_only_outside_text_fields_and_dialogs() {
        for keys in ["e", "shift-3", "hash", "g i", "backspace", "up", "shift-u"] {
            assert!(guarded(keys), "{keys}");
        }
        for keys in [
            "secondary-e",
            "alt-down",
            "escape",
            "f5",
            "ctrl-tab",
            "fn-a",
        ] {
            assert!(!guarded(keys), "{keys}");
        }
        let predicate = KeyBindingContextPredicate::parse(&format!("(Mail) && {GUARD}")).unwrap();
        let stack = |contexts: &[&str]| -> Vec<KeyContext> {
            contexts
                .iter()
                .map(|c| KeyContext::parse(c).unwrap())
                .collect()
        };
        assert!(predicate.depth_of(&stack(&["Mail Browse"])).is_some());
        assert!(
            predicate
                .depth_of(&stack(&["Root", "Mail Browse", "List"]))
                .is_some()
        );
        // A text field, the rich editor, a menu, or a dialog open.
        assert!(
            predicate
                .depth_of(&stack(&["Mail Browse", "Input"]))
                .is_none()
        );
        assert!(
            predicate
                .depth_of(&stack(&["Mail Browse", "Composer", "Input"]))
                .is_none()
        );
        assert!(
            predicate
                .depth_of(&stack(&["Mail Browse", "PopupMenu"]))
                .is_none()
        );
        assert!(predicate.depth_of(&stack(&["Mail"])).is_none());
    }

    #[gpui::test]
    fn presets_bind_their_keys_where_they_work(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            for preset in Preset::ALL {
                let custom = HashMap::from([(PRESET.to_owned(), preset.id().to_owned())]);
                let (bindings, warnings) = bindings_for(&custom, cx);
                assert!(warnings.is_empty(), "{}: {warnings:?}", preset.id());
                let expected: usize = bindable()
                    .iter()
                    .map(|b| effective(b, &custom).len() * b.targets.len())
                    .sum();
                assert_eq!(bindings.len(), expected, "{}", preset.id());
            }

            // Gmail's: `#` (Shift-3 on most keyboards) deletes, `e`
            // archives, outside text fields only.
            let custom = HashMap::from([(PRESET.to_owned(), "gmail".to_owned())]);
            let keymap = gpui::Keymap::new(bindings_for(&custom, cx).0);
            let stack = |contexts: &[&str]| -> Vec<KeyContext> {
                contexts
                    .iter()
                    .map(|c| KeyContext::parse(c).unwrap())
                    .collect()
            };
            let browsing = stack(&["Mail Browse"]);
            let typing = stack(&["Mail Browse", "Input"]);
            let dialog = stack(&["Mail"]);
            let typed = |key: &str, shift: bool, char: &str| Keystroke {
                modifiers: Modifiers {
                    shift,
                    ..Default::default()
                },
                key: key.into(),
                key_char: Some(char.into()),
            };
            let action_for = |k: &Keystroke, stack: &[KeyContext]| {
                keymap
                    .bindings_for_input(std::slice::from_ref(k), stack)
                    .0
                    .first()
                    .map(|b| b.action().name())
            };
            assert_eq!(
                action_for(&typed("e", false, "e"), &browsing),
                Some(Archive.name())
            );
            assert_eq!(action_for(&typed("e", false, "e"), &typing), None);
            assert_eq!(action_for(&typed("e", false, "e"), &dialog), None);
            assert_eq!(
                action_for(&typed("3", true, "#"), &browsing),
                Some(DeleteMail.name())
            );
            // `g` waits for the folder's key.
            let (found, pending) = keymap.bindings_for_input(&[typed("g", false, "g")], &browsing);
            assert!(found.is_empty() && pending);
            let (found, _) = keymap
                .bindings_for_input(&[typed("g", false, "g"), typed("i", false, "i")], &browsing);
            assert_eq!(
                found.first().map(|b| b.action().name()),
                Some(GoInbox.name())
            );
            // Modified shortcuts still work while typing.
            let send = Keystroke::parse_with_os("secondary-enter", os()).unwrap();
            assert_eq!(
                action_for(&send, &stack(&["Mail Browse", "Composer", "Input"])),
                Some(composer::SendDraft.name())
            );

            // A preset that isn't known is said, and Picacho's are kept.
            let custom = HashMap::from([(PRESET.to_owned(), "outlook".to_owned())]);
            let (bindings, warnings) = bindings_for(&custom, cx);
            assert_eq!(warnings.len(), 1);
            assert!(warnings[0].contains("outlook"));
            assert_eq!(bindings.len(), bindings_for(&HashMap::new(), cx).0.len());
        });
    }

    #[test]
    fn a_preset_starts_the_file_over_and_changes_build_on_it() {
        let (dir, path) = temp_file();
        set_at(&path, "reply", Some("secondary-y")).unwrap();
        apply_preset_at(&path, Preset::Thunderbird).unwrap();
        let text = crate::sys::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\npreset = thunderbird\n"));
        assert!(text.contains("# archive = a\n"), "its keys are listed");
        assert!(!dir.join("shortcuts.txt.tmp").exists());
        let custom = overrides_from(&path);
        assert!(!custom.contains_key("reply"), "changes are replaced");
        let all = bindable();
        let find = |n: &str| all.iter().find(|b| b.name == n).unwrap();
        assert_eq!(effective(find("forward"), &custom), vec!["secondary-l"]);
        assert_eq!(effective(find("reply"), &custom), vec!["secondary-shift-r"]);
        // A change, then back to the preset's keys.
        set_at(&path, "archive", Some("shift-a")).unwrap();
        let custom = overrides_from(&path);
        assert_eq!(effective(find("archive"), &custom), vec!["shift-a"]);
        assert!(!is_default(find("archive"), &custom));
        set_at(&path, "archive", None).unwrap();
        let text = crate::sys::fs::read_to_string(&path).unwrap();
        let archive_lines = text
            .lines()
            .filter(|l| l.trim_start_matches(['#', ' ']).starts_with("archive ="))
            .count();
        assert_eq!(archive_lines, 1);
        assert!(text.contains("# archive = a\n"));
        // Keys that can't be read fall back to the preset's, not Picacho's.
        crate::sys::fs::write(&path, format!("{text}forward = secondary-\n")).unwrap();
        let custom = overrides_from(&path);
        assert_eq!(effective(find("forward"), &custom), vec!["secondary-l"]);
        // `preset` is never written as an action's line.
        set_many_at(&path, &[(PRESET, Some("vim")), ("delete", Some("none"))]).unwrap();
        let custom = overrides_from(&path);
        assert_eq!(preset_of(&custom), Preset::Thunderbird);
        assert!(effective(find("delete"), &custom).is_empty());
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_huge_shortcuts_file_is_read_only_so_far() {
        let (dir, path) = temp_file();
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let mut text = String::from("reply = secondary-y\n");
        while (text.len() as u64) < MAX_FILE + 10 {
            text.push_str("# padding padding padding padding\n");
        }
        text.push_str("archive = none\n");
        crate::sys::fs::write(&path, &text).unwrap();
        let read = read_bounded(&path).unwrap();
        assert!(read.len() as u64 <= MAX_FILE);
        assert!(read.ends_with('\n'), "no line is cut in half");
        let custom = overrides_from(&path);
        assert_eq!(custom.get("reply").map(String::as_str), Some("secondary-y"));
        assert!(!custom.contains_key("archive"));
        // Bytes that aren't UTF-8 don't lose the rest.
        crate::sys::fs::write(&path, b"\xff\xfe\nreply = secondary-u\n").unwrap();
        let custom = overrides_from(&path);
        assert_eq!(custom.get("reply").map(String::as_str), Some("secondary-u"));
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    #[gpui::test]
    fn reloading_shortcuts_updates_active_keybindings(cx: &mut gpui::TestAppContext) {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-shortcuts-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("shortcuts.txt");

        cx.update(|cx| {
            // Seed a base binding (like gpui_component::init does) and snapshot it.
            let base = key(cx, "ctrl-shift-b", Hide, Some("TestBase"));
            cx.bind_keys([base]);
            save_base(cx);

            crate::sys::fs::write(&path, "reply = ctrl-alt-r\narchive = none\n").unwrap();
            let warnings = reload_from(&path, cx);
            assert!(warnings.is_empty());

            let active = cx.key_bindings();
            let active = active.borrow();
            let reply_keys: Vec<String> = active
                .bindings()
                .filter(|b| b.action().name() == Reply.name())
                .map(|b| {
                    b.keystrokes()
                        .iter()
                        .map(|k| k.unparse(gpui::OperatingSystem::Linux))
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect();
            assert_eq!(reply_keys, vec!["ctrl-alt-r"]);
            assert!(
                !active
                    .bindings()
                    .any(|b| b.action().name() == Archive.name()),
                "archive = none should remove the Archive binding"
            );
            assert!(
                active.bindings().any(|b| {
                    b.action().name() == Hide.name()
                        && b.predicate()
                            .is_some_and(|p| format!("{p}").contains("TestBase"))
                }),
                "base bindings snapshotted before reload should be preserved"
            );
            drop(active);

            // Edit the file again: live reload replaces the custom Reply key and restores Archive.
            crate::sys::fs::write(&path, "reply = ctrl-shift-y\n").unwrap();
            let warnings = reload_from(&path, cx);
            assert!(warnings.is_empty());

            let active = cx.key_bindings();
            let active = active.borrow();
            let reply_keys: Vec<String> = active
                .bindings()
                .filter(|b| b.action().name() == Reply.name())
                .map(|b| {
                    b.keystrokes()
                        .iter()
                        .map(|k| k.unparse(gpui::OperatingSystem::Linux))
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect();
            assert_eq!(reply_keys, vec!["ctrl-shift-y"]);
            assert!(
                active
                    .bindings()
                    .any(|b| b.action().name() == Archive.name()),
                "removing archive = none should restore Archive's default binding"
            );
        });

        let _ = crate::sys::fs::remove_dir_all(&dir);
    }
}
