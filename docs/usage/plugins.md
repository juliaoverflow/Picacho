# Plugins

Plugins are small add-ons written in WebAssembly. They add to three places Picacho draws itself, the same way on macOS, Linux, Windows, Android, iPhone and iPad, with no program to install beside Picacho:

- **A tab beside the message.** The reader's side panel (the contact panel's drawer, **Show contact panel** in the reader's toolbar) gets a tab for each plugin that draws one, next to **Contact**: a CRM's card for the sender, the GitHub, Jira or Linear issue a notification is about with a form to file one, an order's status. On phones, where there's no side panel, each plugin's panel is a card under the message.
- **Badges on messages.** Short tags on a message's row, beside its labels ("PR #12", "Overdue", "VIP customer"), in the card list, the table's Subject column and on phones.
- **Buttons in the composer.** Icons in the formatting toolbar, before Find. Pressing one hands the plugin the draft (where it reads drafts) and writes its answer in: text at the caret, the subject, a To or Cc address.
- **Actions for rules.** A rule (Settings → Rules & Layout) can **Send to plugin**: each allowed plugin offers what it can do ("GitHub Issues: File as a GitHub issue"), done once per message, for arriving mail or mail just sent. A rule whose plugin isn't installed or allowed on this device says so, and waits: the message is handed over at a later check once it is.

Settings → **Plugins** lists what's installed. **Install Plugin…** takes a plugin's `.zip` (its `plugin.json` and `plugin.wasm`, at the top or in one folder; nothing else in it is kept), replacing an installed plugin with the same id. On a computer a plugin's folder can also go in the data folder's `plugins/` (**Show Folder**), named by its id. A plugin that can't be read is listed under **Not installed** with why.

## Permissions

Nothing runs until it's allowed on this device (the switch beside its name). Each plugin's card says what it adds and everything it asks for, before you allow it. Once allowed, each permission and host has a switch of its own: what the plugin requires starts on, what it marks **Optional** starts off, and any of them can be turned off. A plugin that needs an optional one asks after you press one of its buttons, naming what it wants; **Allow** turns it on.

- **See who messages are from and to, their subjects and dates**: any plugin with a tab or badges. Badges are worked out from this alone.
- **Read the text of the message you open** (`message.text`): for its tab and its rule actions, never for badges. A tab drawn before the message's text was downloaded is drawn again once it is.
- **Read what you're writing when you press its buttons** (`draft.read`): only when you press one.
- **Mark messages read or unread**, **Star messages**, **Add labels to messages**, **Add to messages' notes** (`message.mark`, `message.star`, `message.label`, `message.note`): only after you press a button in its tab, or by a rule you made, and only to that message.
- **Write into the message you're composing** (`draft.write`): only after you press its composer button.
- **Connect to** each host it names, over HTTPS only (`host_permissions`). A plugin without hosts has no network at all; one with them can't reach this computer or its local network, and gets no cookies.

With more than one account, **Accounts it sees** keeps a plugin to some of them: it isn't told of other accounts' mail, gets no badges for it, and its tab says it isn't allowed to see that account.

Allowing remembers the plugin as it is: its id, what it adds, what it asks for and a digest of its code. An updated plugin, or one asking for more, stops until it's allowed again (its card says so); what you turned on or off of what it still asks for is kept, and so it is when you stop allowing a plugin and allow it again. A plugin made for a newer Picacho (a newer `manifest_version`, or a `min_picacho_version` above this one) isn't installed, and says so. What's allowed, a plugin's settings and what it keeps are this device's: never shared by Settings Sync, never in backups.

A plugin's **Settings** (an address, a repository, a sign-in token) are what it asks for in its `plugin.json`; **Edit Settings** shows a field for each. Secret ones (tokens) go in the system's keychain and are never shown again: **Saved** says one is there, and leaving its field empty keeps it.

**Remove** deletes the plugin, its settings (keychain entries too) and what it kept.

## What confines a plugin

Picacho runs plugins with an interpreter (wasmi), so nothing is compiled at run time and they run alike on every system. A plugin has no files, sockets or other apps of its own to reach: only what Picacho hands it for the event and what it asks for above. Each event (drawing its tab, a press, a batch of badges, a composer button) starts it afresh with at most 64 MB of memory and a fixed amount of work; past it, it's stopped and says it took too long. An event makes at most 8 web requests within 45 seconds, each answer up to 4 MB. What it keeps between events is at most 512 KB. Its answers are checked against what it may do: anything else is left out, links open only `http` and `https` pages, and everything it shows is plain text in Picacho's own style.

Organizations can turn plugins off with `DisablePlugins` ([Managed deployment](managed.md)).

Writing a plugin is described in [PLUGINS.md](../PLUGINS.md); `plugins/github-issues` is one to start from.
