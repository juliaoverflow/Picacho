//! Instant notifications on Linux and the BSDs: JMAP accounts' changes
//! pushed (RFC 8620 §7.2) through the desktop's UnifiedPush distributor,
//! over the session bus (UnifiedPush's D-Bus specification). KDE Plasma
//! runs one (`kunifiedpush-distributor`, configured in System Settings →
//! Push Notifications); others may be installed. The distributor keeps one
//! connection to its push service for every app, and hands each push to
//! the app it's for, starting the app first if it doesn't run.
//!
//! This module is JMAP push's distributor on these systems
//! (`jmap_push::Distributor`). Picacho serves the connector interfaces
//! (`org.unifiedpush.Connector1` and `2`) at `CONNECTOR_PATH` on a name of
//! its own per data directory (`bus_name`), and registers each JMAP account
//! with the distributor by a random token (version 2 of the distributor's
//! interface also takes the server's VAPID key, RFC 9749). The endpoint it
//! gives comes back to the connector (`NewEndpoint`), and the account's
//! server is subscribed to it with this installation's Web Push keys; its
//! pushes come back as `Message`, encrypted to those keys (RFC 8291).
//!
//! While Picacho runs (its window, or its background process), an account
//! whose server verified the subscription keeps no event source open: its
//! watcher waits for the distributor's pushes (`jmap_push::Listening`).
//! While it doesn't, and running in the background is on (Settings →
//! General), the session bus starts the background process for a push
//! (D-Bus activation, `display::push_activation`), which checks the
//! account and announces its new mail; quitting Picacho takes that back.
//!
//! Only the distributor Picacho registered with is listened to: a call
//! from anyone else on the bus is ignored (`Shared::called_by_distributor`), as
//! is one naming a token Picacho didn't give, and a push that doesn't
//! decrypt with this installation's keys.
//!
//! The D-Bus calls are answered at once; the work they bring (decrypting,
//! subscribing, checking) waits in a bounded queue for a thread of its own,
//! so the bus's thread is never held up by the network.
use crate::manage::backend::Backend;
use crate::manage::backend::jmap_push::{self, Distributor};
use crate::manage::model::Provider;
use crate::manage::store::Store;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, Weak, mpsc};
use std::time::Duration;
use web_time::Instant;
use zbus::zvariant::{OwnedValue, Value};

/// Settings → General: instant notifications ("false" turns them off), as
/// on iOS (`apns_push`).
pub const PREFERENCE: &str = "instant_notifications";
/// The distributor last registered with (its bus name), kept as
/// UnifiedPush asks: an app stays with the distributor it chose.
const DISTRIBUTOR_PREFERENCE: &str = "unified_push_distributor";
/// "true" once Picacho was quit (rather than left running in the
/// background): a push doesn't start it again until it runs
/// (`starts_for_push`). A Flatpak's activation can't be taken back, so
/// this is what says no there.
const QUIT_PREFERENCE: &str = "unified_push_quit";
/// Picacho's name on the bus for its default data directory; others add
/// a digest of theirs (`bus_name`). One of the app ID's, which a Flatpak
/// may own.
pub const BUS_NAME: &str = "tech.pinal.picacho.UnifiedPush";
/// Where the connector's interfaces are served (the specification's).
const CONNECTOR_PATH: &str = "/org/unifiedpush/Connector";
/// Where distributors serve theirs.
const DISTRIBUTOR_PATH: &str = "/org/unifiedpush/Distributor";
/// Every distributor's bus name starts so.
const DISTRIBUTOR_PREFIX: &str = "org.unifiedpush.Distributor.";
const DISTRIBUTOR_1: &str = "org.unifiedpush.Distributor1";
const DISTRIBUTOR_2: &str = "org.unifiedpush.Distributor2";
/// What a distributor answers a registration it took.
const SUCCEEDED: &str = "REGISTRATION_SUCCEEDED";
/// The longest endpoint taken (URLs past this are no push service's).
const MOST_ENDPOINT: usize = 2048;
/// The longest token read: Picacho's are UUIDs.
const MOST_TOKEN: usize = 64;
/// How many calls may wait for the worker; past that they're dropped
/// (the distributor sends again, and registrations are made again).
const QUEUE: usize = 128;
/// How many of those may come from someone not yet known to be the
/// distributor (checked by the worker, which asks the bus): anyone on the
/// bus can call, and mustn't crowd the distributor's pushes out.
const MOST_UNVETTED: usize = 4;
/// How often every account is registered again: subscriptions are
/// extended before they expire, and the distributor kept in step.
const AGAIN: Duration = Duration::from_secs(6 * 3600);
/// How long a call to the bus may take.
const CALL_TIMEOUT: Duration = Duration::from_secs(10);
/// How long whether the distributor runs is believed before asking again.
const PRESENCE_AGAIN: Duration = Duration::from_secs(60);

/// Whether instant notifications are on (Settings → General).
pub fn enabled(store: &Store) -> bool {
    store.preference(PREFERENCE).as_deref() != Some("false")
}

/// What Settings says about instant notifications.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    /// Not looked yet.
    Starting,
    /// There's no session bus to reach a distributor on.
    NoSessionBus,
    /// No distributor is on the session bus, or can be started there.
    NoDistributor,
    /// Registered with this distributor (its name, past the prefix).
    Distributor(String),
}

static STATUS: Mutex<Status> = Mutex::new(Status::Starting);

/// Instant notifications' state, for Settings.
pub fn status() -> Status {
    STATUS.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

fn set_status(status: Status) {
    *STATUS.lock().unwrap_or_else(|e| e.into_inner()) = status;
}

/// Picacho quits for good (not to run in the background): a push no longer
/// starts it until it runs again. Written soon, before the store's
/// last flush.
pub fn quitting(store: &Store) {
    store.set_preference_soon(QUIT_PREFERENCE, "true");
}

/// Whether a push may start the background process for `store` (the
/// session bus starting it, `resident::PUSHED_FLAG`): instant
/// notifications and running in the background are on, and Picacho
/// wasn't quit since it last ran.
pub fn starts_for_push(store: &Store) -> bool {
    enabled(store)
        && super::background::enabled(store)
        && store.preference(QUIT_PREFERENCE).as_deref() != Some("true")
}

/// Picacho's bus name for the data directory `dir`: `BUS_NAME` for the
/// default one (which a Flatpak's exported service starts), else
/// `BUS_NAME.P` and 16 hexadecimal digits of the directory's digest, so
/// two profiles running at once each get their own pushes.
pub fn bus_name(dir: &Path) -> String {
    let canonical = |p: &Path| crate::sys::fs::canonicalize(p).unwrap_or_else(|_| p.to_owned());
    let this = canonical(dir);
    if super::paths::data_dir().is_some_and(|d| canonical(&d) == this) {
        return BUS_NAME.to_owned();
    }
    named_for(&this)
}

fn named_for(dir: &Path) -> String {
    use sha2::Digest as _;
    let digest = sha2::Sha256::digest(dir.as_os_str().as_encoded_bytes());
    let hex: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("{BUS_NAME}.P{hex}")
}

/// Starts or stops the session bus starting Picacho's background process
/// for the data directory (`dir`, `bus_name`, `on`). The window's code
/// (`display::push_activation`), handed in so this module needs none.
pub type Activation = fn(&Path, &str, bool);

/// A distributor, as chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Chosen {
    /// Its bus name.
    name: String,
    /// It serves version 2 of the interface (options as a dictionary,
    /// with the VAPID key).
    v2: bool,
}

/// What the worker does.
enum Job {
    /// Every account's registration, subscription and activation brought
    /// up to date (the distributor looked for again).
    Reconcile,
    /// Every account registered (`push_register`: JMAP's, and those the
    /// push relay pushes for).
    RegisterAll,
    /// One account registered with the distributor.
    Register {
        token: String,
        vapid: Option<String>,
    },
    /// One account's registration given up.
    Unregister(String),
    /// A call to the connector: who made it (its unique name), and whether
    /// that's the distributor as last known (else it's counted among the
    /// unvetted until the worker asked).
    Bus {
        sender: String,
        vetted: bool,
        call: Call,
    },
}

/// The distributor's calls to the connector.
enum Call {
    NewEndpoint { token: String, endpoint: String },
    Message { token: String, body: Vec<u8> },
    Unregistered { token: String },
}

struct Shared {
    backend: Weak<Backend>,
    connection: zbus::blocking::Connection,
    /// The data directory, and Picacho's name on the bus for it.
    dir: PathBuf,
    name: String,
    /// The distributor registered with, once one was found.
    chosen: Mutex<Option<Chosen>>,
    /// The chosen distributor's unique name, as last asked (shared with
    /// the connector, which vets callers by it).
    owner: Arc<Mutex<Option<String>>>,
    /// Calls waiting from callers not yet vetted.
    unvetted: Arc<AtomicUsize>,
    /// Whether the chosen distributor was on the bus, and when that was
    /// asked.
    present: Mutex<Option<(Instant, bool)>>,
    jobs: mpsc::SyncSender<Job>,
    activation: Activation,
}

static SHARED: OnceLock<Arc<Shared>> = OnceLock::new();

/// Serves the connector for `backend`'s data directory on the session bus
/// and makes the desktop's distributor JMAP push's, once per process (the
/// window's, or the background one). Off the caller's thread: connecting
/// waits on the bus. Every account is registered at once, and every few
/// hours after.
pub fn start(backend: &Arc<Backend>, activation: Activation) {
    // Tests never reach the session bus.
    if cfg!(test) {
        return;
    }
    // Running again: pushes may start it once more.
    if backend.store.preference(QUIT_PREFERENCE).as_deref() == Some("true") {
        backend.store.set_preference_soon(QUIT_PREFERENCE, "false");
    }
    static STARTED: std::sync::Once = std::sync::Once::new();
    let weak = Arc::downgrade(backend);
    let dir = backend.store.path.clone();
    STARTED.call_once(move || {
        let started = crate::sys::thread::Builder::new()
            .name("unified-push".into())
            .spawn(move || {
                if let Err(e) = connect(weak, dir, activation) {
                    eprintln!("Picacho: instant notifications: no session bus: {e}");
                    set_status(Status::NoSessionBus);
                }
            });
        if let Err(e) = started {
            eprintln!("Picacho: instant notifications: {e}");
        }
    });
}

fn connect(backend: Weak<Backend>, dir: PathBuf, activation: Activation) -> zbus::Result<()> {
    let name = bus_name(&dir);
    let (jobs, receive) = mpsc::sync_channel::<Job>(QUEUE);
    let owner: Arc<Mutex<Option<String>>> = Arc::default();
    let unvetted: Arc<AtomicUsize> = Arc::default();
    let inbox = Inbox {
        jobs: jobs.clone(),
        owner: owner.clone(),
        unvetted: unvetted.clone(),
    };
    let connection = zbus::blocking::connection::Builder::session()?
        .method_timeout(CALL_TIMEOUT)
        .serve_at(CONNECTOR_PATH, Connector1(inbox.clone()))?
        .serve_at(CONNECTOR_PATH, Connector2(inbox))?
        .build()?;
    let shared = Arc::new(Shared {
        backend,
        connection,
        dir,
        name,
        chosen: Mutex::new(None),
        owner,
        unvetted,
        present: Mutex::new(None),
        jobs: jobs.clone(),
        activation,
    });
    if SHARED.set(shared.clone()).is_err() {
        return Ok(());
    }
    // First in the queue: calls the bus delivers once the name is taken
    // are checked against the distributor it finds.
    let _ = jobs.try_send(Job::Reconcile);
    let worker = shared.clone();
    crate::sys::thread::Builder::new()
        .name("unified-push-work".into())
        .spawn(move || {
            while let Ok(job) = receive.recv() {
                worker.work(job);
            }
        })
        .map_err(|e| zbus::Error::InputOutput(Arc::new(e)))?;
    jmap_push::set_distributor(Box::new(BusDistributor(shared.clone())));
    // The window's process and the background one hand over to each
    // other: the one starting takes the name.
    use zbus::fdo::RequestNameFlags;
    shared.connection.request_name_with_flags(
        shared.name.as_str(),
        RequestNameFlags::ReplaceExisting | RequestNameFlags::AllowReplacement,
    )?;
    crate::sys::thread::Builder::new()
        .name("unified-push-again".into())
        .spawn(move || {
            loop {
                crate::sys::thread::sleep(AGAIN);
                if let Err(mpsc::TrySendError::Disconnected(_)) = jobs.try_send(Job::Reconcile) {
                    break;
                }
            }
        })
        .map_err(|e| zbus::Error::InputOutput(Arc::new(e)))?;
    Ok(())
}

/// Brings registrations and the activation up to date again: instant
/// notifications were turned on or off, or running in the background was.
pub fn reconcile() {
    if let Some(shared) = SHARED.get()
        && shared.jobs.try_send(Job::Reconcile).is_err()
    {
        eprintln!("Picacho: instant notifications: too much waiting");
    }
}

/// Turns instant notifications on or off (Settings → General): off, every
/// subscription goes.
pub fn set_enabled(store: &Store, on: bool) {
    if let Err(e) = store.set_preference(PREFERENCE, if on { "true" } else { "false" }) {
        eprintln!("Picacho: instant notifications: {e:#}");
    }
    reconcile();
    // And the push relay's FCM, where it stands in for a distributor.
    crate::manage::backend::relay_push::reconcile_soon();
}

impl Shared {
    fn work(&self, job: Job) {
        let Some(backend) = self.backend.upgrade() else {
            return;
        };
        match job {
            Job::Reconcile => self.reconcile(&backend),
            Job::RegisterAll => {
                if enabled(&backend.store) {
                    backend.push_register();
                }
            }
            Job::Register { token, vapid } => self.register(&backend, &token, vapid.as_deref()),
            Job::Unregister(token) => {
                if let Some(chosen) = self.chosen() {
                    self.unregister_at(&chosen, &token);
                }
            }
            Job::Bus {
                sender,
                vetted,
                call,
            } => {
                if !vetted {
                    self.unvetted.fetch_sub(1, Ordering::AcqRel);
                }
                if !self.called_by_distributor(&sender) {
                    return;
                }
                self.answer(&backend, call);
            }
        }
    }

    /// Does what the distributor called for.
    fn answer(&self, backend: &Arc<Backend>, call: Call) {
        match call {
            Call::NewEndpoint { token, endpoint } => {
                if !usable_endpoint(&endpoint) {
                    eprintln!(
                        "Picacho: instant notifications: the distributor gave an unusable endpoint"
                    );
                    return;
                }
                if let Err(e) = backend.push_endpoint(&token, &endpoint) {
                    eprintln!("Picacho: instant notifications: could not subscribe: {e:#}");
                }
            }
            Call::Message { token, body } => match backend.push_message(&token, &body) {
                Ok(Some(account)) => {
                    // Its watcher looks; one following the event source
                    // heard of it already.
                    jmap_push::ring(&account.id);
                    backend.push_keep_alive(&account);
                }
                Ok(None) => {}
                Err(e) => eprintln!("Picacho: instant notifications: {e:#}"),
            },
            Call::Unregistered { token } => {
                if let Err(e) = backend.push_unregistered(&token) {
                    eprintln!("Picacho: instant notifications: {e:#}");
                }
            }
        }
    }

    fn chosen(&self) -> Option<Chosen> {
        self.chosen
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Looks for the distributor again, registers every account with it
    /// (instant notifications on) or removes every subscription (off), and
    /// has the session bus start Picacho for a push only where both they
    /// and running in the background are on.
    fn reconcile(&self, backend: &Arc<Backend>) {
        let store = &backend.store;
        if !enabled(store) {
            // Before the distributor is forgotten: its registrations go
            // too (`Job::Unregister`, queued by `push_disable_all`).
            if self.chosen().is_none() {
                self.choose(store);
            }
            backend.push_disable_all();
            (self.activation)(&self.dir, &self.name, false);
            return;
        }
        let chosen = self.choose(store);
        // Accounts whose pushes come through the distributor: JMAP's,
        // zero-access Pinal Mail's, and
        // where a push relay is set, Graph's and Gmail's.
        let relay = crate::sync::push_relay::configured().is_some();
        let jmap =
            store.accounts().unwrap_or_default().iter().any(|a| {
                a.provider == Provider::Jmap || a.zero_access() || (relay && a.native_api())
            });
        let starts = chosen.is_some() && jmap && super::background::enabled(store);
        (self.activation)(&self.dir, &self.name, starts);
        if chosen.is_some() {
            // Behind any call already waiting: those come before the
            // network round trips of registering every account.
            let _ = self.jobs.try_send(Job::RegisterAll);
        } else {
            // No distributor: the push relay reaches this desktop through
            // its FCM, where it's set up (`relay_push`).
            backend.relay_push_register();
        }
    }

    /// Finds the distributor to use: the one `UNIFIEDPUSH_DISTRIBUTOR`
    /// names, else the one used before, else one running, else one the bus
    /// can start. A new one has the old one's registrations given up.
    fn choose(&self, store: &Store) -> Option<Chosen> {
        let names = match self.distributors() {
            Ok(names) => names,
            Err(e) => {
                eprintln!("Picacho: instant notifications: couldn't list the bus's names: {e}");
                return self.chosen();
            }
        };
        let wanted = std::env::var("UNIFIEDPUSH_DISTRIBUTOR").ok();
        let kept = store.preference(DISTRIBUTOR_PREFERENCE);
        let Some(name) = pick(&names, wanted.as_deref(), kept.as_deref()) else {
            *self.chosen.lock().unwrap_or_else(|e| e.into_inner()) = None;
            *self.present.lock().unwrap_or_else(|e| e.into_inner()) = None;
            set_status(Status::NoDistributor);
            return None;
        };
        let chosen = Chosen {
            v2: self.serves_v2(&name),
            name,
        };
        let before = self
            .chosen()
            .map(|c| c.name)
            .or(kept)
            .filter(|old| *old != chosen.name);
        if let Some(old) = before
            && names.iter().any(|(n, _)| *n == old)
            && let Some(backend) = self.backend.upgrade()
        {
            // Its endpoints lead nowhere once another distributor gives
            // new ones (each account's server is subscribed to those).
            let old = Chosen {
                v2: self.serves_v2(&old),
                name: old,
            };
            for token in backend.push_tokens() {
                self.unregister_at(&old, &token);
            }
        }
        if let Err(e) = store.set_preference(DISTRIBUTOR_PREFERENCE, &chosen.name) {
            eprintln!("Picacho: instant notifications: {e:#}");
        }
        *self.chosen.lock().unwrap_or_else(|e| e.into_inner()) = Some(chosen.clone());
        *self.owner.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *self.present.lock().unwrap_or_else(|e| e.into_inner()) = None;
        set_status(Status::Distributor(
            chosen
                .name
                .strip_prefix(DISTRIBUTOR_PREFIX)
                .unwrap_or(&chosen.name)
                .to_owned(),
        ));
        Some(chosen)
    }

    /// The distributors' names on the bus, each with whether it runs now
    /// (rather than only being startable).
    fn distributors(&self) -> zbus::Result<Vec<(String, bool)>> {
        let bus = zbus::blocking::fdo::DBusProxy::new(&self.connection)?;
        let running: Vec<String> = bus
            .list_names()?
            .into_iter()
            .map(|n| n.to_string())
            .filter(|n| distributor_name(n))
            .collect();
        let mut all: Vec<(String, bool)> = running.iter().map(|n| (n.clone(), true)).collect();
        // A bus may not list what it can start; then only running ones.
        if let Ok(startable) = bus.list_activatable_names() {
            for n in startable.into_iter().map(|n| n.to_string()) {
                if distributor_name(&n) && !running.contains(&n) {
                    all.push((n, false));
                }
            }
        }
        Ok(all)
    }

    /// Whether distributor `name` serves version 2 of the interface.
    fn serves_v2(&self, name: &str) -> bool {
        let reply = self.connection.call_method(
            Some(name),
            DISTRIBUTOR_PATH,
            Some("org.freedesktop.DBus.Introspectable"),
            "Introspect",
            &(),
        );
        reply
            .ok()
            .and_then(|r| r.body().deserialize::<String>().ok())
            .is_some_and(|xml| xml.contains(&format!("\"{DISTRIBUTOR_2}\"")))
    }

    /// Registers the account `token` names with the distributor (looked
    /// for first, if none was found yet). A refusal has the next
    /// registration use a new token, as UnifiedPush asks; a bus that
    /// couldn't be reached is tried again at the next reconciling.
    fn register(&self, backend: &Arc<Backend>, token: &str, vapid: Option<&str>) {
        if !enabled(&backend.store) {
            return;
        }
        let chosen = match self.chosen() {
            Some(c) => c,
            None => match self.choose(&backend.store) {
                Some(c) => c,
                None => return,
            },
        };
        let description = t!("manage-unified-push-description");
        let answer = if chosen.v2 {
            let mut args: HashMap<&str, Value<'_>> = HashMap::from([
                ("service", Value::from(self.name.as_str())),
                ("token", Value::from(token)),
                ("description", Value::from(description)),
            ]);
            if let Some(vapid) = vapid {
                args.insert("vapid", Value::from(vapid));
            }
            self.connection
                .call_method(
                    Some(chosen.name.as_str()),
                    DISTRIBUTOR_PATH,
                    Some(DISTRIBUTOR_2),
                    "Register",
                    &(args,),
                )
                .and_then(|reply| {
                    let res: HashMap<String, OwnedValue> = reply.body().deserialize()?;
                    Ok(registered_v2(&res))
                })
        } else {
            self.connection
                .call_method(
                    Some(chosen.name.as_str()),
                    DISTRIBUTOR_PATH,
                    Some(DISTRIBUTOR_1),
                    "Register",
                    &(self.name.as_str(), token, description),
                )
                .and_then(|reply| {
                    let (result, reason): (String, String) = reply.body().deserialize()?;
                    Ok(if result == SUCCEEDED {
                        Ok(())
                    } else {
                        Err(reason)
                    })
                })
        };
        match answer {
            Ok(Ok(())) => {}
            Ok(Err(reason)) => {
                eprintln!(
                    "Picacho: instant notifications: the distributor refused a registration: {}",
                    printable(&reason)
                );
                if let Err(e) = backend.push_registration_failed(token) {
                    eprintln!("Picacho: instant notifications: {e:#}");
                }
            }
            Err(e) => {
                eprintln!("Picacho: instant notifications: couldn't reach the distributor: {e}");
                // It may have gone: asked again before trusting it.
                *self.present.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }
        }
    }

    /// Gives up the registration `token` names with distributor `chosen`.
    /// Best effort: a distributor gone has nothing to give up.
    fn unregister_at(&self, chosen: &Chosen, token: &str) {
        let done = if chosen.v2 {
            let args: HashMap<&str, Value<'_>> = HashMap::from([("token", Value::from(token))]);
            self.connection
                .call_method(
                    Some(chosen.name.as_str()),
                    DISTRIBUTOR_PATH,
                    Some(DISTRIBUTOR_2),
                    "Unregister",
                    &(args,),
                )
                .map(drop)
        } else {
            // Version 1 answers nothing (`NoReply`).
            zbus::blocking::proxy::Builder::<zbus::blocking::Proxy<'_>>::new(&self.connection)
                .destination(chosen.name.as_str())
                .and_then(|b| b.path(DISTRIBUTOR_PATH))
                .and_then(|b| b.interface(DISTRIBUTOR_1))
                .map(|b| b.cache_properties(zbus::proxy::CacheProperties::No))
                .and_then(|b| b.build())
                .and_then(|p| p.call_noreply("Unregister", &(token,)))
        };
        if let Err(e) = done {
            eprintln!("Picacho: instant notifications: couldn't give up a registration: {e}");
        }
    }

    /// Whether a call came from the distributor registered with (`sender`,
    /// the caller's unique name): anyone else on the bus is ignored.
    fn called_by_distributor(&self, sender: &str) -> bool {
        let Some(chosen) = self.chosen() else {
            return false;
        };
        if sender.is_empty() {
            return false;
        }
        let mut owner = self.owner.lock().unwrap_or_else(|e| e.into_inner());
        if owner.as_deref() == Some(sender) {
            return true;
        }
        // Asked again: the distributor may have restarted.
        let asked = zbus::blocking::fdo::DBusProxy::new(&self.connection).and_then(|bus| {
            let name = zbus::names::BusName::try_from(chosen.name.as_str())?;
            Ok(bus.get_name_owner(name)?.to_string())
        });
        *owner = asked.ok();
        let from = owner.as_deref() == Some(sender);
        if !from {
            eprintln!(
                "Picacho: instant notifications: ignored a call from outside the distributor"
            );
        }
        from
    }

    /// Whether the chosen distributor is on the bus now (believed for a
    /// minute at a time).
    fn present(&self) -> bool {
        let mut present = self.present.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((at, yes)) = *present
            && at.elapsed() < PRESENCE_AGAIN
        {
            return yes;
        }
        let yes = self.chosen().is_some_and(|chosen| {
            zbus::blocking::fdo::DBusProxy::new(&self.connection)
                .and_then(|bus| {
                    let name = zbus::names::BusName::try_from(chosen.name.as_str())?;
                    Ok(bus.name_has_owner(name)?)
                })
                .unwrap_or(false)
        });
        *present = Some((Instant::now(), yes));
        yes
    }
}

/// Whether `name` is a distributor's bus name.
fn distributor_name(name: &str) -> bool {
    name.strip_prefix(DISTRIBUTOR_PREFIX)
        .is_some_and(|rest| !rest.is_empty() && name.len() <= 255)
}

/// The distributor to use of `names` (each with whether it runs): the one
/// `wanted` names (whole, or past the prefix), else the one `kept`, else
/// the first running, else the first the bus can start; in name order.
fn pick(names: &[(String, bool)], wanted: Option<&str>, kept: Option<&str>) -> Option<String> {
    let has = |n: &str| names.iter().any(|(m, _)| m == n);
    if let Some(wanted) = wanted.map(str::trim).filter(|w| !w.is_empty()) {
        let full = if wanted.starts_with(DISTRIBUTOR_PREFIX) {
            wanted.to_owned()
        } else {
            format!("{DISTRIBUTOR_PREFIX}{wanted}")
        };
        if has(&full) {
            return Some(full);
        }
    }
    if let Some(kept) = kept.filter(|k| has(k)) {
        return Some(kept.to_owned());
    }
    let mut sorted: Vec<&(String, bool)> = names.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    sorted.first().map(|(n, _)| n.clone())
}

/// Whether a version 2 registration's answer says it was taken.
fn registered_v2(res: &HashMap<String, OwnedValue>) -> Result<(), String> {
    let success = res.get("success").is_some_and(|v| {
        v.downcast_ref::<&str>().is_ok_and(|s| s == SUCCEEDED)
            || v.downcast_ref::<bool>() == Ok(true)
    });
    if success {
        Ok(())
    } else {
        Err(res
            .get("reason")
            .and_then(|v| v.downcast_ref::<&str>().ok())
            .unwrap_or("")
            .to_owned())
    }
}

/// Whether an endpoint can be given to a JMAP server: an `https` address
/// (RFC 8620 §7.2) of reasonable length, with a host and no credentials.
fn usable_endpoint(endpoint: &str) -> bool {
    if endpoint.is_empty() || endpoint.len() > MOST_ENDPOINT {
        return false;
    }
    url::Url::parse(endpoint).is_ok_and(|u| {
        u.scheme() == "https"
            && u.host_str().is_some_and(|h| !h.is_empty())
            && u.username().is_empty()
            && u.password().is_none()
    })
}

/// Whether a token from the bus may name an account: Picacho's are UUIDs.
fn usable_token(token: &str) -> bool {
    !token.is_empty()
        && token.len() <= MOST_TOKEN
        && token
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A distributor's text for the log: printable, and not too long.
fn printable(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).take(200).collect()
}

/// The desktop's distributor as JMAP push's.
struct BusDistributor(Arc<Shared>);

impl Distributor for BusDistributor {
    fn register(&self, instance: &str, vapid: Option<&str>) {
        let job = Job::Register {
            token: instance.to_owned(),
            vapid: vapid.map(str::to_owned),
        };
        if self.0.jobs.try_send(job).is_err() {
            // Registered again with the others in a few hours.
            eprintln!("Picacho: instant notifications: too many registrations waiting");
        }
    }

    fn unregister(&self, instance: &str) {
        if self
            .0
            .jobs
            .try_send(Job::Unregister(instance.to_owned()))
            .is_err()
        {
            eprintln!("Picacho: instant notifications: too much waiting");
        }
    }

    fn replaces_watch(&self) -> bool {
        self.0.present()
    }

    fn available(&self) -> bool {
        self.0.chosen().is_some()
    }
}

/// Where the connector's calls go: the worker's queue.
#[derive(Clone)]
struct Inbox {
    jobs: mpsc::SyncSender<Job>,
    /// The distributor's unique name, as the worker last asked.
    owner: Arc<Mutex<Option<String>>>,
    /// Calls waiting from callers not yet vetted (`MOST_UNVETTED`).
    unvetted: Arc<AtomicUsize>,
}

impl Inbox {
    /// Queues `call` from `sender` (none: not over a bus, refused), with
    /// its token checked first. One from someone other than the
    /// distributor as last known waits only while few others do.
    fn take(&self, sender: Option<String>, token: &str, call: Call) {
        let Some(sender) = sender else { return };
        if !usable_token(token) {
            return;
        }
        let vetted = self
            .owner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_deref()
            == Some(sender.as_str());
        if !vetted && self.unvetted.fetch_add(1, Ordering::AcqRel) >= MOST_UNVETTED {
            self.unvetted.fetch_sub(1, Ordering::AcqRel);
            return;
        }
        let job = Job::Bus {
            sender,
            vetted,
            call,
        };
        if self.jobs.try_send(job).is_err() {
            if !vetted {
                self.unvetted.fetch_sub(1, Ordering::AcqRel);
            }
            eprintln!("Picacho: instant notifications: a push was dropped (too many waiting)");
        }
    }

    fn endpoint(&self, sender: Option<String>, token: String, endpoint: String) {
        self.take(
            sender,
            &token.clone(),
            Call::NewEndpoint { token, endpoint },
        );
    }

    fn message(&self, sender: Option<String>, token: String, body: Vec<u8>) {
        if body.is_empty() || body.len() > jmap_push::MOST_PUSH {
            return;
        }
        self.take(sender, &token.clone(), Call::Message { token, body });
    }

    fn unregistered(&self, sender: Option<String>, token: String) {
        self.take(sender, &token.clone(), Call::Unregistered { token });
    }
}

fn sender(header: &zbus::message::Header<'_>) -> Option<String> {
    header.sender().map(|s| s.to_string())
}

/// A string from a version 2 call's options.
fn text(args: &HashMap<String, OwnedValue>, key: &str) -> String {
    args.get(key)
        .and_then(|v| v.downcast_ref::<&str>().ok())
        .unwrap_or("")
        .to_owned()
}

/// The bytes of a version 2 message (`message`, an array of bytes).
fn bytes(args: HashMap<String, OwnedValue>, key: &str) -> Vec<u8> {
    args.into_iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| Vec::<u8>::try_from(v).ok())
        .unwrap_or_default()
}

/// The connector, version 1: positional arguments, no answers.
struct Connector1(Inbox);

#[zbus::interface(name = "org.unifiedpush.Connector1")]
impl Connector1 {
    fn message(
        &self,
        token: String,
        message: Vec<u8>,
        _message_identifier: String,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) {
        self.0.message(sender(&header), token, message);
    }

    fn new_endpoint(
        &self,
        token: String,
        endpoint: String,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) {
        self.0.endpoint(sender(&header), token, endpoint);
    }

    fn unregistered(&self, token: String, #[zbus(header)] header: zbus::message::Header<'_>) {
        self.0.unregistered(sender(&header), token);
    }
}

/// The connector, version 2: options and answers as dictionaries.
struct Connector2(Inbox);

#[zbus::interface(name = "org.unifiedpush.Connector2")]
impl Connector2 {
    fn message(
        &self,
        args: HashMap<String, OwnedValue>,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> HashMap<String, OwnedValue> {
        let token = text(&args, "token");
        let body = bytes(args, "message");
        self.0.message(sender(&header), token, body);
        HashMap::new()
    }

    fn new_endpoint(
        &self,
        args: HashMap<String, OwnedValue>,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> HashMap<String, OwnedValue> {
        self.0.endpoint(
            sender(&header),
            text(&args, "token"),
            text(&args, "endpoint"),
        );
        HashMap::new()
    }

    fn unregistered(
        &self,
        args: HashMap<String, OwnedValue>,
        #[zbus(header)] header: zbus::message::Header<'_>,
    ) -> HashMap<String, OwnedValue> {
        self.0.unregistered(sender(&header), text(&args, "token"));
        HashMap::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned(v: Value<'_>) -> OwnedValue {
        OwnedValue::try_from(v).unwrap()
    }

    #[test]
    fn distributors_are_picked_as_asked_then_as_before_then_running_first() {
        let names = vec![
            ("org.unifiedpush.Distributor.ntfy".to_owned(), false),
            ("org.unifiedpush.Distributor.kde".to_owned(), true),
            ("org.unifiedpush.Distributor.zz".to_owned(), true),
        ];
        assert_eq!(
            pick(&names, None, None).as_deref(),
            Some("org.unifiedpush.Distributor.kde"),
            "running ones first, in name order"
        );
        assert_eq!(
            pick(&names, None, Some("org.unifiedpush.Distributor.ntfy")).as_deref(),
            Some("org.unifiedpush.Distributor.ntfy"),
            "the one used before"
        );
        assert_eq!(
            pick(&names, Some("zz"), Some("org.unifiedpush.Distributor.ntfy")).as_deref(),
            Some("org.unifiedpush.Distributor.zz"),
            "UNIFIEDPUSH_DISTRIBUTOR, by its short name"
        );
        assert_eq!(
            pick(&names, Some("org.unifiedpush.Distributor.ntfy"), None).as_deref(),
            Some("org.unifiedpush.Distributor.ntfy")
        );
        assert_eq!(
            pick(
                &names,
                Some("gone"),
                Some("org.unifiedpush.Distributor.gone")
            )
            .as_deref(),
            Some("org.unifiedpush.Distributor.kde"),
            "names no longer on the bus are passed over"
        );
        assert_eq!(pick(&[], Some("kde"), None), None);
        assert!(distributor_name("org.unifiedpush.Distributor.kde"));
        assert!(!distributor_name("org.unifiedpush.Distributor."));
        assert!(!distributor_name("org.unifiedpush.Distributor1"));
        assert!(!distributor_name("tech.pinal.picacho.UnifiedPush"));
    }

    #[test]
    fn only_https_endpoints_and_uuid_like_tokens_are_taken() {
        assert!(usable_endpoint("https://push.example/up/abc?x=1"));
        assert!(!usable_endpoint("http://push.example/up/abc"));
        assert!(!usable_endpoint("https://user:pw@push.example/up"));
        assert!(!usable_endpoint("unix:/run/push"));
        assert!(!usable_endpoint(""));
        assert!(!usable_endpoint(&format!(
            "https://push.example/{}",
            "a".repeat(MOST_ENDPOINT)
        )));
        assert!(usable_token("0b7f6a2e-4c1d-4e5f-9a8b-1234567890ab"));
        assert!(!usable_token(""));
        assert!(!usable_token("a b"));
        assert!(!usable_token("../x"));
        assert!(!usable_token(&"a".repeat(MOST_TOKEN + 1)));
    }

    #[test]
    fn version_2_answers_and_options_are_read() {
        let taken = HashMap::from([("success".to_owned(), owned(Value::from(SUCCEEDED)))]);
        assert_eq!(registered_v2(&taken), Ok(()));
        let taken = HashMap::from([("success".to_owned(), owned(Value::from(true)))]);
        assert_eq!(registered_v2(&taken), Ok(()));
        let refused = HashMap::from([
            (
                "success".to_owned(),
                owned(Value::from("REGISTRATION_FAILED")),
            ),
            ("reason".to_owned(), owned(Value::from("ACTION_REQUIRED"))),
        ]);
        assert_eq!(registered_v2(&refused), Err("ACTION_REQUIRED".to_owned()));
        assert_eq!(registered_v2(&HashMap::new()), Err(String::new()));

        let args = HashMap::from([
            ("token".to_owned(), owned(Value::from("t-1"))),
            ("message".to_owned(), owned(Value::from(vec![1u8, 2, 3]))),
        ]);
        assert_eq!(text(&args, "token"), "t-1");
        assert_eq!(text(&args, "endpoint"), "");
        assert_eq!(bytes(args, "message"), vec![1, 2, 3]);
        // The wrong type is nothing, not a panic.
        let odd = HashMap::from([("message".to_owned(), owned(Value::from("text")))]);
        assert!(bytes(odd, "message").is_empty());
    }

    #[test]
    fn calls_reach_the_queue_only_when_well_formed_and_bounded() {
        let (jobs, received) = mpsc::sync_channel(2);
        let inbox = Inbox {
            jobs,
            owner: Arc::new(Mutex::new(Some(":1.5".into()))),
            unvetted: Arc::default(),
        };
        let token = "0b7f6a2e-4c1d".to_owned();
        // No sender (a peer-to-peer call), a malformed token, an empty or
        // oversized body: dropped.
        inbox.message(None, token.clone(), vec![1]);
        inbox.message(Some(":1.5".into()), "a b".into(), vec![1]);
        inbox.message(Some(":1.5".into()), token.clone(), Vec::new());
        inbox.message(
            Some(":1.5".into()),
            token.clone(),
            vec![0; jmap_push::MOST_PUSH + 1],
        );
        assert!(received.try_recv().is_err());
        inbox.message(Some(":1.5".into()), token.clone(), vec![1]);
        inbox.endpoint(
            Some(":1.5".into()),
            token.clone(),
            "https://e.example/x".into(),
        );
        // Full: dropped rather than waited for.
        inbox.unregistered(Some(":1.5".into()), token.clone());
        let first = received.try_recv();
        assert!(matches!(
            first,
            Ok(Job::Bus {
                vetted: true,
                call: Call::Message { .. },
                ..
            })
        ));
        assert!(matches!(
            received.try_recv(),
            Ok(Job::Bus {
                call: Call::NewEndpoint { .. },
                ..
            })
        ));
        assert!(received.try_recv().is_err());
    }

    #[test]
    fn callers_not_known_to_be_the_distributor_wait_only_a_few_at_a_time() {
        let (jobs, received) = mpsc::sync_channel(QUEUE);
        let inbox = Inbox {
            jobs,
            owner: Arc::new(Mutex::new(Some(":1.5".into()))),
            unvetted: Arc::default(),
        };
        let token = || "0b7f6a2e-4c1d".to_owned();
        for _ in 0..(MOST_UNVETTED * 3) {
            inbox.message(Some(":1.66".into()), token(), vec![1]);
        }
        assert_eq!(inbox.unvetted.load(Ordering::Acquire), MOST_UNVETTED);
        // The distributor's own still get through.
        inbox.message(Some(":1.5".into()), token(), vec![2]);
        let queued: Vec<bool> = received
            .try_iter()
            .map(|job| match job {
                Job::Bus { vetted, .. } => vetted,
                _ => unreachable!(),
            })
            .collect();
        assert_eq!(queued.len(), MOST_UNVETTED + 1);
        assert_eq!(queued.iter().filter(|v| **v).count(), 1);
    }

    #[test]
    fn data_directories_get_names_of_their_own() {
        let a = named_for(Path::new("/home/a/.picacho/profiles/work"));
        let b = named_for(Path::new("/home/a/.picacho/profiles/home"));
        assert_ne!(a, b);
        assert!(a.starts_with(&format!("{BUS_NAME}.P")));
        // A valid bus name: elements of letters, digits and underscores,
        // none starting with a digit, under 255 characters.
        assert!(a.len() < 255);
        for element in a.split('.') {
            assert!(!element.is_empty());
            assert!(!element.as_bytes()[0].is_ascii_digit(), "{a}");
            assert!(
                element
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_')
            );
        }
        assert!(zbus::names::WellKnownName::try_from(a.as_str()).is_ok());
    }

    /// A distributor on the bus for the test: takes registrations
    /// (version 1) and records them.
    struct FakeDistributor(Arc<Mutex<Vec<(String, String)>>>);

    #[zbus::interface(name = "org.unifiedpush.Distributor1")]
    impl FakeDistributor {
        fn register(
            &self,
            service: String,
            token: String,
            _description: String,
        ) -> (String, String) {
            self.0.lock().unwrap().push((service, token));
            (SUCCEEDED.to_owned(), String::new())
        }
        fn unregister(&self, token: String) {
            self.0.lock().unwrap().push(("-".to_owned(), token));
        }
    }

    /// Over a session bus, as a distributor calls it: Picacho registers
    /// its JMAP account by its token under its own bus name, takes the
    /// distributor's calls, and ignores the same calls from anyone else.
    /// Takes no name a running Picacho has (its data directory is a
    /// temporary one); run by hand, on a bus of its own:
    /// `dbus-run-session -- cargo test -- --ignored over_the_session_bus`.
    #[test]
    #[ignore = "needs a session bus"]
    fn registers_and_hears_only_the_distributor_over_the_session_bus() {
        const FAKE: &str = "org.unifiedpush.Distributor.picachotest";
        let wait_until = |what: &str, done: &dyn Fn() -> bool| {
            let deadline = Instant::now() + Duration::from_secs(15);
            while !done() {
                assert!(Instant::now() < deadline, "{what}");
                crate::sys::thread::sleep(Duration::from_millis(50));
            }
        };
        let registered = Arc::new(Mutex::new(Vec::new()));
        let fake = zbus::blocking::connection::Builder::session()
            .unwrap()
            .serve_at(DISTRIBUTOR_PATH, FakeDistributor(registered.clone()))
            .unwrap()
            .name(FAKE)
            .unwrap()
            .build()
            .unwrap();

        let dir =
            crate::sys::temp_dir().join(format!("picacho-unified-push-{}", uuid::Uuid::new_v4()));
        let store = Arc::new(Store::open(&dir).unwrap());
        // Another distributor may run (a desktop's): this one is used.
        store.set_preference(DISTRIBUTOR_PREFERENCE, FAKE).unwrap();
        let mut backend = Backend::new(store.clone());
        backend.set_test_secret(crate::manage::model::Secret {
            password: "x".into(),
            ..Default::default()
        });
        let backend = Arc::new(backend);
        // An account whose server isn't there: registering doesn't need it.
        let mut a = crate::manage::model::Account::new(Provider::Jmap);
        a.email = "qa@example.com".into();
        a.incoming_host = "127.0.0.1".into();
        a.incoming_port = 9;
        store.save_account(&a).unwrap();
        let token = backend.jmap_push_token(&a.id).unwrap();

        connect(Arc::downgrade(&backend), dir.clone(), |_, _, _| {}).unwrap();
        let name = bus_name(&dir);
        wait_until("registered", &|| {
            registered
                .lock()
                .unwrap()
                .contains(&(name.clone(), token.clone()))
        });
        // (The status is the process's: the other test's may show.)
        assert!(matches!(status(), Status::Distributor(d) if d.starts_with("picachotest")));
        assert!(matches!(status(), Status::Distributor(_)));
        // The distributor is on the bus: pushes may stand in for the event
        // source.
        assert!(SHARED.get().unwrap().present());

        // Someone else saying the registration was dropped: ignored.
        let stranger = zbus::blocking::Connection::session().unwrap();
        stranger
            .call_method(
                Some(name.as_str()),
                CONNECTOR_PATH,
                Some("org.unifiedpush.Connector1"),
                "Unregistered",
                &(token.as_str(),),
            )
            .unwrap();
        crate::sys::thread::sleep(Duration::from_millis(500));
        assert_eq!(backend.jmap_push_tokens(), std::slice::from_ref(&token));
        // The distributor saying so (version 2's dictionary): the token goes.
        let args: HashMap<&str, Value<'_>> =
            HashMap::from([("token", Value::from(token.as_str()))]);
        let reply = fake
            .call_method(
                Some(name.as_str()),
                CONNECTOR_PATH,
                Some("org.unifiedpush.Connector2"),
                "Unregistered",
                &(args,),
            )
            .unwrap();
        assert_eq!(reply.body().signature().to_string(), "a{sv}");
        wait_until("unregistered", &|| backend.jmap_push_tokens().is_empty());

        // Turned off: the distributor's registrations are given up.
        let token = backend.jmap_push_token(&a.id).unwrap();
        set_enabled(&store, false);
        wait_until("given up", &|| {
            registered
                .lock()
                .unwrap()
                .contains(&("-".to_owned(), token.clone()))
        });
        drop((backend, store));
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    /// A distributor serving version 2 of the interface as well: records
    /// each call's options.
    struct FakeDistributor2(Arc<Mutex<Vec<HashMap<String, String>>>>);

    fn options(args: &HashMap<String, OwnedValue>) -> HashMap<String, String> {
        args.keys().map(|k| (k.clone(), text(args, k))).collect()
    }

    #[zbus::interface(name = "org.unifiedpush.Distributor2")]
    impl FakeDistributor2 {
        fn register(&self, args: HashMap<String, OwnedValue>) -> HashMap<String, OwnedValue> {
            let mut seen = options(&args);
            seen.insert("call".into(), "register".into());
            self.0.lock().unwrap().push(seen);
            HashMap::from([("success".to_owned(), owned(Value::from(SUCCEEDED)))])
        }
        fn unregister(&self, args: HashMap<String, OwnedValue>) -> HashMap<String, OwnedValue> {
            let mut seen = options(&args);
            seen.insert("call".into(), "unregister".into());
            self.0.lock().unwrap().push(seen);
            HashMap::new()
        }
    }

    /// A distributor serving version 2 is registered with by its options,
    /// with the server's VAPID key, and its registrations given up so.
    /// Run as the test above.
    #[test]
    #[ignore = "needs a session bus"]
    fn version_2_distributors_get_options_over_the_session_bus() {
        const FAKE: &str = "org.unifiedpush.Distributor.picachotest2";
        let calls = Arc::new(Mutex::new(Vec::new()));
        let _fake = zbus::blocking::connection::Builder::session()
            .unwrap()
            .serve_at(DISTRIBUTOR_PATH, FakeDistributor(Arc::default()))
            .unwrap()
            .serve_at(DISTRIBUTOR_PATH, FakeDistributor2(calls.clone()))
            .unwrap()
            .name(FAKE)
            .unwrap()
            .build()
            .unwrap();
        let dir =
            crate::sys::temp_dir().join(format!("picacho-unified-push-{}", uuid::Uuid::new_v4()));
        let store = Arc::new(Store::open(&dir).unwrap());
        store.set_preference(DISTRIBUTOR_PREFERENCE, FAKE).unwrap();
        let backend = Arc::new(Backend::new(store.clone()));
        let mut a = crate::manage::model::Account::new(Provider::Jmap);
        a.incoming_host = "127.0.0.1".into();
        store.save_account(&a).unwrap();
        let token = backend.jmap_push_token(&a.id).unwrap();
        let (jobs, _queued) = mpsc::sync_channel(QUEUE);
        let shared = Shared {
            backend: Arc::downgrade(&backend),
            connection: zbus::blocking::Connection::session().unwrap(),
            name: bus_name(&dir),
            dir: dir.clone(),
            chosen: Mutex::new(None),
            owner: Arc::default(),
            unvetted: Arc::default(),
            present: Mutex::new(None),
            jobs,
            activation: |_, _, _| {},
        };
        assert_eq!(
            shared.choose(&store),
            Some(Chosen {
                name: FAKE.into(),
                v2: true
            })
        );
        shared.register(&backend, &token, Some("BVapidKey"));
        let seen = calls.lock().unwrap().clone();
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0]["service"], shared.name);
        assert_eq!(seen[0]["token"], token);
        assert_eq!(seen[0]["vapid"], "BVapidKey");
        assert_eq!(
            seen[0]["description"],
            t!("manage-unified-push-description")
        );
        assert_eq!(
            backend.jmap_push_tokens(),
            std::slice::from_ref(&token),
            "taken"
        );
        shared.unregister_at(&shared.chosen().unwrap(), &token);
        assert_eq!(calls.lock().unwrap()[1]["call"], "unregister");
        assert_eq!(calls.lock().unwrap()[1]["token"], token);
        drop((shared, backend, store));
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn instant_notifications_are_on_unless_turned_off() {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-unified-push-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&dir).unwrap();
        assert!(enabled(&store));
        set_enabled(&store, false);
        assert!(!enabled(&store));
        set_enabled(&store, true);
        assert!(enabled(&store));
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(dir);
    }
}
