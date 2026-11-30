# src/manage/retention.rs: archiving by date, folder cleanup rules and emptying Trash and Spam on closing; Settings → Rules & Layout's Archiving and Folder Cleanup cards (src/display/retention.rs).

retention-archive-single = One folder

retention-archive-yearly = By year

retention-archive-monthly = By month

retention-disposal-trash = Move to Trash

retention-disposal-delete = Delete for good

retention-no-date = No dated folder for this message.

retention-folder-not-made = The server didn’t make the folder { $name }.

retention-not-for-this-mailbox = Cleanup rules can’t be set for this mailbox.

retention-archiving = Archiving

retention-file-archived-mail = File archived mail

retention-file-archived-mail-caption = By year or month, in folders inside the Archive folder (Archive/2026/2026-11), or in Archives where the Archive folder takes no folders, such as Gmail’s.

retention-on-closing = When Picacho Closes

retention-on-closing-caption = Emptied as the window closes, waiting at most { $seconds } seconds. Whatever isn’t done by then waits for the next time.

retention-empty-trash-of = Empty Trash of { $account }

retention-empty-spam-of = Empty Spam of { $account }

retention-cleanup = Folder Cleanup

retention-cleanup-caption = Rules remove old mail from a folder every few hours, asking the server for all of it, not just the mail here. For other folders, choose Cleanup Rule… in a folder’s menu in the sidebar.

retention-cleanup-rule = Cleanup Rule…

retention-rule-title = { $mailbox } · { $account }

retention-edit = Edit

retention-remove = Remove

retention-add-rule-for = Add a rule for { $account }

retention-clean-up-now = Clean Up Now

retention-cleaning-up = Cleaning up…

retention-editing = Cleanup rule for { $mailbox } · { $account }

retention-older-than = Remove mail older than

retention-keep-newest = Keep only the newest

retention-never = Never

retention-keep-all = All

retention-days = { $count ->
    [one] 1 day
   *[other] { $count } days
}

retention-years = { $count ->
    [one] 1 year
   *[other] { $count } years
}

retention-removed-mail = Removed mail

retention-delete-caption = Deleted for good on the server: it can’t be undone.

retention-deleted-for-good-here = Mail removed from here is deleted for good.

retention-spare-starred = Never remove starred mail

retention-spare-unread = Never remove unread mail

retention-removes-nothing = This rule removes nothing: saving it removes the folder’s rule.

retention-save = Save Rule

retention-cancel = Cancel

retention-too-many-rules = You can have up to { $count } cleanup rules.

retention-summary-older = Older than { $days ->
    [one] 1 day
   *[other] { $days } days
}

retention-summary-keep = Keeps the newest { $shown }

retention-summary-deleted = deleted for good

retention-summary-trashed = moved to Trash

retention-summary-spares-starred = spares starred

retention-summary-spares-unread = spares unread

retention-not-run-yet = Hasn’t run yet.

retention-last-run = Last ran { $when }: { $count ->
    [0] nothing to remove.
    [one] removed 1 message.
   *[other] removed { $shown } messages.
}

retention-last-failed = Last ran { $when }: { $e }

retention-cleaned-up = { $count ->
    [0] Nothing to clean up.
    [one] Removed 1 message.
   *[other] Removed { $shown } messages.
}

retention-some-failed = { $count ->
    [one] A cleanup rule couldn’t run. Its status says why.
   *[other] { $count } cleanup rules couldn’t run. Their status says why.
}
