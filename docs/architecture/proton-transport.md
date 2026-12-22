# Proton's transport, security and other apps

Proton's transport, security and other apps: `sync/proton/routing.rs` (pins, `Rerouting` for alternative routing, `Verifier` for human verification mid-session, `pim_client`'s pinned and relayed clients), `sync/proton/kt.rs` (Key Transparency's constants from `kt_data.json`, recipients checked before `send`/`send_with`, `self_audit`), `sync/proton/security.rs` (Sentinel, sessions, sign-in log, address keys, the post-quantum opt-in, the per-address encryption switch Forwarding's PGP uses), `sync/proton/drive_browse.rs` (a child of `drive.rs`) and `sync/proton/pass_items.rs` (a child of `aliases.rs`, re-exported as `proton::pass_items`).
Manage's side is `manage/proton_security.rs` (`SecurityPanel`, `Commitments`, the daily `proton_audit_if_due` from `watch.rs`) and `manage/proton_apps.rs` (Drive and Pass, Pass through `forwarding::with_proton_pass`);
the window's is `display/proton_security.rs`, `display/proton_drive.rs` and `display/proton_pass.rs`, groups of the account's Settings page (tests in `display/proton_apps_tests.rs`).
Proton Calendar's and Contacts' changes come with the events watcher (`Events::contacts`/`calendars`, `Session::calendar_changes`, `Backend::proton_pim_sources`);
push notices with a page carry it as `notify::Target::link`.
