//! Exchange's tasks (EWS) in a calendar source: with an Exchange account's
//! calendars, or as a source of tasks alone (Tasks → Task services). The
//! mailbox's Tasks folder and the task folders inside it are the source's
//! task lists (`ewstasks:` hrefs, as its tasks' are), kept with
//! `TASK_LISTS` and `TASKS` as a JMAP server's are; what Exchange keeps of
//! a task, and how a repeating one moves on, is `sync::ews::tasks`'s.
use super::*;
use crate::sync::ews::tasks::{self as ews, ExchangeTask};

/// An Exchange task list's and task's hrefs start so.
pub const PREFIX: &str = "ewstasks:";
/// The most tasks to do read from one list.
const MOST_OPEN: usize = 5_000;

/// A task read from Exchange, kept in list `list`.
fn stored_of(t: ExchangeTask, list: &str) -> Stored {
    Stored {
        event: t.event,
        calendar: list.to_owned(),
        href: format!("{PREFIX}{}", t.id),
        etag: t.change_key,
        ..Default::default()
    }
}

/// Gives a task whose UID another already has (`taken`, or one before it)
/// its own item id instead: a task copied in Outlook, or the done copy
/// Exchange leaves of a repeating one, carries the original's UID along.
/// Saved, it keeps the new one.
fn unique_uids(tasks: &mut [Stored], taken: &std::collections::HashSet<String>) {
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
    for t in tasks.iter_mut() {
        if taken.contains(&t.event.uid) || !seen.insert(t.event.uid.clone()) {
            t.event.uid = t.href.trim_start_matches(PREFIX).to_owned();
            seen.insert(t.event.uid.clone());
        }
    }
}

/// The day (midnight UTC) of today, here.
fn today() -> i64 {
    chrono::Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .map_or(0, |d| d.and_utc().timestamp())
}

impl Backend {
    /// Whether Exchange account `account`'s (its id) tasks are a source of
    /// tasks alone besides the source worked within (Tasks → Task
    /// services): its calendars' source leaves them to that one, or each
    /// would show twice. Read from the sources' settings alone.
    pub(crate) fn ews_tasks_elsewhere(&self, account: &str) -> bool {
        let here = pim_sources::current(Pim::Calendar).unwrap_or_default();
        self.calendar_source_ids()
            .into_iter()
            .filter(|id| *id != here)
            .any(|id| {
                self.in_calendar_source(&id, || {
                    self.calendar_server()
                        .is_some_and(|s| s.tasks_only && s.ews_account == account)
                })
            })
    }
    /// Writes `value` as `base`, where it changed: an unchanged list isn't
    /// written again (which would count as a change of every preference's).
    fn set_cal_pref_changed(&self, base: &str, value: &str) -> Result<()> {
        if self.cal_pref(base).as_deref() != Some(value) {
            self.set_cal_pref(base, value)?;
        }
        Ok(())
    }

    /// Reads an Exchange mailbox's task lists and the tasks to do in them
    /// (at most `MOST_OPEN` in all).
    pub(crate) fn sync_ews_tasks(&self, a: &Account) -> Result<usize> {
        let tasks_only = self.calendar_server().is_some_and(|s| s.tasks_only);
        if !tasks_only && self.ews_tasks_elsewhere(&a.id) {
            self.set_cal_pref_changed(TASK_LISTS, "[]")?;
            self.set_cal_pref_changed(TASKS, "[]")?;
            return Ok(0);
        }
        let (folders, found) = self.with_ews_locked(a, |s| {
            let folders = s.task_folders()?;
            let mut found = Vec::new();
            for f in &folders {
                let room = MOST_OPEN.saturating_sub(found.len());
                if room == 0 {
                    break;
                }
                let ids = s.open_task_ids(&f.id, room)?;
                found.extend(s.tasks(&ids)?.into_iter().map(|t| (f.id.clone(), t)));
            }
            Ok((folders, found))
        })?;
        let lists: Vec<caldav::Calendar> = folders
            .into_iter()
            .map(|f| caldav::Calendar {
                href: format!("{PREFIX}{}", f.id),
                name: f.name,
                writable: true,
                components: vec!["VTODO".into()],
                primary: f.default,
                ..Default::default()
            })
            .collect();
        let mut tasks: Vec<Stored> = found
            .into_iter()
            .filter(|(_, t)| !t.event.completed)
            .map(|(folder, t)| stored_of(t, &format!("{PREFIX}{folder}")))
            .collect();
        unique_uids(&mut tasks, &Default::default());
        caldav::sort_tasks(&mut tasks);
        let count = tasks.len();
        self.set_cal_pref_changed(TASK_LISTS, &serde_json::to_string(&lists)?)?;
        self.set_cal_pref_changed(TASKS, &serde_json::to_string(&tasks)?)?;
        if tasks_only {
            self.set_cal_pref(SYNCED, &chrono::Utc::now().timestamp().to_string())?;
        }
        Ok(count)
    }

    /// The tasks done in an Exchange mailbox since `since`, the latest
    /// first: the latest `MOST_DONE` of every list's, picked by when they
    /// were done before any is read whole.
    pub(crate) fn ews_completed_tasks(&self, a: &Account, since: i64) -> Result<Vec<Stored>> {
        if !self.calendar_server().is_some_and(|s| s.tasks_only) && self.ews_tasks_elsewhere(&a.id)
        {
            return Ok(Vec::new());
        }
        let found = self.with_ews_locked(a, |s| {
            let mut done: Vec<(String, String, i64)> = Vec::new();
            for f in s.task_folders()? {
                done.extend(
                    s.done_task_ids(&f.id, since, super::MOST_DONE)?
                        .into_iter()
                        .map(|(id, at)| (f.id.clone(), id, at)),
                );
            }
            done.sort_by_key(|(_, _, at)| std::cmp::Reverse(*at));
            done.truncate(super::MOST_DONE);
            let folder_of: HashMap<String, String> = done
                .iter()
                .map(|(folder, id, _)| (id.clone(), folder.clone()))
                .collect();
            let ids: Vec<String> = done.into_iter().map(|(_, id, _)| id).collect();
            Ok(s.tasks(&ids)?
                .into_iter()
                .filter_map(|t| Some((folder_of.get(&t.id)?.clone(), t)))
                .collect::<Vec<_>>())
        })?;
        let mut done: Vec<Stored> = found
            .into_iter()
            .filter(|(_, t)| t.event.completed && t.event.completed_at >= since)
            .map(|(folder, t)| stored_of(t, &format!("{PREFIX}{folder}")))
            .collect();
        // A repeating task's done copies aren't the task still to do.
        let open: std::collections::HashSet<String> = self
            .calendar_tasks()
            .into_iter()
            .map(|t| t.event.uid)
            .collect();
        unique_uids(&mut done, &open);
        Ok(done)
    }

    /// Saves a task in Exchange task list `calendar`: made, or changed (and
    /// moved into the list, where it was in another). Done, a repeating
    /// task goes on to its next occurrence (Exchange's, else Picacho's
    /// `ews::next_due`), and comes back to do again, due then.
    pub(crate) fn ews_save_task(
        &self,
        a: &Account,
        calendar: &str,
        stored: &Stored,
    ) -> Result<Stored> {
        let folder = calendar
            .strip_prefix(PREFIX)
            .filter(|f| !f.is_empty())
            .with_context(|| t!("manage-tasks-not-a-task-list"))?;
        ensure!(
            stored.event.task,
            t!("manage-tasks-only-tasks-go-in-a-task-list")
        );
        let mut e = stored.event.clone();
        // A repeating task is due somewhere: from today, where it wasn't.
        if !e.recurrence.trim().is_empty() && e.start == 0 {
            e.start = today();
            e.end = e.start;
            e.all_day = true;
        }
        let read = ews::ReadState::from_kept(&e.kept).unwrap_or_default();
        let id = stored
            .href
            .strip_prefix(PREFIX)
            .filter(|i| !i.is_empty())
            .map(str::to_owned);
        let gone = || anyhow::anyhow!(t!("manage-calendar-this-task-is-no-longer-on"));
        let saved = self.with_ews_locked(a, |s| {
            let Some(mut id) = id else {
                let made = s.create_task(folder, &ews::task_xml(&e, true)?)?;
                return s.task(&made)?.ok_or_else(gone);
            };
            let completing = e.completed && read.status != "Completed";
            s.update_task(&id, &ews::task_changes(&e, &read)?)
                .map_err(|err| {
                    if crate::sync::rest::not_found(&err) {
                        gone()
                    } else {
                        err
                    }
                })?;
            let mut now = s.task(&id)?.ok_or_else(gone)?;
            // Done and repeating, but left done: Exchange didn't move it on
            // (it does, leaving a done copy). Picacho does the same.
            if completing && now.event.completed && !now.read.rule.is_empty() {
                let due = ews::due_date(&now.event).unwrap_or_else(today);
                let done_at = if now.event.completed_at != 0 {
                    now.event.completed_at
                } else {
                    chrono::Utc::now().timestamp()
                };
                if let Some(next) = ews::next_due(&now.read, due, done_at) {
                    let copy = Event {
                        uid: String::new(),
                        recurrence: String::new(),
                        alarms: Vec::new(),
                        kept: String::new(),
                        completed: true,
                        ..now.event.clone()
                    };
                    s.create_task(&now.folder, &ews::task_xml(&copy, false)?)?;
                    s.update_task(&id, &ews::advance_changes(&now, next))?;
                    now = s.task(&id)?.ok_or_else(gone)?;
                }
            }
            if !now.folder.is_empty() && now.folder != folder {
                id = s
                    .move_to(std::slice::from_ref(&id), folder)?
                    .into_iter()
                    .next()
                    .filter(|i| !i.is_empty())
                    .ok_or_else(gone)?;
                now = s.task(&id)?.ok_or_else(gone)?;
            }
            Ok(now)
        })?;
        Ok(stored_of(saved, calendar))
    }

    /// Deletes an Exchange task (into Deleted Items).
    pub(crate) fn ews_delete_task(&self, a: &Account, stored: &Stored) -> Result<()> {
        let Some(id) = stored.href.strip_prefix(PREFIX).filter(|i| !i.is_empty()) else {
            return Ok(());
        };
        self.with_ews_locked(a, |s| s.delete_task(id))
    }

    /// The Exchange task list new tasks go to: the one chosen or the
    /// first, the lists read first where they haven't been.
    pub(crate) fn ews_task_list(&self, a: &Account) -> Result<String> {
        if let Some(list) = self.task_calendar() {
            return Ok(list.href);
        }
        self.sync_ews_tasks(a)?;
        Ok(self
            .task_calendar()
            .with_context(|| t!("manage-calendar-none-of-your-calendars-can-take"))?
            .href)
    }

    /// Makes a task folder inside the mailbox's Tasks.
    pub(crate) fn ews_create_task_list(&self, a: &Account, name: &str) -> Result<caldav::Calendar> {
        let id = self.with_ews_locked(a, |s| s.create_task_folder(name))?;
        Ok(caldav::Calendar {
            href: format!("{PREFIX}{id}"),
            name: name.to_owned(),
            writable: true,
            components: vec!["VTODO".into()],
            ..Default::default()
        })
    }
    /// Renames a task folder.
    pub(crate) fn ews_rename_task_list(&self, a: &Account, href: &str, name: &str) -> Result<()> {
        let id = href
            .strip_prefix(PREFIX)
            .filter(|i| !i.is_empty())
            .with_context(|| t!("manage-tasks-not-a-task-list"))?;
        self.with_ews_locked(a, |s| s.rename_any_folder(id, name))
    }
    /// Deletes a task folder with its tasks, into Deleted Items (where
    /// Outlook can bring it back from).
    pub(crate) fn ews_delete_task_list(&self, a: &Account, href: &str) -> Result<()> {
        let id = href
            .strip_prefix(PREFIX)
            .filter(|i| !i.is_empty())
            .with_context(|| t!("manage-tasks-not-a-task-list"))?;
        match self.with_ews_locked(a, |s| s.delete_any_folder(id)) {
            Err(e) if crate::sync::rest::not_found(&e) => Ok(()),
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_uids_become_the_items_own() {
        let task = |uid: &str, id: &str| Stored {
            event: Event {
                uid: uid.into(),
                task: true,
                ..Default::default()
            },
            href: format!("{PREFIX}{id}"),
            ..Default::default()
        };
        let mut tasks = vec![task("a", "1"), task("a", "2"), task("b", "3")];
        unique_uids(&mut tasks, &["b".to_owned()].into_iter().collect());
        let uids: Vec<&str> = tasks.iter().map(|t| t.event.uid.as_str()).collect();
        assert_eq!(uids, ["a", "2", "3"]);
    }
}
