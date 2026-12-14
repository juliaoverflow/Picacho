# src/display/patch_series.rs, src/manage/patch_series.rs: Send Patches
# (sending a series of Git patches as `git send-email` does).
# "Cover letter" is Git's word for the message introducing a series.

patch-series-title = Send Patches

# In the command palette
patch-series-palette = Send Patches…

# Words the command palette also finds Send Patches by
patch-series-palette-keywords = git send-email format-patch patch series cover letter

patch-series-explained = Each patch goes as a message of its own, numbered and threaded under the first, as git send-email sends them.

patch-series-choose-files = Choose Patch Files…

patch-series-choose-repository = Choose Repository…

patch-series-choose-repository-first = Choose a repository first.

# Label of the field for the commits to send, given to git format-patch
patch-series-range = Commits

patch-series-range-placeholder = origin/main.. or -3

patch-series-load = Load

patch-series-reading = Reading patches…

# $address (String): the account's address
patch-series-from = From { $address }

patch-series-to = To

patch-series-to-placeholder = Addresses, separated by commas

patch-series-cc = Cc

patch-series-cc-placeholder = Addresses, separated by commas

# $subject (String): the subject of the message open when the dialog opened
patch-series-answer = In reply to “{ $subject }”

patch-series-answer-caption = Threads the series under this message, such as the last version's cover letter.

# Label of the field for what goes in brackets before each subject, as "PATCH" in "[PATCH 1/3]"
patch-series-prefix = Prefix

# Label of the field for the series' version, as 2 in "[PATCH v2 1/3]"
patch-series-version = Version

patch-series-cover = Cover Letter

patch-series-cover-caption = Sent first, introducing the series.

patch-series-cover-subject = Subject of the cover letter

patch-series-cover-placeholder = What the series does, and why

patch-series-count = { $count ->
    [one] { $count } patch
   *[other] { $count } patches
}

# $count (Number): how many messages go, the cover letter included
patch-series-send = { $count ->
    [one] Send
   *[other] Send { $count } Messages
}

patch-series-sending = Sending…

patch-series-sent = { $count ->
    [one] Patch sent.
   *[other] { $count } messages sent.
}

# $sent (Number): how many went before it stopped; $error (String): why
patch-series-stopped = { $sent ->
    [0] Nothing was sent: { $error }
   *[other] Stopped after { $sent } of { $count }: { $error }
}

patch-series-no-account = Add an account to send patches from.

patch-series-nothing-to-send = Choose the patches to send first.

patch-series-add-recipient = Add at least one address to To.

patch-series-version-invalid = The version must be a number from 1.

patch-series-cover-needs-subject = Give the cover letter a subject.

patch-series-not-a-patch = These aren't patches from git format-patch.

# $name (String): a file's name
patch-series-file-not-a-patch = { $name } isn't a patch from git format-patch.

patch-series-not-utf8 = The patches aren't UTF-8 text.

# $name (String): a file's name
patch-series-file-not-utf8 = { $name } isn't UTF-8 text.

# $name (String): a file's name
patch-series-cant-read = { $name } can't be read.

patch-series-too-large = The patches are too large to send.

# $most (Number): the most patches a series can have
patch-series-too-many = A series can have at most { $most } patches.

patch-series-range-invalid = Type commits as Git takes them, such as origin/main.. or -3.

patch-series-range-empty = There are no commits in that range.

patch-series-not-a-repository = That folder can't be opened.

patch-series-no-git = Git isn't installed, or Picacho can't find it.

patch-series-git-failed = Git couldn't be run.

patch-series-git-too-long = Git took too long and was stopped.

# $error (String): the last line of what Git said
patch-series-git-said = Git couldn't write the patches: { $error }

# $count (Number): how many messages go, the cover letter included; shown with Undo
patch-series-sending-soon = { $count ->
    [one] Sending the patch…
   *[other] Sending { $count } messages…
}

patch-series-canceled = Patches not sent.

# $count (Number): how many messages are left to send
patch-series-send-rest = { $count ->
    [one] Send the Last One
   *[other] Send the Other { $count }
}

# $sent (Number): how many went before it stopped; $count (Number): how many in all
patch-series-partly-sent = { $sent } of { $count } went. Send goes on with the rest as they were made, threaded with those.

patch-series-sign = Sign Each Patch

patch-series-sign-caption = Signed with your OpenPGP key or S/MIME certificate, in an attachment git am reads past.
