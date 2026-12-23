//! The unread count on Picacho's app icon: the Dock's badge (macOS), an
//! overlay on the taskbar button (Windows), the Home Screen icon's badge
//! (iPhone and iPad), and the count docks and task managers show on Linux
//! and BSD. Android's launchers count notifications themselves.
//!
//! The count is the widget snapshot's `total_unread`: unread inbox mail in
//! the accounts the workspace on shows, as the tray's tooltip and the
//! widgets say. `widgets::publish` hands it here whenever it builds a
//! snapshot (`show_unread`), in whichever process does (the window's, the
//! background one, an iPhone's background refresh), from any thread; the
//! system is told only when the count shown changes. Settings → General →
//! **Unread count on app icon** (`PREFERENCE`, on unless turned off) shows
//! none.
//!
//! Each system is told on its own terms:
//! - macOS (`dock`) and Windows (`taskbar`): on the main thread, by the
//!   window's process (`attach`). The background process has no Dock icon
//!   or taskbar button to badge.
//! - iOS: through Notifications.swift (`picacho_ios_set_badge`), from any
//!   thread. A push the Notification Service Extension handles sets it too
//!   (`ios::push`, with `widgets::inbox_unread`), while Picacho isn't
//!   running.
//! - Linux and BSD (`launcher`): over the session bus, from a thread of its
//!   own, in both processes; cleared as Picacho quits for good
//!   (`clear_now`).
use crate::manage::store::Store;
use std::sync::{Arc, Mutex};

#[cfg(target_os = "macos")]
mod dock;
#[cfg(any(windows, test))]
mod glyphs;
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod launcher;
#[cfg(windows)]
mod taskbar;

/// The preference that shows the unread count on the app icon: on unless
/// "false".
pub(crate) const PREFERENCE: &str = "app_badge";

/// Whether the unread count shows on the app icon (Settings → General).
pub(crate) fn enabled(store: &Store) -> bool {
    store.preference(PREFERENCE).as_deref() != Some("false")
}

/// Whether this system has an app icon badge Picacho sets (not Android's,
/// whose launchers count notifications).
pub(crate) const SUPPORTED: bool = !cfg!(target_os = "android");

/// What the icon shows, and what the system was last told.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct State {
    /// The latest snapshot's unread inbox mail; `None` before the first.
    unread: Option<usize>,
    /// Settings shows the count.
    on: bool,
    /// The count the system was last told to show.
    told: Option<usize>,
}

impl State {
    const fn new() -> Self {
        Self {
            unread: None,
            on: true,
            told: None,
        }
    }
    /// The count to show: none while turned off, or before any is known.
    fn shown(&self) -> usize {
        match self.unread {
            Some(unread) if self.on => unread,
            _ => 0,
        }
    }
    /// Takes `unread` and `on`; the count to tell the system, if it changed.
    fn update(&mut self, unread: Option<usize>, on: bool) -> Option<usize> {
        if unread.is_some() {
            self.unread = unread;
        }
        self.on = on;
        let shown = self.shown();
        if self.told == Some(shown) {
            return None;
        }
        // Nothing to clear before anything was shown.
        if self.told.is_none() && shown == 0 && self.unread.is_none() {
            return None;
        }
        self.told = Some(shown);
        Some(shown)
    }
}

static STATE: Mutex<State> = Mutex::new(State::new());

fn state() -> std::sync::MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(|e| e.into_inner())
}

/// Changes the state with `change`, and tells the system the count it
/// returns, if any, before letting go: two threads' counts reach it in the
/// order they were taken. (Telling never blocks: a wake-up, a message to a
/// thread, a call Swift hands on.)
fn change(change: impl FnOnce(&mut State) -> Option<usize>) {
    let mut state = state();
    if let Some(count) = change(&mut state) {
        tell(count);
    }
}

/// The count shown now (for the main thread, and windows that open later).
#[cfg_attr(not(any(target_os = "macos", windows)), allow(dead_code))]
fn shown() -> usize {
    state().shown()
}

/// Shows `unread` (the snapshot's unread inbox mail) on the app icon, or
/// none where Settings turned it off. From any thread.
pub(crate) fn show_unread(store: &Store, unread: usize) {
    if !SUPPORTED {
        return;
    }
    let on = enabled(store);
    change(|state| state.update(Some(unread), on));
}

/// Settings turned the count on or off: shown, or cleared, now. A count
/// not known yet comes with the next snapshot, made soon.
pub(crate) fn refresh(store: &Arc<Store>) {
    if !SUPPORTED {
        return;
    }
    let on = enabled(store);
    let mut known = false;
    change(|state| {
        known = state.unread.is_some();
        state.update(None, on)
    });
    if on && !known {
        crate::manage::widgets::publish_soon(store.clone());
    }
}

/// Shows the count the last snapshot written held, until the next one is
/// made: at launch, so the icon needn't wait for the first check. Off the
/// caller's thread; a snapshot made meanwhile wins.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) fn start(store: &Arc<Store>) {
    let store = store.clone();
    let _ = crate::sys::thread::Builder::new()
        .name("picacho-badge-start".into())
        .spawn(move || {
            let Some(snapshot) = crate::manage::widgets::read_cached(&store.path) else {
                return;
            };
            let on = enabled(&store);
            change(|state| {
                // A snapshot made meanwhile is newer.
                if state.unread.is_some() {
                    return None;
                }
                state.update(Some(snapshot.total_unread), on)
            });
        });
}

/// Clears the count as Picacho quits for good (not handing over to the
/// background process): Linux's docks may keep showing the last one.
/// Elsewhere the badge goes with the process (macOS, Windows) or rightly
/// stays (iOS).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) fn clear_now() {
    // (Never started in tests, which leave the desktop alone: see `tell`.)
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    launcher::clear_now();
}

/// Tells the system to show `count` (none: no badge).
fn tell(count: usize) {
    // Tests make many stores and snapshots: they leave the desktop alone.
    if cfg!(test) {
        return;
    }
    tell_system(count);
}

fn tell_system(count: usize) {
    // The main thread reads the count itself (`shown`).
    #[cfg(any(target_os = "macos", windows, target_os = "android"))]
    let _ = count;
    #[cfg(any(target_os = "macos", windows))]
    main_thread::wake();
    #[cfg(target_os = "ios")]
    crate::ios::set_badge(count);
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    launcher::show(count);
}

/// The window's process shows the count on the main thread (macOS's Dock,
/// Windows' taskbar buttons): woken by `tell`, it shows the count then
/// current, once for a burst of changes.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub(crate) fn attach(cx: &mut gpui::App) {
    #[cfg(any(target_os = "macos", windows))]
    main_thread::attach(cx);
    #[cfg(not(any(target_os = "macos", windows)))]
    let _ = cx;
}

#[cfg(any(target_os = "macos", windows))]
mod main_thread {
    use futures::{StreamExt, channel::mpsc::UnboundedSender};
    use std::sync::Mutex;

    static WAKE: Mutex<Option<UnboundedSender<()>>> = Mutex::new(None);

    /// Asks the main thread to show the current count, if it's attached.
    pub(super) fn wake() {
        if let Some(wake) = WAKE.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            let _ = wake.unbounded_send(());
        }
    }

    pub(super) fn attach(cx: &mut gpui::App) {
        let (wake, mut woken) = futures::channel::mpsc::unbounded::<()>();
        *WAKE.lock().unwrap_or_else(|e| e.into_inner()) = Some(wake);
        // Windows: each window's button, from when it opens. Every window
        // has a Root (gpui-component's) as its view.
        #[cfg(windows)]
        cx.observe_new::<gpui_component::Root>(|_, window, _| {
            if let Some(hwnd) = window.and_then(|w| hwnd(w)) {
                super::taskbar::track(hwnd);
            }
        })
        .detach();
        cx.spawn(async move |cx| {
            while woken.next().await.is_some() {
                // One showing for every change waiting.
                while woken.try_recv().is_ok() {}
                cx.update(|_| show(super::shown()));
            }
        })
        .detach();
        show(super::shown());
    }

    fn show(count: usize) {
        #[cfg(target_os = "macos")]
        super::dock::show(count);
        #[cfg(windows)]
        super::taskbar::show(count);
    }

    /// The window as Windows knows it.
    #[cfg(windows)]
    fn hwnd(w: &gpui::Window) -> Option<isize> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        match HasWindowHandle::window_handle(w).ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(handle.hwnd.get()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_system_is_told_only_when_the_count_shown_changes() {
        let mut state = State::new();
        // Nothing known, nothing to clear.
        assert_eq!(state.update(None, true), None);
        assert_eq!(state.update(Some(0), true), Some(0));
        assert_eq!(state.update(Some(0), true), None);
        assert_eq!(state.update(Some(3), true), Some(3));
        assert_eq!(state.update(Some(3), true), None);
        // Turned off: cleared, and kept clear as mail comes.
        assert_eq!(state.update(None, false), Some(0));
        assert_eq!(state.update(Some(5), false), None);
        assert_eq!(state.shown(), 0);
        // Turned on again: the latest count, without a new snapshot.
        assert_eq!(state.update(None, true), Some(5));
        assert_eq!(state.shown(), 5);
    }

    #[test]
    fn turned_off_the_first_count_clears_what_an_earlier_run_left() {
        let mut state = State::new();
        assert_eq!(state.update(None, false), None);
        // An iPhone's badge outlives the app: cleared.
        assert_eq!(state.update(Some(2), false), Some(0));
        assert_eq!(state.update(None, true), Some(2));
    }

    #[test]
    fn the_preference_is_on_unless_turned_off() {
        let dir = crate::sys::temp_dir().join(format!("picacho-badge-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&dir).unwrap();
        assert!(enabled(&store));
        store.set_preference_soon(PREFERENCE, "false");
        assert!(!enabled(&store));
        store.set_preference_soon(PREFERENCE, "true");
        assert!(enabled(&store));
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }
}
