//! Calendars to and from `.ics` files, and events moved by dragging them.
//!
//! An imported file's events go into the calendar chosen, each saved to
//! its server as an event made here would be (one already there by its UID
//! is replaced where it is); an exported calendar is one VCALENDAR with
//! every event and task in it, written as each is saved to its server.
use super::pim_sources::{self, Pim};
use super::*;
use crate::sync::caldav::Stored;
use crate::sync::ical::{self, Event, files};

/// Calendar files past this aren't read: a calendar of decades is a few
/// megabytes.
const LARGEST_FILE: u64 = 64 * 1024 * 1024;

/// What importing a calendar file did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Imported {
    /// Events new to the calendar.
    pub added: usize,
    /// Events already there (by UID), replaced by the file's.
    pub replaced: usize,
    /// Events the server had already, past the time read here (a new one
    /// of the same UID was refused as there), left as they are.
    pub already: usize,
    /// Events the server wouldn't take, and why the first wasn't.
    pub failed: usize,
    pub first_error: Option<String>,
    /// Stopped before every item was saved (an import of another app's).
    pub stopped: bool,
}

/// Whether saving a new item failed because the server has one of its
/// UID already (its resource is there: 412 to If-None-Match), as an
/// item imported before and since gone out of the time read here.
pub(super) fn there_already(e: &anyhow::Error) -> bool {
    e.chain()
        .any(|c| c.downcast_ref::<crate::sync::dav::Changed>().is_some())
}

impl Backend {
    /// Adds the events in iCalendar files to calendar `calendar` (an href;
    /// `None` for where new events go). An event whose UID is already in
    /// the calendars of that account is replaced where it is. Events the
    /// server refuses are counted and the rest still imported.
    pub fn import_ics(
        &self,
        paths: &[std::path::PathBuf],
        calendar: Option<&str>,
    ) -> Result<Imported> {
        let mut read = Vec::new();
        for path in paths {
            ensure!(
                crate::sys::fs::metadata(path)?.len() <= LARGEST_FILE,
                t!(
                    "manage-calendar-files-too-large",
                    path = path.display().to_string()
                )
            );
            let bytes = crate::sys::fs::read(path)?;
            read.extend(ical::parse_file(&bytes).events);
        }
        ensure!(!read.is_empty(), t!("manage-calendar-files-no-events"));
        self.import_events(read, calendar, None)
    }

    /// Adds events read from iCalendar (a file's, another app's) to
    /// calendar `calendar` (an href; `None` for where new events go), as
    /// `import_ics` does: by series (a repeating event with its changed
    /// occurrences), each replacing the one of its UID where it is. No
    /// invitations go out for meetings among them (`calendar::quietly`):
    /// they were sent, if ever, when the meetings were made. A stop asked
    /// for with `cancel` ends it with what was saved (`stopped`).
    pub fn import_events(
        &self,
        read: Vec<Event>,
        calendar: Option<&str>,
        cancel: Option<&AtomicBool>,
    ) -> Result<Imported> {
        let target = match calendar {
            Some(c) => c.to_owned(),
            None => {
                self.default_calendar()
                    .with_context(|| t!("manage-calendar-none-of-your-calendars-can-take-2"))?
                    .href
            }
        };
        if !pim_sources::inside(Pim::Calendar) {
            let id = self
                .calendar_source_of(&target)
                .unwrap_or_else(|| self.default_calendar_source());
            return self
                .in_calendar_source(&id, || self.import_events(read, Some(&target), cancel));
        }
        let server = self
            .calendar_server()
            .with_context(|| t!("manage-calendar-set-up-a-calendar-server-in"))?;
        ensure!(
            !server.feed,
            t!("manage-calendar-subscribed-calendars-are-read-only")
        );
        if let Some(cal) = self.calendars().into_iter().find(|c| c.href == target) {
            ensure!(
                cal.writable,
                t!("manage-calendar-files-is-read-only", name = cal.name)
            );
        }
        ensure!(!read.is_empty(), t!("manage-calendar-files-no-events"));
        let mut kept = self.calendar_events();
        let mut done = Imported::default();
        super::calendar::quietly(|| {
            for (mut series, mut overrides) in files::grouped(read) {
                if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                    done.stopped = true;
                    break;
                }
                if series.uid.trim().is_empty() {
                    series.uid = format!("{}@picacho", uuid::Uuid::new_v4());
                    series.source.clear();
                }
                for o in overrides.iter_mut() {
                    o.uid = series.uid.clone();
                }
                let existing = kept.iter().find(|s| s.event.uid == series.uid).cloned();
                let replacing = existing.is_some();
                let stored = match existing {
                    Some(s) => Stored {
                        event: series,
                        overrides,
                        ..s
                    },
                    None => Stored {
                        event: series,
                        overrides,
                        calendar: target.clone(),
                        ..Default::default()
                    },
                };
                match self.calendar_save(&server, &stored.calendar, &stored) {
                    Ok(saved) => {
                        kept.retain(|s| s.event.uid != saved.event.uid);
                        kept.push(saved);
                        if replacing {
                            done.replaced += 1;
                        } else {
                            done.added += 1;
                        }
                    }
                    Err(e) if !replacing && there_already(&e) => done.already += 1,
                    Err(e) => {
                        done.failed += 1;
                        done.first_error.get_or_insert_with(|| format!("{e:#}"));
                    }
                }
            }
        });
        self.save_events(kept)?;
        if done.added + done.replaced + done.already == 0
            && let Some(e) = &done.first_error
        {
            bail!("{e}");
        }
        Ok(done)
    }

    /// Writes calendar `calendar`'s events and tasks (an href; every
    /// calendar's for `None`) to `path` as one iCalendar file. Returns how
    /// many were written.
    pub fn export_ics(&self, calendar: Option<&str>, path: &std::path::Path) -> Result<usize> {
        let items: Vec<Stored> = self
            .calendar_events()
            .into_iter()
            .chain(self.calendar_tasks())
            .filter(|s| calendar.is_none_or(|c| s.calendar == c))
            .collect();
        let name = calendar
            .and_then(|c| self.calendar_list().into_iter().find(|e| e.href == c))
            .map(|e| e.name)
            .unwrap_or_default();
        let objects: Vec<String> = items
            .iter()
            .map(|s| files::object_of(&s.event, &s.overrides))
            .collect();
        crate::sys::fs::write(
            path,
            files::bundle(objects.iter().map(String::as_str), &name),
        )?;
        Ok(items.len())
    }

    /// Moves event `uid` to `start` until `end` (Unix seconds), as dragging
    /// it in the calendar does: for a repeating event, only the repeat that
    /// started at `occurrence`; otherwise the event. Returns it as saved.
    pub fn move_event(
        &self,
        uid: &str,
        occurrence: Option<i64>,
        start: i64,
        end: i64,
    ) -> Result<Stored> {
        let stored = self
            .stored_event(uid)
            .with_context(|| t!("manage-calendar-this-event-is-no-longer-in"))?;
        ensure!(
            end >= start,
            t!("manage-calendar-the-event-ends-before-it-starts")
        );
        let repeats = !stored.event.recurrence.trim().is_empty() || !stored.event.rdates.is_empty();
        match occurrence.filter(|_| repeats) {
            Some(at) => {
                // As it is now: changed on its own, or as the series has it.
                let now = stored
                    .overrides
                    .iter()
                    .find(|o| o.recurrence_id == Some(at))
                    .cloned()
                    .or_else(|| {
                        ical::occurrences(&stored.event, &stored.overrides, at, at + 1)
                            .into_iter()
                            .find(|o| o.recurrence_id == Some(at))
                    })
                    .unwrap_or_else(|| stored.event.clone());
                self.save_occurrence(uid, at, Event { start, end, ..now })?;
            }
            None => {
                let event = Event {
                    start,
                    end,
                    ..stored.event
                };
                self.save_event(event, None)?;
            }
        }
        self.stored_event(uid)
            .with_context(|| t!("manage-calendar-this-event-is-no-longer-in"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::caldav;

    fn backend() -> Result<(Backend, std::path::PathBuf)> {
        let path = crate::sys::temp_dir().join(format!("picacho-ics-{}", uuid::Uuid::new_v4()));
        let mut b = Backend::new(Arc::new(Store::open(&path)?));
        b.test_secret = Some(Secret {
            password: "secret".into(),
            ..Default::default()
        });
        Ok((b, path))
    }

    /// A CalDAV calendar at `home` on the server at `port`, with `events`.
    fn calendar_at(b: &Backend, port: u16, home: &str, events: &[Stored]) -> Result<()> {
        b.store.set_preference(
            "calendar_server",
            &serde_json::to_string(&caldav::Server {
                url: format!("http://127.0.0.1:{port}"),
                user: "ana".into(),
                ..Default::default()
            })?,
        )?;
        b.store.set_preference(
            "calendars",
            &serde_json::to_string(&[caldav::Calendar {
                href: home.to_owned(),
                name: "Home".into(),
                writable: true,
                ..Default::default()
            }])?,
        )?;
        b.store
            .set_preference("calendar_events", &serde_json::to_string(events)?)?;
        Ok(())
    }

    const FILE: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nMETHOD:PUBLISH\r\nBEGIN:VEVENT\r\nUID:weekly\r\nDTSTART:20270104T090000Z\r\nDTEND:20270104T100000Z\r\nRRULE:FREQ=WEEKLY;COUNT=4\r\nSUMMARY:Standup\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:weekly\r\nRECURRENCE-ID:20270111T090000Z\r\nDTSTART:20270111T110000Z\r\nDTEND:20270111T120000Z\r\nSUMMARY:Standup (moved)\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:lunch\r\nDTSTART:20270201T120000Z\r\nDTEND:20270201T130000Z\r\nSUMMARY:Lunch with Bo\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    /// A file's events go into the calendar chosen, a repeating one with its
    /// changed repeat in one resource, one already there replaced where it
    /// is; and the calendar written out reads back as the same events.
    #[test]
    fn calendar_files_are_imported_and_exported() -> Result<()> {
        let (b, path) = backend()?;
        let puts = Arc::new(std::sync::Mutex::new(Vec::<(String, String)>::new()));
        let seen = puts.clone();
        let (port, server) = crate::sync::dav::test_server(2, move |method, path, body| {
            if method == "PUT" {
                seen.lock()
                    .unwrap()
                    .push((path.to_owned(), body.to_owned()));
                ("201 Created", String::new())
            } else {
                ("404 Not Found", String::new())
            }
        });
        let home = format!("http://127.0.0.1:{port}/cal/");
        let lunch = Stored {
            event: Event {
                uid: "lunch".into(),
                summary: "Lunch".into(),
                start: 1_800_000_000,
                end: 1_800_003_600,
                utc: true,
                ..Default::default()
            },
            calendar: home.clone(),
            href: format!("{home}lunch.ics"),
            etag: "\"1\"".into(),
            ..Default::default()
        };
        calendar_at(&b, port, &home, std::slice::from_ref(&lunch))?;
        let file = path.with_extension("ics");
        crate::sys::fs::write(&file, FILE)?;

        let done = b.import_ics(std::slice::from_ref(&file), None)?;
        assert_eq!((done.added, done.replaced, done.failed), (1, 1, 0));
        server.join().unwrap();
        let puts = puts.lock().unwrap().clone();
        assert_eq!(puts.len(), 2, "{puts:?}");
        assert!(puts[0].0.starts_with("/cal/"), "{puts:?}");
        assert!(
            puts[0].1.contains("RECURRENCE-ID"),
            "with its changed repeat"
        );
        assert!(
            !puts[0].1.contains("METHOD:"),
            "a calendar object, not an invitation"
        );
        assert_eq!(puts[1].0, "/cal/lunch.ics", "replaced where it was");
        assert_eq!(
            b.stored_event("lunch").unwrap().event.summary,
            "Lunch with Bo"
        );
        let weekly = b.stored_event("weekly").unwrap();
        assert_eq!(weekly.calendar, home);
        assert_eq!(weekly.overrides.len(), 1);

        let out = path.with_extension("out.ics");
        assert_eq!(b.export_ics(Some(&home), &out)?, 2);
        let text = crate::sys::fs::read_to_string(&out)?;
        assert!(text.contains("X-WR-CALNAME:Home"));
        let back = ical::parse(&text);
        assert_eq!(back.events.len(), 3, "{text}");
        let groups = files::grouped(back.events);
        assert_eq!(groups.len(), 2);
        assert!(
            groups
                .iter()
                .any(|(e, o)| e.uid == "weekly" && o.len() == 1)
        );

        // A file without events says so.
        crate::sys::fs::write(&file, "BEGIN:VCALENDAR\r\nEND:VCALENDAR\r\n")?;
        assert!(b.import_ics(std::slice::from_ref(&file), None).is_err());
        let _ = crate::sys::fs::remove_file(&file);
        let _ = crate::sys::fs::remove_file(&out);
        let _ = crate::sys::fs::remove_dir_all(&path);
        Ok(())
    }

    /// Dragging an event moves it; dragging one repeat changes only it.
    #[test]
    fn events_and_single_repeats_are_moved() -> Result<()> {
        let (b, path) = backend()?;
        let bodies = Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let seen = bodies.clone();
        let (port, server) = crate::sync::dav::test_server(2, move |method, _, body| {
            if method == "PUT" {
                seen.lock().unwrap().push(body.to_owned());
                ("204 No Content", String::new())
            } else {
                ("404 Not Found", String::new())
            }
        });
        let home = format!("http://127.0.0.1:{port}/cal/");
        let event = |uid: &str, rule: &str| Stored {
            event: Event {
                uid: uid.into(),
                summary: uid.into(),
                start: 1_800_000_000,
                end: 1_800_003_600,
                utc: true,
                recurrence: rule.into(),
                ..Default::default()
            },
            calendar: home.clone(),
            href: format!("{home}{uid}.ics"),
            etag: "\"1\"".into(),
            ..Default::default()
        };
        calendar_at(
            &b,
            port,
            &home,
            &[event("once", ""), event("daily", "FREQ=DAILY;COUNT=5")],
        )?;
        let moved = b.move_event("once", None, 1_800_007_200, 1_800_010_800)?;
        assert_eq!(
            (moved.event.start, moved.event.end),
            (1_800_007_200, 1_800_010_800)
        );
        let second = 1_800_000_000 + 86_400;
        let daily = b.move_event("daily", Some(second), second + 1800, second + 5400)?;
        assert_eq!(daily.event.start, 1_800_000_000, "the series stays");
        assert_eq!(daily.overrides.len(), 1);
        assert_eq!(daily.overrides[0].recurrence_id, Some(second));
        assert_eq!(daily.overrides[0].start, second + 1800);
        assert_eq!(daily.overrides[0].summary, "daily");
        server.join().unwrap();
        assert!(bodies.lock().unwrap()[1].contains("RECURRENCE-ID"));
        let _ = crate::sys::fs::remove_dir_all(&path);
        Ok(())
    }
}
