# The CalDAV/CardDAV server for apps on this device (Settings → Connected Apps, off by default)

The CalDAV/CardDAV server for apps on this device (Settings → Connected Apps, off by default): `sync/dav_server/` is the protocol (`handle` answers a `Request` from a `Repository`: discovery, PROPFIND, REPORTs, GET/PUT/DELETE;
tests against one in memory; `props.rs` PROPPATCH and dead properties, `moves.rs` COPY, MOVE, BIND, UNBIND, REBIND, `locks.rs` LOCK, UNLOCK, the `If` header and `Locks` (made by `Doors` each time the server starts, kept in the store through `Locks::kept`, `dav_server_locks`), `acl.rs` ACL, resource sharing and principals, `post.rs` `add-member`, the free/busy outbox and managed attachments, `busy.rs` the `free-busy-query` REPORT, `negotiate.rs` the forms items are given and taken in (jCal, xCal, jCard, xCard by `Accept`, `Content-Type` and `calendar-data`'s `content-type`) and `Prefer`, `schedule.rs` RFC 6638 scheduling of what apps write (`Repository::schedules`/`deliver`, `Outgoing`;
Schedule-Tag, SCHEDULE-STATUS, per-repeat CANCELs, `attendee_may_write`, and `write_scheduled`/`remove_scheduled` for the phone bridges' `put_item`/`delete_item`;
`Repository::availability` the inbox's `calendar-availability`, counted in the outbox's free/busy), each with its `*_tests.rs`), `filter.rs` the queries' filters (`calendar`, `card` and `limit` read from the REPORT;
`calendar_matches`, `card_matches` applied to an item's text, time ranges over each repeat through `ical::occurrences`, floating times and dates by a `Clock`: the query's zone, else the calendar's, else this device's) and `http.rs` its HTTP side (`serve` on loopback with hyper, a `Gate` deciding who may ask: `loopback_host`, no `Origin`, Basic credentials).
`manage/dav_server.rs` (tests in `dav_server_tests.rs`, and over Proton Drive in `proton_pim_tests.rs`) keeps `Settings` (the `dav_server` preference: on, port, refuse while locked, `served` collection ids, `App`s;
each app's password hash in the keychain), `dav_offered` (every source's calendars, task lists, notebooks and address books as `Offered`), `AppRepo` (a `Repository` over the backend, one app's view: items written as Picacho keeps them, writes through `import_events`, `import_tasks_reviving`, `journal::put_note_entry`, `save_contact_in`, done tasks removed with `delete_done_task`;
collections an app makes through `dav_make`/`dav_adopt`, at the segment it chose, `Settings::aliases`;
sync tokens from `SyncLog`, kept in the store by `record`; an app's invitations, cancellations and answers sent by `dav_deliver` through the account of their address (`calendar::imip`, `send_raw`);
`quota` with `free_space`; dead properties `dav_server_props@`, bindings `Bindings`, kept files `Kept`, sharing between apps through `App::sees`, `withheld`, `read_only_in` and `set_dav_app_sharing`;
moves within one account on its server through `move_within_source` (calendar.rs: CalDAV MOVE/REBIND, Proton), `move_card_to_book` (contacts.rs, `carddav::move_card`) and `move_note_on_server` (journal.rs);
colours through `rename_calendar` and `recolor_notebook`, else kept as the collection's `calendar-color`), `Doors` (the `Gate`: settings, policy `DisableDavServer`, `applock::locked_now`) and `start`/`watch` (one thread per process serving while the settings say so;
`wake` after a change; `status` for Settings), started from `display/shell.rs`, `display/resident.rs` and Android's `install`;
not on iOS (`AVAILABLE`). `display/dav_server.rs` is the page (`DavUi`, `DavAction`, `Page::ConnectedApps`;
each app's collections, `set_dav_app_collections`). `scripts/dav/real-clients.py` runs python-caldav and vdirsyncer against it (the ignored `real_dav_clients_sync_with_it`, `PICACHO_DAV_CLIENTS`);
`scripts/dav/record.py` records a real app against the ignored `serve_for_recording_an_app`, `scripts/dav/fixture.py` makes it a fixture (`tests/fixtures/dav/`), replayed by `recorded_apps_get_the_answers_they_got` in `sync/dav_server/tests.rs`.
`manage/dav_overlay.rs` (a child of `dav_server.rs`) keeps what an app wrote that its account can't keep (`kept_aside`, `merged`, the `dav_server_overlay@<collection>` records), applied in `dav_items`.
Neither the server nor the phone's bridge runs while the database opens only with a security key (`store_on_security_keys`).
`apple_profile`/`write_apple_profile` make macOS's configuration profile for an app;
on Android `DavSetup.java` opens DAVx⁵'s login filled in (`android::open_davx5`).
`move_collection` (with `move_targets`) copies or moves a collection to another source through the same writes;
its page is `display/pim_move.rs` (Settings → Backup & Sync, `Action::PimMove`).
Kept out of backups (`dav_server*`).
