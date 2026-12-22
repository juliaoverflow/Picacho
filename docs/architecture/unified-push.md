# Instant notifications on Linux and the BSDs (`docs/PUSH.md`)

Instant notifications on Linux and the BSDs (`docs/PUSH.md`): `manage/unified_push.rs` serves the UnifiedPush connector (`org.unifiedpush.Connector1`/`2`, at `/org/unifiedpush/Connector` on `unified_push::bus_name`, from the window's shell and the background process) and is JMAP push's distributor there (`jmap_push::Distributor`): the bus's calls only queue work for a thread of its own, which registers accounts with the desktop's distributor (version 1 or 2 of its interface), subscribes servers to the endpoints it gives and rings accounts' watchers (`jmap_push::ring`);
a watcher whose account's pushes stand in for its event source (`Backend::jmap_push_live`) waits for them (`watch.rs`, `jmap_await_pushes`).
`display/push_activation.rs` keeps the session bus's service file that starts `picacho --pushed <dir>` (`resident::run_pushed`, refused after a quit: `unified_push::starts_for_push`).
