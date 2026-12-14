# src/display/mailbox_sharing.rs: sharing a server folder with other people (IMAP ACL).

# A folder's menu in the sidebar
mailbox-sharing-menu = Sharing…

mailbox-sharing-title = Folder Sharing

# $folder: the folder's name; $email: the account's address
mailbox-sharing-explained = Who can use “{ $folder }” on { $email }'s mail server. People it's shared with see it among their folders, in their own mail app.

mailbox-sharing-reading = Reading who it's shared with…

mailbox-sharing-not-yours = You can't change who this folder is shared with: that takes the right to manage its sharing.

# $access: what this sign-in may do, in words
mailbox-sharing-your-access = Your access: { $access }

mailbox-sharing-not-shared = Not shared with anyone yet.

# $count: how many entries are shown
mailbox-sharing-truncated = { $count ->
    [one] Only the first entry is shown.
   *[other] Only the first { $count } entries are shown.
}

mailbox-sharing-anyone = Anyone

# $name: the account's own sign-in name
mailbox-sharing-you = { $name } (you)

# $access: the rights taken away, in words
mailbox-sharing-denied = Denied: { $access }

mailbox-sharing-no-access = No access

mailbox-sharing-read = Read

mailbox-sharing-write = Read & write

mailbox-sharing-manage = Full control

mailbox-sharing-rights = Rights…

mailbox-sharing-hide-rights = Hide Rights

mailbox-sharing-stop = Stop Sharing

mailbox-sharing-asking = Asking the server what can be given…

# $access: the rights, in words
mailbox-sharing-always = Always has: { $access }

mailbox-sharing-share-with = Share with

mailbox-sharing-who-placeholder = User name or address

mailbox-sharing-who-hint = The name they sign in to this server with; some servers also take a group's name.

mailbox-sharing-who-hint-directory = Their name or address in the server's directory of people.

mailbox-sharing-anyone-warning = “anyone” means everyone who can reach this server, even without signing in.

mailbox-sharing-share = Share

mailbox-sharing-changed = Sharing changed.

# $name: whom it was to be shared with; $e: the server's or connection's error
mailbox-sharing-couldnt-share = Couldn't share with { $name }: { $e }

mailbox-sharing-confirm-lose-admin = This takes away your own right to manage this folder's sharing. You may not be able to undo it.

mailbox-sharing-confirm-remove-self = This removes your own entry, with the right to manage this folder's sharing. You may not be able to undo it.

mailbox-sharing-change-anyway = Change Anyway

mailbox-sharing-reload = Read Again

mailbox-sharing-done = Done

# The rights of RFC 4314, each shown on its own
mailbox-sharing-right-lookup = See the folder

mailbox-sharing-right-read = Read mail

mailbox-sharing-right-seen = Mark read

mailbox-sharing-right-write = Flag and label

mailbox-sharing-right-insert = Add mail

mailbox-sharing-right-post = Send to it

mailbox-sharing-right-create = Make subfolders

mailbox-sharing-right-delete-folder = Delete the folder

mailbox-sharing-right-delete-messages = Delete mail

mailbox-sharing-right-expunge = Erase deleted mail

mailbox-sharing-right-administer = Manage sharing
