//! Built-in sets of keyboard shortcuts modeled on other mail apps, so
//! someone coming from one starts with the keys their fingers know and
//! changes single shortcuts from there (Settings → Keyboard Shortcuts).
//!
//! A preset is a base layer under the shortcuts file's own lines: an
//! action takes the file's keys, else the preset's, else Picacho's
//! default. The file names its preset on a `preset = …` line.
//!
//! Single keys without ⌘/Ctrl or Alt (Gmail's `e`, Mutt's `d`) only work
//! while no text field has the keyboard: see `shortcuts::guarded`.
use super::MAC_KEYS;

/// A built-in set of shortcuts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(in crate::display::ui) enum Preset {
    /// Picacho's own shortcuts: every action's default.
    #[default]
    Picacho,
    /// Gmail's single-key shortcuts, which Superhuman shares (`e`
    /// archives, `#` deletes, `g i` goes to the inbox).
    Gmail,
    /// Apple Mail's menu shortcuts (⌘R replies, ⌃⌘A archives).
    AppleMail,
    /// Thunderbird's (Ctrl+L forwards, `a` archives, `m` marks read).
    Thunderbird,
    /// Mutt's and Vim's keys (`j`/`k` move, `d` deletes, `/` searches).
    Vim,
}

impl Preset {
    pub(in crate::display::ui) const ALL: [Self; 5] = [
        Self::Picacho,
        Self::Gmail,
        Self::AppleMail,
        Self::Thunderbird,
        Self::Vim,
    ];

    /// Its name on the shortcuts file's `preset` line.
    pub(in crate::display::ui) fn id(self) -> &'static str {
        match self {
            Self::Picacho => "picacho",
            Self::Gmail => "gmail",
            Self::AppleMail => "apple-mail",
            Self::Thunderbird => "thunderbird",
            Self::Vim => "vim",
        }
    }

    /// The preset a `preset` line names, if it's one of these. Names are
    /// matched ignoring case, with a few other spellings people may type.
    pub(in crate::display::ui) fn from_id(id: &str) -> Option<Self> {
        let id = id.trim();
        let is = |name: &str| id.eq_ignore_ascii_case(name);
        Some(if is("picacho") || is("default") {
            Self::Picacho
        } else if is("gmail") || is("superhuman") {
            Self::Gmail
        } else if is("apple-mail") || is("apple") || is("mail.app") {
            Self::AppleMail
        } else if is("thunderbird") {
            Self::Thunderbird
        } else if is("vim") || is("mutt") || is("neomutt") {
            Self::Vim
        } else {
            return None;
        })
    }

    /// Its name in Settings.
    pub(in crate::display::ui) fn label(self) -> &'static str {
        match self {
            Self::Picacho => t!("shortcuts-preset-picacho"),
            Self::Gmail => t!("shortcuts-preset-gmail"),
            Self::AppleMail => t!("shortcuts-preset-apple-mail"),
            Self::Thunderbird => t!("shortcuts-preset-thunderbird"),
            Self::Vim => t!("shortcuts-preset-vim"),
        }
    }

    /// A line under its name in Settings, giving a taste of its keys.
    pub(in crate::display::ui) fn about(self) -> &'static str {
        match self {
            Self::Picacho => t!("shortcuts-preset-picacho-about"),
            Self::Gmail => t!("shortcuts-preset-gmail-about"),
            Self::AppleMail => t!("shortcuts-preset-apple-mail-about"),
            Self::Thunderbird => t!("shortcuts-preset-thunderbird-about"),
            Self::Vim => t!("shortcuts-preset-vim-about"),
        }
    }

    /// The keys this preset gives action `name`, written as the shortcuts
    /// file writes them, where they aren't Picacho's default.
    pub(in crate::display::ui) fn keys(self, name: &str) -> Option<&'static str> {
        match self {
            Self::Picacho => None,
            Self::Gmail => gmail(name),
            Self::AppleMail => apple_mail(name),
            Self::Thunderbird => thunderbird(name),
            Self::Vim => vim(name),
        }
    }
}

/// Gmail's keyboard shortcuts (Gmail → Settings → Keyboard shortcuts on),
/// which Superhuman follows for the same actions.
fn gmail(name: &str) -> Option<&'static str> {
    Some(match name {
        "new-message" => "c, secondary-n",
        "reply" => "r",
        "reply-all" => "a",
        "forward" => "f",
        "archive" => "e",
        "delete" => "#",
        "move-to-spam" => "!",
        "toggle-read" => "shift-u, shift-i",
        "toggle-star" => "s",
        "next-message" => "j",
        "previous-message" => "k",
        "search-mailbox" => "/",
        "select-all" => "* a, secondary-a",
        "undo" => "z, secondary-z",
        "go-inbox" => "g i",
        "go-starred" => "g s",
        "go-sent" => "g t",
        "go-drafts" => "g d",
        "go-all-mail" => "g a",
        // Superhuman's: Gmail has none for these.
        "go-archive" => "g e",
        "go-spam" => "g !",
        "go-trash" => "g #",
        "strikethrough" => "alt-shift-5",
        _ => return None,
    })
}

/// Apple Mail's menu shortcuts. Archive's ⌃⌘A is macOS's alone: Ctrl+Alt+A
/// elsewhere is Browse Attachments', so Archive keeps Ctrl+Shift+A there.
fn apple_mail(name: &str) -> Option<&'static str> {
    Some(match name {
        "reply" => "secondary-r",
        "reply-all" => "secondary-shift-r",
        "redirect" => "secondary-shift-e",
        // Its own ⌘⌥E was Redirect's.
        "edit-as-new" => "secondary-alt-e",
        "archive" if MAC_KEYS => "ctrl-cmd-a",
        "delete" => "secondary-backspace, backspace",
        "toggle-star" => "secondary-shift-l",
        // ⇧⌘L is Flag's now.
        "toggle-dark-mode" => "secondary-alt-shift-l",
        "refresh" => "secondary-shift-n",
        "send" => "secondary-shift-d, secondary-enter",
        "quote" => "secondary-'",
        "toggle-sidebar" => "secondary-shift-m",
        _ => return None,
    })
}

/// Thunderbird's keyboard shortcuts.
fn thunderbird(name: &str) -> Option<&'static str> {
    Some(match name {
        "reply-list" => "secondary-shift-l",
        // Ctrl+Shift+L is Reply to List's.
        "toggle-dark-mode" => "secondary-alt-shift-l",
        "forward" => "secondary-l",
        "redirect" => "secondary-b",
        "edit-as-new" => "secondary-e",
        "archive" => "a",
        // The key macOS labels Delete is Backspace to everyone else.
        "delete" if MAC_KEYS => "backspace, secondary-backspace",
        "delete" => "delete, secondary-backspace",
        "move-to-spam" => "j",
        "toggle-read" => "m",
        "toggle-star" => "s",
        "next-message" => "f",
        "previous-message" => "b",
        "refresh" => "f5, secondary-shift-t",
        // Ctrl+Shift+T gets new messages.
        "group-by-conversation" => "secondary-alt-t",
        "search-mailbox" => "secondary-k",
        // Ctrl+K searches.
        "command-palette" => "secondary-shift-p",
        "close-tab" => "secondary-w",
        "close-window" => "secondary-shift-w",
        _ => return None,
    })
}

/// Mutt's index keys (as NeoMutt and mutt-wizard bind them, with `g`
/// going to folders) and Vim's movement.
fn vim(name: &str) -> Option<&'static str> {
    Some(match name {
        "new-message" => "m, secondary-n",
        "reply" => "r",
        "reply-all" => "shift-r",
        "reply-list" => "shift-l",
        "forward" => "f",
        "redirect" => "b",
        "edit-as-new" => "e",
        "archive" => "a",
        "delete" => "d",
        "move-to-spam" => "shift-s",
        "toggle-read" => "shift-n",
        "toggle-star" => "shift-f",
        "next-message" => "j",
        "previous-message" => "k",
        "open-in-window" => "o",
        "print" => "p, secondary-p",
        "attachments" => "v",
        "refresh" => "$, secondary-r",
        "search-mailbox" => "/",
        "quick-filter" => "l",
        "undo" => "u, secondary-z",
        "command-palette" => ":, secondary-k",
        "toggle-sidebar" if MAC_KEYS => "shift-b, ctrl-cmd-s",
        "toggle-sidebar" => "shift-b, ctrl-alt-s",
        "close" => "escape, q",
        "go-inbox" => "g i",
        "go-starred" => "g f",
        "go-sent" => "g s",
        "go-drafts" => "g d",
        "go-archive" => "g a",
        "go-spam" => "g j",
        "go-trash" => "g t",
        "go-all-mail" => "g m",
        _ => return None,
    })
}
