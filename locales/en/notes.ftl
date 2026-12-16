# Notes: the Notes view (notebooks on this computer or on a CalDAV
# server), notes made from email, and notes on single messages.

manage-journal-notes = Notes
manage-journal-on-this-computer = On this computer
manage-journal-unnamed-notebook = Notebook
manage-journal-no-subject = (No subject)
manage-journal-from-email = From { $from }, { $when }
manage-journal-conflicted-copy = { $title } (changed on two devices)
manage-journal-write-something-first = Write a title or some text first.
manage-journal-the-note-is-too-long = The note is too long to keep.
manage-journal-that-link-cant-be-kept = That link can't be kept with the note.
manage-journal-give-the-notebook-a-name = Give the notebook a name.
manage-journal-that-name-cant-be-used = A notebook's name is one line of at most 255 characters.
manage-journal-that-note-is-no-longer-there = That note is no longer there.
manage-journal-that-notebook-is-no-longer-there = That notebook is no longer there.
manage-journal-that-notebook-cant-take-notes = That notebook can't take notes: it's read-only.
manage-journal-that-server-cant-keep-notebooks = Notebooks are kept on this computer, on a CalDAV server set up in Settings → Calendar, or in a Pinal or Proton account with Notes turned on there.
manage-journal-notes-still-to-write = Notes changed here haven't been written to the account yet. Try again once it can be reached.
manage-journal-this-notebook-stays = The Notes notebook on this computer can't be deleted.
manage-journal-shared-notebooks-cant-be-read = The notebooks shared by your other computers can't be read.

manage-message-notes-the-note-is-too-long = A note on a message can be at most { $most } KB.
manage-message-notes-the-shared-notes-cant-be-read = The notes on messages kept on the server can't be read.
manage-message-notes-this-message-cant-have-a-note = This message can't have a note.
manage-message-notes-too-many-notes = This account has too many notes on messages. Remove some first.

notes-notes = Notes
notes-all-notes = All notes
notes-all-notebooks = All notebooks
notes-new-note = New note
notes-edit-note = Edit note
notes-new-notebook = New notebook
notes-rename-notebook = Rename notebook
notes-delete-notebook = Delete notebook
notes-delete-notebook-title = Delete Notebook
notes-delete-notebook-body = “{ $name }” and its notes will be deleted, from its server too.
notes-make-default-notebook = New notes go here
notes-notebook-name = Notebook name
notes-notebook-made = Made the notebook “{ $name }”
notes-notebook-renamed = Renamed the notebook “{ $name }”
notes-notebook-deleted = Notebook deleted
notes-find = Find in notes
notes-title = Title
notes-write-here = Write here
notes-tags-placeholder = Tags, separated by commas
notes-save = Save
notes-cancel = Cancel
notes-delete = Delete
notes-deleted = Note deleted
notes-untitled = Untitled
notes-reading = Reading…
notes-read-now = Read now
notes-read = { $n ->
    [one] One note on your servers
   *[other] { $n } notes on your servers
}
notes-no-notes-yet = No notes yet.
notes-no-notes-found = No notes have those words.
notes-more-notes = { $n ->
    [one] One more note: find it by its words.
   *[other] { $n } more notes: find them by their words.
}
notes-not-yet-on-the-server = Not on its server yet
notes-open-the-email = Open the email
notes-add-to-notes = Add to Notes
notes-add-selection-to-notes = Add Selection to Notes
notes-added-to-notes = Added “{ $title }” to Notes
notes-has-a-note = has a note
notes-share-message-notes = Share notes on messages
notes-share-message-notes-caption = Notes you add to messages in the reader go to your other computers and phones through each account's server. Off, they stay on this computer.

# A heading in a note made about an event, above links to emails about it.
note-links-related-email = Related email

# The note editor's button and slash command that link to an email, event, task, contact or note.
notes-link-to = Link To…
notes-link-to-detail = Link an email, event, task, contact or note

notes-link-to-placeholder = Find an email, event, task, contact or note

# A link in a note to something deleted since.
notes-link-gone = That's no longer here.

# Below a note: what it links to, and the notes that link to it.
notes-links-heading = Links
notes-linked-from = Linked from

# In the event, task and contact editors: a new note linking to what's open.
notes-new-linked-note = New Note

# A new note's title for an event: its name and the day.
notes-about-event = { $event } · { $day }

# Under the note editor's toolbar, while the cursor is on a link.
notes-open-link = Open Link

# A note named in a note as [[Title]] that doesn't exist yet: starts it.
notes-start-note = New note “{ $title }”

# The editor's name while one entry of a repeating note is open.
notes-edit-entry = Edit entry
# Above the entries of a repeating note. $rule: how it repeats ("Every week")
notes-repeats = Repeats: { $rule }
notes-repeats-on-dates = On set dates
# An entry of a repeating note that has text of its own. $date: its day
notes-entry-written = { $date } (written)
notes-whole-note = Whole note
