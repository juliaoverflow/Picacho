//! What the phone presentation asks of the operating system: the safe
//! area, the software keyboard (and which layout it shows), haptics and the
//! status bar. Each call does nothing where the system has no such thing,
//! so the presentation also runs, as a preview, on a desktop.
use super::Insets;
use gpui::{Pixels, Window};

/// The software keyboard layout a text field wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::display) enum Keys {
    Text,
    /// `@` and `.` on the main layer; no autocorrection.
    Email,
    /// Server names: `.` and `/` on the main layer.
    Url,
    /// Digits: ports and sign-in codes.
    Number,
    /// Text, with Search on the return key (set by the field itself).
    Search,
    /// A password, PIN, passphrase or key: hidden, without suggestions, and
    /// kept out of the keyboard's learning (any masked field).
    Password,
}

/// The system's reserved edges and the keyboard, in points.
pub(super) fn insets(window: &Window) -> Insets {
    let reported = window.insets();
    let px = |p: Pixels| f32::from(p);
    let mut insets = Insets {
        top: px(reported.safe_area.top),
        bottom: px(reported.safe_area.bottom),
        left: px(reported.safe_area.left),
        right: px(reported.safe_area.right),
        keyboard: px(reported.ime.bottom),
    };
    // iOS reports each window's own (an iPad shows several, each with its
    // safe area, and the keyboard covering some of each or none) through
    // GPUI's insets, read above.
    #[cfg(target_os = "android")]
    {
        // Before Android 15 the keyboard resizes the content area, so it
        // arrives here as part of the bottom inset.
        if let Some(window) = gpui_mobile::android::jni::platform().and_then(|p| p.primary_window())
        {
            let safe = window.safe_area_insets_logical();
            insets.top = insets.top.max(safe.top);
            insets.bottom = insets.bottom.max(safe.bottom);
            insets.left = insets.left.max(safe.left);
            insets.right = insets.right.max(safe.right);
        }
        insets.keyboard = insets.keyboard.max(gpui_mobile::keyboard_height());
        // Edge to edge (Android 15 and later) the safe area above covers
        // the whole screen and the keyboard resizes nothing: the bars and
        // keyboard come from Android's window insets.
        let system = crate::android::system_insets();
        insets.top = insets.top.max(system.top);
        insets.bottom = insets.bottom.max(system.bottom);
        insets.left = insets.left.max(system.left);
        insets.right = insets.right.max(system.right);
        insets.keyboard = insets.keyboard.max(system.keyboard);
    }
    // A desktop preview leaves room where a notched phone would.
    // As Settings → Developer chose, else `PICACHO_MOBILE_TOP` and
    // `PICACHO_MOBILE_BOTTOM`.
    if super::desktop_preview() {
        let (top, bottom) = crate::manage::developer::preview_insets();
        insets.top = insets.top.max(top);
        insets.bottom = insets.bottom.max(bottom);
    }
    insets
}

/// Raises the software keyboard with the layout for `keys`, in `window`
/// (on an iPad, the window is one of several scenes).
pub(super) fn show_keyboard(window: &Window, keys: Keys) {
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        use gpui_mobile::KeyboardType;
        gpui_mobile::show_keyboard_in(
            window,
            match keys {
                Keys::Text | Keys::Search => KeyboardType::Default,
                Keys::Email => KeyboardType::EmailAddress,
                Keys::Url => KeyboardType::URL,
                Keys::Number => KeyboardType::NumberPad,
                Keys::Password => KeyboardType::Password,
            },
        );
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    let _ = (window, keys);
}

/// Lowers `window`'s software keyboard.
pub(super) fn hide_keyboard(window: &Window) {
    #[cfg(any(target_os = "ios", target_os = "android"))]
    gpui_mobile::hide_keyboard_in(window);
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    let _ = window;
}

/// A tap of feedback that confirms a gesture did something.
#[derive(Clone, Copy, Debug)]
pub(super) enum Haptic {
    /// A swipe or long press reached the point where it acts.
    Selection,
    /// Something was done (a swipe's action, a refresh).
    Success,
}

pub(super) fn haptic(kind: Haptic) {
    #[cfg(any(target_os = "ios", target_os = "android"))]
    {
        use gpui_mobile::packages::vibration::{HapticFeedback, haptic_feedback};
        let _ = haptic_feedback(match kind {
            Haptic::Selection => HapticFeedback::Selection,
            Haptic::Success => HapticFeedback::Success,
        });
    }
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    let _ = kind;
}

/// Draws the status bar's text light on dark backgrounds and dark on
/// light ones, and colors Android's navigation bar like the app.
pub(super) fn system_chrome(dark: bool, background: u32) {
    // Not gpui-mobile's on Android: it changes the window from the render
    // thread, which raced Android's layout of the bars and crashed it.
    #[cfg(target_os = "android")]
    crate::android::set_system_bars(background, !dark);
    #[cfg(target_os = "ios")]
    gpui_mobile::set_system_chrome(&gpui_mobile::SystemChromeStyle {
        status_bar_color: Some(background),
        status_bar_style: if dark {
            gpui_mobile::StatusBarContentStyle::Light
        } else {
            gpui_mobile::StatusBarContentStyle::Dark
        },
        navigation_bar_color: Some(background),
    });
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    let _ = (dark, background);
}
