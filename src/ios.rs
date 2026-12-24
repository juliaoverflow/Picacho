//! Picacho on iOS. The host app (packaging/ios/main.m) calls
//! `picacho_ios_start` when its scene connects, which opens the mail window,
//! then drives frames and the app's lifecycle through gpui-mobile's
//! `gpui_ios_*` functions. The Swift beside it (packaging/ios/*.swift) does
//! what the system offers through its own frameworks, and calls in here.
//!
//! The mail backend is the process's, opened by whichever comes first: the
//! window, a background refresh, or a notification's button, which iOS may
//! each start the app for without the others (a background launch connects
//! no scene, so no window opens).
//!
//! Checking mail in the background. iOS doesn't let apps keep connections
//! open once they leave the screen. While checking in the background is on
//! (Settings → General, on by default), the host asks for background app
//! refresh (BGTaskScheduler); when iOS grants a moment, `background_refresh`
//! does one pass of the background monitor's work (`background::check_once`)
//! and announces new mail. iOS decides how often, by how Picacho is used.
//!
//! Instant notifications (`push`, `manage::apns_push`): accounts whose
//! server pushes are subscribed to Picacho's push relay, which passes their
//! pushes on through APNs; the Notification Service Extension
//! (packaging/ios/NotificationService) checks the account, on the store
//! the app shares with it, and shows what arrived.
//!
//! Notifications go through UserNotifications (Notifications.swift): tapping
//! one opens what it tells of, and its buttons (Mark as Read, Archive,
//! Delete, Reply) act as on the other systems (`notification_action`).
//!
//! Windows (`scenes`): an iPad shows each of Picacho's windows in a scene of
//! its own (main.m keeps them); the mail window is the one opened here, and
//! messages and messages being written may open in windows of their own.

use crate::{
    display,
    manage::{self, backend::Backend, background, store::Store},
};
use gpui_mobile::ios::ffi;
use std::{
    ffi::c_void,
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

mod bridge;
pub(crate) mod cards;
pub(crate) mod keys;
mod push;
mod requests;
pub(crate) mod scenes;

/// The app's managed configuration (an organization's device management
/// sets it), as JSON: read as a policy source. Before anything else, as
/// the policy is read once.
///
/// # Safety
/// `json` is null or points to `len` readable bytes for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_set_managed(json: *const u8, len: usize) {
    guarded("picacho_ios_set_managed", (), move || {
        if json.is_null() || len == 0 {
            return;
        }
        // Safety: as the caller promises.
        let bytes = unsafe { std::slice::from_raw_parts(json, len) };
        if let Ok(text) = std::str::from_utf8(bytes) {
            manage::policy::set_ios_managed(text.to_owned());
        }
    })
}

/// Writes log records to standard error, which Xcode's console and
/// `xcrun devicectl device process launch --console` show.
struct Stderr;

impl log::Log for Stderr {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Info
    }
    fn log(&self, record: &log::Record) {
        if self.enabled(record.metadata()) {
            eprintln!("[{} {}] {}", record.level(), record.target(), record.args());
        }
    }
    fn flush(&self) {}
}

/// Logging and the panic hook, once, for whichever entry point runs first.
fn init() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        static LOGGER: Stderr = Stderr;
        if log::set_logger(&LOGGER).is_ok() {
            log::set_max_level(log::LevelFilter::Info);
        }
        let default_hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            log::error!("panic: {info}");
            default_hook(info);
        }));
    });
}

/// Accounts and mail live in the App Group container the app shares with
/// its Notification Service Extension (moved there from the app's own the
/// first time, `push::data_dir`); Push.swift keeps the folder out of
/// backups before it is opened.
fn data_dir() -> Option<PathBuf> {
    push::data_dir()
}

/// The process's backend, once opened: one store and one set of
/// connections and sessions for the window and the background.
static BACKEND: Mutex<Option<Arc<Backend>>> = Mutex::new(None);

/// The process's backend, opening the store if nothing has yet. A failure
/// isn't kept: the next caller tries again (the Keychain may only open once
/// the device has been unlocked).
fn backend() -> anyhow::Result<Arc<Backend>> {
    let mut opened = BACKEND.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(backend) = &*opened {
        return Ok(backend.clone());
    }
    let path = data_dir().ok_or_else(|| anyhow::anyhow!("no home directory"))?;
    // The store is in the App Group container: iOS ends an app suspended
    // in the middle of writing there, so background time is asked for
    // while it writes.
    manage::store::set_write_activity(Box::new(WriteActivity));
    let store = Arc::new(Store::open(&path)?);
    manage::widgets::publish_soon(store.clone());
    // Mail in Spotlight, when turned on (Settings → Privacy). A result
    // chosen comes through the scene (main.m, `picacho_ios_launch`).
    manage::system_search::start(store.clone(), |_| {});
    let backend = display::new_backend(store);
    // Taps that come before the window is up wait for it; buttons pressed
    // without a window act through `notification_action`.
    display::notify::set_background(display::notify::Background {
        backend: backend.clone(),
        open: None,
    });
    *opened = Some(backend.clone());
    drop(opened);
    // Instant notifications: the push relay as JMAP push's distributor.
    push::opened(&backend);
    // The iPhone's own apps (Contacts, Calendar, Reminders).
    bridge::opened(&backend);
    Ok(backend)
}

/// Background time while the store is written (Push.swift).
struct WriteActivity;
impl manage::store::WriteActivity for WriteActivity {
    fn begin(&self) {
        // Safety: no arguments; Swift moves to the main thread.
        unsafe { picacho_ios_write_begin() };
    }
    fn end(&self) {
        // Safety: as above.
        unsafe { picacho_ios_write_end() };
    }
}

/// The process's backend, if something opened it already.
fn opened_backend() -> Option<Arc<Backend>> {
    BACKEND.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Opens the store and the mail window. Returns false if Picacho could not
/// start; the host then shows nothing rather than an empty window.
#[unsafe(no_mangle)]
pub extern "C" fn picacho_ios_start() -> bool {
    guarded("picacho_ios_start", false, move || {
        init();
        let Some(path) = data_dir() else {
            log::error!("no home directory");
            return false;
        };
        let opened = backend();
        if let Ok(backend) = &opened {
            set_background(background::enabled(&backend.store));
        }
        register_categories();

        // The platform keeps the launch callback for `gpui_ios_did_finish_launching`.
        ffi::gpui_ios_initialize();
        let platform = Rc::new(gpui_mobile::ios::IosPlatform::new());
        let app = gpui::Application::with_platform(display::emoji::platform(platform));
        match opened {
            Ok(backend) => display::run_on(app, backend),
            // A window says why (an encrypted database whose key is gone, say)
            // and offers to try again or start over.
            Err(e) => {
                log::error!("could not open the mail store at {}: {e:#}", path.display());
                display::run_recovery_on(app, path, e, || {
                    let backend = backend()?;
                    set_background(background::enabled(&backend.store));
                    Ok(backend)
                });
            }
        }
        ffi::gpui_ios_did_finish_launching(std::ptr::null_mut());
        !ffi::gpui_ios_get_window().is_null()
    })
}

unsafe extern "C" {
    /// Implemented by `packaging/ios/WidgetBridge.swift`: writes the widget
    /// snapshot into the shared App Group container and asks WidgetKit to
    /// reload Picacho's home-screen widget timelines.
    fn picacho_ios_publish_widgets(json: *const u8, len: usize);
    /// Notifications.swift: shows a notification, described by JSON (see
    /// `notify`).
    fn picacho_ios_notify(json: *const u8, len: usize);
    /// Notifications.swift: takes back the notification of a key (UTF-8),
    /// where it's still shown.
    fn picacho_ios_withdraw_notification(key: *const u8, len: usize);
    /// Notifications.swift: the notification categories, by JSON (see
    /// `register_categories`).
    fn picacho_ios_notification_categories(json: *const u8, len: usize);
    /// Notifications.swift: the number on Picacho's Home Screen icon (0:
    /// none).
    fn picacho_ios_set_badge(count: isize);
    /// Notifications.swift: the notifications scheduled for the next
    /// delivery, by JSON (see `schedule_delivery`): those scheduled before
    /// under its prefix are taken away first.
    fn picacho_ios_schedule_notifications(json: *const u8, len: usize);
    /// Accessibility.swift: says the `len` bytes of UTF-8 at `text` to
    /// VoiceOver (copied before it returns), ahead of what it is saying if
    /// `assertive`.
    fn picacho_ios_announce(text: *const u8, len: usize, assertive: bool);
    /// BackgroundRefresh.swift: asks for background app refresh, or stops.
    fn picacho_ios_set_background(on: bool);
    /// Verify.swift: shows Proton's verification page at `url` for request
    /// `id`, under `title`; false if it couldn't be shown.
    fn picacho_ios_verify_start(
        id: i32,
        url: *const u8,
        len: usize,
        title: *const u8,
        title_len: usize,
    ) -> bool;
    /// Verify.swift: closes request `id`'s page, if it still shows.
    fn picacho_ios_verify_close(id: i32);
    /// DefaultMailApp.swift: opens Picacho's page in the Settings app.
    fn picacho_ios_open_app_settings();
    /// Push.swift: asks iOS for background time while the store is
    /// written, and gives it back.
    fn picacho_ios_write_begin();
    fn picacho_ios_write_end();
    /// Print.swift: whether this device prints
    /// (`UIPrintInteractionController.isPrintingAvailable`).
    fn picacho_ios_print_available() -> bool;
    /// Print.swift: shows the system's print dialog
    /// (`UIPrintInteractionController`) for the `len` bytes of PDF at `pdf`
    /// (copied before it returns), as print job `title`, turned to
    /// landscape if `landscape`: a `print_answer`.
    fn picacho_ios_print(
        pdf: *const u8,
        len: usize,
        title: *const u8,
        title_len: usize,
        landscape: bool,
    ) -> i32;
}

/// `picacho_ios_print`'s answers (Print.swift's `PicachoPrintAnswer`).
mod print_answer {
    pub const SHOWN: i32 = 0;
    pub const UNAVAILABLE: i32 = 1;
    pub const NO_WINDOW: i32 = 2;
    pub const UNPRINTABLE: i32 = 3;
}

/// Whether this device prints, once asked: AirPrint is there or not for
/// the app's life.
static PRINT_AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

/// Whether the system can print here, so Print is offered. Asked of UIKit
/// once; cheap after (the interface asks as it draws).
pub fn print_available() -> bool {
    // Safety: no pointers; Swift moves to the main thread.
    *PRINT_AVAILABLE.get_or_init(|| unsafe { picacho_ios_print_available() })
}

/// Shows the system's print dialog (`UIPrintInteractionController`, over
/// the window in front) for `pdf`, as print job `job`, turned as its pages
/// (`landscape`). Returns once the dialog is showing: the print system
/// reports on the job itself. From any thread but the main one, which it
/// waits for.
pub fn print_pdf(pdf: &[u8], job: &str, landscape: bool) -> anyhow::Result<()> {
    anyhow::ensure!(
        !pdf.is_empty(),
        t!("html-print-couldnt-show-the-print-dialog")
    );
    // Safety: `pdf` and `job` are valid for the call; Swift copies both
    // before it returns.
    let answer =
        unsafe { picacho_ios_print(pdf.as_ptr(), pdf.len(), job.as_ptr(), job.len(), landscape) };
    match answer {
        print_answer::SHOWN => Ok(()),
        print_answer::UNAVAILABLE => {
            anyhow::bail!(t!("html-print-printing-isnt-available-on-this-device"))
        }
        print_answer::NO_WINDOW => anyhow::bail!(t!("html-print-open-picacho-to-print")),
        print_answer::UNPRINTABLE => anyhow::bail!(t!("html-print-the-pdf-cant-be-printed")),
        _ => anyhow::bail!(t!("html-print-couldnt-show-the-print-dialog")),
    }
}

/// Opens Picacho's page in the Settings app, where iOS offers it as the
/// default mail app (Default Mail App). From any thread.
pub fn open_app_settings() {
    // Safety: no pointers; Swift moves to the main thread.
    unsafe { picacho_ios_open_app_settings() };
}

/// Copies `json` into the iOS App Group container and reloads WidgetKit.
pub fn publish_widgets(json: &str) {
    // Safety: `json` points to `json.len()` valid UTF-8 bytes for the call's duration.
    unsafe { picacho_ios_publish_widgets(json.as_ptr(), json.len()) };
}

/// Says `text` to VoiceOver while it runs and Picacho is in front
/// (`display::announce`). From any thread.
pub fn announce(text: &str, assertive: bool) {
    if text.is_empty() {
        return;
    }
    // Safety: `text` points to `text.len()` valid UTF-8 bytes for the call's
    // duration; Swift copies them before it returns.
    unsafe { picacho_ios_announce(text.as_ptr(), text.len(), assertive) };
}

/// Shows `count` on Picacho's Home Screen icon, or no badge for none
/// (`display::badge`). From any thread.
pub fn set_badge(count: usize) {
    let count = isize::try_from(count).unwrap_or(isize::MAX);
    // Safety: no pointers; Swift moves to the notification center.
    unsafe { picacho_ios_set_badge(count) };
}

/// Shows a notification. `key` picks it: one with the same key replaces it
/// (a newer announcement for an account replaces the last). Tapping it
/// opens Picacho and hands `target` (`notify::Target`'s JSON; empty for
/// none) back through `picacho_ios_notification_tapped`; `category` names
/// its buttons (`notify::categories`), whose presses reach
/// `picacho_ios_notification_action`.
pub fn notify(key: &str, title: &str, subtitle: &str, body: &str, target: &str, category: &str) {
    let json = serde_json::json!({
        "id": key,
        "title": title,
        "subtitle": subtitle,
        "body": body,
        "target": target,
        "category": category,
        // Grouped by account, as Android groups them.
        "thread": subtitle,
    })
    .to_string();
    // In the Notification Service Extension, what a push announced is
    // shown in its place (`push`).
    if push::capture(&json) {
        return;
    }
    // Safety: `json` is valid for the call; Swift copies what it keeps.
    unsafe { picacho_ios_notify(json.as_ptr(), json.len()) };
}

/// Takes back the notification of key `key` (as `notify` showed it), on
/// screen or in the Notification Center.
pub fn withdraw(key: &str) {
    // Safety: `key` is valid for the call; Swift copies what it keeps.
    unsafe { picacho_ios_withdraw_notification(key.as_ptr(), key.len()) };
}

/// Schedules the next delivery's announcement (`delivery::plan_next`)
/// with iOS, one notification an account at the delivery's time, worded
/// as new mail is (`notify::new_mail_note`); `None` takes any scheduled
/// before away. iOS shows them whether Picacho runs then or not: it wakes
/// Picacho when it chooses, not at a delivery. Handed over whole each
/// time, replacing what any process (the app, the Notification Service
/// Extension) scheduled before.
pub fn schedule_delivery(store: &Store, plan: Option<manage::delivery::Planned>) {
    let hide_codes = manage::local_ai::otp_enabled(store);
    let notes: Vec<serde_json::Value> = plan
        .iter()
        .flat_map(|p| p.mail.iter().map(move |(a, mail)| (p.at, a, mail)))
        .filter_map(|(at, a, mail)| {
            let latest = mail.first()?;
            // A code in a subject never shows on the lock screen: told by
            // its shape, as no model is loaded for this.
            let subject = if hide_codes {
                let codes = manage::local_ai::otp::codes_to_hide(None, &latest.subject, "");
                manage::local_ai::otp::mask(&latest.subject, &codes).into_owned()
            } else {
                latest.subject.clone()
            };
            let ids: Vec<&str> = mail.iter().map(|m| m.id.as_str()).collect();
            let note = display::notify::new_mail_note(
                &a.email,
                &a.id,
                &latest.id,
                &ids,
                (&latest.sender, &subject),
                mail.len(),
            );
            Some(serde_json::json!({
                "id": format!("{DELIVERY_PREFIX}{}", a.id),
                "title": note.title,
                "subtitle": a.email,
                "body": note.body,
                "target": serde_json::to_string(&note.target).ok()?,
                "category": note.category(),
                "thread": a.email,
                "at": at,
            }))
        })
        .collect();
    let json = serde_json::json!({ "prefix": DELIVERY_PREFIX, "notes": notes }).to_string();
    // Safety: `json` is valid for the call; Swift copies what it keeps.
    unsafe { picacho_ios_schedule_notifications(json.as_ptr(), json.len()) };
}

/// The ids of scheduled delivery announcements begin with this; one an
/// account. Notifications.swift keeps them from showing while Picacho is
/// in front, where the delivered mail shows in the list.
const DELIVERY_PREFIX: &str = "picacho-delivery:";

/// Picacho is leaving the screen (BackgroundRefresh.swift's `schedule`,
/// off the main thread): the next delivery's announcement is scheduled
/// with iOS as things are now, since Picacho may not run again by then.
#[unsafe(no_mangle)]
pub extern "C" fn picacho_ios_left_screen() {
    guarded("picacho_ios_left_screen", (), move || {
        init();
        if let Ok(backend) = backend() {
            manage::delivery::reschedule(&backend);
        }
    })
}

/// Tells the Swift side which buttons each category of notification has
/// (at launch, and again when the language changes: the buttons' words).
pub fn register_categories() {
    let categories: Vec<_> = display::notify::categories()
        .iter()
        .map(|(id, buttons)| {
            serde_json::json!({
                "id": id,
                "actions": buttons.iter().map(|(key, label)| serde_json::json!({
                    "id": key,
                    "title": label,
                    "destructive": *key == "trash",
                    // Reply opens Picacho to write; the others act without.
                    "foreground": display::notify::quick_change(key).is_none()
                        && !display::notify::is_reminder_action(key),
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let json = serde_json::Value::from(categories).to_string();
    // Safety: `json` is valid for the call.
    unsafe { picacho_ios_notification_categories(json.as_ptr(), json.len()) };
}

/// Turns checking in the background on or off (Settings): asks iOS for
/// background app refresh, or stops asking.
pub fn set_background(on: bool) {
    // Safety: no pointers.
    unsafe { picacho_ios_set_background(on) };
}

/// Shows Proton's human verification page at `url` in a sheet over the app
/// (Verify.swift) and waits until it passes, `Some((token, type))`, or is
/// closed, `None`.
pub fn verify(url: &str, cancel: &AtomicBool) -> anyhow::Result<Option<(String, String)>> {
    use requests::{Request, Waited};
    let request = Request::new();
    let id = request.id();
    let title = t!("ios-verify-that-its-you");
    // Safety: `url` and `title` are valid for the call; Swift copies them.
    let shown = unsafe {
        picacho_ios_verify_start(id, url.as_ptr(), url.len(), title.as_ptr(), title.len())
    };
    anyhow::ensure!(shown, t!("ios-proton-wants-to-check-that-its"));
    let deadline = web_time::Instant::now() + Duration::from_secs(30 * 60);
    let outcome = loop {
        match request.next(cancel, deadline) {
            Waited::Answer(Some(message)) => {
                match crate::sync::proton::verification_result(&message) {
                    Ok(Some(found)) => break Ok(Some(found)),
                    Ok(None) => {}
                    Err(()) => break Ok(None),
                }
            }
            Waited::Answer(None) | Waited::TimedOut => break Ok(None),
            Waited::Cancelled => break Err(anyhow::anyhow!(t!("ios-sign-in-cancelled"))),
        }
    };
    // Safety: no pointers.
    unsafe { picacho_ios_verify_close(id) };
    outcome
}

/// Runs an entry point's `body`, a panic in it logged and taken for
/// `fallback`: one crossing into Swift aborts the app.
pub(crate) fn guarded<T>(what: &str, fallback: T, body: impl FnOnce() -> T) -> T {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)).unwrap_or_else(|_| {
        log::error!("{what} panicked");
        fallback
    })
}

/// A completion the Swift side passed in: called once, from any thread,
/// with whether the work went.
struct Done {
    call: extern "C" fn(*mut c_void, bool),
    context: *mut c_void,
    called: bool,
}
// Safety: the Swift side's context is an object retained for this call,
// which it releases on whichever thread calls it.
unsafe impl Send for Done {}
impl Done {
    fn new(call: extern "C" fn(*mut c_void, bool), context: *mut c_void) -> Self {
        Self {
            call,
            context,
            called: false,
        }
    }
    fn finish(mut self, ok: bool) {
        self.called = true;
        (self.call)(self.context, ok);
    }
}
impl Drop for Done {
    /// Never finished (a thread that couldn't be started took it along):
    /// called now, unsuccessful, so the Swift side's completion runs and
    /// its retained context is released.
    fn drop(&mut self) {
        if !self.called {
            self.called = true;
            (self.call)(self.context, false);
        }
    }
}

/// Whether the app lock is on, so the window is covered as Picacho leaves
/// the screen (main.m's `sceneWillResignActive:`), before iOS takes the
/// app switcher's picture of it: GPUI's own cover may not be drawn by then.
static PRIVACY_COVER: AtomicBool = AtomicBool::new(false);

/// Sets whether the window is covered as Picacho leaves the screen.
pub fn set_privacy_cover(on: bool) {
    PRIVACY_COVER.store(on, Ordering::Relaxed);
}

/// For main.m: cover the window now that Picacho leaves the screen.
#[unsafe(no_mangle)]
pub extern "C" fn picacho_ios_privacy_cover() -> bool {
    PRIVACY_COVER.load(Ordering::Relaxed)
}

/// `len` UTF-8 bytes at `ptr` (null for none).
///
/// # Safety
/// `ptr` is null or points to `len` readable bytes for the call.
unsafe fn text(ptr: *const u8, len: usize) -> Option<String> {
    if ptr.is_null() || len > display::launch::MAX_REQUEST * 8 {
        return None;
    }
    // Safety: as the caller promises.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(bytes).ok().map(str::to_owned)
}

/// A notification was tapped: `target` is what it showed. The window opens
/// it, now or once it is up (`notify::clicked`).
///
/// # Safety
/// `target` points to `len` readable bytes for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_notification_tapped(target: *const u8, len: usize) {
    guarded("picacho_ios_notification_tapped", (), move || {
        init();
        // Safety: as the caller promises.
        if let Some(target) = unsafe { text(target, len) } {
            display::notify::clicked(&target);
        }
    })
}

/// How long iOS is asked to keep Picacho awake for the window to act on a
/// button (it acts as from its own list, which reports no end).
const GRACE: Duration = Duration::from_secs(8);

/// A button on a notification was pressed: `action` is its key, `target`
/// what the notification showed. Reply (which opens Picacho) goes to the
/// window as a tap that says to reply. Mark as Read, Archive and Delete
/// don't open Picacho: the window acts if there is one, otherwise the
/// backend does here. `done` is called once it has (iOS ends the app's
/// time then).
///
/// # Safety
/// `target` and `action` point to `target_len` and `action_len` readable
/// bytes for the call; `done` may be called once, from any thread, with
/// `context`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_notification_action(
    target: *const u8,
    target_len: usize,
    action: *const u8,
    action_len: usize,
    done: extern "C" fn(*mut c_void, bool),
    context: *mut c_void,
) {
    guarded("picacho_ios_notification_action", (), move || {
        init();
        let done = Done::new(done, context);
        // Safety: as the caller promises.
        let (target, action) = unsafe { (text(target, target_len), text(action, action_len)) };
        let (Some(json), Some(action)) = (target, action) else {
            return done.finish(false);
        };
        let Ok(mut target) = serde_json::from_str::<display::notify::Target>(&json) else {
            return done.finish(false);
        };
        // A button of a notification shown before the lock went on (or mail
        // was hidden) just opens Picacho, behind its lock.
        let quick = crate::manage::applock::quick_actions();
        // A reminder's Dismiss or Snooze: acted on without opening
        // Picacho, unless the lock is on (it then opens, and acts once
        // unlocked).
        if quick && display::notify::is_reminder_action(&action) {
            if display::notify::window_listening() {
                display::notify::quick(&json, &action);
                return done.finish(true);
            }
            let _ = crate::sys::thread::Builder::new()
                .name("picacho-reminder".into())
                .spawn(move || {
                    let acted = backend().and_then(|b| {
                        if display::notify::locked(&b) {
                            target.action = Some(action.clone());
                            if let Ok(json) = serde_json::to_string(&target) {
                                display::notify::clicked(&json);
                            }
                            return Ok(());
                        }
                        display::notify::act_on_reminder(&b, &target, &action)
                    });
                    if let Err(e) = &acted {
                        log::warn!("a reminder's button couldn't act: {e:#}");
                    }
                    done.finish(acted.is_ok());
                });
            return;
        }
        let Some(change) = display::notify::quick_change(&action).filter(|_| quick) else {
            if quick {
                target.action = Some(action);
            }
            if let Ok(json) = serde_json::to_string(&target) {
                display::notify::clicked(&json);
            }
            return done.finish(true);
        };
        if display::notify::window_listening() {
            display::notify::quick(&json, &action);
            // Not started: `done` went with the closure, and was called
            // (unsuccessful) as it was dropped.
            let _ = crate::sys::thread::Builder::new()
                .name("picacho-grace".into())
                .spawn(move || {
                    crate::sys::thread::sleep(GRACE);
                    done.finish(true);
                });
            return;
        }
        let _ = crate::sys::thread::Builder::new()
            .name("picacho-quick".into())
            .spawn(move || {
                // With the app lock on, the button opens Picacho, which acts once
                // unlocked, rather than changing mail from the lock screen.
                let locked = match backend() {
                    Ok(b) => display::notify::locked(&b),
                    Err(_) => true,
                };
                if locked {
                    target.action = Some(action);
                    if let Ok(json) = serde_json::to_string(&target) {
                        display::notify::clicked(&json);
                    }
                    return done.finish(true);
                }
                let acted = backend().and_then(|b| display::notify::act(&b, &target, change));
                if let Err(e) = &acted {
                    log::warn!("a notification's button couldn't act: {e:#}");
                }
                done.finish(acted.is_ok());
            });
    })
}

/// Whether to ask iOS for background app refresh: checking in the
/// background is on (Settings → General). On if the store can't be read.
#[unsafe(no_mangle)]
pub extern "C" fn picacho_ios_background_enabled() -> bool {
    guarded("picacho_ios_background_enabled", true, move || {
        init();
        backend()
            .map(|b| background::enabled(&b.store))
            .unwrap_or(true)
    })
}

/// A background refresh is running: its time can be cut short.
static REFRESHING: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

/// iOS granted a background refresh: one pass of the background monitor's
/// work, on a thread of its own. `done` is called with whether every check
/// went, once it's over (or at once, when checking in the background is
/// off, or a refresh is already running).
#[unsafe(no_mangle)]
pub extern "C" fn picacho_ios_background_refresh(
    done: extern "C" fn(*mut c_void, bool),
    context: *mut c_void,
) {
    guarded("picacho_ios_background_refresh", (), move || {
        init();
        let done = Done::new(done, context);
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut refreshing = REFRESHING.lock().unwrap_or_else(|e| e.into_inner());
            if refreshing.is_some() {
                return done.finish(true);
            }
            *refreshing = Some(cancel.clone());
        }
        let spawned = crate::sys::thread::Builder::new()
            .name("picacho-refresh".into())
            .spawn(move || {
                let ok = match backend() {
                    Ok(backend) if background::enabled(&backend.store) => {
                        let announce: background::Announce = Box::new(display::notify::announce);
                        let ok = background::check_once(backend.clone(), &announce, cancel.clone());
                        // Calendars and contacts a WebDAV push named while
                        // the app didn't run, too large for the extension.
                        if !cancel.load(Ordering::Relaxed) {
                            backend.refresh_pushed_pim();
                        }
                        // Instant notifications' subscriptions are kept
                        // going (extended, made again where lost) with the
                        // time left: the app may not run otherwise for days.
                        if !cancel.load(Ordering::Relaxed) {
                            manage::apns_push::reconcile(&backend);
                        }
                        backend.store.flush();
                        ok
                    }
                    Ok(_) => true,
                    Err(e) => {
                        log::warn!("could not check mail in the background: {e:#}");
                        false
                    }
                };
                *REFRESHING.lock().unwrap_or_else(|e| e.into_inner()) = None;
                done.finish(ok);
            });
        if let Err(e) = spawned {
            // Its `done` went with the closure, and was called (unsuccessful)
            // as it was dropped.
            log::error!("could not check mail in the background: {e}");
            *REFRESHING.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    })
}

/// iOS's time for the background refresh is up: it stops between steps
/// (and calls its `done`).
#[unsafe(no_mangle)]
pub extern "C" fn picacho_ios_background_expire() {
    guarded("picacho_ios_background_expire", (), move || {
        if let Some(cancel) = &*REFRESHING.lock().unwrap_or_else(|e| e.into_inner()) {
            cancel.store(true, Ordering::Relaxed);
        }
    })
}

/// Something to open (Shares.swift: what the Share extension handed over;
/// Documents.swift: an email file opened in Picacho, copied; main.m: a
/// Spotlight result chosen): a `mailto:` address, `attach:` and a file's
/// path, `file:` and an email file's path, or a message's
/// `picacho://widget/message` link. The window takes it (`display::launch`);
/// requests pushed together start one message.
///
/// # Safety
/// `request` points to `len` readable bytes for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_launch(request: *const u8, len: usize) {
    guarded("picacho_ios_launch", (), move || {
        init();
        // Safety: as the caller promises.
        if let Some(request) =
            unsafe { text(request, len) }.and_then(|r| display::launch::request(&r))
        {
            display::launch::push(request);
        }
    })
}

/// A URL Picacho was opened with (main.m): a `mailto:` link (Picacho as
/// the default mail app) or a widget's link, which the window takes
/// (`display::launch`), or a sign-in's redirect, which the sign-in waiting
/// for it claims (`oauth::opened`). Anything else is dropped. Any app or web
/// page can open these, so each is checked as a link from anywhere would be.
///
/// # Safety
/// `url` points to `len` readable bytes for the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_open_url(url: *const u8, len: usize) {
    guarded("picacho_ios_open_url", (), move || {
        init();
        // Safety: as the caller promises.
        if let Some(url) = unsafe { text(url, len) } {
            display::launch::opened_link(url);
        }
    })
}

/// Whether a hardware keyboard is connected (Keyboards.swift, from
/// GameController's keyboard notifications): a tablet then offers Settings
/// → Keyboard Shortcuts. Told at launch and at each change, on the main
/// thread.
#[unsafe(no_mangle)]
pub extern "C" fn picacho_ios_hardware_keyboard(connected: bool) {
    guarded("picacho_ios_hardware_keyboard", (), move || {
        display::hardware_keyboard::set_connected(connected);
    })
}
