//! What an event's editor does on a CalDAV server besides saving it.
//!
//! While an event is edited, it is locked on servers that lock (WebDAV
//! class 2, RFC 4918 §9.10): an exclusive write lock for `LOCK_SECONDS`,
//! refreshed while the editor stays open (`refresh_event_lock`) and
//! released when it closes (`end_event_edit`), so another person or app
//! can't change it meanwhile and have the save refused. Picacho's own
//! requests to it submit the lock (`sync::dav::locks`); a lock someone
//! else holds is said in the editor (`EditLock::Taken`). Saves stay
//! conditional on the ETag (or Schedule-Tag) as without a lock.
//!
//! On servers that bind (RFC 5842), an event can also be shown in more of
//! the same server's calendars (`bind_event`): the same resource in each,
//! so a change in one is the others'. Such an event is listed here once
//! per calendar it's in (each with its own address), saved through the
//! one in the calendar chosen, taken out of one calendar alone with
//! `unbind_event`, and deleted from all of them by `delete_event`.
use super::pim_sources::{self, Pim};
use super::*;
use crate::sync::caldav::{self, Stored};

/// How long an event being edited is locked for, refreshed at half that
/// while its editor is open; a lock left behind (Picacho quit) is gone
/// after it.
pub const LOCK_SECONDS: u32 = 300;
/// The most locks kept at once (one editor holds one).
const MOST_LOCKS: usize = 8;
/// The locks held, as last kept (JSON), so those left behind by a
/// Picacho that ended without releasing them are released at the next
/// launch (`release_leftover_event_locks`). This computer's alone: never
/// backed up, nor shared by settings sync.
const HELD_LOCKS: &str = "calendar_held_locks";
/// How long quitting waits for its locks to be released (computers: a
/// phone's app isn't quit, it's suspended).
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
const RELEASE_ON_QUIT: std::time::Duration = std::time::Duration::from_secs(3);

/// What locking an event being edited came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditLock {
    /// Locked here, for `seconds` unless refreshed.
    Held { seconds: u32 },
    /// Someone else is editing it: the server holds their lock.
    Taken,
    /// Its server doesn't lock, or it isn't on a CalDAV server.
    Unsupported,
}

/// What an event's editor can do on its server (`begin_event_edit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditSession {
    pub lock: EditLock,
    /// It can be shown in more of the server's calendars (`bind_event`).
    pub binds: bool,
}

impl EditSession {
    const NONE: EditSession = EditSession {
        lock: EditLock::Unsupported,
        binds: false,
    };
}

/// A lock held on an event being edited.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HeldLock {
    /// The calendar source it's in.
    source: String,
    href: String,
    token: String,
}

/// A calendar an event can also be shown in (`event_bind_choices`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindChoice {
    pub href: String,
    pub name: String,
    /// `#RRGGBB`, or empty.
    pub color: String,
    /// The event is in it already.
    pub bound: bool,
}

/// What other clients are told holds a lock: the account's name on the
/// server, which it knows already.
fn lock_owner(server: &caldav::Server) -> String {
    let user = server.user.trim();
    if user.is_empty() || user.len() > 256 {
        "Picacho".to_owned()
    } else {
        format!("Picacho ({user})")
    }
}

impl Backend {
    /// Opens event `uid` for editing on its server: locks it where the
    /// server locks, and says whether it binds. Nothing for events
    /// elsewhere (JMAP, Google, Exchange, feeds) or not saved yet.
    pub fn begin_event_edit(&self, uid: &str) -> Result<EditSession> {
        if uid.is_empty() {
            return Ok(EditSession::NONE);
        }
        if let Some(id) = self.route_event(uid) {
            return self.in_calendar_source(&id, || self.begin_event_edit(uid));
        }
        let Some(server) = self.calendar_server().filter(|s| s.dav() && !s.tasks_only) else {
            return Ok(EditSession::NONE);
        };
        let Some(stored) = self
            .stored_event(uid)
            .filter(|s| !s.href.is_empty() && dav_url(&s.href) && dav_url(&s.calendar))
        else {
            return Ok(EditSession::NONE);
        };
        let password = self.calendar_password()?;
        let support = caldav::edit_support(
            &server,
            &password,
            self.calendar_tls(&server)?,
            &stored.calendar,
        )?;
        if !support.locks {
            return Ok(EditSession {
                lock: EditLock::Unsupported,
                binds: support.binds,
            });
        }
        // Opened again while still held: kept on.
        match self.held_lock(uid) {
            Some(held) if held.href == stored.href => {
                if let Ok(lock) = self.refresh_event_lock(uid) {
                    return Ok(EditSession {
                        lock,
                        binds: support.binds,
                    });
                }
            }
            Some(_) => {
                let _ = self.end_event_edit(uid);
            }
            None => {}
        }
        let lock = match caldav::lock_event(
            &server,
            &password,
            self.calendar_tls(&server)?,
            &stored.href,
            &lock_owner(&server),
            LOCK_SECONDS,
        )? {
            caldav::Locking::Held(lock) => {
                self.keep_lock(
                    uid,
                    HeldLock {
                        source: pim_sources::current(Pim::Calendar).unwrap_or_default(),
                        href: stored.href.clone(),
                        token: lock.token,
                    },
                );
                EditLock::Held {
                    seconds: lock.seconds.unwrap_or(LOCK_SECONDS).min(LOCK_SECONDS),
                }
            }
            caldav::Locking::Taken => EditLock::Taken,
            caldav::Locking::Unsupported => EditLock::Unsupported,
        };
        Ok(EditSession {
            lock,
            binds: support.binds,
        })
    }

    /// Keeps the lock on event `uid` for `LOCK_SECONDS` more, while its
    /// editor is open. A lock the server no longer has is forgotten here
    /// (`Unsupported` after that); one that couldn't be refreshed now
    /// (the server unreachable) is kept, to try again.
    pub fn refresh_event_lock(&self, uid: &str) -> Result<EditLock> {
        let Some(held) = self.held_lock(uid) else {
            return Ok(EditLock::Unsupported);
        };
        let refreshed = self.in_calendar_source(&held.source, || {
            let server = self
                .calendar_server()
                .with_context(|| t!("manage-calendar-no-calendar-server-is-set-up"))?;
            caldav::refresh_event_lock(
                &server,
                &self.calendar_password()?,
                self.calendar_tls(&server)?,
                &held.href,
                &held.token,
                LOCK_SECONDS,
            )
        });
        match refreshed {
            Ok(seconds) => Ok(EditLock::Held {
                seconds: seconds.unwrap_or(LOCK_SECONDS).min(LOCK_SECONDS),
            }),
            Err(e) => {
                if caldav::lock_lost(&e) {
                    self.take_lock(uid, &held.token);
                }
                Err(e)
            }
        }
    }

    /// Closes event `uid`'s editor on its server: releases its lock, if
    /// one is held. Nothing to do otherwise.
    pub fn end_event_edit(&self, uid: &str) -> Result<()> {
        let Some(held) = self.held_lock(uid) else {
            return Ok(());
        };
        // No longer submitted from here on, whatever the server says.
        self.take_lock(uid, &held.token);
        self.in_calendar_source(&held.source, || {
            let Some(server) = self.calendar_server() else {
                return Ok(());
            };
            caldav::unlock_event(
                &server,
                &self.calendar_password()?,
                self.calendar_tls(&server)?,
                &held.href,
                &held.token,
            )
        })
    }

    /// Releases the lock on event `uid` before a change through another of
    /// its addresses than `keeping` (a move, another calendar's binding)
    /// or its deletion (`keeping` `None`): the lock is on the address it
    /// was taken at. Not worth failing the change over.
    pub(super) fn yield_event_lock(&self, uid: &str, keeping: Option<&str>) {
        if self
            .held_lock(uid)
            .is_some_and(|h| keeping != Some(h.href.as_str()))
        {
            let _ = self.end_event_edit(uid);
        }
    }

    /// Releases every lock held (Picacho quitting), waiting at most
    /// `RELEASE_ON_QUIT`: those not released by then end with the
    /// server's timeout, and at the next launch.
    #[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
    pub fn release_event_locks(self: &Arc<Self>) {
        let uids: Vec<String> = self.event_locks.lock().unwrap().keys().cloned().collect();
        if uids.is_empty() {
            return;
        }
        let (done, wait) = std::sync::mpsc::channel();
        let backend = self.clone();
        let spawned = std::thread::Builder::new()
            .name("picacho-unlock".into())
            .spawn(move || {
                for uid in uids {
                    let _ = backend.end_event_edit(&uid);
                }
                let _ = done.send(());
            });
        if spawned.is_ok() {
            let _ = wait.recv_timeout(RELEASE_ON_QUIT);
        }
    }

    /// Releases the locks a Picacho that ended without releasing them left
    /// on their servers (kept in `HELD_LOCKS`), those held now aside. One
    /// that can't be released now ends with the server's timeout.
    pub fn release_leftover_event_locks(&self) {
        let kept = self.kept_locks();
        if kept.is_empty() {
            return;
        }
        let held: Vec<HeldLock> = self.event_locks.lock().unwrap().values().cloned().collect();
        for left in kept.iter().filter(|k| !held.contains(k)) {
            let _ = self.in_calendar_source(&left.source, || {
                let Some(server) = self.calendar_server().filter(|s| s.dav()) else {
                    return Ok(());
                };
                caldav::unlock_event(
                    &server,
                    &self.calendar_password()?,
                    self.calendar_tls(&server)?,
                    &left.href,
                    &left.token,
                )
            });
        }
        self.write_kept_locks(&held);
    }

    /// The locks kept in `HELD_LOCKS`, those that couldn't be one left out.
    fn kept_locks(&self) -> Vec<HeldLock> {
        let mut kept: Vec<HeldLock> = self
            .store
            .preference(HELD_LOCKS)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        kept.retain(|k| crate::sync::dav::locks::is_token(&k.token) && dav_url(&k.href));
        kept.truncate(MOST_LOCKS);
        kept
    }

    fn write_kept_locks(&self, held: &[HeldLock]) {
        let text = serde_json::to_string(held).unwrap_or_default();
        if self.store.preference(HELD_LOCKS).unwrap_or_default() != text {
            let _ = self.store.set_preference(HELD_LOCKS, &text);
        }
    }

    fn held_lock(&self, uid: &str) -> Option<HeldLock> {
        self.event_locks.lock().unwrap().get(uid).cloned()
    }

    fn keep_lock(&self, uid: &str, held: HeldLock) {
        let mut locks = self.event_locks.lock().unwrap();
        if locks.len() >= MOST_LOCKS && !locks.contains_key(uid) {
            // Editors open one at a time: those left behind are let go of
            // here, and end with the server's timeout.
            for (_, old) in locks.drain() {
                if let Ok(at) = url::Url::parse(&old.href) {
                    crate::sync::dav::locks::forget(&at, &old.token);
                }
            }
        }
        locks.insert(uid.to_owned(), held);
        let held: Vec<HeldLock> = locks.values().cloned().collect();
        drop(locks);
        self.write_kept_locks(&held);
    }

    /// Forgets the lock `token` on `uid` here, and stops submitting it.
    fn take_lock(&self, uid: &str, token: &str) {
        let mut locks = self.event_locks.lock().unwrap();
        if let Some(held) = locks.get(uid).filter(|h| h.token == token) {
            if let Ok(at) = url::Url::parse(&held.href) {
                crate::sync::dav::locks::forget(&at, token);
            }
            locks.remove(uid);
            let held: Vec<HeldLock> = locks.values().cloned().collect();
            drop(locks);
            self.write_kept_locks(&held);
        }
    }

    /// The calendars event `uid` could also be shown in: its server's
    /// others that take events and can be written, each saying whether
    /// it's in it already. Empty where the event isn't on a CalDAV server.
    pub fn event_bind_choices(&self, uid: &str) -> Vec<BindChoice> {
        if uid.is_empty() {
            return Vec::new();
        }
        if let Some(id) = self.route_event(uid) {
            return self.in_calendar_source(&id, || self.event_bind_choices(uid));
        }
        if !self.calendar_server().is_some_and(|s| s.dav()) {
            return Vec::new();
        }
        let events = self.cached_events();
        let mut bindings = events.iter().filter(|s| s.event.uid == uid);
        let Some(first) = bindings.next() else {
            return Vec::new();
        };
        let Some(origin) = url::Url::parse(&first.href).ok().map(|u| u.origin()) else {
            return Vec::new();
        };
        let bound: HashSet<&str> = std::iter::once(first)
            .chain(bindings)
            .map(|s| s.calendar.as_str())
            .collect();
        self.calendars()
            .into_iter()
            .filter(|c| {
                c.href != first.calendar
                    && c.writable
                    && (c.components.is_empty() || c.components.iter().any(|k| k == "VEVENT"))
                    && url::Url::parse(&c.href).is_ok_and(|u| u.origin() == origin)
            })
            .map(|c| BindChoice {
                bound: bound.contains(c.href.as_str()),
                href: c.href,
                name: c.name,
                color: c.color,
            })
            .collect()
    }

    /// Shows event `uid` in `calendar` too (BIND), on the same CalDAV
    /// server: the same event, in both. Returns it as listed there.
    pub fn bind_event(&self, uid: &str, calendar: &str) -> Result<Stored> {
        if let Some(id) = self.route_event(uid) {
            return self.in_calendar_source(&id, || self.bind_event(uid, calendar));
        }
        let server = self
            .calendar_server()
            .filter(|s| s.dav())
            .with_context(|| t!("sync-caldav-this-calendar-server-cant-show-one-event"))?;
        let mut events = self.calendar_events();
        if let Some(there) = events
            .iter()
            .find(|s| s.event.uid == uid && s.calendar == calendar)
        {
            return Ok(there.clone());
        }
        let stored = events
            .iter()
            .find(|s| s.event.uid == uid && !s.href.is_empty())
            .cloned()
            .with_context(|| t!("manage-calendar-this-event-is-no-longer-in"))?;
        let target = self
            .calendars()
            .into_iter()
            .find(|c| c.href == calendar)
            .with_context(|| t!("manage-calendar-edits-that-calendar-is-no-longer-here"))?;
        ensure!(
            target.writable
                && (target.components.is_empty()
                    || target.components.iter().any(|k| k == "VEVENT")),
            t!("manage-calendar-edits-that-calendar-cant-take-events")
        );
        caldav::check_limits(&target.limits, &stored)?;
        let bound = caldav::bind_event(
            &server,
            &self.calendar_password()?,
            self.calendar_tls(&server)?,
            &stored,
            calendar,
        )?;
        events.push(bound.clone());
        self.save_events(events)?;
        Ok(bound)
    }

    /// Takes event `uid` out of `calendar` alone (UNBIND), where it is in
    /// another of the server's calendars too; its last one is left to
    /// deleting it.
    pub fn unbind_event(&self, uid: &str, calendar: &str) -> Result<()> {
        if let Some(id) = self.route_event(uid) {
            return self.in_calendar_source(&id, || self.unbind_event(uid, calendar));
        }
        let server = self
            .calendar_server()
            .filter(|s| s.dav())
            .with_context(|| t!("sync-caldav-this-calendar-server-cant-show-one-event"))?;
        let mut events = self.calendar_events();
        let Some(there) = events
            .iter()
            .find(|s| s.event.uid == uid && s.calendar == calendar)
            .cloned()
        else {
            return Ok(());
        };
        // Only a binding of a resource bound elsewhere too: UNBIND of a
        // separate copy (its resource's last binding) would delete it.
        let others: Vec<Stored> = events
            .iter()
            .filter(|s| s.event.uid == uid && !s.href.is_empty() && s.href != there.href)
            .cloned()
            .collect();
        let password = self.calendar_password()?;
        ensure!(
            caldav::bindings_of(
                &server,
                &password,
                self.calendar_tls(&server)?,
                &there,
                &others
            )
            .contains(&true),
            t!("manage-calendar-edits-this-is-the-only-calendar")
        );
        // The lock was taken at that address: it goes with it.
        if self.held_lock(uid).is_some_and(|h| h.href == there.href) {
            let _ = self.end_event_edit(uid);
        }
        caldav::unbind_event(&server, &password, self.calendar_tls(&server)?, &there)?;
        events.retain(|s| !(s.event.uid == uid && s.calendar == calendar));
        self.save_events(events)
    }
}

/// Whether `href` is a CalDAV server's address (rather than a JMAP or
/// other API's id).
fn dav_url(href: &str) -> bool {
    url::Url::parse(href).is_ok_and(|u| matches!(u.scheme(), "https" | "http"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::caldav::Calendar;
    use crate::sync::ical::Event;

    /// A backend with a CalDAV server at `base`, its calendars Home and
    /// Work, and event "a" in Home.
    fn backend(base: &str) -> Result<(Backend, std::path::PathBuf)> {
        let path = std::env::temp_dir().join(format!("picacho-edits-{}", uuid::Uuid::new_v4()));
        let mut b = Backend::new(Arc::new(Store::open(&path)?));
        b.test_secret = Some(Secret {
            password: "secret".into(),
            ..Default::default()
        });
        b.store.set_preference(
            "calendar_server",
            &serde_json::to_string(&caldav::Server {
                url: base.to_owned(),
                user: "ana".into(),
                ..Default::default()
            })?,
        )?;
        let calendar = |name: &str| Calendar {
            href: format!("{base}/{}/", name.to_lowercase()),
            name: name.into(),
            writable: true,
            ..Default::default()
        };
        b.store.set_preference(
            "calendars",
            &serde_json::to_string(&[calendar("Home"), calendar("Work")])?,
        )?;
        b.save_events(vec![Stored {
            event: Event {
                uid: "a".into(),
                summary: "Lunch".into(),
                start: 1_800_000_000,
                end: 1_800_003_600,
                utc: true,
                ..Default::default()
            },
            calendar: format!("{base}/home/"),
            href: format!("{base}/home/a.ics"),
            etag: "\"1\"".into(),
            ..Default::default()
        }])?;
        Ok((b, path))
    }

    fn lock_answer(token: &str, seconds: u32) -> String {
        format!(
            "<d:prop xmlns:d=\"DAV:\"><d:lockdiscovery><d:activelock><d:locktype><d:write/></d:locktype><d:lockscope><d:exclusive/></d:lockscope><d:timeout>Second-{seconds}</d:timeout><d:locktoken><d:href>{token}</d:href></d:locktoken></d:activelock></d:lockdiscovery></d:prop>"
        )
    }

    /// RFC 4918 §9.10: an event opened in the editor is locked, the lock
    /// submitted with its save and refreshed; one the server lost is no
    /// longer submitted, and someone else's is said.
    #[test]
    fn an_event_being_edited_is_locked_on_its_server() -> Result<()> {
        let puts = std::sync::atomic::AtomicUsize::new(0);
        let (port, server) = crate::sync::dav::test_server(8, move |method, path, body| {
            let lower = body.to_ascii_lowercase();
            match (method, path) {
                ("OPTIONS", "/home/") => ("200 OK", "DAV: 1, 2, 3, bind, calendar-access".into()),
                ("LOCK", "/home/a.ics") if lower.contains("if: (<urn:uuid:t1>)") => {
                    assert!(lower.contains("timeout: second-300"), "{body}");
                    ("200 OK", lock_answer("urn:uuid:t1", 300))
                }
                ("LOCK", "/home/a.ics") => {
                    assert!(body.contains("<d:owner>Picacho (ana)</d:owner>"), "{body}");
                    assert!(body.contains("<d:exclusive/>"), "{body}");
                    ("200 OK", lock_answer("urn:uuid:t1", 120))
                }
                ("PUT", "/home/a.ics") => {
                    let n = puts.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let submitted = lower.contains("if: <http://127.0.0.1:")
                        && lower.contains("/home/a.ics> (<urn:uuid:t1>)");
                    match n {
                        0 => {
                            assert!(submitted, "the lock goes with the save: {body}");
                            ("204 No Content", String::new())
                        }
                        // The server lost the lock: its token fails the save…
                        1 => {
                            assert!(submitted, "{body}");
                            ("412 Precondition Failed", String::new())
                        }
                        // …which goes again without it.
                        _ => {
                            assert!(!submitted, "{body}");
                            ("204 No Content", String::new())
                        }
                    }
                }
                ("UNLOCK", "/home/a.ics") => {
                    assert!(lower.contains("lock-token: <urn:uuid:t1>"), "{body}");
                    ("409 Conflict", String::new())
                }
                ("LOCK", "/home/b.ics") => ("423 Locked", String::new()),
                _ => ("404 Not Found", String::new()),
            }
        });
        let base = format!("http://127.0.0.1:{port}");
        let (b, path) = backend(&base)?;
        let opened = b.begin_event_edit("a")?;
        assert_eq!(
            opened,
            EditSession {
                lock: EditLock::Held { seconds: 120 },
                binds: true
            }
        );
        let event = b.stored_event("a").unwrap().event;
        b.save_event(event.clone(), None)?;
        assert_eq!(b.refresh_event_lock("a")?, EditLock::Held { seconds: 300 });
        b.save_event(event, None)?;
        let href = url::Url::parse(&format!("{base}/home/a.ics"))?;
        assert!(
            crate::sync::dav::locks::held(&href).is_none(),
            "a lost lock is no longer submitted"
        );
        // Released (the server had let it go already).
        b.end_event_edit("a")?;
        assert!(b.held_lock("a").is_none());
        b.end_event_edit("a")?;
        // Someone else's lock.
        let mut events = b.calendar_events();
        let mut other = events[0].clone();
        other.event.uid = "b".into();
        other.href = format!("{base}/home/b.ics");
        events.push(other);
        b.save_events(events)?;
        assert_eq!(b.begin_event_edit("b")?.lock, EditLock::Taken);
        // Nothing to lock for an event not on the server yet.
        assert_eq!(b.begin_event_edit("")?, EditSession::NONE);
        let seen: Vec<String> = server
            .join()
            .unwrap()
            .iter()
            .map(|(m, p, _)| format!("{m} {p}"))
            .collect();
        assert_eq!(
            seen,
            [
                "OPTIONS /home/",
                "LOCK /home/a.ics",
                "PUT /home/a.ics",
                "LOCK /home/a.ics",
                "PUT /home/a.ics",
                "PUT /home/a.ics",
                "UNLOCK /home/a.ics",
                "LOCK /home/b.ics",
            ]
        );
        drop(b);
        std::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// RFC 5842: an event shown in a second calendar is the same resource
    /// there, listed (and shown) once per calendar, taken out of one alone,
    /// and deleted from both.
    #[test]
    fn an_event_is_shown_in_a_second_calendar_and_taken_out_of_it() -> Result<()> {
        let found = |path: &str, rid: &str| {
            format!(
                "<d:multistatus xmlns:d=\"DAV:\"><d:response><d:href>{path}</d:href><d:propstat><d:prop><d:getetag>\"1\"</d:getetag><d:resource-id><d:href>{rid}</d:href></d:resource-id></d:prop><d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"
            )
        };
        let (port, server) = crate::sync::dav::test_server(15, move |method, path, body| {
            match (method, path) {
                ("OPTIONS", _) => ("200 OK", "DAV: 1, 2, 3, bind, calendar-access".into()),
                ("PROPFIND", "/home/a.ics") | ("PROPFIND", "/work/a.ics") => {
                    ("207 Multi-Status", found(path, "urn:uuid:res-a"))
                }
                // A copy of its own in each, by the same UID.
                ("PROPFIND", "/home/c.ics") => ("207 Multi-Status", found(path, "urn:uuid:res-c1")),
                ("PROPFIND", "/work/c.ics") => ("207 Multi-Status", found(path, "urn:uuid:res-c2")),
                ("DELETE", "/home/c.ics") => ("204 No Content", String::new()),
                ("BIND", "/work/") => {
                    assert!(body.contains("<d:segment>a.ics</d:segment>"), "{body}");
                    assert!(body.contains("/home/a.ics</d:href>"), "{body}");
                    ("201 Created", String::new())
                }
                ("UNBIND", "/work/") => {
                    assert!(body.contains("<d:segment>a.ics</d:segment>"), "{body}");
                    ("200 OK", String::new())
                }
                ("DELETE", "/home/a.ics") | ("DELETE", "/work/a.ics") => {
                    ("204 No Content", String::new())
                }
                _ => ("404 Not Found", String::new()),
            }
        });
        let base = format!("http://127.0.0.1:{port}");
        let (b, path) = backend(&base)?;
        let work = format!("{base}/work/");
        let choices = b.event_bind_choices("a");
        assert_eq!(
            choices
                .iter()
                .map(|c| (c.name.as_str(), c.bound))
                .collect::<Vec<_>>(),
            [("Work", false)]
        );
        let bound = b.bind_event("a", &work)?;
        assert_eq!(bound.href, format!("{work}a.ics"));
        assert_eq!(bound.etag, "\"1\"");
        assert!(b.event_bind_choices("a")[0].bound);
        assert_eq!(b.calendar_events().len(), 2);
        // Shown once, though in both calendars.
        assert_eq!(b.agenda(1_799_990_000, 1_800_010_000).len(), 1);
        // Already there: nothing asked.
        b.bind_event("a", &work)?;
        // Another server's calendar can't hold it.
        assert!(b.bind_event("a", "https://elsewhere.example/cal/").is_err());
        b.unbind_event("a", &work)?;
        assert_eq!(b.calendar_events().len(), 1);
        assert!(
            b.unbind_event("a", &format!("{base}/home/")).is_err(),
            "its last calendar is left to deleting it"
        );
        b.bind_event("a", &work)?;
        b.delete_event("a")?;
        assert!(b.calendar_events().is_empty());
        // Separate copies: deleting one leaves the other, and neither is
        // taken out of its calendar as a binding.
        let copy = |calendar: &str| Stored {
            event: Event {
                uid: "c".into(),
                summary: "Copy".into(),
                start: 1_800_000_000,
                end: 1_800_003_600,
                ..Default::default()
            },
            calendar: format!("{base}/{calendar}/"),
            href: format!("{base}/{calendar}/c.ics"),
            etag: format!("\"{calendar}\""),
            ..Default::default()
        };
        b.save_events(vec![copy("home"), copy("work")])?;
        b.delete_event("c")?;
        let left: Vec<String> = b.calendar_events().into_iter().map(|s| s.href).collect();
        assert_eq!(left, [format!("{base}/work/c.ics")]);
        let seen: Vec<String> = server
            .join()
            .unwrap()
            .iter()
            .map(|(m, p, _)| format!("{m} {p}"))
            .collect();
        assert_eq!(
            seen,
            [
                "BIND /work/",
                "PROPFIND /work/a.ics",
                // Taken out of Work: a binding, by resource-id.
                "OPTIONS /work/a.ics",
                "PROPFIND /work/a.ics",
                "PROPFIND /home/a.ics",
                "UNBIND /work/",
                "BIND /work/",
                "PROPFIND /work/a.ics",
                // Deleted: both bindings.
                "PROPFIND /home/a.ics",
                "PROPFIND /work/a.ics",
                "DELETE /home/a.ics",
                "DELETE /work/a.ics",
                "PROPFIND /home/c.ics",
                "PROPFIND /work/c.ics",
                "DELETE /home/c.ics",
            ]
        );
        drop(b);
        std::fs::remove_dir_all(path)?;
        Ok(())
    }

    /// Locks are released when Picacho quits, and those a Picacho that
    /// ended without releasing them left are released at the next launch.
    #[test]
    fn locks_left_behind_are_released() -> Result<()> {
        let (port, server) = crate::sync::dav::test_server(4, |method, path, body| {
            let lower = body.to_ascii_lowercase();
            match (method, path) {
                ("UNLOCK", "/home/a.ics") if lower.contains("lock-token: <urn:uuid:old>") => {
                    ("204 No Content", String::new())
                }
                ("OPTIONS", "/home/") => ("200 OK", "DAV: 1, 2, calendar-access".into()),
                ("LOCK", "/home/a.ics") => ("200 OK", lock_answer("urn:uuid:new", 300)),
                ("UNLOCK", "/home/a.ics") if lower.contains("lock-token: <urn:uuid:new>") => {
                    ("204 No Content", String::new())
                }
                _ => ("404 Not Found", String::new()),
            }
        });
        let base = format!("http://127.0.0.1:{port}");
        let (b, path) = backend(&base)?;
        let left = HeldLock {
            source: String::new(),
            href: format!("{base}/home/a.ics"),
            token: "urn:uuid:old".into(),
        };
        // A token unsafe in a header, kept by mistake, is never sent.
        let unsafe_token = HeldLock {
            token: "urn:a>b".into(),
            ..left.clone()
        };
        b.store
            .set_preference(HELD_LOCKS, &serde_json::to_string(&[left, unsafe_token])?)?;
        b.release_leftover_event_locks();
        assert!(b.kept_locks().is_empty());
        assert_eq!(
            b.begin_event_edit("a")?.lock,
            EditLock::Held { seconds: 300 }
        );
        assert_eq!(b.kept_locks().len(), 1, "kept in case Picacho ends");
        let b = Arc::new(b);
        b.release_event_locks();
        assert!(b.kept_locks().is_empty());
        assert!(b.held_lock("a").is_none());
        let seen: Vec<String> = server
            .join()
            .unwrap()
            .iter()
            .map(|(m, p, _)| format!("{m} {p}"))
            .collect();
        assert_eq!(
            seen,
            [
                "UNLOCK /home/a.ics",
                "OPTIONS /home/",
                "LOCK /home/a.ics",
                "UNLOCK /home/a.ics"
            ]
        );
        drop(b);
        std::fs::remove_dir_all(path)?;
        Ok(())
    }

    #[test]
    fn the_lock_owner_names_the_account() {
        let named = caldav::Server {
            user: "ana@example.org".into(),
            ..Default::default()
        };
        assert_eq!(lock_owner(&named), "Picacho (ana@example.org)");
        assert_eq!(lock_owner(&caldav::Server::default()), "Picacho");
    }
}
