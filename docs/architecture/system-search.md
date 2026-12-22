# Mail in the system's search

Mail in the system's search: `manage/system_search/` (the `system_search` preference;
`system_search::start`, from the window's shell, the background process, `ios.rs` and `android.rs`'s `open_backend`;
`available()` is the run-time check, false on Android before 12). Linux is `desktop_search.rs`: `org.gnome.Shell.SearchProvider2` and `org.kde.krunner1` served with zbus on `tech.pinal.picacho.SearchProvider` (the newest process takes the name, so the window and the background one hand it over), answering from `Store::search_texts`;
GNOME and KRunner find it through `packaging/linux/tech.pinal.picacho.search-provider.ini` and `.krunner.desktop`.
`answers_over_the_session_bus` (ignored) tests it on a real bus. Elsewhere (`PUSHES`, with the `system_search_push` preference) the store's `system_search_push_*` triggers queue messages that are added, removed, moved or reworded;
one worker thread per process hands the queue to `spotlight.rs` (Core Spotlight on macOS and iOS, loaded at run time;
results come back through `handle_activities` on GPUI's and tao's app delegates on macOS, and the scene in `packaging/ios/main.m` on iOS;
`scripts/check-spotlight.sh` type-checks it for both without Xcode), `windows_search.rs` (`.eml` files under the local app data folder, plus a crawl scope rule;
`link_for_file` turns an opened one back into its message) or `app_search.rs` (Android 12 and later: JSON requests, at most 1 MiB of documents each, through `android::app_search_request` to `AppSearch.java`, which keeps the framework's AppSearch session, sets the `Email` and `builtin:PotentialAction` types with `setSchemaTypeDisplayedBySystem`, and puts documents in Binder-sized parts, each in a namespace named by its account with an id hashed from its link and an `intent:` URI that starts the launcher alias with `ACTION_OPEN_SEARCH_RESULT`, the link and a per-install key;
`AppSearch.resultOf` checks those in `PicachoActivity.opened`. Where AppSearch is full it evicts older documents for newer ones and reports them, and `system_search::follow_index` drops them from the `system_search` table (`Store::system_search_unlist`) or, when the database was found emptied or its types changed, queues everything again (`system_search_relist`)).
`system_search_queue_all` queues newest first. `allowed` keeps it off while mail is hidden outside Picacho or the database is encrypted (on Linux unless `system_search_when_encrypted`);
Linux's answers also wait for `applock::locked_now` to be false. `kept_out` (Proton, Tuta and zero-access Pinal accounts) is never given, nor answered on Linux;
`run_round` queues what was given of them to be taken out (`Store::system_search_requeue_accounts`).
