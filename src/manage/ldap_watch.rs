//! Hearing of a directory's changes as they're made (`ldap::listen`, RFC
//! 4533 `refreshAndPersist`): on a desktop, each directory whose people are
//! kept has a connection of its own that stays open, as each inbox does
//! (`watch`). Whoever checks mail starts these too (the window, or the
//! background monitor) and `stop_all_watching` ends them.
//!
//! A change is applied to the people as they are kept at that moment, under
//! the lock a read holds, and saved as a read is: the people, then the
//! cookie. Where someone else has read the directory since, or someone kept
//! was deleted here, it starts over from what's kept now.
//!
//! Where a server won't, or has too many people, the directory is read now
//! and then as before (`ldap_sync`). On a phone always: a connection held
//! open keeps its radio awake.
use super::*;
use crate::manage::backend::watch::pause;
use crate::sync::ldap;
use crate::sync::wire::Interrupter;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use web_time::Instant;

/// Waits after a failure, doubling up to the longest, each give or take a
/// quarter: a server that restarts isn't asked by everyone at once.
#[cfg(not(test))]
const FIRST_RETRY: Duration = Duration::from_secs(30);
#[cfg(test)]
const FIRST_RETRY: Duration = Duration::from_millis(50);
const LONGEST_RETRY: Duration = Duration::from_secs(15 * 60);
/// Listening this long counts as having worked: the waits start afresh.
/// A server that ends each search after a minute is asked ever less often.
#[cfg(not(test))]
const STEADY: Duration = Duration::from_secs(5 * 60);
#[cfg(test)]
const STEADY: Duration = Duration::from_millis(200);
/// How often in a row a connection may break as soon as the server is asked
/// to listen before it's taken to be unable to.
const MOST_BROKEN_OFF: u32 = 5;
/// How often news of the server's progress alone is saved: a busy directory
/// has some with every change to anything in it, and losing it costs only
/// hearing the same again.
const PROGRESS_KEPT: Duration = Duration::from_secs(60);

/// The directories listened to, by contacts source.
pub(in crate::manage) type Watches = Mutex<HashMap<String, Watch>>;

/// Called when a directory's people have changed.
type Changed = Arc<dyn Fn() + Send + Sync>;

/// Why a directory isn't listened to any more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ended {
    Stopped,
    /// What's kept isn't what was listened from: start over.
    Behind,
    /// The connection broke as the server was asked to listen.
    BrokenOff,
    /// It isn't offered, or there are too many people.
    Unsuited,
    /// The sign-in was refused. Not tried again by itself: that can lock
    /// the person out of their account.
    Refused,
}

/// A directory listened to, or given up on.
pub(in crate::manage) struct Watch {
    hold: Arc<Hold>,
    /// The source's settings it was started with (`settings_of`).
    of: String,
    thread: crate::sys::thread::Thread,
}

/// What a listening thread shares with whoever stops it.
#[derive(Default)]
struct Hold {
    stop: AtomicBool,
    connection: Mutex<Option<Interrupter>>,
    ended: Mutex<Option<Ended>>,
}

impl Hold {
    fn stopped(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }
    /// Keeps what ends the connection now open; false once stopped.
    fn keep(&self, connection: Interrupter) -> bool {
        *self.connection.lock().unwrap_or_else(|e| e.into_inner()) = Some(connection);
        !self.stopped()
    }
    fn let_go(&self) {
        *self.connection.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
    fn ended(&self) -> Option<Ended> {
        *self.ended.lock().unwrap_or_else(|e| e.into_inner())
    }
}

impl Watch {
    fn stop(&self) {
        self.hold.stop.store(true, Ordering::Release);
        self.thread.unpark();
        let connection = self
            .hold
            .connection
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        if let Some(connection) = &*connection {
            connection.stop();
        }
    }
}

/// `server`'s settings that decide what is listened to and how; `None` for
/// one that isn't. What it says of itself, and whether it's asked while
/// typing, don't matter.
fn settings_of(server: &carddav::Server) -> Option<String> {
    let mut server = server.clone();
    let dir = server.ldap.as_mut().filter(|dir| dir.offline > 0)?;
    dir.identity = None;
    dir.changes_passwords = false;
    dir.live = true;
    serde_json::to_string(&server).ok()
}

impl Backend {
    /// Listens to every directory whose people are kept, calling `changed`
    /// when they have changed, and stops listening to those disconnected or
    /// set up differently since. Called again and again; returns at once.
    pub fn watch_directories(self: &Arc<Self>, changed: impl Fn() + Send + Sync + 'static) {
        if cfg!(any(target_os = "android", target_os = "ios")) {
            return;
        }
        let wanted: HashMap<String, String> = self
            .contacts_source_ids()
            .into_iter()
            .filter_map(|id| {
                let server = self.in_contacts_source(&id, || self.contacts_server())?;
                Some((id, settings_of(&server)?))
            })
            .collect();
        let changed: Changed = Arc::new(changed);
        let mut watches = self.directory_watches();
        watches.retain(|id, watch| {
            let keep = wanted.get(id) == Some(&watch.of);
            if !keep {
                watch.stop();
            }
            keep
        });
        for (id, of) in wanted {
            if !watches.contains_key(&id)
                && let Some(watch) = self.spawn_directory_watch(&id, of, changed.clone())
            {
                watches.insert(id, watch);
            }
        }
    }

    fn directory_watches(&self) -> std::sync::MutexGuard<'_, HashMap<String, Watch>> {
        self.directory_watches
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// Stops listening to every directory, until `watch_directories`.
    pub fn stop_directory_watches(&self) {
        for (_, watch) in self.directory_watches().drain() {
            watch.stop();
        }
    }

    /// Stops listening to the directory of the contacts source worked in.
    pub(super) fn stop_directory_watch(&self) {
        let id = pim_sources::current(Pim::Contacts).unwrap_or_default();
        if let Some(watch) = self.directory_watches().remove(&id) {
            watch.stop();
        }
    }

    /// The directory of the contacts source worked in was read: listening
    /// to it, if given up, is worth another try where the sign-in was
    /// refused before, or it `synchronizes`.
    pub(super) fn directory_answered(&self, synchronizes: bool) {
        let id = pim_sources::current(Pim::Contacts).unwrap_or_default();
        let mut watches = self.directory_watches();
        let again = watches.get(&id).is_some_and(|w| match w.hold.ended() {
            Some(Ended::Refused) => true,
            Some(_) => synchronizes,
            None => false,
        });
        if again {
            watches.remove(&id);
        }
    }

    fn spawn_directory_watch(
        self: &Arc<Self>,
        id: &str,
        of: String,
        changed: Changed,
    ) -> Option<Watch> {
        let hold = Arc::new(Hold::default());
        let backend = self.clone();
        let (held, settings, source) = (hold.clone(), of.clone(), id.to_owned());
        let spawned = crate::sys::thread::Builder::new()
            .name(format!("ldap-watch-{id}"))
            .spawn(move || {
                let ended = backend.in_contacts_source(&source, || {
                    backend.keep_listening(&held, &settings, &*changed)
                });
                *held.ended.lock().unwrap_or_else(|e| e.into_inner()) = Some(ended);
            });
        // Without a thread, the directory is read now and then.
        spawned.ok().map(|handle| Watch {
            hold,
            of,
            thread: handle.thread().clone(),
        })
    }

    /// Listens to the directory of the contacts source worked in, again
    /// after each failure, until stopped or it's no use.
    fn keep_listening(&self, hold: &Hold, of: &str, changed: &(dyn Fn() + Send + Sync)) -> Ended {
        let mut retry = FIRST_RETRY;
        let mut broken_off = 0;
        let mut ever = false;
        loop {
            // When it was brought up to date and began to wait for changes.
            let mut since = None;
            // A misbehaving server must not take the app down with it.
            let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.listen_to_directory(hold, of, changed, &mut since)
            }))
            .unwrap_or(Ok(Ended::Unsuited));
            hold.let_go();
            if hold.stopped() {
                return Ended::Stopped;
            }
            ever |= since.is_some();
            match outcome {
                Ok(Ended::Behind) => {}
                Ok(Ended::Unsuited) => {
                    // It was the way changes came: read as ever from here.
                    if ever && let Some((server, dir)) = self.directory_listened_to(of) {
                        let _ = self.ldap_sync(&server, &dir);
                        changed();
                    }
                    return Ended::Unsuited;
                }
                Ok(Ended::BrokenOff) => {
                    broken_off += 1;
                    if broken_off == MOST_BROKEN_OFF {
                        return Ended::Unsuited;
                    }
                }
                Ok(ended) => return ended,
                Err(e) if e.is::<ldap::SignInRefused>() => return Ended::Refused,
                Err(_) => {}
            }
            if since.is_some() {
                broken_off = 0;
            }
            if since.is_some_and(|since: Instant| since.elapsed() >= STEADY) {
                retry = FIRST_RETRY;
            }
            let around = 0.75 + rand::random::<f64>() / 2.0;
            if pause(&hold.stop, retry.mul_f64(around)) {
                return Ended::Stopped;
            }
            retry = (retry * 2).min(LONGEST_RETRY);
        }
    }

    /// The directory of the contacts source worked in, while its settings
    /// are still `of`.
    fn directory_listened_to(&self, of: &str) -> Option<(carddav::Server, ldap::Directory)> {
        let server = self
            .contacts_server()
            .filter(|server| settings_of(server).as_deref() == Some(of))?;
        let dir = server.ldap.clone()?;
        Some((server, dir))
    }

    /// One connection's life: brings the people up to date, then applies
    /// changes as they come. `since` is when it began to wait for them.
    fn listen_to_directory(
        &self,
        hold: &Hold,
        of: &str,
        changed: &(dyn Fn() + Send + Sync),
        since: &mut Option<Instant>,
    ) -> Result<Ended> {
        let lock = self.directory_lock();
        let reading = lock.lock().unwrap_or_else(|e| e.into_inner());
        let Some((server, dir)) = self.directory_listened_to(of).filter(|_| !hold.stopped()) else {
            return Ok(Ended::Stopped);
        };
        let same =
            |now: &carddav::Server| !hold.stopped() && settings_of(now).as_deref() == Some(of);
        let known = self.directory_cards();
        let listened = self.with_ldap_login(&server, &dir, |login, tls| {
            let keep = |connection| hold.keep(connection);
            let state = self.directory_state();
            ldap::listen(&server.url, &dir, login, tls, &known, &state, &keep)
        })?;
        let (mut listening, read) = match listened {
            ldap::Listened::Listening(listening, read) => (listening, read),
            ldap::Listened::Unsuited => return Ok(Ended::Unsuited),
            ldap::Listened::BrokenOff => return Ok(Ended::BrokenOff),
        };
        // Said goodbye to however it ends: stopped while a change is being
        // kept, too.
        let ended = (|| {
            let news = read.cards != known;
            let mut state = read.state.clone();
            self.keep_directory_read(read, same)?;
            drop((known, reading));
            *since = Some(Instant::now());
            if news {
                changed();
            }
            let mut progress = Instant::now();
            loop {
                let changes = match listening.next(|| hold.stopped()) {
                    Ok(changes) => changes,
                    Err(e) => {
                        if let Some(required) = e.downcast_ref::<ldap::RefreshRequired>() {
                            let _one = lock.lock().unwrap_or_else(|e| e.into_inner());
                            if self.directory_listened_to(of).is_some()
                                && self.directory_state() == state
                            {
                                self.keep_directory_state(&required.state(state))?;
                            }
                        }
                        return Err(e);
                    }
                };
                if changes.only_progress() && progress.elapsed() < PROGRESS_KEPT {
                    continue;
                }
                let _one = lock.lock().unwrap_or_else(|e| e.into_inner());
                if self.directory_listened_to(of).is_none() {
                    return Ok(Ended::Stopped);
                }
                let known = self.directory_cards();
                let read = if self.directory_state() == state {
                    listening.apply(&changes, &known, &state)?
                } else {
                    None
                };
                let Some(read) = read else {
                    return Ok(Ended::Behind);
                };
                progress = Instant::now();
                state = read.state.clone();
                if read.cards == known {
                    self.keep_directory_state(&state)?;
                } else {
                    self.keep_directory_read(read, same)?;
                    drop(known);
                    changed();
                }
            }
        })();
        listening.close();
        ended
    }
}

#[cfg(test)]
#[path = "ldap_watch_tests.rs"]
mod tests;
