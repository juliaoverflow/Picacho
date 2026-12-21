# A Proton account's tasks and notes

A Proton account's tasks and notes: Proton Calendar keeps events alone, so `manage/proton_pim.rs` (a child of `calendar.rs`;
tests in `proton_pim_tests.rs` against a `FakeDrive`) keeps them in the account's Proton Drive, each turned on apart for its calendar source (`set_proton_tasks`, the `calendar_drive_tasks` preference;
notes as in [notes-view.md](notes-view.md)), off by default. `sync/proton/drive_pim.rs` is Drive's side: `PimStore` (folders of an `Area`, `Picacho/Tasks` and `Picacho/Notes`;
files with their active revision; `replace_file`/`trash_file` over the revision read, else `dav::Changed`), `DriveItems` over the bridge's `DriveClient` (`Session::drive_items`, the areas' folders found once a session, `drive_areas`).
Each list or notebook is a folder (`pdrive:<link>`), each task or note an `.ics` file named by a hash of its UID (`item_name`).
Task lists are the source's `calendar_task_lists`; `sync_drive_tasks` downloads only files whose revision changed (all kept in `calendar_drive_tasks_kept`, the open ones `TASKS`, the done ones the Completed history through `drive_done_tasks`);
`calendar_save_now`/`calendar_delete_now` send a Proton source's tasks to `drive_save_task`/`drive_delete_task` (never Proton Calendar), which moves a task's file between lists in place (`move_task`'s `in_place`).
`Backend::pim_drive` gives Drive (in tests `test_drive`).
