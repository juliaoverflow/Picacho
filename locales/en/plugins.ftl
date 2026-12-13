# src/display/plugins.rs, src/display/composer/plugins.rs and
# src/manage/plugins.rs: plugins, small add-ons that add a tab to the
# reader's side panel, badges to messages and buttons to the composer.

# Settings page and its entry in the list of pages.
plugins-title = Plugins
plugins-intro = Plugins add a tab beside the message, badges to messages and buttons to the composer. Each runs sealed off from your files and apps, and gets only what it asks for below.
# $path: the folder plugins are kept in.
plugins-none = No plugins yet. Install one from its .zip file, or put its folder in { $path }.
plugins-none-phone = No plugins yet. Install one from its .zip file.
plugins-install = Install Plugin…
plugins-show-folder = Show Folder
# $name: the plugin's name.
plugins-installed = { $name } is installed. Allow it below to use it.
plugins-problems = Not installed
# $id: a folder's name; $why: what's wrong, technical.
plugins-cant-read = { $id }: { $why }

# What a plugin adds. $slots: a list of plugins-adds-panel and the others.
plugins-adds = Adds { $slots }.
plugins-adds-panel = a tab beside messages
plugins-adds-badges = badges on messages
plugins-adds-buttons = { $count ->
        [one] a composer button
       *[other] { $count } composer buttons
    }
# Why a plugin can't be installed. $version: the manifest's format, a number.
plugins-newer-manifest = Made for a newer Picacho (manifest version { $version }).
# $version: a Picacho version, such as 0.3.0.
plugins-needs-newer-picacho = Needs Picacho { $version } or later.
plugins-adds-rules = { $count ->
        [one] an action for rules
       *[other] { $count } actions for rules
    }
# Beside a permission the plugin can do without.
plugins-optional = Optional
# Asked after a press in a plugin wants an optional permission. $name: the plugin's name.
plugins-ask-title = Allow { $name } more?
# $asks: lines such as plugins-writes-star and plugins-connects-to, joined with "; ".
plugins-ask-body = It asks to: { $asks }.
plugins-ask-allow = Allow
# $version: the plugin's version, such as 1.2.0.
plugins-version = Version { $version }.
# $author: who made it.
plugins-by = By { $author }.
plugins-version-by = Version { $version }, by { $author }.
# Shown when a plugin allowed earlier was updated or asks for more.
plugins-changed = Updated or asking for more since you allowed it. Allow it again to use it.

# What a plugin asks for, one per line.
plugins-permissions = Permissions
plugins-asks-nothing = Nothing beyond what it adds.
plugins-sees-envelope = See who messages are from and to, their subjects and dates
plugins-reads-text = Read the text of the message you open
plugins-reads-draft = Read what you're writing when you press its buttons
plugins-writes-mark = Mark messages read or unread
plugins-writes-star = Star messages
plugins-writes-label = Add labels to messages
plugins-writes-note = Add to messages' notes
plugins-writes-compose = Write into the message you're composing
# $hosts: web addresses, such as api.github.com, *.atlassian.net.
plugins-connects-to = Connect to { $hosts }
# Heading over a switch per account.
plugins-accounts = Accounts it sees

# A plugin's own settings, such as an address or a sign-in token.
plugins-settings = Settings
plugins-edit-settings = Edit Settings
plugins-save = Save
plugins-cancel = Cancel
plugins-settings-saved = Settings saved.
# A secret setting kept in the system's keychain.
plugins-secret-saved = Saved
plugins-not-set = Not set
plugins-setting-too-long = That setting is too long.

plugins-remove = Remove
# $name: the plugin's name.
plugins-remove-title = Remove { $name }?
plugins-remove-body = Its settings and what it saved on this device go too.

# The plugin's tab beside the message.
plugins-panel-empty = Nothing to show for this message.
plugins-try-again = Try Again

# Errors. $name: the plugin's name.
plugins-turned-off = Your organization turned plugins off.
plugins-not-installed = No plugin { $id } is installed.
plugins-not-allowed = { $name } isn't allowed on this device.
plugins-not-for-account = { $name } isn't allowed to see this account's mail.
plugins-changed-while-read = { $name } changed while it was being read. Try again.
plugins-bad-answer = { $name } answered something Picacho can't use.
plugins-too-much-work = { $name } took too long and was stopped.
plugins-failed = { $name } stopped with an error.
plugins-not-a-package = That isn't a plugin package. It needs a plugin.json and a plugin.wasm.
plugins-package-too-large = That plugin is too large.
# $why: what's wrong, technical.
plugins-bad-manifest = Its plugin.json can't be used: { $why }
plugins-bad-module = Its plugin.wasm can't be run: { $why }
