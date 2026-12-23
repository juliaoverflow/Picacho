//! Instant notifications on iOS, the Swift side's way in (`manage::apns_push`
//! has what they do):
//!
//! - At launch, the app (Push.swift) and the Notification Service Extension
//!   (NotificationService.swift) name the App Group container, the keychain
//!   access group they share and the app's bundle ID
//!   (`picacho_ios_set_shared`); the app then asks where its data
//!   directory is (`picacho_ios_data_dir`), the store moved into the
//!   container first (`app_group`), to keep it out of backups.
//! - The app delegate hands over the device's APNs token
//!   (`picacho_ios_push_token`), at every launch.
//! - The extension hands over each push (`picacho_nse_receive`) and is told,
//!   once it's handled, what to show in its place: the notifications it
//!   announced, captured here rather than shown (`capture`).
use crate::{
    display,
    manage::{self, apns_push, app_group, backend::Backend, background::Announce, store::Store},
};
use std::{
    ffi::c_void,
    path::PathBuf,
    sync::{
        Arc, Mutex, OnceLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

/// What the Swift side named at launch.
struct Shared {
    /// The App Group container (`group.<bundle ID>`), if there is one.
    container: Option<PathBuf>,
    /// The app's bundle ID (APNs' topic).
    bundle: String,
}

static SHARED: OnceLock<Shared> = OnceLock::new();

/// The longest path, access group or bundle ID taken.
const LONGEST: usize = 4096;

/// `len` bytes at `ptr` as UTF-8 text, or `None`.
///
/// # Safety
/// `ptr` is null or points to `len` readable bytes for the call.
unsafe fn text(ptr: *const u8, len: usize) -> Option<String> {
    if ptr.is_null() || len == 0 || len > LONGEST {
        return None;
    }
    // Safety: as the caller promises.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    std::str::from_utf8(bytes).ok().map(str::to_owned)
}

/// The App Group container's path, the keychain access group the app and
/// the extension share, and the app's bundle ID; before anything opens the
/// store or reads the keychain. Only the first call counts.
///
/// # Safety
/// Each pointer is null or points to its length's readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_set_shared(
    container: *const u8,
    container_len: usize,
    keychain_group: *const u8,
    keychain_group_len: usize,
    bundle: *const u8,
    bundle_len: usize,
) {
    super::guarded("picacho_ios_set_shared", (), move || {
        super::init();
        // Safety: as the caller promises.
        let (container, group, bundle) = unsafe {
            (
                text(container, container_len),
                text(keychain_group, keychain_group_len),
                text(bundle, bundle_len),
            )
        };
        if let Some(group) = group {
            manage::keychain_share::set_access_group(&group);
        }
        let container = container
            .map(PathBuf::from)
            .filter(|p| p.is_absolute() && p.is_dir());
        let _ = SHARED.set(Shared {
            container,
            bundle: bundle.unwrap_or_default(),
        });
    })
}

/// The app's data directory: in the App Group container, moved there from
/// the app's own the first time (or left, or put back, in the app's own
/// when the store is encrypted, `app_group::place`). Decided once.
pub(super) fn data_dir() -> Option<PathBuf> {
    static PLACED: OnceLock<Option<PathBuf>> = OnceLock::new();
    PLACED
        .get_or_init(|| {
            let home = std::env::var_os("HOME")?;
            let private = app_group::data_dir_in(&PathBuf::from(home));
            let shared = SHARED
                .get()
                .and_then(|s| s.container.as_deref())
                .map(app_group::data_dir_in);
            Some(app_group::place(&private, shared.as_deref()))
        })
        .clone()
}

/// Whether the store is in the App Group container, where extensions
/// open it (it isn't while it's encrypted, `app_group`).
pub(super) fn store_in_group() -> bool {
    let shared = SHARED
        .get()
        .and_then(|s| s.container.as_deref())
        .map(app_group::data_dir_in);
    shared.is_some() && data_dir() == shared
}

/// Writes the data directory's path to `out` (at most `cap` bytes) and
/// returns its length; 0 if there is none or it doesn't fit. The app keeps
/// the folder out of iCloud and computer backups (Push.swift).
///
/// # Safety
/// `out` points to `cap` writable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_data_dir(out: *mut u8, cap: usize) -> usize {
    super::guarded("picacho_ios_data_dir", 0, move || {
        super::init();
        let Some(dir) = data_dir() else { return 0 };
        if let Err(e) = crate::sys::fs::create_dir_all(&dir) {
            log::error!("couldn't make the data directory: {e}");
            return 0;
        }
        let path = dir.to_string_lossy();
        if out.is_null() || path.len() > cap {
            return 0;
        }
        // Safety: `out` has `cap` bytes, and `path` fits.
        unsafe { std::ptr::copy_nonoverlapping(path.as_ptr(), out, path.len()) };
        path.len()
    })
}

/// The app's backend was opened: the relay becomes JMAP push's distributor,
/// and a token that came first is used now.
pub(super) fn opened(backend: &Arc<Backend>) {
    let bundle = SHARED.get().map(|s| s.bundle.as_str()).unwrap_or_default();
    apns_push::install(backend, bundle);
    let waiting = TOKEN.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some((token, sandbox)) = waiting {
        apns_push::device_token(backend, &token, sandbox);
    }
}

/// A token that came before the backend was opened.
static TOKEN: Mutex<Option<(String, bool)>> = Mutex::new(None);

/// The device's APNs token (its raw bytes), from the app delegate;
/// `sandbox` when the app is signed for development.
///
/// # Safety
/// `token` points to `len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_push_token(token: *const u8, len: usize, sandbox: bool) {
    super::guarded("picacho_ios_push_token", (), move || {
        super::init();
        if token.is_null() || !(16..=100).contains(&len) {
            log::warn!("iOS gave a push token of an unexpected length");
            return;
        }
        // Safety: as the caller promises.
        let bytes = unsafe { std::slice::from_raw_parts(token, len) };
        let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
        // Off the main thread: opening the store may take a moment.
        let _ = crate::sys::thread::Builder::new()
            .name("picacho-push-token".into())
            .spawn(move || match super::opened_backend() {
                Some(backend) => apns_push::device_token(&backend, &hex, sandbox),
                None => {
                    *TOKEN.lock().unwrap_or_else(|e| e.into_inner()) = Some((hex, sandbox));
                    // Opened now (a launch in the background, with no
                    // window): the token is used as it opens, or here if
                    // another thread opened it meanwhile.
                    match super::backend() {
                        Ok(backend) => {
                            let waiting = TOKEN.lock().unwrap_or_else(|e| e.into_inner()).take();
                            if let Some((token, sandbox)) = waiting {
                                apns_push::device_token(&backend, &token, sandbox);
                            }
                        }
                        Err(e) => log::warn!("instant notifications wait for the store: {e:#}"),
                    }
                }
            });
    })
}

/// The app came to the front: lists the extension changed meanwhile are
/// read again.
#[unsafe(no_mangle)]
pub extern "C" fn picacho_ios_became_active() {
    super::guarded("picacho_ios_became_active", (), move || {
        if let Some(backend) = super::opened_backend() {
            let _ = crate::sys::thread::Builder::new()
                .name("picacho-outside-writes".into())
                .spawn(move || {
                    backend.store.refresh_after_outside_writes();
                });
        }
    })
}

/// Notifications announced while a push is handled in the extension, as
/// `ios::notify`'s JSON: shown by the extension in the push's place.
static CAPTURED: Mutex<Option<Vec<String>>> = Mutex::new(None);
/// At most this many are kept from one push.
const MOST_CAPTURED: usize = 8;

/// Keeps `json` for the extension when a push is being handled; false
/// otherwise (the app shows it itself).
pub(super) fn capture(json: &str) -> bool {
    let mut captured = CAPTURED.lock().unwrap_or_else(|e| e.into_inner());
    match captured.as_mut() {
        Some(list) => {
            if list.len() < MOST_CAPTURED {
                list.push(json.to_owned());
            }
            true
        }
        None => false,
    }
}

/// One push at a time: what each announces is told apart.
static NSE_TURN: Mutex<()> = Mutex::new(());
/// The push being handled can be cut short (`picacho_nse_expire`).
static NSE_CANCEL: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);
/// iOS gives the extension about 30 seconds; the check stops before.
const NSE_TIME: Duration = Duration::from_secs(24);

/// The extension's backend, on the store the app shares with it: opened
/// for each push and let go once it's handled. Kept between pushes, its
/// connections, caches and a Proton account's session stayed in the
/// extension's memory (24 MB in all) while iOS kept it alive.
fn nse_backend() -> anyhow::Result<Arc<Backend>> {
    group_backend()
}

/// A backend on the store in the App Group container, opened beside the
/// app's (an extension's: notifications, contacts).
pub(super) fn group_backend() -> anyhow::Result<Arc<Backend>> {
    let container = SHARED
        .get()
        .and_then(|s| s.container.as_deref())
        .ok_or_else(|| anyhow::anyhow!("no App Group container"))?;
    let dir = app_group::shared_store(&app_group::data_dir_in(container))
        .ok_or_else(|| anyhow::anyhow!("the store isn't in the App Group container"))?;
    let store = Arc::new(Store::open_secondary(&dir)?);
    Ok(display::new_backend(store))
}

/// What the extension is told: the notifications to show, what the push
/// came to (`quiet`: nothing to show; `checked`; `failed`: the push
/// couldn't be handled, its own text is shown) and, once the inbox was
/// checked, the app icon's count (`badge`; absent where Settings shows
/// none).
fn answer(outcome: &str, shown: Vec<String>, badge: Option<usize>) -> String {
    let notifications: Vec<serde_json::Value> = shown
        .iter()
        .filter_map(|n| serde_json::from_str(n).ok())
        .collect();
    let mut answer = serde_json::json!({ "outcome": outcome, "notifications": notifications });
    if let Some(badge) = badge {
        answer["badge"] = badge.into();
    }
    answer.to_string()
}

/// The extension's completion: called once with the answer's JSON (null
/// when there's none).
struct NseDone {
    call: extern "C" fn(*mut c_void, *const u8, usize),
    context: *mut c_void,
    called: bool,
}
// Safety: the Swift side's context is an object retained for this call,
// released on whichever thread calls it.
unsafe impl Send for NseDone {}
impl NseDone {
    fn finish(mut self, json: &str) {
        self.called = true;
        (self.call)(self.context, json.as_ptr(), json.len());
    }
}
impl Drop for NseDone {
    fn drop(&mut self) {
        if !self.called {
            self.called = true;
            (self.call)(self.context, std::ptr::null(), 0);
        }
    }
}

/// The extension received a push: `payload` is the notification's
/// `userInfo` as JSON. Handled on a thread of its own; `done` is called
/// once with what to show (`answer`), or with null.
///
/// # Safety
/// `payload` points to `len` readable bytes for the call; `done` may be
/// called once, from any thread, with `context`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_nse_receive(
    payload: *const u8,
    len: usize,
    done: extern "C" fn(*mut c_void, *const u8, usize),
    context: *mut c_void,
) {
    super::guarded("picacho_nse_receive", (), move || {
        super::init();
        manage::store::set_constrained();
        let done = NseDone {
            call: done,
            context,
            called: false,
        };
        if payload.is_null() || len > 16 * 1024 {
            return done.finish(&answer("failed", Vec::new(), None));
        }
        // Safety: as the caller promises.
        let payload = unsafe { std::slice::from_raw_parts(payload, len) }.to_vec();
        let _ = crate::sys::thread::Builder::new()
            .name("picacho-nse".into())
            .spawn(move || {
                let _turn = NSE_TURN.lock().unwrap_or_else(|e| e.into_inner());
                let cancel = Arc::new(AtomicBool::new(false));
                *NSE_CANCEL.lock().unwrap_or_else(|e| e.into_inner()) = Some(cancel.clone());
                // Goes as soon as the push is handled (dropped at the end
                // of this thread), rather than sleeping out its time.
                let _deadline = manage::deadline::Deadline::start(
                    "picacho-nse-deadline",
                    NSE_TIME,
                    cancel.clone(),
                );
                *CAPTURED.lock().unwrap_or_else(|e| e.into_inner()) = Some(Vec::new());
                let mut badge = None;
                let handled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    let backend = nse_backend()?;
                    let pushed = apns_push::read_payload(&payload)?;
                    let announce: Announce = Box::new(display::notify::announce);
                    let received = apns_push::receive(&backend, &pushed, &announce, cancel);
                    // Written before iOS may suspend the extension: a lock
                    // held then in the shared container would end it.
                    backend.store.flush();
                    // The icon counts what the check brought, as the app
                    // would once it next runs.
                    if matches!(received, Ok(apns_push::Received::Checked(_)))
                        && display::badge::enabled(&backend.store)
                    {
                        badge = Some(manage::widgets::inbox_unread(&backend.store));
                    }
                    drop(backend);
                    received
                }));
                let shown = CAPTURED
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .take()
                    .unwrap_or_default();
                *NSE_CANCEL.lock().unwrap_or_else(|e| e.into_inner()) = None;
                let outcome = match handled {
                    Ok(Ok(apns_push::Received::Quiet)) => "quiet",
                    Ok(Ok(apns_push::Received::Checked(_))) => "checked",
                    Ok(Err(e)) => {
                        log::warn!("a push couldn't be handled: {e:#}");
                        "failed"
                    }
                    Err(_) => {
                        log::error!("handling a push panicked");
                        "failed"
                    }
                };
                done.finish(&answer(outcome, shown, badge));
            });
    })
}

/// iOS's time for the push is up: the check stops at its next step.
#[unsafe(no_mangle)]
pub extern "C" fn picacho_nse_expire() {
    super::guarded("picacho_nse_expire", (), move || {
        if let Some(cancel) = &*NSE_CANCEL.lock().unwrap_or_else(|e| e.into_inner()) {
            cancel.store(true, Ordering::Relaxed);
        }
    })
}
