# src/display/organize.rs and nearby views.

organize-mark-read = Mark read

organize-star = Star

organize-archive = Archive

organize-spam = Spam

organize-trash = Trash

organize-move-to-folder = Move to folder

organize-label = Label

organize-text-to-look-for-as-newsletter = Text to look for, as newsletter@shop.example

organize-folder-or-label-name = Folder or label name

organize-copy-to-folder = Copy to folder

organize-forward = Forward

# Sends the message on unchanged, as if it had been delivered to them
organize-redirect = Redirect

organize-reply-with-template = Reply with template

organize-delete-permanently = Delete permanently

organize-play-sound = Play sound

organize-run-command = Run command

organize-addresses-to-send-to = Addresses, as ana@example.com, team@example.com

organize-command-to-run = Command, as notify-send "New invoice"

organize-command-not-allowed-here = Its command doesn't run on this computer until you allow it

organize-allow-command = Allow Command

organize-when-mail-arrives = When mail arrives

organize-after-sending = After sending

organize-no-templates-yet = Write a template in Settings → Composing first, then choose it here.

organize-forward-caption = Sent from the account as a forward, with its text and attachments. Encrypted mail stays encrypted, or isn't forwarded.

organize-redirect-caption = Sent on unchanged, as if delivered to them. Where the account sends through its provider's API (Gmail, Outlook, Exchange, Proton, JMAP), it's forwarded as an attachment instead.

organize-reply-caption = Each sender gets it once a week at most. Mailing lists, automatic mail and no-reply addresses never get one.

organize-delete-caption = Deleted for good, not moved to Trash. Gmail deletes only from Trash, so there it goes to Trash.

organize-command-caption = Runs without a shell. The message's source is on its input, and PICACHO_FROM, PICACHO_TO, PICACHO_SUBJECT, PICACHO_MESSAGE_ID, PICACHO_DATE, PICACHO_ACCOUNT and PICACHO_DIRECTION in its environment. It's stopped after a minute.

organize-copy-caption = A copy goes in the folder; the message stays where it is.

organize-address-or-domain-to-block = Address or @domain to block

organize-already-in-all-mail = Already in All Mail

organize-started-in-drafts = { $n ->
        [one] Started { $n } draft in Drafts
       *[other] Started { $n } drafts in Drafts
    }

organize-moving-to = { $n ->
        [one] Moving { $n } message to { $name }…
       *[other] Moving { $n } messages to { $name }…
    }

organize-unpin = Unpin

organize-pin-to-top = Pin to Top

organize-unmute-conversation = Unmute Conversation

organize-mute-conversation = Mute Conversation

organize-watch-conversation = Watch Conversation

organize-stop-watching-conversation = Stop Watching Conversation

organize-watched-conversation = Watched conversation

organize-print = Print…

organize-unblock = Unblock { $from }

organize-block = Block { $from }

organize-group-by-conversation = Group by Conversation

organize-comfortable-rows = Comfortable Rows

organize-compact-rows = Compact Rows

organize-reader-beside-list = Reader Beside List

organize-reader-below-list = Reader Below List

organize-conversation-unmuted = Conversation unmuted

organize-conversation-muted-new-messages-in-it = Conversation muted: new messages in it are marked read and not announced

organize-conversation-watched-new-messages-in-it = Watching conversation: new messages in it are highlighted and always announced

organize-stopped-watching-conversation = Stopped watching conversation

organize-blocked-their-mail-goes-to-trash = Blocked { $from }: their mail goes to Trash

organize-unblocked = Unblocked { $from }

organize-type-an-address-or-and-a = Type an address, or @ and a domain

organize-saved-its-in-the-sidebar-under = Saved: it's in the sidebar under Saved Searches

organize-type-the-folder-or-labels-name = Type the folder or label's name

organize-a-rule-couldnt-be-applied = A rule couldn't be applied: { $e }

organize-add-a-rule-or-block-a = Add a rule or block a sender first

organize-no-mail-in-your-inboxes-matches = No mail in your inboxes matches the rules

organize-rules-applied-to-1-message = Rules applied to 1 message

organize-rules-applied-to-messages = { $count ->
        [one] Rules applied to { $shown } message
       *[other] Rules applied to { $shown } messages
    }

organize-rules-couldnt-be-applied-everywhere = Rules couldn't be applied everywhere: { $e }

organize-searching-message-text = Searching message text…
organize-includes-mail-similar-in-meaning = Includes mail similar in meaning

organize-asking-the-server-about-mail-not = Asking the server about mail not downloaded yet…

organize-save-search = Save Search

organize-search-all-mail-on-this-computer = Search All Mail on This Device

organize-search-in-folder = Search in { $folder }

organize-back-to-where-you-were = @Back to where you were

organize-results-on-this-computer = Results on This Device

organize-no-messages-found-in-every-accounts = No messages found in every account's mail

organize-1-message-from-every-accounts-mail = 1 message, from every account's mail

organize-messages-from-every-accounts-mail = { $count ->
        [one] { $shown } message, from every account's mail
       *[other] { $shown } messages, from every account's mail
    }

organize-saved-searches = SAVED SEARCHES

organize-open = Open

organize-remove-saved-search = Remove Saved Search

organize-comfortable = Comfortable

organize-compact = Compact

organize-beside-the-list = Beside the list

organize-below-the-list = Below the list

organize-layout = Layout

organize-rows = Rows

organize-reader = Reader

organize-group-by-conversation-2 = Group by conversation

organize-saved-searches-2 = Saved searches

organize-search-then-choose-save-search-beside = Search, then choose Save Search beside the search field.

organize-blocked-senders = Blocked senders

organize-unblock-2 = Unblock

organize-block-2 = Block

organize-rules = Rules

organize-remove-rule = @Remove rule

organize-when = When

organize-applying = Applying…

organize-apply-rules-now = Apply Rules Now

organize-add-rule = Add Rule


organize-dont-notify = Don't notify

organize-header-name = Header, as X-Mailer

organize-then-stop = Later rules don't apply to what it matches

organize-being-changed-below = Being changed below

organize-move-up = @Move up

organize-edit-rule = Edit

organize-remove-part = Remove “{ $part }”

organize-attachment-condition = Mail with attachments (turn on “Doesn't match” for mail without)

organize-new-rule = New rule

organize-change-rule = Change rule

organize-all-conditions = All conditions

organize-any-condition = Any condition

organize-doesnt-match = Doesn't match

organize-add-condition = Add Condition

organize-then = then

organize-add-action = Add Action

organize-stop-other-rules = Stop after this rule

organize-stop-other-rules-caption = Later rules don't apply to mail this one matches

organize-cancel = Cancel

organize-save-rule = Save Rule

organize-favorites = FAVORITES

organize-favorites-label = Favorite folders

organize-add-to-favorites = Add to Favorites

organize-remove-from-favorites = Remove from Favorites

organize-too-many-favorites = You can keep up to { $n } favorite folders.

organize-sidebar-move-up = Move Up

organize-sidebar-move-down = Move Down

organize-new-virtual-folder = New Virtual Folder…

organize-new-virtual-folder-with-this = New Virtual Folder with This Folder…

organize-new-virtual-folder-title = New virtual folder

organize-edit-virtual-folder = Edit virtual folder

organize-edit-saved-search = Edit…

organize-virtual-folder-name = Name (optional)

organize-virtual-folder-name-label = Name

organize-virtual-folder-query = Leave empty for everything in the folders

organize-virtual-folder-query-label = Search

organize-virtual-folder-query-caption = What to list from the chosen folders, as typed in the search field: is:unread, from:ana, has:attachment…

organize-virtual-folder-folders = Folders

organize-virtual-folder-folders-caption = Choose the folders to look in. They can be different accounts'.

organize-virtual-folder-folders-chosen = { $n ->
        [one] 1 folder chosen
       *[other] { $n } folders chosen
    }

organize-virtual-folder-save = Save Virtual Folder

organize-virtual-folder-choose-folders = Choose at least one folder for the virtual folder to look in.

organize-virtual-folder-too-many-folders = A virtual folder can look in up to { $n } folders.

organize-virtual-folder-folders-gone = The folders this virtual folder looked in are no longer here.

organize-too-many-saved-searches = There are too many saved searches. Remove one to save another.

organize-virtual-folder-and-more = { $names } and { $n } more

organize-virtual-folder-tip = { $query }, in { $folders }

organize-virtual-folder-tip-all = Everything in { $folders }

organize-virtual-folder-in = In { $folders }

organize-virtual-folder-everything = Everything

organize-saved-search-everywhere = In every account's mail

organize-saved-search-found-nothing = No messages found

organize-saved-search-found = { $count ->
        [one] { $shown } message
       *[other] { $shown } messages
    }

organize-favorites-2 = Favorite folders

organize-favorites-empty = Choose Add to Favorites in a folder's menu to keep it at the top of the sidebar.

organize-favorite-not-here = Not shown: its account or folder isn't here, or isn't in this workspace

organize-favorite-move-down = @Move down

## Rules that send mail to an extension, and Settings → Rules & Layout's
## Extensions: programs handed a message as typed JSON (extension.json)

organize-run-extension = Send to extension

organize-no-extensions-yet = No extensions are installed on this computer yet: see Extensions below.

organize-extension-caption = The extension gets the message's sender, recipients, subject and date, and what its extension.json lets it read. Its answer can only mark, star, label or add a note, as its extension.json allows.

organize-extension-not-installed-here = Its extension isn't installed on this computer

organize-extension-not-allowed-here = Its extension doesn't run on this computer until you allow it
organize-run-plugin = Send to plugin
organize-no-plugin-rules = No allowed plugin offers anything for rules yet: see Settings → Plugins.
organize-plugin-caption = The plugin gets the message's sender, recipients, subject and date, and what Settings → Plugins lets it read. Its answer can only mark, star, label or add a note, as you allowed it.
organize-plugin-not-installed-here = Its plugin isn't installed on this device
organize-plugin-not-allowed-here = Its plugin isn't allowed on this device: see Settings → Plugins

organize-extensions-title = Extensions

# $path: the folder extensions are installed in
organize-extensions-none = No extensions yet. An extension is a folder in { $path } holding an extension.json that names its program and what it may read and do: a note app, an issue tracker or a CRM can then get messages from rules and from a message's menu, as typed JSON.

# $path: the folder extensions are installed in
organize-extensions-intro = Extensions are folders in { $path }. Each runs only once allowed here, and asks again if its extension.json changes what it runs or may do.

organize-extensions-confined = On this computer an extension writes only in its own folder and those its extension.json names, and uses the network only if its extension.json says "network": true.

organize-extensions-confined-files = On this computer an extension writes only in its own folder and those its extension.json names; this system can't keep it off the network.

organize-extensions-not-confined = This system can't keep an extension to its own folders or off the network: it runs with your rights, as any program you install does.

organize-extensions-uses-network = Uses the network.

# $places: folders, as a list
organize-extensions-writes-to = Writes to { $places }.

organize-extensions-show-folder = Show Folder

organize-extensions-not-allowed = Not allowed on this computer: rules and menus don't run it.

organize-extensions-reads-envelope = sender, recipients, subject and date

organize-extensions-reads-text = the message's text

organize-extensions-reads-source = the whole message

organize-extensions-writes-mark = mark read or unread

organize-extensions-writes-star = star

organize-extensions-writes-label = add labels

organize-extensions-writes-note = add to the note

# $reads: what it gets, as a list; $writes: what it may do, as a list
organize-extensions-permissions = Gets { $reads }. May { $writes }.

organize-extensions-permissions-read-only = Gets { $reads }. Changes nothing.

# $name: the extension's name
organize-extensions-send-to = Send to { $name }

organize-extensions-sending = Sending to { $name }…

# $log: what the extension said it did
organize-extensions-answered = { $name }: { $log }

# $count: how many messages
organize-extensions-sent = { $count ->
    [one] Sent to { $name }.
   *[other] Sent { $count } messages to { $name }.
}

organize-extensions-refused = { $count ->
    [one] It asked for one thing it isn't allowed, which was left out.
   *[other] It asked for { $count } things it isn't allowed, which were left out.
}

# A conversation's row in the message list, shown as a tree of its replies
organize-open-conversation = Open conversation

organize-close-conversation = Close conversation
