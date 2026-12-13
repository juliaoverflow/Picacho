# src/display/team.rs and src/manage/team.rs: team inboxes, folders a team answers from (support@, billing@).

# A folder's menu in the sidebar
team-folder-on = Use as Team Inbox
team-folder-off = Stop Using as Team Inbox

team-folder-now-team = Now a team inbox.

team-folder-no-longer-team = No longer a team inbox.

# Where a conversation in a team inbox stands
team-status-unassigned = Unassigned
team-status-assigned = Assigned
team-status-waiting = Waiting
team-status-resolved = Resolved

# A row's chip in the list. $status: one of the statuses above; $name: who has the conversation
team-status-with-assignee = { $status } · { $name }

# Stands for the person themselves where a teammate's name would be
team-you = You

# The reader's panel for a conversation in a team inbox
team-panel-title = Team Inbox

# Beside the title: a new message came after the conversation was marked Waiting or Resolved
team-reopened = Reopened by a new message

# $name: a teammate's name or address, or "You"
team-assigned-to = Assigned to { $name }

team-assigned-to-you = Assigned to you

team-nobody-assigned = Nobody is assigned

team-assign-to-me = Assign to Me

team-assign-to = Assign To…

team-unassign = Unassign

team-assign-placeholder = Teammate's email address

team-assign = Assign

# $names: teammates' names, joined with commas; $count: how many
team-replying = { $count ->
    [one] { $names } is replying to this conversation.
   *[other] { $names } are replying to this conversation.
}

# Beside the replying warning, when it may be left from a reply whose Picacho quit: takes the mark off
team-replying-clear = Clear

team-notes-title = Internal Notes

team-notes-caption = Only your team sees these. They're never sent.

team-note-placeholder = Write a note for your team

team-add-note = Add Note

team-remove-note = Remove

# Settings → Composing
team-settings-group = Team Inboxes

team-settings-member = Your name in team inboxes

team-settings-member-caption = How teammates see you in assignments, notes and replies. Empty: each account's own name and address.

team-settings-member-placeholder = Alex Kim <alex@example.com>

team-member-not-an-address = Write an email address, like Alex Kim <alex@example.com>.

# $most: a size in KB
team-note-too-long = An internal note can be at most { $most } KB.

team-notes-cant-be-read = The team's notes kept on the server can't be read.

team-too-many-notes = This conversation has too many notes. Remove some first.
