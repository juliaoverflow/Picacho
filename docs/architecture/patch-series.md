# Patch series

Patch series: `manage/patch_series.rs` (tests in `patch_series_tests.rs`) reads what `git format-patch` writes (`parse`: Git's mbox split at its `From <commit> Mon Sep 17 00:00:00 2001` lines, headers by mailparse, bodies kept byte for byte and refused unless UTF-8;
`from_files` in the order of the files' names; `from_git` runs `git -c core.fsmonitor=false -C <repository> format-patch --stdout --cover-letter` on a range `valid_range` allows (revisions and `-N`, no other options), its output bounded by `MAX_BYTES` and its time by `GIT_TIMEOUT`, read on threads of their own).
`Parsed` keeps Git's cover letter apart (`0/N` or `*** SUBJECT HERE ***`) and offers its text without the placeholders, else a `shortlog`;
`recipients` gathers the patches' To and Cc. `Series::subjects` numbers as Git does (`[PATCH v2 01/12]`, a lone patch unnumbered) and `Series::drafts` makes one `Draft` per message with `verbatim` (sent `text/plain` without format=flowed, `smtp::build_message`) and a `message_id` chosen beforehand (`smtp::message_id_for`, which also the Bcc-apart SMTP and JMAP paths use), each after the first answering it, the first answering the message replied to;
another author's patch starts with their `From:` line. `display/patch_series.rs` is the dialog (`Modal::PatchSeries`, `PatchSeriesAction`, opened from the command palette): files or (not on phones, `RUNS_GIT`) a repository and range, To and Cc, prefix and version, the cover letter, the subjects as they go;
`patch_series_send` checks it with the dialog open, makes the drafts once (`Outgoing`, their Message-IDs fixed) and holds them for the Undo delay (`Undo::PatchSeries`, `patch_series_pending_on_quit`);
`patch_series_deliver` sends them with `patch_series::send_from` through `Backend::send` in a `task`, and a series stopped partway (`Going::Stopped`) goes on from the first that didn't go.
`send_from` marks the first message's Message-ID wanted (`SENT_IDS`); `send_proton` and `send_tuta` then ask the service which one it went with (`sync::proton::Session::sent_message_id`, its ExternalID;
`sync::tuta::Session::sent_message_id`, its conversation entry's) and `note_sent_id` it, and the rest are rethreaded to answer that.
**Sign Each Patch** (`PatchSeriesAction::SetSign`, offered with a key or certificate of your own) signs detached (multipart/signed);
`smtp::protected` never clearsigns a `verbatim` draft and the Graph path doesn't fall back to inline PGP for one.
