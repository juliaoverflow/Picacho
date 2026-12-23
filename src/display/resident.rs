//! Picacho in the background, as a small process of its own.
//!
//! When the last window closes and Picacho keeps running in the background
//! (Settings → General), the window's process quits and starts this one
//! (`picacho --background <data directory>`). It has no GPUI and none of the
//! window's state: only the store, the backend, the monitor that checks
//! mail and announces it (`manage::background`), the tray icon, and the
//! socket later launches reach (`instance`). Its memory stays near what
//! those need, rather than what a window used.
//!
//! Opening Picacho (the tray, launching it again, macOS's Dock) hands back:
//! this process stops the monitor and lets it finish what it was doing (a
//! scheduled send in full), releases the socket, starts the window's process
//! and exits. Exactly one of the two runs at a time, so they never check
//! mail, or send, side by side.
//!
//! The command line's requests are answered here too: unread counts and
//! searches from the store, checks by the monitor (`background::Checker`),
//! drafts through the backend (no window opened), and new messages and
//! drafts to review (`picacho open`) by handing over to the window. Where no Picacho runs,
//! the command line answers them itself as this process would, for as long
//! as that takes (`answer_here`), or for as long as a program keeps a
//! session open (`Headless`: one store and one socket for all its
//! requests, rather than opening them again for each). A command line
//! told `--ensure-background` starts this process instead
//! (`ensure_background`), so later commands find it running.
use super::{
    instance,
    tray::{self, TrayCommand},
};
use crate::manage::{
    automation::{self, Asked, Failure, Reply},
    backend::Backend,
    background::{self, Checker, Monitor},
    store::Store,
};
use futures::{StreamExt, channel::mpsc::UnboundedSender};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

/// How long a check the command line asked for may take.
const SYNC_WAIT: Duration = Duration::from_secs(15 * 60);

/// Where the command line's requests are answered in the background
/// process.
struct BackgroundHost {
    store: Arc<Store>,
    /// The monitor's backend, which drafts are written with.
    backend: Arc<Backend>,
    checker: Checker,
    commands: UnboundedSender<TrayCommand>,
}

impl BackgroundHost {
    /// Checks `ids` with the monitor's next pass, telling `each`, until
    /// `cancel` says so (the monitor finishes the account it's checking).
    fn check(
        &self,
        ids: Option<Vec<String>>,
        each: Option<automation::OnAccount>,
        cancel: automation::Cancel,
    ) -> Reply {
        match self
            .checker
            .check_reporting(ids, SYNC_WAIT, each, cancel.clone())
        {
            Some(accounts) => Reply::Synced { accounts },
            None if cancel.is_cancelled() => Reply::failed(Failure::Cancelled, ""),
            None => Reply::failed(Failure::Unavailable, ""),
        }
    }
}

impl automation::Host for BackgroundHost {
    fn store(&self) -> &Store {
        &self.store
    }
    fn answerer(&self) -> automation::Answerer {
        automation::Answerer::Background
    }
    /// No window shows mail here, and the window opens locked.
    fn lock(&self) -> Reply {
        automation::lock_without_window(&self.store)
    }
    fn sync(&self, ids: Option<Vec<String>>) -> Reply {
        self.check(ids, None, automation::Cancel::new())
    }
    /// The monitor tells each account as its pass checks it.
    fn sync_reporting(
        &self,
        ids: Option<Vec<String>>,
        each: &automation::OnAccount,
        cancel: &automation::Cancel,
    ) -> Reply {
        self.check(ids, Some(each.clone()), cancel.clone())
    }
    /// Handed over to the window, which takes it.
    fn open(&self, request: String) -> bool {
        super::launch::push(request);
        self.commands.unbounded_send(TrayCommand::Open).is_ok()
    }
    /// No window, so no draft is before the person.
    fn backend(&self) -> Option<&Backend> {
        Some(&self.backend)
    }
    /// The monitor takes them to the server with its next pass.
    fn drafts_changed(&self, account: &str) {
        self.checker.upload_drafts(account);
    }
    /// Mail a program triaged: the tray's count and the widgets follow,
    /// soon, off this thread.
    fn mail_changed(&self, _accounts: &[String]) {
        crate::manage::widgets::publish_soon(self.store.clone());
    }
}

/// The argument that starts this process; the data directory follows.
pub const FLAG: &str = "--background";
/// The argument the session bus starts this process with for a push
/// (`push_activation`); the data directory follows, or the default one.
pub const PUSHED_FLAG: &str = "--pushed";
/// The argument that opens the window on a data directory (it follows), as
/// this process does when handing over.
pub const DATA_DIR_FLAG: &str = "--data-dir";
/// After `FLAG` and the data directory: started by a command line told to
/// (`ensure_background`), so it runs though running in the background is
/// off in Settings. The command line's own option is spelled the same.
pub const ENSURE_FLAG: &str = "--ensure-background";

/// How long `ensure_background` waits for the background process it
/// started to answer: opening the store may take a while (its key).
pub const ENSURE_WAIT: Duration = Duration::from_secs(20);
/// How often it asks meanwhile.
const ENSURE_EVERY: Duration = Duration::from_millis(100);

/// How long handing over waits for a check under way to finish.
const CHECK_WAIT: Duration = Duration::from_secs(10);

/// Runs Picacho in the background for the data directory `dir` until it is
/// opened or quit. Returns at once if another Picacho already runs there or
/// running in the background has been turned off.
pub fn run(dir: &Path) -> anyhow::Result<()> {
    run_as(dir, false, false)
}

/// Runs Picacho in the background for `dir` because a command line asked
/// for it (`ensure_background`): as `run`, though running in the
/// background is off in Settings (asking was choosing it, this once).
pub fn run_ensured(dir: &Path) -> anyhow::Result<()> {
    run_as(dir, false, true)
}

/// Runs Picacho in the background for `dir` because the session bus
/// started it for a push (`push_activation`): as `run`, but only where a
/// push may start it (`unified_push::starts_for_push`: not after Picacho
/// was quit, nor with instant notifications off).
pub fn run_pushed(dir: &Path) -> anyhow::Result<()> {
    run_as(dir, true, false)
}

fn run_as(dir: &Path, pushed: bool, ensured: bool) -> anyhow::Result<()> {
    let Some(listener) = instance::claim_resident(dir) else {
        return Ok(());
    };
    // Checking mail in the background, the window closed: smaller page
    // caches than the window's.
    crate::manage::store::set_lean();
    let store = match Store::open(dir) {
        Ok(store) => Arc::new(store),
        // The database's key is kept wrapped by security keys: nothing is
        // checked until the window is opened and a key unlocks it.
        Err(e) if crate::manage::vault::security_key_needed(&e) => {
            listener.abandon();
            eprintln!("Picacho: not running in the background: {e}");
            // Started at sign-in to check mail: says why it doesn't (not
            // for each push, which would say it again and again).
            if !pushed {
                super::notify::waiting_for_security_key();
            }
            return Ok(());
        }
        Err(e) => {
            listener.abandon();
            return Err(e);
        }
    };
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    let refused = pushed && !crate::manage::unified_push::starts_for_push(&store);
    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    let refused = pushed;
    if refused || !(ensured || background::enabled(&store)) {
        listener.abandon();
        return Ok(());
    }
    let backend = super::ui::new_backend(store.clone());
    // Linux's docks keep showing the unread count meanwhile (macOS and
    // Windows show none: this process has no Dock icon or taskbar button).
    super::badge::start(&store);
    let backend_for_notifications = backend.clone();
    let backend_for_push = backend.clone();
    let backend_for_drafts = backend.clone();
    let announce: background::Announce = Box::new(super::notify::announce);
    let monitor = match Monitor::start(backend, announce) {
        Ok(monitor) => monitor,
        Err(e) => {
            listener.abandon();
            return Err(e.into());
        }
    };
    let (commands, requests) = futures::channel::mpsc::unbounded::<TrayCommand>();
    // Notifications shown from here: a tap, or Reply, opens the window with
    // it; their other buttons act here (`notify::Background`).
    let opens = commands.clone();
    super::notify::set_background(super::notify::Background {
        backend: backend_for_notifications,
        open: Some(Box::new(move |target| {
            if let Ok(json) = serde_json::to_string(&target) {
                super::launch::push(format!("{}{json}", super::launch::NOTIFICATION));
            }
            let _ = opens.unbounded_send(TrayCommand::Open);
        })),
    });
    // Mail in the system's search: added to Spotlight or Windows Search
    // here too, and Linux's searches ask here. A result chosen opens the
    // window on it.
    let _ = OPENS.set(commands.clone());
    crate::manage::system_search::start(store.clone(), open_result);
    // Pushes from the desktop's UnifiedPush distributor reach this process
    // while it runs, and start it when it doesn't.
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    crate::manage::unified_push::start(&backend_for_push, super::push_activation::set);
    // And those a self-hosted push relay pushes for (`relay_push`).
    crate::manage::backend::relay_push::start(&backend_for_push);
    // The CalDAV/CardDAV server for apps on this computer keeps serving
    // while the window is closed (Settings → Connected Apps).
    crate::manage::backend::dav_server::start(backend_for_push.clone());
    let launches = commands.clone();
    let host = Arc::new(BackgroundHost {
        store: store.clone(),
        backend: backend_for_drafts,
        checker: monitor.checker(),
        commands: commands.clone(),
    });
    let serving = listener.serve(
        move || launches.unbounded_send(TrayCommand::Open).is_ok(),
        Some(Arc::new(move |request, watch| {
            automation::answer_reporting(&*host, request, &watch)
        })),
    );
    let state = State {
        dir: dir.to_owned(),
        store,
        monitor,
        serving,
    };
    event_loop(state, commands, requests)
}

/// Where a system search's result chosen here goes: to the window, which
/// this process starts with it (`TrayCommand::Open`).
static OPENS: std::sync::OnceLock<UnboundedSender<TrayCommand>> = std::sync::OnceLock::new();

/// Opens message `link` (a system search's result) in the window.
fn open_result(link: String) {
    if let Some(request) = super::launch::request(&link) {
        super::launch::push(request);
    }
    if let Some(opens) = OPENS.get() {
        let _ = opens.unbounded_send(TrayCommand::Open);
    }
}

/// What handing over or quitting ends.
struct State {
    dir: PathBuf,
    store: Arc<Store>,
    monitor: Monitor,
    /// The socket, and the instance lock.
    serving: instance::Serving,
}

impl State {
    /// Stops checking, lets go of the socket and, for `Open`, starts the
    /// window's process, calling `before_spawn` just before (or once done,
    /// without one). The caller exits after.
    fn finish(self, command: TrayCommand, before_spawn: impl FnOnce()) {
        self.monitor.stop_and_wait(CHECK_WAIT);
        // Quitting for good: a push doesn't start it again.
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        if command == TrayCommand::Quit {
            crate::manage::unified_push::quitting(&self.store);
        }
        self.store.flush();
        // The window's process takes the lock as soon as it starts.
        self.serving.stop();
        // What later launches (or tapped notifications) asked to open goes to
        // the window's process through a private handover file inside the data
        // directory rather than command-line arguments.
        if matches!(command, TrayCommand::Open | TrayCommand::Widget) {
            if command == TrayCommand::Widget {
                super::launch::push("picacho://widget/panel".to_owned());
            }
            let pending = super::launch::take();
            if let Err(e) = super::launch::save_pending(&self.dir, &pending) {
                eprintln!("Picacho: could not hand over pending requests: {e}");
            }
            let args: Vec<std::ffi::OsString> =
                vec![DATA_DIR_FLAG.into(), self.dir.into_os_string()];
            // A launch's token, so the window comes forward and the
            // launcher stops showing Picacho as starting once it's open.
            let activation = instance::take_activation();
            before_spawn();
            if let Err(e) = spawn(&args, activation.as_deref(), false) {
                eprintln!("Picacho: could not open the mail window: {e}");
            }
        } else {
            // Quitting: no count left in the dock, and not started again
            // for a push.
            super::badge::clear_now();
            #[cfg(any(target_os = "linux", target_os = "freebsd"))]
            super::push_activation::forget(&self.dir);
            before_spawn();
        }
    }
}

/// Linux and BSD: the tray and the socket have threads of their own, so the
/// main thread only waits for a request.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn event_loop(
    state: State,
    commands: UnboundedSender<TrayCommand>,
    mut requests: futures::channel::mpsc::UnboundedReceiver<TrayCommand>,
) -> anyhow::Result<()> {
    // Started at sign-in, this may come before the panel's tray.
    let tray = tray::create_patient(commands);
    tray::follow(&state.store);
    // Switching workspaces is done here; anything else ends the process.
    let command = loop {
        match futures::executor::block_on(requests.next()) {
            Some(TrayCommand::Workspace(id)) => {
                crate::manage::workspaces::Workspaces::switch_in(&state.store, id)
            }
            Some(TrayCommand::Refresh) => tray::apply(),
            command => break command.unwrap_or(TrayCommand::Quit),
        }
    };
    // Opening can take a moment (a check under way finishes first): the
    // icon pulses meanwhile, so the click is seen to have done something.
    if command != TrayCommand::Quit
        && let Some(tray) = &tray
    {
        tray.opening();
    }
    // The icon goes before the window starts: it may show one of its own.
    state.finish(command, move || drop(tray));
    Ok(())
}

/// macOS and Windows: the tray icon needs the system's event loop on the
/// main thread, where its counts and workspaces are updated and workspaces
/// switched too. On macOS the process has no Dock icon, and opening Picacho
/// from Finder or the Dock while it runs reaches it as a reopen.
#[cfg(any(target_os = "macos", windows))]
fn event_loop(
    state: State,
    commands: UnboundedSender<TrayCommand>,
    mut requests: futures::channel::mpsc::UnboundedReceiver<TrayCommand>,
) -> anyhow::Result<()> {
    use tao::{
        event::{Event, StartCause},
        event_loop::{ControlFlow, EventLoopBuilder},
    };
    #[allow(unused_mut)]
    let mut event_loop = EventLoopBuilder::<TrayCommand>::with_user_event().build();
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }
    // A message chosen in Spotlight opens the window on it. tao's
    // delegate (made with the event loop) handles other activities.
    #[cfg(target_os = "macos")]
    {
        crate::manage::system_search::spotlight::handle_activities(
            c"TaoAppDelegateParent",
            open_result,
        );
    }
    let proxy = event_loop.create_proxy();
    crate::sys::thread::Builder::new()
        .name("picacho-requests".into())
        .spawn(move || {
            while let Some(command) = futures::executor::block_on(requests.next()) {
                if proxy.send_event(command).is_err() {
                    break;
                }
            }
        })?;
    // The tooltip's count and the workspace menu follow the snapshots the
    // monitor publishes (`TrayCommand::Refresh`).
    tray::follow(&state.store);
    let mut state = Some(state);
    // Kept for its `Drop`, which removes the icon.
    let mut tray: Option<tray::Tray> = None;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        let command = match event {
            Event::NewEvents(StartCause::Init) => {
                tray = tray::create(commands.clone());
                None
            }
            #[cfg(target_os = "macos")]
            Event::Reopen { .. } => Some(TrayCommand::Open),
            #[cfg(target_os = "macos")]
            Event::Opened { urls } => {
                for url in urls {
                    if let Some(req) = super::launch::request(url.as_str()) {
                        super::launch::push(req);
                    }
                }
                Some(TrayCommand::Open)
            }
            // Switched here, as the window would: a quick write, whose
            // snapshot then updates the tray.
            Event::UserEvent(TrayCommand::Workspace(id)) => {
                if let Some(state) = &state {
                    crate::manage::workspaces::Workspaces::switch_in(&state.store, id);
                }
                None
            }
            Event::UserEvent(TrayCommand::Refresh) => {
                tray::apply();
                None
            }
            Event::UserEvent(command) => Some(command),
            _ => None,
        };
        if let Some(command) = command {
            // The icon goes first: the window may show one of its own.
            drop(tray.take());
            if let Some(state) = state.take() {
                state.finish(command, || {});
            }
            std::process::exit(0);
        }
    })
}

/// Starts Picacho again as a process of its own with `args`: the window's
/// or this one's. It outlives the process starting it. `activation` is the
/// desktop's activation token for the window it opens (see `instance`).
/// `quiet`: its standard error goes nowhere (it logs to its own file).
fn spawn(args: &[OsString], activation: Option<&str>, quiet: bool) -> std::io::Result<()> {
    use std::process::{Command, Stdio};
    const TOKEN: &str = "XDG_ACTIVATION_TOKEN";
    // From an AppImage, the AppImage file: the folder it mounts for this
    // process is gone once this process ends.
    let exe = crate::display::appimage::launcher()?;
    // In a Flatpak, a child ends with the sandbox of the process that
    // started it; the portal starts it in a sandbox of its own instead.
    let mut command = if std::env::var_os("FLATPAK_ID").is_some() {
        let mut command = Command::new("flatpak-spawn");
        if let Some(token) = activation {
            command.arg(format!("--env={TOKEN}={token}"));
        }
        command.arg(exe);
        command
    } else {
        let mut command = Command::new(exe);
        if let Some(token) = activation {
            command.env(TOKEN, token);
        }
        command
    };
    // Startup tokens this process inherited belong to a launch long done.
    if activation.is_none() {
        command.env_remove(TOKEN);
    }
    command
        .env_remove("DESKTOP_STARTUP_ID")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null());
    if quiet {
        command.stderr(Stdio::null());
    }
    #[cfg(unix)]
    {
        // Not ended with the terminal (or session) that started Picacho.
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    command.spawn().map(drop)
}

/// Where the command line answers a request itself, no Picacho running:
/// with the store it opened (and a backend, for a check), while it holds
/// the socket for as long as that takes.
struct HereHost {
    backend: Arc<Backend>,
    /// The window was asked for meanwhile (a launch, or `compose`).
    opened: Arc<AtomicBool>,
    /// Held while checking: another command's check waits, then finds
    /// what this one fetched already in the cache (not announced twice).
    checking: std::sync::Mutex<()>,
    /// Accounts whose drafts a program changed: taken to their servers
    /// once this process is done answering (`Headless::close`).
    drafts: std::sync::Mutex<std::collections::BTreeSet<String>>,
}

impl HereHost {
    /// Takes the drafts programs changed to their servers, each account's
    /// once (an account that can't sign in is tried once, as `picacho sync`
    /// would; failing, it waits for the window's next draft sync).
    fn upload_drafts(&self) {
        let accounts = std::mem::take(&mut *self.drafts.lock().unwrap_or_else(|e| e.into_inner()));
        for id in accounts {
            if let Some(Err(e)) = background::upload_drafts(&self.backend, &id) {
                eprintln!("Picacho: drafts will reach the server later: {e:#}");
            }
        }
    }

    /// Checks `ids` now, telling `each` of every account as it's done,
    /// until `cancel` says so (between accounts).
    fn check(
        &self,
        ids: Option<Vec<String>>,
        each: Option<&automation::OnAccount>,
        cancel: Option<&automation::Cancel>,
    ) -> Reply {
        let _checking = self.checking.lock().unwrap_or_else(|e| e.into_inner());
        let announce: background::Announce = Box::new(super::notify::announce);
        let accounts = background::check_now_reporting(
            self.backend.clone(),
            ids.as_deref(),
            &announce,
            each,
            cancel,
        );
        if cancel.is_some_and(automation::Cancel::is_cancelled) {
            return Reply::failed(Failure::Cancelled, "");
        }
        Reply::Synced { accounts }
    }
}

impl automation::Host for HereHost {
    fn store(&self) -> &Store {
        &self.backend.store
    }
    fn answerer(&self) -> automation::Answerer {
        automation::Answerer::CommandLine
    }
    fn lock(&self) -> Reply {
        automation::lock_without_window(&self.backend.store)
    }
    fn sync(&self, ids: Option<Vec<String>>) -> Reply {
        self.check(ids, None, None)
    }
    fn sync_reporting(
        &self,
        ids: Option<Vec<String>>,
        each: &automation::OnAccount,
        cancel: &automation::Cancel,
    ) -> Reply {
        self.check(ids, Some(each), Some(cancel))
    }
    fn open(&self, request: String) -> bool {
        super::launch::push(request);
        self.opened.store(true, Ordering::Release);
        true
    }
    /// Drafts are written here without opening the window.
    fn backend(&self) -> Option<&Backend> {
        Some(&self.backend)
    }
    /// Noted, and taken to the server before this process ends.
    fn drafts_changed(&self, account: &str) {
        self.drafts
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(account.to_owned());
    }
    /// Mail a program triaged: the widgets' counts follow before this
    /// process ends (`unread` reads them while Picacho isn't running).
    fn mail_changed(&self, _accounts: &[String]) {
        crate::manage::widgets::publish(&self.backend.store);
    }
    /// An event a program wrote: the widgets' agenda follows before this
    /// process ends (saving it only asked for that soon).
    fn calendar_changed(&self) {
        crate::manage::widgets::publish(&self.backend.store);
    }
}

/// Picacho answered from this process (the command line's), none running
/// on its data directory: the store opened once, and the socket held so
/// launches and other commands still reach a Picacho, for as long as this
/// lasts (one request, `answer_here`, or a program's session). A launch
/// that asks for the window meanwhile (or `compose`) opens it once this
/// is closed, as the background process hands over.
pub struct Headless {
    dir: PathBuf,
    store: Arc<Store>,
    host: Arc<HereHost>,
    opened: Arc<AtomicBool>,
    serving: instance::Serving,
}

impl Headless {
    /// Opens the store on `dir` and takes its socket. `Ok(None)` when a
    /// Picacho started first: ask it instead.
    pub fn open(dir: &Path) -> anyhow::Result<Option<Headless>> {
        let Some(listener) = instance::claim_passing(dir) else {
            return Ok(None);
        };
        let store = match Store::open(dir) {
            Ok(store) => Arc::new(store),
            Err(e) => {
                listener.abandon();
                return Err(e);
            }
        };
        let opened = Arc::new(AtomicBool::new(false));
        let host = Arc::new(HereHost {
            backend: super::ui::plain_backend(store.clone()),
            opened: opened.clone(),
            checking: std::sync::Mutex::new(()),
            drafts: std::sync::Mutex::default(),
        });
        let shown = opened.clone();
        let answering = host.clone();
        let serving = listener.serve(
            move || {
                shown.store(true, Ordering::Release);
                true
            },
            Some(Arc::new(move |request, watch| {
                automation::answer_reporting(&*answering, request, &watch)
            })),
        );
        Ok(Some(Headless {
            dir: dir.to_owned(),
            store,
            host,
            opened,
            serving,
        }))
    }

    /// Answers `asked` here, with the store already open.
    pub fn answer(&self, asked: Asked) -> Reply {
        automation::answer(&*self.host, asked)
    }

    /// Whether the window was asked for meanwhile: it opens once this is
    /// closed.
    pub fn wants_window(&self) -> bool {
        self.opened.load(Ordering::Acquire)
    }

    /// Lets go of the socket and the instance lock, the store's work
    /// saved, and opens the window where it was asked for
    /// (`wants_window`), with what launches asked to open meanwhile.
    pub fn close(self) -> std::io::Result<()> {
        // Drafts programs wrote reach the server now, the socket still
        // held (so no Picacho starts and syncs them alongside); the window
        // opening next syncs them itself.
        if !self.opened.load(Ordering::Acquire) {
            self.host.upload_drafts();
        }
        self.store.flush();
        self.serving.stop();
        if !self.opened.load(Ordering::Acquire) {
            return Ok(());
        }
        let pending = super::launch::take();
        if let Err(e) = super::launch::save_pending(&self.dir, &pending) {
            eprintln!("Picacho: could not hand over pending requests: {e}");
        }
        let args: Vec<OsString> = vec![DATA_DIR_FLAG.into(), self.dir.into_os_string()];
        spawn(&args, instance::take_activation().as_deref(), false)
    }
}

/// Answers `asked` in this process (the command line's), Picacho not
/// running on `dir`: as the background process would, holding the socket
/// meanwhile so launches and other commands still reach a Picacho. A
/// launch that asked for the window meanwhile (or `compose`) opens it
/// once done, as the background process hands over. `Ok(None)` when a
/// Picacho started first: ask it instead.
pub fn answer_here(dir: &Path, asked: Asked) -> anyhow::Result<Option<Reply>> {
    let Some(headless) = Headless::open(dir)? else {
        return Ok(None);
    };
    let reply = headless.answer(asked);
    if let Err(e) = headless.close() {
        return Ok(Some(Reply::failed(Failure::Unavailable, e.to_string())));
    }
    Ok(Some(reply))
}

/// Makes sure a Picacho runs on `dir`, starting the background process
/// (`run_ensured`) when none does, and waiting up to `wait` for it to
/// answer. False when none answers by then (one that can't run in the
/// background: a database only a security key opens, say).
pub fn ensure_background(dir: &Path, wait: Duration) -> bool {
    // The command line answering by itself for a while doesn't count: the
    // background process started now takes over once it lets go.
    if instance::lasting(dir) {
        return true;
    }
    let args: Vec<OsString> = vec![FLAG.into(), dir.as_os_str().to_owned(), ENSURE_FLAG.into()];
    // Its standard error isn't the command line's: a program reading
    // that to its end would wait for the background process to end.
    if let Err(e) = spawn(&args, None, true) {
        eprintln!("Picacho: could not start in the background: {e}");
        return false;
    }
    let start = web_time::Instant::now();
    while start.elapsed() < wait {
        crate::sys::thread::sleep(ENSURE_EVERY);
        if instance::running(dir) {
            return true;
        }
    }
    false
}

/// Opens Picacho on the profile in `dir` as a process of its own (Settings
/// → Backup & Sync): a Picacho already running it shows its window.
pub fn open_profile(dir: &Path) -> std::io::Result<()> {
    spawn(
        &[DATA_DIR_FLAG.into(), dir.as_os_str().to_owned()],
        None,
        false,
    )
}

/// Starts the background process for `dir`, as the window's process quits.
pub(super) fn start(dir: &Path) -> std::io::Result<()> {
    spawn(&[FLAG.into(), dir.as_os_str().to_owned()], None, false)
}
