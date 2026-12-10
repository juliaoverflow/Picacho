//! The desktop app's life beyond its windows.
//!
//! Closing Picacho's last window quits this process. When Picacho keeps
//! running in the background (Settings → General), it then starts the
//! small background process (`resident`), which checks mail without any of
//! the window's memory, shows the tray icon, and starts this process again
//! to open the window.
//!
//! The shell owns what outlives a window here: the backend (accounts'
//! connections, sessions and locks, shared with each new window), the tray
//! icon when Settings shows it with a window open, and the socket later
//! launches and the command line reach (`instance`).
use super::*;
use crate::display::{
    instance, resident,
    tray::{self, Tray, TrayCommand},
};
use crate::manage::automation::{self, Failure, Reply};
use crate::manage::background;
use futures::{StreamExt, channel::mpsc::UnboundedSender};
use std::sync::mpsc::SyncSender;

/// What the command line asks of the window, done on the main thread.
enum CliJob {
    Lock(SyncSender<Reply>),
    /// The accounts to check (all of them for `None`).
    Sync(
        Option<Vec<String>>,
        SyncSender<Reply>,
        // Who hears of each account as it's done, and what cancels it.
        Option<(automation::OnAccount, automation::Cancel)>,
    ),
    /// The drafts the person has before them (`Host::drafts_in_use`).
    DraftsInUse(SyncSender<HashSet<String>>),
    /// A program wrote, changed or deleted one of this account's drafts.
    DraftsChanged(String),
    /// A program marked, moved or snoozed some of these accounts' mail.
    MailChanged(Vec<String>),
    /// A program added or changed an event.
    CalendarChanged,
}

/// How long the command line's Lock waits for the window.
const LOCK_WAIT: std::time::Duration = std::time::Duration::from_secs(10);
/// How long a check the command line asked for may take.
const SYNC_WAIT: std::time::Duration = std::time::Duration::from_secs(15 * 60);
/// How often a check asked for looks whether it was cancelled while it
/// waits for the window.
const CANCEL_EVERY: std::time::Duration = std::time::Duration::from_millis(100);
/// How long the command line waits for the window to say which drafts the
/// person has before them: past it, a draft isn't changed.
const DRAFTS_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

/// Where the command line's requests are answered while the window's
/// process runs: unread counts and searches from the store (on the
/// request's own thread), the rest by the window.
struct WindowHost {
    store: Arc<Store>,
    /// The window's backend: drafts are written with it, off the window's
    /// thread.
    backend: Arc<Backend>,
    commands: UnboundedSender<TrayCommand>,
    jobs: UnboundedSender<CliJob>,
}

impl WindowHost {
    /// Asks the window for `job`, waiting up to `wait` for its answer.
    fn ask(
        &self,
        job: impl FnOnce(SyncSender<Reply>) -> CliJob,
        wait: std::time::Duration,
    ) -> Reply {
        let (reply, answer) = std::sync::mpsc::sync_channel(1);
        if self.jobs.unbounded_send(job(reply)).is_err() {
            return Reply::failed(Failure::Unavailable, "");
        }
        answer
            .recv_timeout(wait)
            .unwrap_or_else(|_| Reply::failed(Failure::Unavailable, ""))
    }

    /// As `ask`, no longer waiting once `cancel` says so.
    fn ask_cancellable(
        &self,
        job: impl FnOnce(SyncSender<Reply>) -> CliJob,
        wait: std::time::Duration,
        cancel: &automation::Cancel,
    ) -> Reply {
        let (reply, answer) = std::sync::mpsc::sync_channel(1);
        if self.jobs.unbounded_send(job(reply)).is_err() {
            return Reply::failed(Failure::Unavailable, "");
        }
        let deadline = std::time::Instant::now() + wait;
        loop {
            let left = deadline.saturating_duration_since(std::time::Instant::now());
            match answer.recv_timeout(left.min(CANCEL_EVERY)) {
                Ok(reply) => return reply,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) if !left.is_zero() => {
                    if cancel.is_cancelled() {
                        return Reply::failed(Failure::Cancelled, "");
                    }
                }
                Err(_) => return Reply::failed(Failure::Unavailable, ""),
            }
        }
    }
}

impl automation::Host for WindowHost {
    fn store(&self) -> &Store {
        &self.store
    }
    fn answerer(&self) -> automation::Answerer {
        automation::Answerer::Window
    }
    fn lock(&self) -> Reply {
        self.ask(CliJob::Lock, LOCK_WAIT)
    }
    fn sync(&self, ids: Option<Vec<String>>) -> Reply {
        self.ask(|reply| CliJob::Sync(ids, reply, None), SYNC_WAIT)
    }
    /// Cancelled, it's no longer waited for and the window forgets it
    /// (the inbox checks it started finish as Refresh's would).
    fn sync_reporting(
        &self,
        ids: Option<Vec<String>>,
        each: &automation::OnAccount,
        cancel: &automation::Cancel,
    ) -> Reply {
        let watched = (each.clone(), cancel.clone());
        self.ask_cancellable(
            |reply| CliJob::Sync(ids, reply, Some(watched)),
            SYNC_WAIT,
            cancel,
        )
    }
    fn open(&self, request: String) -> bool {
        crate::display::launch::push(request);
        self.commands.unbounded_send(TrayCommand::Open).is_ok()
    }
    fn backend(&self) -> Option<&Backend> {
        Some(&self.backend)
    }
    fn drafts_in_use(&self) -> Option<HashSet<String>> {
        let (reply, answer) = std::sync::mpsc::sync_channel(1);
        self.jobs.unbounded_send(CliJob::DraftsInUse(reply)).ok()?;
        answer.recv_timeout(DRAFTS_WAIT).ok()
    }
    fn drafts_changed(&self, account: &str) {
        let _ = self
            .jobs
            .unbounded_send(CliJob::DraftsChanged(account.to_owned()));
    }
    fn mail_changed(&self, accounts: &[String]) {
        let _ = self
            .jobs
            .unbounded_send(CliJob::MailChanged(accounts.to_vec()));
    }
    fn calendar_changed(&self) {
        let _ = self.jobs.unbounded_send(CliJob::CalendarChanged);
    }
}

/// Does what the command line asked of the window.
fn cli_job(job: CliJob, cx: &mut App) {
    let Some(shell) = cx.try_global::<Shell>() else {
        // Dropping the job tells the command line Picacho is unavailable.
        return;
    };
    let view = shell.view.as_ref().and_then(|v| v.upgrade());
    let store = shell.backend.store.clone();
    let windows = cx.windows();
    let window = shell
        .main
        .filter(|main| windows.iter().any(|w| w.window_id() == main.window_id()))
        .or_else(|| windows.first().copied());
    match job {
        CliJob::Lock(reply) => {
            let answer = match (view, window) {
                (Some(view), Some(window)) => window
                    .update(cx, |_, w, cx| {
                        view.update(cx, |this, cx| this.cli_lock(w, cx))
                    })
                    .unwrap_or_else(|_| automation::lock_without_window(&store)),
                // No window shows mail: the next opens locked.
                _ => automation::lock_without_window(&store),
            };
            let _ = reply.try_send(answer);
        }
        CliJob::Sync(ids, reply, each) => match view {
            Some(view) => view.update(cx, |this, cx| this.cli_sync(ids, reply, each, cx)),
            None => {
                let _ = reply.try_send(Reply::failed(Failure::Unavailable, ""));
            }
        },
        // No view, no composer: none is before the person.
        CliJob::DraftsInUse(reply) => {
            let in_use = view
                .map(|view| view.read(cx).cli_drafts_in_use(cx))
                .unwrap_or_default();
            let _ = reply.try_send(in_use);
        }
        CliJob::DraftsChanged(account) => {
            if let Some(view) = view {
                view.update(cx, |this, cx| this.cli_drafts_changed(&account, cx));
            }
        }
        CliJob::MailChanged(accounts) => {
            if let Some(view) = view {
                view.update(cx, |this, cx| this.cli_mail_changed(&accounts, cx));
            }
        }
        CliJob::CalendarChanged => {
            if let Some(view) = view {
                view.update(cx, |this, cx| this.cli_calendar_changed(cx));
            }
        }
    }
}

pub(super) struct Shell {
    backend: Arc<Backend>,
    /// The main window, while it is open.
    main: Option<AnyWindowHandle>,
    /// The latest main window's view. It may outlive its window while a
    /// detached window (Settings, a message) still draws from it.
    view: Option<WeakEntity<MailApp>>,
    /// The main window is being opened (windows open once the current
    /// update is over), so asking again doesn't open a second one.
    opening: bool,
    /// The last window closed and the background process takes over once
    /// this one has quit.
    hand_over: bool,
    tray: TrayState,
    /// Bumped for each tray being created, so a creation that finishes
    /// after the tray was no longer wanted is dropped.
    tray_generation: u64,
    /// Where the tray and later launches send their requests.
    commands: UnboundedSender<TrayCommand>,
    /// The single-instance socket and lock: the socket removed as the app
    /// quits, the lock let go of once the cache is saved.
    instance: Option<instance::Serving>,
}

enum TrayState {
    Hidden,
    /// Being registered off the main thread (Linux's session bus).
    #[cfg_attr(not(any(target_os = "linux", target_os = "freebsd")), allow(dead_code))]
    Creating(u64),
    /// Kept for its `Drop`, which removes the icon.
    Shown(#[allow(dead_code)] Tray),
    /// This desktop has no tray; asked again once the icon was not wanted
    /// for a while (a tray may have appeared since).
    Unavailable,
}

impl Global for Shell {}

/// Sets up the shell and opens the main window. `listener` answers later
/// launches of Picacho.
pub(super) fn launch(store: Arc<Store>, listener: Option<instance::Listener>, cx: &mut App) {
    let backend = new_backend(store);
    let (commands, mut requests) = futures::channel::mpsc::unbounded::<TrayCommand>();
    let (jobs, mut cli_jobs) = futures::channel::mpsc::unbounded::<CliJob>();
    let instance = listener.map(|listener| {
        let launches = commands.clone();
        let host = Arc::new(WindowHost {
            store: backend.store.clone(),
            backend: backend.clone(),
            commands: commands.clone(),
            jobs,
        });
        listener.serve(
            move || launches.unbounded_send(TrayCommand::Open).is_ok(),
            Some(Arc::new(move |request, watch| {
                automation::answer_reporting(&*host, request, &watch)
            })),
        )
    });
    // The command line's requests of the window, for as long as the app runs.
    cx.spawn(async move |cx| {
        while let Some(job) = cli_jobs.next().await {
            cx.update(|cx| cli_job(job, cx));
        }
    })
    .detach();
    // The login item follows the app should it have moved (an update, an
    // AppImage elsewhere).
    if background::starts_at_login(&backend.store) {
        let dir = backend.store.path.clone();
        cx.background_executor()
            .spawn(async move { crate::display::autostart::refresh(&dir) })
            .detach();
    }
    // The tray's counts follow the widget snapshots, and so does the app
    // icon's (the Dock's and taskbar's on the main thread).
    tray::follow(&backend.store);
    crate::display::badge::attach(cx);
    crate::display::badge::start(&backend.store);
    // JMAP accounts' changes pushed through the desktop's UnifiedPush
    // distributor (instant notifications, Settings → General).
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    crate::manage::unified_push::start(&backend, crate::display::push_activation::set);
    // Microsoft 365, Outlook and Gmail accounts' pushes (and on Windows and
    // macOS, JMAP's) through a self-hosted push relay, where one is set.
    crate::manage::backend::relay_push::start(&backend);
    // The CalDAV/CardDAV server for apps on this computer, while turned
    // on (Settings → Connected Apps).
    crate::manage::backend::dav_server::start(backend.clone());
    // Mail in Spotlight or Windows Search, when turned on (Settings → Privacy).
    crate::manage::system_search::start(backend.store.clone(), |link| {
        if let Some(request) = crate::display::launch::request(&link) {
            crate::display::launch::push(request);
        }
    });
    cx.set_global(Shell {
        backend,
        main: None,
        view: None,
        opening: false,
        hand_over: false,
        tray: TrayState::Hidden,
        tray_generation: 0,
        commands,
        instance,
    });
    // Lives as long as the app: the shell keeps a sender.
    cx.spawn(async move |cx| {
        while let Some(command) = requests.next().await {
            cx.update(|cx| match command {
                TrayCommand::Open => open(cx),
                TrayCommand::Widget => {
                    crate::display::launch::push("picacho://widget/panel".to_owned());
                    open(cx);
                }
                TrayCommand::Workspace(id) => switch_workspace(id, cx),
                // macOS's and Windows' tray lives on this, the main, thread.
                TrayCommand::Refresh => tray::apply(),
                TrayCommand::Quit => quit(cx),
            });
        }
    })
    .detach();
    cx.on_window_closed(|cx, _| window_closed(cx)).detach();
    cx.on_app_quit(|cx| {
        shut_down(cx);
        std::future::ready(())
    })
    .detach();
    open(cx);
}

/// Turns a workspace on from the tray: in the window, where one is open.
fn switch_workspace(id: Option<String>, cx: &mut App) {
    let shell = cx.global::<Shell>();
    match shell.view.as_ref().and_then(|v| v.upgrade()) {
        Some(view) => view.update(cx, |this, cx| this.switch_workspace(id, cx)),
        None => crate::manage::workspaces::Workspaces::switch_in(&shell.backend.store, id),
    }
}

/// Whether closing the last window leaves Picacho running in the
/// background (as `window_closed` decides) rather than quitting.
pub(super) fn hands_over(cx: &App) -> bool {
    cx.try_global::<Shell>()
        .is_some_and(|shell| background::enabled(&shell.backend.store) && shell.instance.is_some())
}

/// Brings Picacho's window forward, opening the main window if none is.
pub(super) fn open(cx: &mut App) {
    // What macOS's Share menu left, should it not have opened Picacho.
    #[cfg(target_os = "macos")]
    crate::display::launch::push_waiting_shares();
    let windows = cx.windows();
    let main = cx.global::<Shell>().main;
    let shown = main
        .filter(|main| windows.iter().any(|w| w.window_id() == main.window_id()))
        .or_else(|| windows.first().copied());
    if let Some(window) = shown {
        let _ = window.update(cx, |_, w, _| w.activate_window());
        cx.activate(true);
        // Drawn again, it takes what a later launch asked to open.
        if let Some(view) = cx.global::<Shell>().view.as_ref().and_then(|v| v.upgrade()) {
            view.update(cx, |_, cx| cx.notify());
        }
        return;
    }
    if cx.global::<Shell>().opening {
        return;
    }
    cx.global_mut::<Shell>().opening = true;
    let backend = cx.global::<Shell>().backend.clone();
    let opened = open_main_window(backend, cx);
    cx.spawn(async move |cx| {
        let opened = opened.await;
        cx.update(|cx| {
            cx.global_mut::<Shell>().opening = false;
            match opened {
                Ok((window, view)) => {
                    let shell = cx.global_mut::<Shell>();
                    shell.main = Some(window);
                    shell.view = Some(view);
                }
                Err(e) => {
                    eprintln!("Picacho: could not open the mail window: {e:#}");
                    // Back to the background, or out if there's none to go to.
                    window_closed(cx);
                    return;
                }
            }
            update_tray(cx);
            cx.activate(true);
        })
    })
    .detach();
}

/// Quits from the tray: as the Quit command does, refusing while a message
/// is being sent.
fn quit(cx: &mut App) {
    let app = cx
        .global::<Shell>()
        .view
        .as_ref()
        .and_then(|view| view.upgrade());
    match app {
        Some(app) => app.update(cx, |this, cx| this.quit_app(cx)),
        None => cx.quit(),
    }
}

fn window_closed(cx: &mut App) {
    let windows = cx.windows();
    let shell = cx.global_mut::<Shell>();
    if shell
        .main
        .is_some_and(|main| !windows.iter().any(|w| w.window_id() == main.window_id()))
    {
        shell.main = None;
    }
    if !windows.is_empty() {
        return;
    }
    // The background process needs the socket to be reached by later
    // launches; without one, Picacho just quits.
    shell.hand_over = background::enabled(&shell.backend.store) && shell.instance.is_some();
    if let Some(view) = shell.view.take().and_then(|view| view.upgrade()) {
        view.update(cx, |this, _| this.retire());
    }
    // Quitting at once left the window on screen, frozen, until the process
    // had ended: on Wayland its removal is only sent to the compositor as
    // the event loop next goes to sleep, which a loop told to stop never
    // does. A moment's wait lets it go first; the saving and handing over
    // that quitting does then happen with nothing showing.
    cx.spawn(async move |cx| {
        cx.background_executor().timer(QUIT_AFTER_CLOSE).await;
        cx.update(|cx| {
            // Opened again meanwhile (a launch, the tray): it stays.
            if cx.windows().is_empty() {
                cx.quit();
            }
        });
    })
    .detach();
}

/// How long quitting waits once the last window has closed, so the system
/// takes the window away first (see `window_closed`).
const QUIT_AFTER_CLOSE: std::time::Duration = std::time::Duration::from_millis(50);

/// Shows or hides the tray icon with a window open, as Settings asks. (The
/// background process shows its own.)
pub(super) fn update_tray(cx: &mut App) {
    let Some(shell) = cx.try_global::<Shell>() else {
        return;
    };
    let wanted = background::tray_while_open(&shell.backend.store);
    let shell = cx.global_mut::<Shell>();
    match (&shell.tray, wanted) {
        (TrayState::Hidden, true) => {}
        (TrayState::Hidden | TrayState::Unavailable, false) => {
            shell.tray = TrayState::Hidden;
            return;
        }
        (_, false) => {
            // Dropping it removes the icon.
            shell.tray = TrayState::Hidden;
            return;
        }
        (_, true) => return,
    }
    shell.tray_generation += 1;
    let generation = shell.tray_generation;
    let commands = shell.commands.clone();
    // Linux registers with the tray over the session bus, which must never
    // hold up the window; the other systems add it on the main thread.
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        shell.tray = TrayState::Creating(generation);
        let created = cx
            .background_executor()
            .spawn(async move { tray::create(commands) });
        cx.spawn(async move |cx| {
            let tray = created.await;
            cx.update(|cx| {
                let Some(shell) = cx.try_global::<Shell>() else {
                    return;
                };
                if !matches!(shell.tray, TrayState::Creating(g) if g == generation) {
                    // No longer wanted: dropping `tray` removes it again.
                    return;
                }
                cx.global_mut::<Shell>().tray = match tray {
                    Some(tray) => TrayState::Shown(tray),
                    None => TrayState::Unavailable,
                };
            });
        })
        .detach();
    }
    #[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
    {
        let _ = generation;
        shell.tray = match tray::create(commands) {
            Some(tray) => TrayState::Shown(tray),
            None => TrayState::Unavailable,
        };
    }
}

/// As the app quits: the tray ends, what was set to be saved is, and the
/// background process starts when it takes over.
fn shut_down(cx: &mut App) {
    let window_open = cx
        .global::<Shell>()
        .view
        .as_ref()
        .is_some_and(|view| view.upgrade().is_some());
    let shell = cx.global_mut::<Shell>();
    // First, so a launch meanwhile starts afresh rather than reaching an
    // app that is going away.
    let serving = shell.instance.take();
    if let Some(serving) = &serving {
        instance::release(serving);
    }
    shell.tray = TrayState::Hidden;
    // Events locked while edited are released on their servers (briefly
    // waited for), so no one else waits for the locks' timeouts.
    shell.backend.release_event_locks();
    // Quitting for good: a push doesn't start Picacho again until it runs.
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    if !shell.hand_over {
        crate::manage::unified_push::quitting(&shell.backend.store);
    }
    shell.backend.store.flush();
    // The window does this itself as it quits (`MailApp::new`).
    if !window_open {
        let _ = shell.backend.store.compact_on_quit();
    }
    // Quitting for good: no count left in the dock. (The background
    // process shows its own.)
    if !shell.hand_over {
        crate::display::badge::clear_now();
        // Nor is it started again for a push.
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        crate::display::push_activation::forget(&shell.backend.store.path);
    }
    // The lock goes once the cache is saved: a launch meanwhile waited
    // for it rather than opening the cache beside this process.
    let dir = serving
        .as_ref()
        .and_then(|serving| serving.path().parent())
        .map(std::path::Path::to_owned);
    drop(serving);
    // Last, once the cache is saved and the socket and lock free for it.
    if shell.hand_over
        && let Some(dir) = &dir
        && let Err(e) = resident::start(dir)
    {
        eprintln!("Picacho: could not keep running in the background: {e}");
    }
}
