# macOS's extensions

macOS's extensions: `packaging/macos/project.yml` (XcodeGen, `PicachoMacExtensions`) builds `PicachoWidgets.appex` and `PicachoShare.appex`, which `scripts/bundle.sh` embeds and signs (each with its own entitlements naming the team-prefixed App Group) only with a team's identity;
the app finds the group through `manage/group_container.rs` (Info.plist's `PicachoAppGroup`).
The Share extension (`packaging/macos/ShareExtension/ShareViewController.swift`, sandboxed, macOS 12 and later) copies what's shared into the container's `Shares/<UUID>/` (size-capped;
folders zipped by `NSFileCoordinator`'s `forUploading`), writes `share.json` last and opens the Picacho it came with at `picacho://share/<id>`, which `launch::request` keeps as `shares::LINK` (also pushed by `shell::open` when `shares::waiting`).
`MailApp::take_launch_requests` sees it (`launch::is_shares`) and `take_shares` runs `shares::collect` off the window's thread: finished shares oldest first, `MAX_SHARES` a round (another round is queued while more wait), each manifest bounded and read without following links (`O_NOFOLLOW`), names only (no paths, hidden files, links or hard-linked files), sizes and counts bounded as the extension bounds them, each file moved into a folder of its own under the cache's `shared/` (re-checked after the move), half-written shares dropped after a day and unadopted files after a week.
`open_share` starts a message through `compose_link` (the `mailto:` path without a link's length limit) and `Composer::add_files` adopts the files among the draft's own (`Backend::adopt_picked`, `shares::holds`).
`shares_tests.rs` covers the collector and keeps the project, entitlements, Swift and bundle script wired;
`scripts/check-macos-shares.sh` type-checks the macOS-only modules without Xcode.
