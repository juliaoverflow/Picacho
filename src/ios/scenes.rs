//! Picacho's windows in iPad scenes (multitasking, Stage Manager): what the
//! host app (packaging/ios/main.m) and Rust tell each other about them.
//!
//! An iPad shows each of Picacho's windows in a scene of its own: the mail
//! window, and the message and compose windows opened from it, as on a
//! computer (`display::scenes`). iPhones have one scene, and show
//! everything in the mail window, as before.
//!
//! The host keeps the scenes: which window each shows (gpui-mobile tells it
//! of windows opening and closing), what would show a window again when iOS
//! restores its scene (`picacho_ios_window_link`: a message, or a draft),
//! and asks here for a restored scene's window (`picacho_ios_open_scene`),
//! which the mail window opens. It also says when Picacho comes to the front or leaves it
//! (`picacho_ios_app_active`): with several windows on screen, the app lock
//! goes by whether any of them is in front, not the mail window alone.
use crate::display::scenes;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use std::{
    ffi::c_void,
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU8, Ordering},
    },
};

unsafe extern "C" {
    /// main.m: whether this device shows several scenes (an iPad), from
    /// `UIApplication.supportsMultipleScenes`. Main thread only.
    fn picacho_ios_supports_multiple_windows() -> bool;
    /// main.m: the window a restored scene asked for (`token`) won't open;
    /// the scene goes.
    fn picacho_ios_scene_failed(token: u64);
}

/// Whether windows open in scenes of their own: unknown (0), no (1), yes (2).
static SUPPORTED: AtomicU8 = AtomicU8::new(0);

/// Whether this device shows Picacho's windows in scenes of their own (an
/// iPad). The first call must be on the main thread (it asks UIKit); the
/// answer doesn't change while Picacho runs.
pub fn supported() -> bool {
    match SUPPORTED.load(Ordering::Relaxed) {
        1 => false,
        2 => true,
        _ => {
            // Safety: no arguments; MailApp calls this on the main thread.
            let yes = unsafe { picacho_ios_supports_multiple_windows() };
            SUPPORTED.store(if yes { 2 } else { 1 }, Ordering::Relaxed);
            yes
        }
    }
}

/// The window restored scene `token` asked for won't open: the host lets
/// the scene go.
pub fn failed(token: u64) {
    // Safety: no pointers; main thread (the mail window's).
    unsafe { picacho_ios_scene_failed(token) };
}

/// The GPUI window `window` (a native window the host was told of) shows.
fn window_id(window: *mut c_void) -> Option<gpui::WindowId> {
    gpui_mobile::ios::ffi::window_handle_of(window).map(|h| h.window_id())
}

/// A restored scene (the host's `token`, never 0) asks for the window it
/// showed, which `link` names (`display::scenes::SceneLink`: a message or
/// a draft), as `picacho_ios_window_link` gave it. The mail window opens it (or says
/// it couldn't, `picacho_ios_scene_failed`). Returns false at once for
/// anything else, which the host lets go.
///
/// # Safety
/// `link` points to `len` readable bytes for the call. Main thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_open_scene(token: u64, link: *const u8, len: usize) -> bool {
    super::guarded("picacho_ios_open_scene", false, move || {
        if token == 0 || len > crate::display::launch::MAX_REQUEST {
            return false;
        }
        // Safety: as the caller promises.
        let Some(link) = (unsafe { super::text(link, len) }) else {
            return false;
        };
        // Only what Picacho itself said of a window (a message, a draft),
        // checked as any link from outside: iOS keeps it, in its own data.
        if scenes::SceneLink::parse(&link).is_none() {
            return false;
        }
        scenes::push(scenes::Request { token, link })
    })
}

/// The restored scene `window` (a window the host was told of) was opened
/// for, as `picacho_ios_open_scene` named it; 0 for none.
///
/// Main thread.
#[unsafe(no_mangle)]
pub extern "C" fn picacho_ios_window_token(window: *mut c_void) -> u64 {
    super::guarded("picacho_ios_window_token", 0, move || {
        window_id(window).map_or(0, scenes::token_of)
    })
}

/// What would show `window` again should iOS restore its scene, copied to
/// `out` as UTF-8 if it fits in `capacity` bytes. Returns its length, or 0
/// when there is none (the mail window, a window not worth restoring) or
/// it doesn't fit.
///
/// # Safety
/// `out` is null or valid for writing `capacity` bytes. Main thread.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn picacho_ios_window_link(
    window: *mut c_void,
    out: *mut u8,
    capacity: usize,
) -> usize {
    super::guarded("picacho_ios_window_link", 0, move || {
        let Some(link) = window_id(window).and_then(scenes::link_of) else {
            return 0;
        };
        if out.is_null() || link.len() > capacity {
            return 0;
        }
        // Safety: `out` holds `capacity` bytes, at least the link's.
        unsafe { std::ptr::copy_nonoverlapping(link.as_ptr(), out, link.len()) };
        link.len()
    })
}

/// Whether one of Picacho's scenes is in front now (foreground and active).
static APP_ACTIVE: AtomicBool = AtomicBool::new(false);
/// The mail window's, told of each change.
static ACTIVITY: Mutex<Option<UnboundedSender<bool>>> = Mutex::new(None);

/// Picacho came to the front (one of its scenes became active, none was)
/// or left it (the last active one resigned). From the host's scenes.
#[unsafe(no_mangle)]
pub extern "C" fn picacho_ios_app_active(active: bool) {
    super::guarded("picacho_ios_app_active", (), move || {
        if APP_ACTIVE.swap(active, Ordering::AcqRel) == active {
            return;
        }
        if let Some(sender) = ACTIVITY.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            let _ = sender.unbounded_send(active);
        }
    })
}

/// Whether one of Picacho's scenes is in front now.
pub fn app_active() -> bool {
    APP_ACTIVE.load(Ordering::Acquire)
}

/// Picacho coming to the front and leaving it from now on, for the mail
/// window. A window opened later takes them over.
pub fn app_activity() -> UnboundedReceiver<bool> {
    let (sender, receiver) = unbounded();
    *ACTIVITY.lock().unwrap_or_else(|e| e.into_inner()) = Some(sender);
    receiver
}
