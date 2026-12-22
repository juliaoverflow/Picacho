# Saving files

Saving files: every export asks where through `display/save_to.rs` (`MailApp::ask_save_file`, `ask_save_folder`), never `prompt_for_new_path` directly.
It hands the flow a `SaveTarget` (a `FolderTarget` for several files) to write at `path()` (`dir()`) in its background job and then `commit()` (`publish`, `publish_all`).
On desktops that is GPUI's save dialog and a no-op commit. On Android, which has no GPUI save dialog, `SaveFile.java` shows the document picker first (`ACTION_CREATE_DOCUMENT`, or `ACTION_OPEN_DOCUMENT_TREE` for a folder) on a thread of its own, the flow writes into a private staging folder in the app's cache (`picacho-save/<uuid>`, 0700, left-over ones removed after a day), and commit copies it into the picked document (checking the byte count) or the picked folder's tree (folders found or made, WKD's files replaced);
dropping an uncommitted target removes its staging and the empty document. Detaching calls `Backend::detach_attachments_then`, whose `publish` runs between saving and taking anything out, so its notes name the place the person chose.
`lasting()` is `None` on Android, so staged paths are never remembered or revealed.
