# src/display/announce.rs: what screen readers are told without focus
# moving (live regions). Notices and errors are announced as shown; these
# are the announcements of their own.

# A new problem with an account, said once. $task is what failed
# ("Checking mail", "Downloading messages"); $details the error.
announce-account-problem = { $account }: { $task } didn't work. { $details }

# Downloading messages for reading offline, said every half minute or so.
announce-downloading = Downloading messages: { $done } of { $total }

# Listing a large mailbox, said every half minute or so.
announce-listing-mail = Listing mail: { $listed } of { $total }

# The mailbox's listing is done (said where its progress was).
announce-listed-mail = { $count ->
        [one] { $shown } message listed
       *[other] All { $shown } messages listed
    }

# Refresh is done, and every account it checked answered.
announce-checked-for-mail = Finished checking for mail
