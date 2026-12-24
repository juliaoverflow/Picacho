# src/display/theme.rs, src/display/theme_editor.rs: themes and the theme editor.

theme-token-bg = Background

theme-token-surface = Surface

theme-token-raised = Raised surface

theme-token-text = Text

theme-token-muted = Secondary text

theme-token-border = Border

theme-token-accent = Accent

theme-token-accent-hover = Accent under the pointer

theme-token-on-accent = Text on accent

theme-token-soft = Selection

theme-token-danger = Danger

theme-token-warning = Warning

theme-token-success = Success

theme-token-on-status = Text on danger and success

# The colors inbox categories, initials and views are told apart by.
theme-token-hue-green = Green

theme-token-hue-teal = Teal

theme-token-hue-sky = Sky blue

theme-token-hue-blue = Blue

theme-token-hue-indigo = Indigo

theme-token-hue-violet = Violet

theme-token-hue-pink = Pink

theme-token-hue-red = Red

theme-token-hue-orange = Orange

theme-token-hue-amber = Amber

theme-token-hue-lime = Lime

theme-token-hue-brown = Brown

theme-token-hue-slate = Slate

theme-token-hue-fuchsia = Fuchsia

theme-radius-xs = Marks and chips

theme-radius-sm = Menu rows and small buttons

theme-radius-md = Buttons and fields

theme-radius-lg = Cards and groups

theme-radius-xl = Dialogs and sheets

theme-error-radius = Corner size “{ $size }” must be a number from 0 to { $max }.

theme-error-font = A font needs a name.

theme-error-file-name = That isn’t a theme’s file name.

theme-error-name = Give the theme a name.

theme-error-unknown-color = There’s no color called “{ $name }” (line { $line }).

theme-error-unknown-radius = There’s no corner size called “{ $name }”: they’re xs, sm, md, lg and xl (line { $line }).

theme-error-unknown-setting = There’s no setting called “{ $name }” (line { $line }).

theme-error-syntax = This isn’t valid JSON (line { $line }).

theme-error-at-line = { $error } (line { $line }).

theme-picacho = Picacho

theme-new = New Theme

theme-edit = Edit

theme-duplicate = Duplicate

theme-delete = Delete

theme-delete-title = Delete Theme?

theme-delete-body = “{ $name }” will be deleted from the themes folder.

theme-open-folder = Open Themes Folder

theme-reload = Reload

theme-caption = Themes are JSON files in { $folder }, applied as soon as they’re saved.

theme-copy-name = { $name } Copy

theme-couldnt-delete = Couldn’t delete the theme: { $error }

theme-couldnt-open-folder = Couldn’t open the themes folder: { $error }

theme-couldnt-save = Couldn’t save the theme: { $error }

theme-file-error = { $file }: { $error }

theme-font-missing = The font “{ $font }” isn’t installed, so the default is used.

theme-contrast-low = { $fore } on { $back } reads poorly ({ $ratio }:1, { $needed }:1 wanted).

theme-name-placeholder = Theme name

theme-font-system = System font

theme-font-default = Default

theme-font-search = Search or type a font

theme-font-use = Use “{ $font }”

theme-font-interface = Interface

theme-font-mono = Fixed width

theme-color-automatic = { $value } · automatic

theme-reset-color = Use automatic color

theme-group-surfaces = Surfaces

theme-group-text = Text

theme-group-accent = Accent

theme-group-status = Status

theme-group-hues = Other colors

theme-corners = Corners

theme-fonts = Fonts

theme-cancel = Cancel

theme-save = Save

theme-edit-title = Edit Theme

theme-new-title = New Theme

theme-preview-inbox = Inbox

theme-preview-archive = Archive

theme-preview-sender = Rosa Díaz

theme-preview-subject = Plans for Saturday

theme-preview-sender-2 = Front Desk

theme-preview-subject-2 = Your table is booked

theme-preview-reply = Reply

theme-preview-archived = Archived

theme-preview-deleted = Deleted

theme-preview-warning = Sync paused

# src/display/theme_emoji.rs: a theme’s emoji font, in the theme editor.
theme-font-emoji = Emoji

emoji-system = System default

emoji-downloading = Downloading… { $percent }%

emoji-not-downloaded = { $font } couldn’t be downloaded, so the system’s emoji are used.

emoji-not-installed = “{ $font }” isn’t installed, so the system’s emoji are used.

emoji-none-in-font = “{ $font }” has no emoji, so the system’s are used.

emoji-try-again = Try Again
