// A Proton account's tasks and notes in its Proton Drive, against Drive
// kept in memory (`FakeDrive`, a `PimStore` as Proton Drive's folders are
// to Picacho): each turned on apart, off by default; lists, tasks,
// notebooks and notes as folders and files; changes over the revision
// read; and what other apps wrote kept.
use super::*;
use crate::manage::backend::calendar::tasks::TaskDraft;
use crate::manage::backend::journal::{LOCAL_SOURCE, NoteDraft};
use std::sync::Mutex as M;

struct FakeFile {
    link: String,
    folder: String,
    name: String,
    revision: String,
    data: Vec<u8>,
}

#[derive(Default)]
struct Inner {
    next: u64,
    folders: Vec<(Area, String, String)>,
    files: Vec<FakeFile>,
}

impl Inner {
    fn id(&mut self, kind: &str) -> String {
        self.next += 1;
        format!("{kind}{}", self.next)
    }
}

#[derive(Default)]
struct FakeDrive(M<Inner>);

impl FakeDrive {
    /// A file put there by another device: its link.
    fn put(&self, folder: &str, name: &str, text: &str) -> String {
        let mut d = self.0.lock().unwrap();
        let link = d.id("f");
        let revision = d.id("r");
        d.files.push(FakeFile {
            link: link.clone(),
            folder: folder.into(),
            name: name.into(),
            revision,
            data: text.as_bytes().to_vec(),
        });
        link
    }
    /// A file changed by another device.
    fn change(&self, link: &str, text: &str) {
        let mut d = self.0.lock().unwrap();
        let revision = d.id("r");
        let f = d.files.iter_mut().find(|f| f.link == link).unwrap();
        f.revision = revision;
        f.data = text.as_bytes().to_vec();
    }
    fn text(&self, link: &str) -> String {
        let d = self.0.lock().unwrap();
        let f = d.files.iter().find(|f| f.link == link).unwrap();
        String::from_utf8(f.data.clone()).unwrap()
    }
    fn files_in(&self, folder: &str) -> Vec<(String, String)> {
        let d = self.0.lock().unwrap();
        d.files
            .iter()
            .filter(|f| f.folder == folder)
            .map(|f| (f.link.clone(), f.name.clone()))
            .collect()
    }
    fn folder_named(&self, area: Area, name: &str) -> Option<String> {
        let d = self.0.lock().unwrap();
        d.folders
            .iter()
            .find(|(a, _, n)| *a == area && n == name)
            .map(|(_, l, _)| l.clone())
    }
}

impl PimStore for FakeDrive {
    fn folders(&self, area: Area) -> Result<Vec<Entry>> {
        let d = self.0.lock().unwrap();
        Ok(d.folders
            .iter()
            .filter(|(a, _, _)| *a == area)
            .map(|(_, link, name)| Entry {
                link: link.clone(),
                name: name.clone(),
                revision: String::new(),
            })
            .collect())
    }
    fn create_folder(&self, area: Area, name: &str) -> Result<Entry> {
        if let Some(link) = self.folder_named(area, name) {
            return Ok(Entry {
                link,
                name: name.into(),
                revision: String::new(),
            });
        }
        let mut d = self.0.lock().unwrap();
        let link = d.id("d");
        d.folders.push((area, link.clone(), name.into()));
        Ok(Entry {
            link,
            name: name.into(),
            revision: String::new(),
        })
    }
    fn rename_folder(&self, link: &str, name: &str) -> Result<()> {
        let mut d = self.0.lock().unwrap();
        let f = d.folders.iter_mut().find(|(_, l, _)| l == link).unwrap();
        f.2 = name.into();
        Ok(())
    }
    fn trash_folder(&self, link: &str) -> Result<()> {
        let mut d = self.0.lock().unwrap();
        d.folders.retain(|(_, l, _)| l != link);
        d.files.retain(|f| f.folder != link);
        Ok(())
    }
    fn files(&self, folder: &str) -> Result<Vec<Entry>> {
        let d = self.0.lock().unwrap();
        Ok(d.files
            .iter()
            .filter(|f| f.folder == folder)
            .map(|f| Entry {
                link: f.link.clone(),
                name: f.name.clone(),
                revision: f.revision.clone(),
            })
            .collect())
    }
    fn read(&self, link: &str) -> Result<Vec<u8>> {
        let d = self.0.lock().unwrap();
        Ok(d.files
            .iter()
            .find(|f| f.link == link)
            .unwrap()
            .data
            .clone())
    }
    fn create_file(&self, folder: &str, name: &str, data: &[u8]) -> Result<Entry> {
        let mut d = self.0.lock().unwrap();
        if d.files.iter().any(|f| f.folder == folder && f.name == name) {
            return Err(anyhow::Error::new(crate::sync::dav::Changed));
        }
        let link = d.id("f");
        let revision = d.id("r");
        d.files.push(FakeFile {
            link: link.clone(),
            folder: folder.into(),
            name: name.into(),
            revision: revision.clone(),
            data: data.to_vec(),
        });
        Ok(Entry {
            link,
            name: name.into(),
            revision,
        })
    }
    fn replace_file(&self, link: &str, revision: &str, data: &[u8]) -> Result<String> {
        let mut d = self.0.lock().unwrap();
        let next = d.id("r");
        match d.files.iter_mut().find(|f| f.link == link) {
            Some(f) if f.revision == revision => {
                f.revision = next.clone();
                f.data = data.to_vec();
                Ok(next)
            }
            _ => Err(anyhow::Error::new(crate::sync::dav::Changed)),
        }
    }
    fn trash_file(&self, link: &str, revision: &str) -> Result<()> {
        let mut d = self.0.lock().unwrap();
        match d.files.iter().find(|f| f.link == link) {
            None => Ok(()),
            Some(f) if !revision.is_empty() && f.revision != revision => {
                Err(anyhow::Error::new(crate::sync::dav::Changed))
            }
            Some(_) => {
                d.files.retain(|f| f.link != link);
                Ok(())
            }
        }
    }
}

/// A backend with a Proton account's calendars as its first source, its
/// Proton Drive in memory.
fn setup() -> Result<(Backend, Arc<FakeDrive>, std::path::PathBuf)> {
    let path = crate::sys::temp_dir().join(format!("picacho-proton-pim-{}", uuid::Uuid::new_v4()));
    let store =
        Store::open_with_keys(&path, Arc::new(crate::manage::vault::MemoryKeys::default()))?;
    let b = Backend::new(Arc::new(store));
    let mut a = Account::new(Provider::Proton);
    a.id = "proton1".into();
    a.email = "amy@proton.me".into();
    a.name = "Amy".into();
    b.store.save_account(&a)?;
    b.start_source(&caldav::Server {
        url: "https://calendar.proton.me".into(),
        user: a.email.clone(),
        proton_account: a.id.clone(),
        ..Default::default()
    })?;
    let drive = Arc::new(FakeDrive::default());
    *b.test_drive.lock().unwrap() = Some(drive.clone());
    Ok((b, drive, path))
}

#[test]
fn file_names_tell_nothing_and_are_the_same_everywhere() {
    let name = item_name("call-amy@picacho");
    assert_eq!(name, item_name("call-amy@picacho"));
    assert_ne!(name, item_name("call-bo@picacho"));
    assert!(name.ends_with(".ics") && name.len() == 36);
    assert!(!name.contains("amy"));
    assert_eq!(drive_link("pdrive:abc=="), Some("abc=="));
    assert_eq!(drive_link("pdrive:"), None);
    assert_eq!(drive_link("pdrive:a/b"), None);
    assert_eq!(drive_link("jmap:x"), None);
}

#[test]
fn proton_tasks_live_in_proton_drive_once_turned_on() -> Result<()> {
    let (b, drive, path) = setup()?;
    // Off until turned on: nowhere to put a task.
    assert_eq!(b.drive_task_sources(), [""]);
    assert!(!b.drive_tasks(""));
    assert!(b.task_calendar().is_none());
    assert!(b.task_list_sources().is_empty());
    assert!(b.create_task_list("", "Errands").is_err());
    assert!(drive.folders(Area::Tasks)?.is_empty());

    // On: a first list, where Drive has none.
    b.set_drive_tasks("", true)?;
    assert!(b.drive_tasks(""));
    let first = drive
        .folder_named(Area::Tasks, "Tasks")
        .expect("a first list");
    assert_eq!(b.sync_tasks()?, 0);
    assert_eq!(b.task_lists().len(), 1);
    assert_eq!(b.task_lists()[0].href, format!("pdrive:{first}"));
    assert_eq!(b.task_list_sources(), [""]);

    // A task added here: a file of its own, named by a hash of its UID.
    let added = b.add_task("Buy stamps", 0)?;
    assert_eq!(added.calendar, format!("pdrive:{first}"));
    let files = drive.files_in(&first);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].1, item_name(&added.event.uid));
    assert_eq!(added.href, format!("pdrive:{}", files[0].0));
    let text = drive.text(&files[0].0);
    assert!(text.contains("BEGIN:VTODO") && text.contains("SUMMARY:Buy stamps"));

    // One added on another device, with what its app keeps.
    let other = drive.put(
        &first,
        &item_name("t2"),
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:t2\r\nSUMMARY:Call Amy\r\nSTATUS:NEEDS-ACTION\r\nX-OTHER-APP:kept\r\nEND:VTODO\r\nEND:VCALENDAR\r\n",
    );
    assert_eq!(b.sync_tasks()?, 2);
    b.complete_task("t2", true)?;
    let text = drive.text(&other);
    assert!(text.contains("STATUS:COMPLETED"));
    assert!(text.contains("X-OTHER-APP:kept"));
    assert_eq!(b.sync_tasks()?, 1);
    assert!(b.sync_completed_tasks()? >= 1);
    assert!(b.completed_tasks().iter().any(|t| t.event.uid == "t2"));

    // Changed elsewhere since it was read: not written over.
    let stamps = added.href.strip_prefix(PREFIX).unwrap().to_owned();
    drive.change(
        &stamps,
        &drive
            .text(&stamps)
            .replace("Buy stamps", "Buy stamps and envelopes"),
    );
    assert!(
        b.edit_task(&added.event.uid, "Buy two stamps", "", 0, false)
            .is_err()
    );
    assert!(drive.text(&stamps).contains("envelopes"));
    b.sync_tasks()?;
    assert!(
        b.calendar_tasks()
            .iter()
            .any(|t| t.event.summary == "Buy stamps and envelopes")
    );

    // A list made, the task moved there (its file with it), renamed.
    let errands = b.create_task_list("", "Errands")?;
    let errands_link = drive.folder_named(Area::Tasks, "Errands").unwrap();
    assert_eq!(errands.href, format!("pdrive:{errands_link}"));
    let moved = b.edit_task_draft(
        &added.event.uid,
        &TaskDraft {
            summary: "Buy stamps and envelopes".into(),
            list: errands.href.clone(),
            ..Default::default()
        },
    )?;
    assert_eq!(moved.calendar, errands.href);
    assert!(drive.files_in(&first).iter().all(|(l, _)| *l != stamps));
    assert_eq!(drive.files_in(&errands_link).len(), 1);
    b.rename_task_list(&errands.href, "Out and about")?;
    assert!(drive.folder_named(Area::Tasks, "Out and about").is_some());

    // Deleted here: out of Drive.
    b.delete_task(&added.event.uid)?;
    assert!(drive.files_in(&errands_link).is_empty());
    b.delete_task_list(&errands.href)?;
    assert!(drive.folder_named(Area::Tasks, "Out and about").is_none());

    // Off: the lists and tasks leave this device; Drive keeps them.
    b.add_task("Water plants", 0)?;
    b.set_drive_tasks("", false)?;
    assert!(!b.drive_tasks(""));
    assert!(b.task_lists().is_empty());
    assert!(b.calendar_tasks().is_empty());
    assert!(
        b.completed_tasks()
            .iter()
            .all(|t| !t.calendar.starts_with(PREFIX))
    );
    assert!(b.add_task("Anything", 0).is_err());
    assert_eq!(drive.files_in(&first).len(), 2);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// Tuta has no tasks either: a Tuta account's are kept in its Tuta Drive
/// as Proton's are in Proton Drive, off until turned on; its calendar
/// source keeps events as before.
#[test]
fn tuta_tasks_live_in_tuta_drive_once_turned_on() -> Result<()> {
    let path = crate::sys::temp_dir().join(format!("picacho-tuta-pim-{}", uuid::Uuid::new_v4()));
    let store =
        Store::open_with_keys(&path, Arc::new(crate::manage::vault::MemoryKeys::default()))?;
    let b = Backend::new(Arc::new(store));
    let mut a = Account::new(Provider::Tuta);
    a.id = "tuta1".into();
    a.email = "ana@tuta.com".into();
    b.store.save_account(&a)?;
    b.start_source(&caldav::Server {
        url: "https://app.tuta.com".into(),
        user: a.email.clone(),
        tuta_account: a.id.clone(),
        ..Default::default()
    })?;
    let drive = Arc::new(FakeDrive::default());
    *b.test_drive.lock().unwrap() = Some(drive.clone());

    assert_eq!(b.drive_task_sources(), [""]);
    assert!(!b.drive_tasks(""));
    let off = b.add_task("Anything", 0).unwrap_err().to_string();
    assert!(!off.contains("Proton"), "{off}");

    b.set_drive_tasks("", true)?;
    assert!(b.drive_tasks(""));
    let first = drive
        .folder_named(Area::Tasks, "Tasks")
        .expect("a first list");
    assert_eq!(b.sync_tasks()?, 0);
    assert_eq!(b.task_lists()[0].href, format!("pdrive:{first}"));
    let added = b.add_task("Renew passport", 0)?;
    let files = drive.files_in(&first);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].1, item_name(&added.event.uid));
    assert!(drive.text(&files[0].0).contains("SUMMARY:Renew passport"));
    assert_eq!(b.sync_tasks()?, 1);
    b.complete_task(&added.event.uid, true)?;
    assert!(drive.text(&files[0].0).contains("STATUS:COMPLETED"));
    assert_eq!(b.sync_tasks()?, 0);

    b.set_drive_tasks("", false)?;
    assert!(b.task_lists().is_empty() && b.calendar_tasks().is_empty());
    assert_eq!(drive.files_in(&first).len(), 1, "Drive keeps them");
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn proton_notes_live_in_proton_drive_once_turned_on() -> Result<()> {
    let (b, drive, path) = setup()?;
    assert!(!b.account_notes(""));
    assert_eq!(b.note_account_sources(), [""]);
    assert!(b.create_notebook("", "Journal").is_err());
    assert!(b.notebooks().iter().all(|nb| nb.source == LOCAL_SOURCE));

    b.set_account_notes("", true)?;
    b.sync_notes()?;
    assert!(b.notebooks().iter().all(|nb| nb.source == LOCAL_SOURCE));
    let journal = b.create_notebook("", "Journal")?;
    let folder = drive.folder_named(Area::Notes, "Journal").unwrap();
    assert_eq!(journal.id, format!("pdrive:{folder}"));

    // A note written here: written to Drive with the next sync.
    let note = b.add_user_note(&NoteDraft {
        title: "Ideas".into(),
        body: "A garden".into(),
        notebook: journal.id.clone(),
        ..Default::default()
    })?;
    assert!(note.waiting);
    b.sync_notes()?;
    let files = drive.files_in(&folder);
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].1, item_name(note.uid()));
    let text = drive.text(&files[0].0);
    assert!(text.contains("BEGIN:VJOURNAL") && text.contains("SUMMARY:Ideas"));
    assert!(!b.user_note(&journal.id, note.uid()).unwrap().waiting);

    // One from another device is read; changed on both, both are kept.
    drive.put(
        &folder,
        &item_name("n2"),
        "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VJOURNAL\r\nUID:n2\r\nSUMMARY:Groceries\r\nDESCRIPTION:Milk\r\nX-OTHER-APP:kept\r\nEND:VJOURNAL\r\nEND:VCALENDAR\r\n",
    );
    b.sync_notes()?;
    assert_eq!(b.user_notes(Some(&journal.id)).len(), 2);
    drive.change(&files[0].0, &text.replace("A garden", "A pond"));
    b.edit_user_note(
        &journal.id,
        note.uid(),
        &NoteDraft {
            title: "Ideas".into(),
            body: "A garden and a pond".into(),
            ..Default::default()
        },
    )?;
    b.sync_notes()?;
    let notes = b.user_notes(Some(&journal.id));
    assert_eq!(notes.len(), 3);
    assert!(notes.iter().any(|n| n.journal.description == "A pond"));
    assert!(
        notes
            .iter()
            .any(|n| n.journal.description == "A garden and a pond")
    );
    // An edit writes back what other apps put in the note.
    b.edit_user_note(
        &journal.id,
        "n2",
        &NoteDraft {
            title: "Groceries".into(),
            body: "Oat milk".into(),
            ..Default::default()
        },
    )?;
    b.sync_notes()?;
    let groceries = b.user_note(&journal.id, "n2").unwrap();
    let written = drive.text(groceries.href.strip_prefix(PREFIX).unwrap());
    assert!(written.contains("DESCRIPTION:Oat milk") && written.contains("X-OTHER-APP:kept"));

    // Deleted here, then out of Drive.
    b.delete_user_note(&journal.id, "n2")?;
    b.sync_notes()?;
    assert_eq!(drive.files_in(&folder).len(), 2);

    b.rename_notebook(&journal.id, "Diary")?;
    assert!(drive.folder_named(Area::Notes, "Diary").is_some());

    // Off: the notebooks leave this device; Drive keeps them.
    b.set_account_notes("", false)?;
    assert!(b.notebooks().iter().all(|nb| nb.source == LOCAL_SOURCE));
    assert_eq!(drive.files_in(&folder).len(), 2);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

#[test]
fn apps_on_this_device_read_and_write_proton_tasks_over_caldav() -> Result<()> {
    use crate::sync::dav_server::{self as dav, http::Gate};
    let (b, drive, path) = setup()?;
    let b = Arc::new(b);
    b.set_drive_tasks("", true)?;
    b.sync_tasks()?;
    let list = drive.folder_named(Area::Tasks, "Tasks").unwrap();
    b.add_task("Buy stamps", 0)?;
    b.set_dav_enabled(true)?;
    let offered = b.dav_offered();
    let tasks = offered
        .iter()
        .find(|o| o.name == "Tasks")
        .expect("the Proton Drive list is offered")
        .clone();
    assert!(tasks.sealed, "said to be end-to-end encrypted");
    b.set_dav_served(&tasks.id, true)?;
    let (app, password) = b.add_dav_app("jtx Board", false, Vec::new())?;
    let doors = crate::manage::backend::dav_server::Doors::new(b.clone());
    let repo = doors.open(&app.user, &password).unwrap();
    let ask = |method: &str, path: &str, body: &str| {
        dav::handle(
            &*repo,
            &dav::Request {
                method: method.into(),
                path: path.into(),
                depth: Some(1),
                body: body.as_bytes().to_vec(),
                ..Default::default()
            },
        )
    };
    let base = format!("/dav/calendars/{}/", tasks.id);
    let listing = ask("PROPFIND", &base, "");
    assert_eq!(listing.status, 207);
    let text = String::from_utf8(listing.body).unwrap();
    assert!(text.contains(".ics"), "the task added in Picacho is listed");
    let todo = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VTODO\r\nUID:jtx-1\r\nSUMMARY:Call Amy\r\nX-JTX:kept\r\nEND:VTODO\r\nEND:VCALENDAR\r\n";
    let put = ask("PUT", &format!("{base}jtx-1.ics"), todo);
    assert_eq!(put.status, 201, "{}", String::from_utf8_lossy(&put.body));
    assert!(
        b.calendar_tasks()
            .iter()
            .any(|t| t.event.summary == "Call Amy")
    );
    let written = drive
        .files_in(&list)
        .into_iter()
        .find(|(_, n)| *n == item_name("jtx-1"))
        .expect("a file of its own in Proton Drive");
    assert!(drive.text(&written.0).contains("X-JTX:kept"));
    let got = ask("GET", &format!("{base}jtx-1.ics"), "");
    assert_eq!(got.status, 200);
    assert!(
        String::from_utf8(got.body)
            .unwrap()
            .contains("SUMMARY:Call Amy")
    );
    // Done in Picacho: still listed, from the Completed history; the app
    // opens it again, then removes it once done.
    b.complete_task("jtx-1", true)?;
    // A request each, as apps send them.
    let ask = |method: &str, path: &str, body: &str| {
        dav::handle(
            &*doors.open(&app.user, &password).unwrap(),
            &dav::Request {
                method: method.into(),
                path: path.into(),
                depth: Some(1),
                body: body.as_bytes().to_vec(),
                ..Default::default()
            },
        )
    };
    let done = ask("GET", &format!("{base}jtx-1.ics"), "");
    assert_eq!(done.status, 200);
    assert!(String::from_utf8(done.body).unwrap().contains("COMPLETED"));
    let reopened = todo.replace(
        "SUMMARY:Call Amy",
        "SUMMARY:Call Amy again\r\nSTATUS:NEEDS-ACTION",
    );
    assert_eq!(
        ask("PUT", &format!("{base}jtx-1.ics"), &reopened).status,
        204
    );
    assert!(
        b.calendar_tasks()
            .iter()
            .any(|t| t.event.summary == "Call Amy again")
    );
    assert!(b.completed_tasks().iter().all(|t| t.event.uid != "jtx-1"));
    b.complete_task("jtx-1", true)?;
    assert!(b.completed_tasks().iter().any(|t| t.event.uid == "jtx-1"));
    assert_eq!(ask("DELETE", &format!("{base}jtx-1.ics"), "").status, 204);
    assert!(b.completed_tasks().iter().all(|t| t.event.uid != "jtx-1"));
    assert!(b.calendar_tasks().iter().all(|t| t.event.uid != "jtx-1"));
    assert!(
        drive
            .files_in(&list)
            .iter()
            .all(|(_, n)| *n != item_name("jtx-1"))
    );
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// Two clients other apps are built on (python-caldav; vdirsyncer, khal's
/// sync) against the server, run from `scripts/dav/real-clients.py` by the
/// command in `PICACHO_DAV_CLIENTS` (see the script for setting them up).
#[test]
#[ignore = "needs python-caldav and vdirsyncer: PICACHO_DAV_CLIENTS"]
fn real_dav_clients_sync_with_it() -> Result<()> {
    let command = std::env::var("PICACHO_DAV_CLIENTS").expect("PICACHO_DAV_CLIENTS");
    let (b, drive, path) = setup()?;
    let b = Arc::new(b);
    b.set_drive_tasks("", true)?;
    b.sync_tasks()?;
    b.set_dav_enabled(true)?;
    for o in b.dav_offered() {
        b.set_dav_served(&o.id, true)?;
    }
    let (app, password) = b.add_dav_app("Real clients", false, Vec::new())?;
    let server = crate::sync::dav_server::http::serve(
        0,
        Arc::new(crate::manage::backend::dav_server::Doors::new(b.clone())),
    )?;
    let mut parts = command.split_whitespace();
    let program = parts.next().unwrap();
    let status = std::process::Command::new(program)
        .args(parts)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("DAV_URL", format!("http://127.0.0.1:{}/", server.port()))
        .env("DAV_USER", &app.user)
        .env("DAV_PASSWORD", &password)
        .status()?;
    assert!(status.success(), "the clients said what failed");
    // What they wrote is Picacho's, and its account's.
    let done = b.completed_tasks();
    let task = done
        .iter()
        .find(|t| t.event.uid == "py-1")
        .expect("python-caldav's task, done");
    assert_eq!(task.event.summary, "From python-caldav");
    let list = drive.folder_named(Area::Tasks, "Tasks").unwrap();
    assert!(
        drive
            .files_in(&list)
            .iter()
            .any(|(l, _)| drive.text(l).contains("X-PYTHON:kept"))
    );
    assert!(
        b.user_notes(None)
            .iter()
            .any(|n| n.journal.summary == "From python-caldav")
    );
    assert!(b.contacts().iter().any(|c| c.name == "Vera Dirsyncer"));
    drop(server);
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}

/// A notebook moved: within this computer its notes are copied with UIDs
/// of their own, and to a Proton account's Drive with theirs; moved (not
/// copied), the notes leave where they were, and nothing does unless every
/// one was copied.
#[test]
fn a_notebook_is_copied_or_moved_to_another_account() -> Result<()> {
    use crate::manage::backend::dav_server::Holds;
    let (b, drive, path) = setup()?;
    b.set_account_notes("", true)?;
    b.sync_notes()?;
    let home = b.create_notebook(LOCAL_SOURCE, "Home")?;
    let note = b.add_user_note(&NoteDraft {
        title: "Ideas".into(),
        body: "A garden".into(),
        notebook: home.id.clone(),
        ..Default::default()
    })?;
    let archive = b.create_notebook(LOCAL_SOURCE, "Archive")?;
    let journal = b.create_notebook("", "Journal")?;
    let id_of = |name: &str| {
        b.dav_offered()
            .into_iter()
            .find(|o| o.holds == Holds::Notes && o.name == name)
            .unwrap()
            .id
    };
    let (home_id, archive_id, journal_id) = (id_of("Home"), id_of("Archive"), id_of("Journal"));
    let offered = b.dav_offered();
    let targets: Vec<String> = crate::manage::backend::dav_server::move_targets(&offered, &home_id)
        .into_iter()
        .map(|o| o.id.clone())
        .collect();
    assert!(targets.contains(&archive_id) && targets.contains(&journal_id));
    assert!(!targets.contains(&home_id));

    // Copied within this computer: a UID of its own, the original stays.
    let done = b.move_collection(&home_id, &archive_id, false)?;
    assert_eq!((done.copied, done.failed, done.removed), (1, 0, false));
    let copy = &b.user_notes(Some(&archive.id))[0];
    assert_eq!(copy.journal.summary, "Ideas");
    assert_ne!(copy.journal.uid, note.uid());
    assert_eq!(b.user_notes(Some(&home.id)).len(), 1);

    // Moved to Proton Drive: its UID kept, written with the next sync, and
    // gone from here with its notebook.
    let done = b.move_collection(&home_id, &journal_id, true)?;
    assert_eq!((done.copied, done.failed, done.removed), (1, 0, true));
    let moved = &b.user_notes(Some(&journal.id))[0];
    assert_eq!(moved.journal.uid, note.uid());
    assert!(b.notebooks().iter().all(|nb| nb.id != home.id));
    b.sync_notes()?;
    let folder = drive.folder_named(Area::Notes, "Journal").unwrap();
    assert_eq!(drive.files_in(&folder).len(), 1);

    // Another kind, or itself: refused.
    let book = b
        .dav_offered()
        .into_iter()
        .find(|o| o.holds == Holds::Contacts)
        .unwrap();
    assert!(b.move_collection(&archive_id, &book.id, false).is_err());
    assert!(b.move_collection(&archive_id, &archive_id, false).is_err());
    let _ = crate::sys::fs::remove_dir_all(path);
    Ok(())
}
