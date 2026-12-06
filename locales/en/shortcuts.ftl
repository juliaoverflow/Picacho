# src/display/shortcuts.rs and nearby views.

shortcuts-messages = Messages

shortcuts-mailbox = Mailbox

shortcuts-writing = Writing

shortcuts-window-app = Window & App

shortcuts-send = Send

shortcuts-reply = Reply

shortcuts-reply-all = Reply All

shortcuts-reply-list = Reply to List

shortcuts-forward = Forward
shortcuts-edit-as-new = Edit as New Message

shortcuts-archive = Archive

shortcuts-move-to-trash = Move to Trash

shortcuts-move-to-spam = Move to Spam

shortcuts-mark-as-read-unread = Mark as Read / Unread

shortcuts-star-unstar = Star / Unstar

shortcuts-next-message = Next Message

shortcuts-previous-message = Previous Message

shortcuts-open-in-new-window = Open in New Window

shortcuts-show-hide-contact-panel = Show/Hide Contact Panel

shortcuts-browse-attachments = Browse Attachments

shortcuts-find-in-message = Find in Message

shortcuts-print = Print

shortcuts-refresh = Refresh

shortcuts-search-mailbox = Search Mailbox

shortcuts-select-all-messages = Select All Messages

shortcuts-quick-filter = Show/Hide Quick Filter Bar

shortcuts-group-by-conversation = Group by Conversation

shortcuts-go-to-inbox = Go to Inbox

shortcuts-go-to-starred = Go to Starred

shortcuts-go-to-sent = Go to Sent

shortcuts-go-to-drafts = Go to Drafts

shortcuts-go-to-archive = Go to Archive

shortcuts-go-to-spam = Go to Spam

shortcuts-go-to-trash = Go to Trash

shortcuts-go-to-all-mail = Go to All Mail

shortcuts-new-message = New Message

shortcuts-save-draft = Save Draft

shortcuts-bold = Bold

shortcuts-italic = Italic

shortcuts-underline = Underline

shortcuts-strikethrough = Strikethrough

shortcuts-code = Code

shortcuts-insert-link = Insert Link

shortcuts-bulleted-list = Bulleted List

shortcuts-numbered-list = Numbered List

shortcuts-quote = Quote

shortcuts-heading = Heading

shortcuts-preview-formatting = Preview Formatting

shortcuts-undo = Undo

shortcuts-command-palette = Command Palette

shortcuts-settings = Settings

shortcuts-show-hide-sidebar = Show / Hide Sidebar

shortcuts-light-dark-appearance = Light / Dark Appearance

shortcuts-zoom-in = Zoom In

shortcuts-zoom-out = Zoom Out

shortcuts-actual-size = Actual Size

shortcuts-close-cancel = Close / Cancel

shortcuts-minimize = Minimize

shortcuts-close-window = Close Window

shortcuts-lock-picacho = Lock Picacho

shortcuts-quit-picacho = Quit Picacho

shortcuts-ctrl = Ctrl+

shortcuts-shift = Shift+

shortcuts-select-a-range-of-messages = Select a Range of Messages

shortcuts-add-to-or-take-from-the = Add to or Take from the Selection

shortcuts-enter = Enter

shortcuts-esc = Esc

shortcuts-page-up = Page Up

shortcuts-page-down = Page Down

shortcuts-space = Space

shortcuts-fn = fn{" "}

shortcuts-win = Win

shortcuts-super = Super

shortcuts-ctrl-2 = Ctrl

shortcuts-alt = Alt

shortcuts-shift-2 = Shift

shortcuts-fn-2 = Fn

shortcuts-the-shortcut-for-isnt-understood-keeping = the shortcut “{ $keys }” for { $name } isn't understood; keeping { $default }

shortcuts-every-shortcut-is-back-to-its = Every shortcut is back to its default

shortcuts-couldnt-save-the-shortcuts = Couldn't save the shortcuts: { $e }

shortcuts-couldnt-write-the-shortcuts-file = Couldn't write the shortcuts file: { $e }

shortcuts-add-or-to-that-key = Add ⌘, ⌃ or ⌥ to that key

shortcuts-add-ctrl-or-alt-to-that = Add Ctrl or Alt to that key

shortcuts-no-longer-has = { $actions } no longer has { $keys }

shortcuts-click-a-shortcut-and-press-the = Click a shortcut, then press the keys you want.

# The same on a tablet, with its hardware keyboard.
shortcuts-tap-a-shortcut-and-press-the = Tap a shortcut, then press the keys you want on the keyboard.

shortcuts-change-the-shortcut-for = Change the shortcut for { $label }

shortcuts-press-keys-esc-cancels = Press keys… (Esc cancels)

shortcuts-none = None

shortcuts-also-used-by = Also used by { $actions }

shortcuts-use-the-default-shortcut = Use the default shortcut

shortcuts-no-shortcut = No shortcut

shortcuts-shortcuts-file = Shortcuts File

shortcuts-edit-as-text = Edit as Text

shortcuts-reset-all-shortcuts = Reset All Shortcuts

shortcuts-find-in-draft = Find and Replace in Message

shortcuts-redirect = Redirect

# Settings → Keyboard Shortcuts: built-in sets of shortcuts from other mail
# apps, chosen in one click (src/display/shortcut_presets.rs).
shortcuts-presets = Presets

shortcuts-presets-explained = Start from the shortcuts of the app you're used to, then change any of them below.

# Picacho's own shortcuts, every action's default.
shortcuts-preset-picacho = Picacho Default

shortcuts-preset-picacho-about = Picacho's own shortcuts, as in its menus

# Gmail's keyboard shortcuts, which Superhuman shares. Product names: keep.
shortcuts-preset-gmail = Gmail / Superhuman

# The keys named are typed as is: E, #, G then I. Keep them.
shortcuts-preset-gmail-about = E archives, # deletes, G then I goes to the inbox

shortcuts-preset-apple-mail = Apple Mail

# ⌘R, ⌃⌘A: keys, keep them. On Windows and Linux ⌘ is Ctrl.
shortcuts-preset-apple-mail-about = ⌘R replies, ⌃⌘A archives, ⌘⌫ deletes

shortcuts-preset-thunderbird = Thunderbird

# Ctrl+L, A, M: keys, keep them.
shortcuts-preset-thunderbird-about = Ctrl+L forwards, A archives, M marks as read

# Vim, the text editor, and Mutt, the terminal mail app. Product names: keep.
shortcuts-preset-vim = Vim / Mutt

# J, K, D, /: keys, keep them.
shortcuts-preset-vim-about = J and K move, D deletes, / searches

# Choosing a preset while shortcuts were changed: asked before replacing them.
shortcuts-preset-replaces-changes = { $count ->
        [one] Your changed shortcut will be replaced by { $preset }'s.
       *[other] Your { $count } changed shortcuts will be replaced by { $preset }'s.
    }

shortcuts-keep-my-shortcuts = Keep My Shortcuts

# The button that confirms the preset: “Use Gmail / Superhuman”.
shortcuts-use-preset = Use { $preset }

# Under the presets, once some shortcuts were changed from the chosen one.
shortcuts-changed-from-preset = { $count ->
        [one] One shortcut changed from { $preset }
       *[other] { $count } shortcuts changed from { $preset }
    }

shortcuts-now-using-preset = Now using { $preset } shortcuts

# Reset All Shortcuts with a preset chosen: back to that preset's keys.
shortcuts-every-shortcut-is-back-to-preset = Every shortcut is back to { $preset }'s

# The shortcuts file names a preset Picacho doesn't have.
shortcuts-the-preset-isnt-known = the shortcuts preset “{ $preset }” isn't known; using { $default }
