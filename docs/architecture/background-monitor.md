# Running without a window

Running without a window: `manage/background.rs` is the monitor that checks inboxes, sends scheduled mail, wakes snoozes and gives follow-up reminders (`manage/follow_up.rs`), and announces each (follow-ups and snoozes are shared with the account's other computers by `manage/shared.rs`, as METADATA or as notes in the mailbox, `manage/notes.rs`) once the window is gone (desktop and Android alike), and with summaries as mail arrives on writes the summaries of new threads on a thread of its own (`summarize::ahead`, under Summarizing mail), where it also builds the daily digest when it's due (`summarize::digest`, under The daily digest;
`check_once` builds it within `digest::Budget::brief` after its checks). On desktops the background is a process of its own, so none of the window's memory stays: as the last window closes, the window's process quits and starts `picacho --background <data dir>` (`display/resident.rs`), which runs only the store, the backend, the monitor and the tray icon (`display/tray.rs`) without GPUI.
Opening Picacho hands back: the background process lets the monitor finish (a scheduled send in full), frees the socket and starts the window's process (`--data-dir <data dir>`), so only one of the two ever runs.
In a Flatpak each is started through `flatpak-spawn`, outside the sandbox of the process ending;
from an AppImage, through the `.AppImage` file (`display/appimage.rs`'s `launcher`, also the desktop entry's and login item's), as what it mounts goes with the process that mounted it.
`display/shell.rs` owns what outlives a window in the window's process (the shared `Backend`, the tray icon when Settings shows it with a window open), and `display/instance.rs` hands later launches to whichever process runs.
`manage/memory.rs` caps glibc's allocator arenas on Linux (C libraries' allocations;
Rust's go to mimalloc on computers) and returns freed memory from both to the system after each background check.
On Android, `src/android.rs` and the Java in `android/app/src/main/java` run the foreground `MailService` that keeps the process alive;
see the comments there for how the activity, the service and process restarts fit together.
