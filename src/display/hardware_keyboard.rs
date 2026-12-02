//! Whether a hardware keyboard is connected to the phone or tablet: a
//! Bluetooth or USB keyboard, an iPad's Magic Keyboard or Smart Keyboard,
//! a keyboard cover. With one, a tablet offers Settings → Keyboard
//! Shortcuts and the command palette shows its key hints.
//!
//! The system tells: Android from the activity's configuration
//! (`Configuration.keyboard` and `hardKeyboardHidden`, at its start and at
//! each change, `android::Native.hardwareKeyboard`), iOS from GameController's
//! `GCKeyboard` connect and disconnect notifications (Keyboards.swift). Until
//! it has, the window goes by the keys it was sent (`MailApp::
//! hardware_keyboard`). Desktops always have a keyboard and never ask.
use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, Ordering};

/// Not told yet.
const UNKNOWN: u8 = 0;
const DISCONNECTED: u8 = 1;
const CONNECTED: u8 = 2;

static STATE: AtomicU8 = AtomicU8::new(UNKNOWN);

/// Where a change is told: the mail window's, which redraws.
static CHANGED: Mutex<Option<futures::channel::mpsc::UnboundedSender<()>>> = Mutex::new(None);

/// The system says whether a hardware keyboard is connected. The window
/// hears of it only when that changes, so a system repeating itself (a
/// configuration change for something else) costs nothing.
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
pub(crate) fn set_connected(connected: bool) {
    let now = if connected { CONNECTED } else { DISCONNECTED };
    if STATE.swap(now, Ordering::Relaxed) != now
        && let Some(sender) = CHANGED.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
    {
        let _ = sender.unbounded_send(());
    }
}

/// Whether a hardware keyboard is connected, once the system has told.
pub(crate) fn connected() -> Option<bool> {
    decode(STATE.load(Ordering::Relaxed))
}

fn decode(state: u8) -> Option<bool> {
    match state {
        CONNECTED => Some(true),
        DISCONNECTED => Some(false),
        _ => None,
    }
}

/// Changes from now on, for the window to redraw. A window opened later
/// takes them over; the earlier one's stream then ends.
#[cfg_attr(not(any(target_os = "android", target_os = "ios")), allow(dead_code))]
pub(crate) fn changes() -> futures::channel::mpsc::UnboundedReceiver<()> {
    let (sender, receiver) = futures::channel::mpsc::unbounded();
    *CHANGED.lock().unwrap_or_else(|e| e.into_inner()) = Some(sender);
    receiver
}

/// Whether a key pressed can only have come from a hardware keyboard:
/// software keyboards type text and send Backspace, Enter and (Gboard's
/// cursor control) arrows, but never hold ⌘, Ctrl or Alt, nor have
/// function keys.
pub(crate) fn from_hardware(keystroke: &gpui::Keystroke) -> bool {
    let m = &keystroke.modifiers;
    if m.platform || m.control || m.alt || m.function {
        return true;
    }
    let key = keystroke.key.as_str();
    key.len() >= 2
        && key.len() <= 3
        && key.starts_with('f')
        && key[1..].parse::<u8>().is_ok_and(|n| (1..=24).contains(&n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn states_read_back() {
        assert_eq!(decode(UNKNOWN), None);
        assert_eq!(decode(CONNECTED), Some(true));
        assert_eq!(decode(DISCONNECTED), Some(false));
        assert_eq!(decode(7), None);
    }

    #[test]
    fn only_a_hardware_keyboard_holds_modifiers() {
        let key =
            |s: &str| gpui::Keystroke::parse_with_os(s, gpui::OperatingSystem::Linux).unwrap();
        assert!(from_hardware(&key("ctrl-k")));
        assert!(from_hardware(&key("cmd-k")));
        assert!(from_hardware(&key("alt-x")));
        assert!(from_hardware(&key("f5")));
        assert!(from_hardware(&key("f12")));
        // What software keyboards send too.
        assert!(!from_hardware(&key("a")));
        assert!(!from_hardware(&key("shift-a")));
        assert!(!from_hardware(&key("backspace")));
        assert!(!from_hardware(&key("enter")));
        assert!(!from_hardware(&key("left")));
        assert!(!from_hardware(&key("f")));
        assert!(!from_hardware(&key("f0")));
        assert!(!from_hardware(&key("f99")));
    }

    #[test]
    fn changes_are_told_once() {
        let mut changes = changes();
        let before = STATE.load(Ordering::Relaxed);
        set_connected(true);
        set_connected(true);
        set_connected(false);
        let mut told = 0;
        while let Ok(()) = changes.try_recv() {
            told += 1;
        }
        // From unknown or disconnected to connected, then back.
        assert_eq!(told, if before == CONNECTED { 1 } else { 2 });
        assert_eq!(connected(), Some(false));
        STATE.store(before, Ordering::Relaxed);
    }
}
