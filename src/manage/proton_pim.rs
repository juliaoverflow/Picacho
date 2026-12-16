//! A Proton account's tasks and notes, kept end-to-end encrypted in its
//! Proton Drive (`sync/proton/drive_pim.rs`): Proton Calendar keeps events
//! alone, so each is turned on apart for the account's calendar source
//! (Settings → Calendar), off until then. A Tuta account's tasks are kept
//! the same way in its Tuta Drive (`sync/tuta/drive_pim.rs`): Tuta has no
//! tasks (VTODO) either.
//!
//! Each task list is a folder in `Picacho/Tasks` and each notebook one in
//! `Picacho/Notes`; each task or note is a file of its own there, one
//! iCalendar object (VTODO, VJOURNAL) named by a hash of its UID
//! (`item_name`), so every device names it alike and none of it is
//! readable from the name. A file's active revision is its version: a
//! change is written over the revision read, and one changed elsewhere
//! meanwhile is refused (`dav::Changed`) as a CalDAV server refuses it.
//!
//! To the rest of Picacho, the source's task lists are lists of its own
//! (`pdrive:` hrefs, in `calendar_task_lists`, as a JMAP account's are),
//! its tasks are read whole on each sync (only files whose revision changed
//! downloaded), and its notebooks are `journal.rs`'s as a CalDAV server's.
use super::*;
use crate::sync::caldav::{Journal, JournalRead};
use crate::sync::proton::drive::pim::{Area, Entry, PimStore};

/// What a list, task, notebook or note in Proton Drive (or a list or task
/// in Tuta Drive) is called here: `pdrive:` and its link id.
pub(in crate::manage::backend) const PREFIX: &str = "pdrive:";
/// "1" where a Proton or Tuta source keeps tasks in its Drive: off until
/// turned on (`set_drive_tasks`).
pub(super) const DRIVE_TASKS: &str = "calendar_drive_tasks";
/// Every task last read from Drive (open and done), JSON: the open
/// ones are `TASKS`, the done ones its Completed history; each with its
/// file's revision, so only what changed is downloaded again.
pub(super) const DRIVE_KEPT: &str = "calendar_drive_tasks_kept";

/// A task's or note's file name: a hash of its UID, the same on every
/// device, telling nothing of it.
pub(in crate::manage::backend) fn item_name(uid: &str) -> String {
    use sha2::Digest;
    let digest = sha2::Sha256::digest(uid.as_bytes());
    let hex: String = digest.iter().take(16).map(|b| format!("{b:02x}")).collect();
    format!("{hex}.ics")
}

/// The link id of a list, task, notebook or note in Proton Drive.
pub(in crate::manage::backend) fn drive_link(href: &str) -> Option<&str> {
    href.strip_prefix(PREFIX)
        .filter(|l| !l.is_empty() && l.len() <= 512 && !l.contains(['/', ':']))
}

fn href_of(e: &Entry) -> String {
    format!("{PREFIX}{}", e.link)
}

/// A list or notebook as a calendar taking `component` alone.
fn folder_calendar(e: &Entry, component: &str) -> caldav::Calendar {
    caldav::Calendar {
        href: href_of(e),
        name: e.name.clone(),
        writable: true,
        components: vec![component.to_owned()],
        ..Default::default()
    }
}

/// The account's Proton Drive, each request in its session (whose renewed
/// tokens are saved after it).
struct ProtonDrive<'a> {
    backend: &'a Backend,
    account: Account,
}

impl ProtonDrive<'_> {
    fn on<T>(&self, work: impl FnOnce(&dyn PimStore) -> Result<T>) -> Result<T> {
        self.backend
            .with_proton(&self.account, |s| work(&s.drive_items()?))
    }
}

/// The account's Tuta Drive, each request in its session. Folders listed
/// are kept for the operation (`DriveListing`), so reading a list's tasks
/// lists it once; changes list it again.
struct TutaDrive<'a> {
    backend: &'a Backend,
    account: Account,
    listed: crate::sync::tuta::drive::pim::DriveListing,
}

impl TutaDrive<'_> {
    fn on<T>(&self, work: impl FnOnce(&dyn PimStore) -> Result<T>) -> Result<T> {
        self.backend
            .with_tuta_locked(&self.account, |s| work(&s.pim_store(&self.listed)))
    }
}

impl PimStore for TutaDrive<'_> {
    fn folders(&self, area: Area) -> Result<Vec<Entry>> {
        self.on(|d| d.folders(area))
    }
    fn create_folder(&self, area: Area, name: &str) -> Result<Entry> {
        self.on(|d| d.create_folder(area, name))
    }
    fn rename_folder(&self, link: &str, name: &str) -> Result<()> {
        self.on(|d| d.rename_folder(link, name))
    }
    fn trash_folder(&self, link: &str) -> Result<()> {
        self.on(|d| d.trash_folder(link))
    }
    fn files(&self, folder: &str) -> Result<Vec<Entry>> {
        self.on(|d| d.files(folder))
    }
    fn read(&self, link: &str) -> Result<Vec<u8>> {
        self.on(|d| d.read(link))
    }
    fn create_file(&self, folder: &str, name: &str, data: &[u8]) -> Result<Entry> {
        self.on(|d| d.create_file(folder, name, data))
    }
    fn replace_file(&self, link: &str, revision: &str, data: &[u8]) -> Result<String> {
        self.on(|d| d.replace_file(link, revision, data))
    }
    fn trash_file(&self, link: &str, revision: &str) -> Result<()> {
        self.on(|d| d.trash_file(link, revision))
    }
}

impl PimStore for ProtonDrive<'_> {
    fn folders(&self, area: Area) -> Result<Vec<Entry>> {
        self.on(|d| d.folders(area))
    }
    fn create_folder(&self, area: Area, name: &str) -> Result<Entry> {
        self.on(|d| d.create_folder(area, name))
    }
    fn rename_folder(&self, link: &str, name: &str) -> Result<()> {
        self.on(|d| d.rename_folder(link, name))
    }
    fn trash_folder(&self, link: &str) -> Result<()> {
        self.on(|d| d.trash_folder(link))
    }
    fn files(&self, folder: &str) -> Result<Vec<Entry>> {
        self.on(|d| d.files(folder))
    }
    fn read(&self, link: &str) -> Result<Vec<u8>> {
        self.on(|d| d.read(link))
    }
    fn create_file(&self, folder: &str, name: &str, data: &[u8]) -> Result<Entry> {
        self.on(|d| d.create_file(folder, name, data))
    }
    fn replace_file(&self, link: &str, revision: &str, data: &[u8]) -> Result<String> {
        self.on(|d| d.replace_file(link, revision, data))
    }
    fn trash_file(&self, link: &str, revision: &str) -> Result<()> {
        self.on(|d| d.trash_file(link, revision))
    }
}

impl Backend {
    /// Account `a`'s Proton Drive, or Tuta Drive for a Tuta account (in
    /// tests, the one put in its place).
    pub(in crate::manage::backend) fn pim_drive<'a>(
        &'a self,
        a: &Account,
    ) -> Arc<dyn PimStore + 'a> {
        #[cfg(test)]
        if let Some(d) = self.test_drive.lock().unwrap().clone() {
            return d;
        }
        if a.tuta() {
            return Arc::new(TutaDrive {
                backend: self,
                account: a.clone(),
                listed: Default::default(),
            });
        }
        Arc::new(ProtonDrive {
            backend: self,
            account: a.clone(),
        })
    }
    /// The Proton or Tuta account of the source worked within, if it is
    /// one, whose Drive can keep its tasks.
    pub(in crate::manage::backend) fn source_drive_account(&self) -> Result<Option<Account>> {
        match self.calendar_server() {
            Some(s) => match self.calendar_proton(&s)? {
                Some(a) => Ok(Some(a)),
                None => self.calendar_tuta(&s),
            },
            None => Ok(None),
        }
    }
    /// `proton`, or `tuta` where the source worked within is a Tuta one.
    fn drive_text(&self, proton: &'static str, tuta: &'static str) -> &'static str {
        if self
            .calendar_server()
            .is_some_and(|s| !s.tuta_account.is_empty())
        {
            tuta
        } else {
            proton
        }
    }
    /// Whether the source worked within keeps tasks in its Drive.
    pub(super) fn drive_tasks_on(&self) -> bool {
        self.cal_pref(DRIVE_TASKS).as_deref() == Some("1")
            && self.calendar_server().is_some_and(|s| {
                !s.feed && (!s.proton_account.is_empty() || !s.tuta_account.is_empty())
            })
    }
    /// The calendar sources of Proton and Tuta accounts, whose Drive can
    /// keep tasks once turned on (`set_drive_tasks`).
    pub fn drive_task_sources(&self) -> Vec<String> {
        self.calendar_source_ids()
            .into_iter()
            .filter(|id| {
                self.in_calendar_source(id, || {
                    self.calendar_server().is_some_and(|s| {
                        !s.feed && (!s.proton_account.is_empty() || !s.tuta_account.is_empty())
                    })
                })
            })
            .collect()
    }
    /// Whether calendar source `source` keeps tasks in its Drive.
    pub fn drive_tasks(&self, source: &str) -> bool {
        self.drive_task_sources().iter().any(|s| s == source)
            && self.in_calendar_source(source, || self.drive_tasks_on())
    }
    /// Turns tasks in calendar source `source`'s Proton or Tuta Drive on
    /// (with a first list, where Drive has none yet; read with the next
    /// sync) or off. Off, its lists and tasks leave this device, the
    /// account's own left as they are; changes made here not yet written
    /// are written first, and it stays on where that fails.
    pub fn set_drive_tasks(&self, source: &str, on: bool) -> Result<()> {
        ensure!(
            self.drive_task_sources().iter().any(|s| s == source),
            t!("manage-calendar-drive-tasks-only")
        );
        self.in_calendar_source(source, || {
            let a = self
                .source_drive_account()?
                .with_context(|| t!("manage-calendar-drive-tasks-only"))?;
            if on {
                let drive = self.pim_drive(&a);
                if drive.folders(Area::Tasks)?.is_empty() {
                    drive.create_folder(Area::Tasks, t!("manage-calendar-proton-first-list"))?;
                }
                return self.set_cal_pref(DRIVE_TASKS, "1");
            }
            let server = self
                .calendar_server()
                .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
            self.replay_calendar(&server).with_context(|| {
                self.drive_text(
                    t!("manage-calendar-proton-tasks-waiting"),
                    t!("manage-calendar-tuta-tasks-waiting"),
                )
            })?;
            ensure!(
                self.queued_messages(&offline::calendar_queue()) == 0,
                self.drive_text(
                    t!("manage-calendar-proton-tasks-waiting"),
                    t!("manage-calendar-tuta-tasks-waiting")
                )
            );
            self.set_cal_pref(DRIVE_TASKS, "")?;
            for base in [TASK_LISTS, TASKS, DRIVE_KEPT] {
                self.set_cal_pref(base, "[]")?;
            }
            let mut history = self.own_done();
            history.retain(|t| !t.calendar.starts_with(PREFIX));
            self.set_cal_pref(TASKS_DONE, &serde_json::to_string(&history)?)
        })
    }
    /// The tasks last read from Drive, open and done.
    fn drive_kept(&self) -> Vec<Stored> {
        self.cal_pref(DRIVE_KEPT)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }
    fn keep_drive_tasks(&self, kept: &[Stored]) -> Result<()> {
        self.set_cal_pref(DRIVE_KEPT, &serde_json::to_string(kept)?)
    }
    /// The tasks in Drive done since `since`, as last read.
    pub(super) fn drive_done_tasks(&self, since: i64) -> Vec<Stored> {
        self.drive_kept()
            .into_iter()
            .filter(|t| t.event.completed && t.event.completed_at >= since)
            .collect()
    }
    /// Reads the task lists in account `a`'s Drive and their tasks:
    /// only files whose revision changed are downloaded. Returns how many
    /// are still to do.
    pub(super) fn sync_drive_tasks(&self, a: &Account) -> Result<usize> {
        ensure!(
            self.drive_tasks_on(),
            self.drive_text(
                t!("manage-calendar-proton-tasks-turned-off"),
                t!("manage-calendar-tuta-tasks-turned-off")
            )
        );
        let drive = self.pim_drive(a);
        let before = self.drive_kept();
        let known: HashMap<&str, &Stored> = before.iter().map(|t| (t.href.as_str(), t)).collect();
        let mut lists = Vec::new();
        let mut kept = Vec::new();
        for folder in drive.folders(Area::Tasks)? {
            let list = folder_calendar(&folder, "VTODO");
            for file in drive.files(&folder.link)? {
                if !file.name.ends_with(".ics") {
                    continue;
                }
                let href = href_of(&file);
                if let Some(k) = known
                    .get(href.as_str())
                    .filter(|k| k.etag == file.revision && k.calendar == list.href)
                {
                    kept.push((*k).clone());
                    continue;
                }
                let text = match drive.read(&file.link) {
                    Ok(data) => String::from_utf8_lossy(&data).into_owned(),
                    // Not read this time: as it was, where it was read before.
                    Err(e) => {
                        eprintln!("Picacho: a task in Drive wasn't read: {e:#}");
                        if let Some(k) = known.get(href.as_str()) {
                            kept.push((*k).clone());
                        }
                        continue;
                    }
                };
                // A repeating one is its occurrence to do, as over CalDAV.
                if let Some((event, overrides)) = crate::sync::caldav::task_of(&text) {
                    kept.push(Stored {
                        event,
                        overrides,
                        calendar: list.href.clone(),
                        href,
                        etag: file.revision.clone(),
                        schedule_tag: String::new(),
                    });
                }
            }
            lists.push(list);
        }
        let mut open: Vec<Stored> = kept
            .iter()
            .filter(|t| !t.event.completed)
            .cloned()
            .collect();
        caldav::sort_tasks(&mut open);
        self.keep_drive_tasks(&kept)?;
        self.set_cal_pref(TASKS, &serde_json::to_string(&open)?)?;
        self.set_cal_pref(TASK_LISTS, &serde_json::to_string(&lists)?)?;
        Ok(open.len())
    }
    /// Saves a task in list `list` of account `a`'s Drive: a new
    /// revision over the one read, a new file where it has none, or a new
    /// file there and the old one trashed where it moved from another list.
    pub(super) fn drive_save_task(
        &self,
        a: &Account,
        list: &str,
        stored: &Stored,
    ) -> Result<Stored> {
        ensure!(
            self.drive_tasks_on(),
            self.drive_text(
                t!("manage-calendar-proton-tasks-turned-off"),
                t!("manage-calendar-tuta-tasks-turned-off")
            )
        );
        ensure!(
            !stored.event.uid.is_empty(),
            t!("sync-caldav-the-event-has-no-identifier")
        );
        let folder = drive_link(list).with_context(|| t!("manage-tasks-not-a-task-list"))?;
        let text = ical::tasks_to_store(&stored.event, &stored.overrides);
        ensure!(
            text.len() <= crate::sync::proton::drive::pim::MAX_ITEM,
            self.drive_text(
                t!("manage-calendar-proton-task-too-large"),
                t!("manage-calendar-tuta-task-too-large")
            )
        );
        let drive = self.pim_drive(a);
        let mut kept = self.drive_kept();
        // Where it is now: the list it was last read or written in.
        let file = drive_link(&stored.href);
        let now_in = file.and_then(|_| {
            kept.iter()
                .find(|k| k.href == stored.href)
                .map(|k| k.calendar.clone())
                .or_else(|| Some(stored.calendar.clone()))
        });
        let (href, etag) = match (file, now_in) {
            (Some(file), Some(now_in)) if now_in == list => {
                let revision = drive.replace_file(file, &stored.etag, text.as_bytes())?;
                (stored.href.clone(), revision)
            }
            (moved, _) => {
                let made =
                    drive.create_file(folder, &item_name(&stored.event.uid), text.as_bytes())?;
                // Moved from another list: out of that one once it's here.
                if let Some(old) = moved
                    && let Err(e) = drive.trash_file(old, &stored.etag)
                {
                    eprintln!("Picacho: a moved task stayed in its old Drive list: {e:#}");
                }
                (href_of(&made), made.revision)
            }
        };
        let mut saved = Stored {
            calendar: list.to_owned(),
            href,
            etag,
            ..stored.clone()
        };
        // As written: a repeating task's occurrence to do may be another now.
        if let Some((event, overrides)) = crate::sync::caldav::task_of(&text) {
            saved.event = event;
            saved.overrides = overrides;
        }
        kept.retain(|k| k.href != stored.href && k.href != saved.href);
        kept.push(saved.clone());
        self.keep_drive_tasks(&kept)?;
        Ok(saved)
    }
    /// Moves a task's file to Drive's trash, if it's still the version
    /// read.
    pub(super) fn drive_delete_task(&self, a: &Account, stored: &Stored) -> Result<()> {
        if let Some(file) = drive_link(&stored.href) {
            self.pim_drive(a).trash_file(file, &stored.etag)?;
        }
        let mut kept = self.drive_kept();
        kept.retain(|k| k.href != stored.href);
        self.keep_drive_tasks(&kept)
    }
    /// Makes task list `name` in account `a`'s Drive.
    pub(super) fn drive_create_task_list(
        &self,
        a: &Account,
        name: &str,
    ) -> Result<caldav::Calendar> {
        ensure!(
            self.drive_tasks_on(),
            self.drive_text(
                t!("manage-calendar-proton-tasks-turned-off"),
                t!("manage-calendar-tuta-tasks-turned-off")
            )
        );
        let made = self.pim_drive(a).create_folder(Area::Tasks, name)?;
        Ok(folder_calendar(&made, "VTODO"))
    }
    pub(super) fn drive_rename_task_list(&self, a: &Account, href: &str, name: &str) -> Result<()> {
        let link = drive_link(href).with_context(|| t!("manage-tasks-not-a-task-list"))?;
        self.pim_drive(a).rename_folder(link, name)
    }
    /// Moves task list `href`, with its tasks, to Drive's trash.
    pub(super) fn drive_delete_task_list(&self, a: &Account, href: &str) -> Result<()> {
        let link = drive_link(href).with_context(|| t!("manage-tasks-not-a-task-list"))?;
        self.pim_drive(a).trash_folder(link)?;
        let mut kept = self.drive_kept();
        kept.retain(|k| k.calendar != href);
        self.keep_drive_tasks(&kept)
    }

    // Notebooks (`journal.rs`).

    /// The notebooks in account `a`'s Proton Drive.
    pub(in crate::manage::backend) fn drive_notebooks(
        &self,
        a: &Account,
    ) -> Result<Vec<caldav::Calendar>> {
        Ok(self
            .pim_drive(a)
            .folders(Area::Notes)?
            .iter()
            .map(|f| folder_calendar(f, "VJOURNAL"))
            .collect())
    }
    /// Reads notebook `cal`'s notes: only files whose revision isn't the
    /// one in `known` (href, revision) are downloaded.
    pub(in crate::manage::backend) fn drive_read_journals(
        &self,
        a: &Account,
        cal: &caldav::Calendar,
        known: &[(String, String)],
    ) -> Result<JournalRead> {
        let folder = drive_link(&cal.href)
            .with_context(|| t!("manage-journal-that-notebook-is-no-longer-there"))?;
        let drive = self.pim_drive(a);
        let known: HashMap<&str, &str> = known
            .iter()
            .map(|(h, e)| (h.as_str(), e.as_str()))
            .collect();
        let mut fetched = Vec::new();
        let mut kept = HashSet::new();
        for file in drive.files(folder)? {
            if !file.name.ends_with(".ics") {
                continue;
            }
            let href = href_of(&file);
            if known.get(href.as_str()) == Some(&file.revision.as_str()) {
                kept.insert(href);
                continue;
            }
            let data = drive.read(&file.link)?;
            if let Some(j) = caldav::parse_journal(&String::from_utf8_lossy(&data)) {
                fetched.push((href, file.revision.clone(), j));
            }
            if fetched.len() >= caldav::MAX_JOURNAL_ENTRIES {
                break;
            }
        }
        Ok(JournalRead {
            fetched,
            kept,
            state: crate::sync::dav::State::default(),
        })
    }
    /// Writes note `j` to notebook `cal`: a new file where `href` is empty,
    /// else a new revision over `etag`. Where it is, its revision, and the
    /// entry as written.
    pub(in crate::manage::backend) fn drive_save_journal(
        &self,
        a: &Account,
        cal: &caldav::Calendar,
        href: &str,
        etag: &str,
        j: &Journal,
    ) -> Result<(String, String, Journal)> {
        ensure!(
            !j.uid.trim().is_empty(),
            t!("sync-caldav-the-event-has-no-identifier")
        );
        let folder = drive_link(&cal.href)
            .with_context(|| t!("manage-journal-that-notebook-is-no-longer-there"))?;
        let text = caldav::journal_text(j, chrono::Utc::now().timestamp());
        let drive = self.pim_drive(a);
        let (href, revision) = if href.is_empty() {
            let made = drive.create_file(folder, &item_name(&j.uid), text.as_bytes())?;
            (href_of(&made), made.revision)
        } else {
            let file = drive_link(href)
                .with_context(|| t!("sync-caldav-this-event-has-no-resource-name"))?;
            (
                href.to_owned(),
                drive.replace_file(file, etag, text.as_bytes())?,
            )
        };
        Ok((
            href,
            revision,
            Journal {
                source: text,
                ..j.clone()
            },
        ))
    }
    pub(in crate::manage::backend) fn drive_delete_journal(
        &self,
        a: &Account,
        href: &str,
        etag: &str,
    ) -> Result<()> {
        match drive_link(href) {
            Some(file) => self.pim_drive(a).trash_file(file, etag),
            None => Ok(()),
        }
    }
    pub(in crate::manage::backend) fn drive_create_notebook(
        &self,
        a: &Account,
        name: &str,
    ) -> Result<caldav::Calendar> {
        let made = self.pim_drive(a).create_folder(Area::Notes, name.trim())?;
        Ok(folder_calendar(&made, "VJOURNAL"))
    }
    pub(in crate::manage::backend) fn drive_rename_notebook(
        &self,
        a: &Account,
        id: &str,
        name: &str,
    ) -> Result<()> {
        let link = drive_link(id)
            .with_context(|| t!("manage-journal-that-notebook-is-no-longer-there"))?;
        self.pim_drive(a).rename_folder(link, name)
    }
    pub(in crate::manage::backend) fn drive_delete_notebook(
        &self,
        a: &Account,
        id: &str,
    ) -> Result<()> {
        let link = drive_link(id)
            .with_context(|| t!("manage-journal-that-notebook-is-no-longer-there"))?;
        self.pim_drive(a).trash_folder(link)
    }
}

#[cfg(test)]
#[path = "proton_pim_tests.rs"]
mod proton_pim_tests;
