//! Copying a secret (a sign-in code) to the system clipboard, marked so the
//! system's and other apps' clipboard histories, cloud clipboards and other
//! devices leave it out, and cleared after `LIFETIME` if it's still there.
//!
//! - macOS: kept to this Mac (`NSPasteboardContentsCurrentHostOnly`, so not
//!   on Universal Clipboard), with nspasteboard.org's `ConcealedType` and
//!   `TransientType` markers that clipboard managers honor; cleared at
//!   expiry if the pasteboard's change count is still the copy's.
//! - iOS: `UIPasteboardOptionLocalOnly` (not on Universal Clipboard) and
//!   `UIPasteboardOptionExpirationDate`, so iOS removes it itself.
//! - Windows: the `ExcludeClipboardContentFromMonitorProcessing`,
//!   `CanIncludeInClipboardHistory` and `CanUploadToCloudClipboard` formats
//!   (Win+V history, cloud clipboard, clipboard managers); cleared at expiry,
//!   with the clipboard open, if its sequence number is still the copy's.
//! - Linux and the BSDs: `x-kde-passwordManagerHint: secret` (Klipper,
//!   CopyQ, cliphist and others), offered by a clipboard owner Picacho keeps
//!   (arboard: Wayland's data-control protocol, else X11); cleared at expiry
//!   if the clipboard still holds the code.
//! - Android: `ClipDescription.EXTRA_IS_SENSITIVE` (`android::
//!   copy_sensitive_to_system`); Android clears the clipboard itself.
//!
//! Where the system refuses the marked copy (no clipboard owner reachable,
//! the clipboard held by another app), the code goes to GPUI's clipboard
//! unmarked, as any copy, and is still cleared at expiry.
use gpui::{App, ClipboardItem, Global};
use zeroize::Zeroizing;

/// How long a copied code stays on the clipboard: time to switch to the
/// sign-in form, or another device, and paste it; codes themselves last
/// minutes. Password managers clear theirs after 10 to 90 seconds. Android
/// clears its clipboard itself.
#[cfg(not(target_os = "android"))]
pub(crate) const LIFETIME: std::time::Duration = std::time::Duration::from_secs(120);

/// The longest secret copied. Sign-in codes are a few characters; anything
/// longer isn't one, and isn't put on the clipboard as a secret.
const MAX_LEN: usize = 64;

/// Which copy is the latest, so an earlier copy's expiry doesn't clear a
/// later one. Per app, not per process (tests run apps side by side).
#[derive(Default)]
struct Copies {
    latest: u64,
}
impl Global for Copies {}

/// Whether `text` may be copied as a secret: not empty, short, and with no
/// control characters (a pasted newline or escape could submit a form or
/// run a command in a terminal).
pub(crate) fn acceptable(text: &str) -> bool {
    !text.is_empty() && text.len() <= MAX_LEN && !text.chars().any(char::is_control)
}

/// Copies `text`, a secret, to the system clipboard (see the module). False,
/// copying nothing, when it isn't `acceptable`.
pub(crate) fn copy(text: &str, cx: &mut App) -> bool {
    if !acceptable(text) {
        return false;
    }
    let copies = cx.default_global::<Copies>();
    copies.latest = copies.latest.wrapping_add(1);
    let generation = copies.latest;
    let text = Zeroizing::new(text.to_owned());
    #[cfg(not(test))]
    system::copy(text, generation, cx);
    // Tests leave the computer's clipboard alone: GPUI's test clipboard.
    #[cfg(test)]
    plain(text, generation, cx);
    true
}

/// Whether `generation` is still the latest copy.
#[cfg(not(target_os = "android"))]
fn latest(generation: u64, cx: &App) -> bool {
    cx.try_global::<Copies>()
        .is_some_and(|c| c.latest == generation)
}

/// Runs `expire` after `LIFETIME`, on the window's thread, unless another
/// secret was copied since.
#[cfg(not(target_os = "android"))]
fn after_lifetime(
    generation: u64,
    cx: &mut App,
    expire: impl AsyncFnOnce(&mut gpui::AsyncApp) + 'static,
) {
    cx.spawn(async move |cx| {
        cx.background_executor().timer(LIFETIME).await;
        if cx.update(|cx| latest(generation, cx)) {
            expire(cx).await;
        }
    })
    .detach();
}

/// The unmarked copy, through GPUI's clipboard, cleared at expiry if it's
/// still there. On Android, also Android's own clipboard, marked sensitive.
fn plain(text: Zeroizing<String>, generation: u64, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
    #[cfg(target_os = "android")]
    {
        // Marked sensitive on Android's own clipboard (see the function);
        // Android clears it itself.
        crate::android::copy_sensitive_to_system(&text);
        let _ = generation;
    }
    #[cfg(not(target_os = "android"))]
    after_lifetime(generation, cx, async move |cx| {
        cx.update(|cx| {
            let still = cx
                .read_from_clipboard()
                .and_then(|c| c.text())
                .map(Zeroizing::new)
                .is_some_and(|t| *t == *text);
            if still {
                cx.write_to_clipboard(ClipboardItem::new_string(String::new()));
            }
        });
    });
}

#[cfg(all(not(test), target_os = "android"))]
mod system {
    use super::*;

    pub(super) fn copy(text: Zeroizing<String>, generation: u64, cx: &mut App) {
        super::plain(text, generation, cx);
    }
}

#[cfg(all(not(test), target_os = "macos"))]
mod system {
    use super::*;
    use objc2_app_kit::{NSPasteboard, NSPasteboardContentsOptions, NSPasteboardTypeString};
    use objc2_foundation::{NSString, ns_string};

    pub(super) fn copy(text: Zeroizing<String>, generation: u64, cx: &mut App) {
        match write(&text) {
            Some(count) => after_lifetime(generation, cx, async move |_| clear(count)),
            None => super::plain(text, generation, cx),
        }
    }

    /// The pasteboard's change count after the copy, or None where it failed.
    fn write(text: &str) -> Option<isize> {
        objc2::rc::autoreleasepool(|_| {
            let board = NSPasteboard::generalPasteboard();
            // Clears it, as `clearContents`, and keeps what follows off
            // Universal Clipboard (macOS 10.12 and later).
            board.prepareForNewContentsWithOptions(NSPasteboardContentsOptions::CurrentHostOnly);
            // The markers first: a clipboard manager polling between these
            // calls never sees the code without them (nspasteboard.org).
            let marked = board
                .setString_forType(ns_string!(""), ns_string!("org.nspasteboard.ConcealedType"))
                && board.setString_forType(
                    ns_string!(""),
                    ns_string!("org.nspasteboard.TransientType"),
                );
            // Safety: AppKit's constant, a static NSString.
            let string = unsafe { NSPasteboardTypeString };
            let written = marked && board.setString_forType(&NSString::from_str(text), string);
            if written {
                Some(board.changeCount())
            } else {
                // Nothing left behind half written.
                board.clearContents();
                None
            }
        })
    }

    /// Clears the pasteboard if nothing was copied since the code.
    fn clear(count: isize) {
        objc2::rc::autoreleasepool(|_| {
            let board = NSPasteboard::generalPasteboard();
            if board.changeCount() == count {
                board.clearContents();
            }
        });
    }
}

#[cfg(all(not(test), target_os = "ios"))]
mod system {
    use super::*;

    pub(super) fn copy(text: Zeroizing<String>, generation: u64, cx: &mut App) {
        // iOS removes it at expiry itself, whatever was copied since.
        if !super::ios::write(&text, LIFETIME) {
            super::plain(text, generation, cx);
        }
    }
}
/// UIKit's pasteboard, apart so `scripts/check-ios-secret-clipboard.sh` can
/// type-check it without the app.
#[cfg(all(not(test), target_os = "ios"))]
#[path = "secret_clipboard_ios.rs"]
mod ios;

#[cfg(all(not(test), windows))]
mod system {
    use super::*;
    use arboard::SetExtWindows;
    use std::time::Duration;
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardSequenceNumber, OpenClipboard,
    };

    pub(super) fn copy(text: Zeroizing<String>, generation: u64, cx: &mut App) {
        match write(&text) {
            Some(sequence) => after_lifetime(generation, cx, async move |cx| {
                // Opening the clipboard can wait for another app to close it.
                cx.background_executor()
                    .spawn(async move { clear(sequence) })
                    .await;
            }),
            None => super::plain(text, generation, cx),
        }
    }

    /// The clipboard's sequence number after the copy, or None where it
    /// failed.
    fn write(text: &str) -> Option<u32> {
        let mut clipboard = arboard::Clipboard::new().ok()?;
        clipboard
            .set()
            .exclude_from_monitoring()
            .exclude_from_history()
            .exclude_from_cloud()
            .text(text)
            .ok()?;
        // Safety: no arguments; reads the clipboard's serial number.
        Some(unsafe { GetClipboardSequenceNumber() })
    }

    /// Empties the clipboard if nothing was copied since the code. The
    /// clipboard is open while it's compared, so nothing can be copied in
    /// between.
    fn clear(sequence: u32) {
        for attempt in 0..10 {
            // Safety: opens the clipboard for this thread, with no owner
            // window (EmptyClipboard then leaves it ownerless), and closes it
            // below before anything else.
            unsafe {
                if OpenClipboard(std::ptr::null_mut()) != 0 {
                    if GetClipboardSequenceNumber() == sequence {
                        EmptyClipboard();
                    }
                    CloseClipboard();
                    return;
                }
            }
            // Another app has it open, as briefly as apps do.
            crate::sys::thread::sleep(Duration::from_millis(10 * (attempt + 1)));
        }
    }
}

#[cfg(all(
    not(test),
    unix,
    not(any(target_os = "macos", target_os = "ios", target_os = "android"))
))]
mod system {
    use super::*;
    use arboard::SetExtLinux;
    use std::sync::Mutex;

    /// The clipboard owner offering the code: on X11 it serves the code to
    /// other apps only while it lives, so it's kept until the code expires
    /// or another is copied.
    struct Held {
        clipboard: arboard::Clipboard,
        code: Zeroizing<String>,
        generation: u64,
    }
    static HELD: Mutex<Option<Held>> = Mutex::new(None);

    pub(super) fn copy(text: Zeroizing<String>, generation: u64, cx: &mut App) {
        // Connecting to the display server and taking the clipboard happen
        // off the window's thread.
        let written = cx
            .background_executor()
            .spawn(async move { write(text, generation) });
        cx.spawn(async move |cx| match written.await {
            Ok(()) => {
                cx.background_executor().timer(LIFETIME).await;
                if cx.update(|cx| latest(generation, cx)) {
                    // Reading the clipboard asks its owner, another app.
                    cx.background_executor()
                        .spawn(async move { clear(generation) })
                        .await;
                }
            }
            Err(text) => cx.update(|cx| super::plain(text, generation, cx)),
        })
        .detach();
    }

    /// Takes the clipboard with the code, marked secret; the code back where
    /// it couldn't.
    fn write(text: Zeroizing<String>, generation: u64) -> Result<(), Zeroizing<String>> {
        let mut held = HELD.lock().unwrap_or_else(|e| e.into_inner());
        let mut clipboard = match held.take() {
            Some(h) => h.clipboard,
            None => match arboard::Clipboard::new() {
                Ok(c) => c,
                Err(_) => return Err(text),
            },
        };
        let written = clipboard
            .set()
            .exclude_from_history()
            .text(text.as_str())
            .is_ok();
        if !written {
            drop(held);
            drop(clipboard);
            return Err(text);
        }
        *held = Some(Held {
            clipboard,
            code: text,
            generation,
        });
        Ok(())
    }

    /// Clears the clipboard if it still holds the code of `generation`, and
    /// lets the clipboard owner go.
    fn clear(generation: u64) {
        let mut guard = HELD.lock().unwrap_or_else(|e| e.into_inner());
        if guard.as_ref().is_none_or(|h| h.generation != generation) {
            return;
        }
        let Some(mut held) = guard.take() else {
            return;
        };
        let still = held
            .clipboard
            .get_text()
            .map(Zeroizing::new)
            .is_ok_and(|t| *t == *held.code);
        if still {
            let _ = held.clipboard.clear();
        }
        // Dropped after unlocking: on X11 letting go may wait briefly for
        // a clipboard manager, which has nothing left to take.
        drop(guard);
        drop(held);
    }
}

#[cfg(test)]
#[path = "secret_clipboard_tests.rs"]
mod tests;
