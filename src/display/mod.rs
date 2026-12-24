//! Display: GPUI views, assets, and desktop notifications.
mod assets;
/// The unread count on the app icon (Dock, taskbar, Home Screen, docks).
pub(crate) mod badge;
/// The interface's font: the system's, or in the browser (which offers a
/// page none of its own) Inter, built in (`web::page`).
#[cfg(not(target_family = "wasm"))]
pub(crate) const UI_FONT: &str = ".SystemUIFont";
#[cfg(target_family = "wasm")]
pub(crate) const UI_FONT: &str = "Inter Variable";
/// Touch ID, Face ID and Android's biometrics, for the app lock.
pub(crate) mod biometric;
mod desktop;
/// Whether a phone or tablet has a hardware keyboard connected.
pub(crate) mod hardware_keyboard;
/// `mailto:` addresses and email files Picacho was opened with.
pub mod launch;
pub mod notify;
/// Picacho's windows as scenes of their own (an iPad's multitasking).
pub(crate) mod scenes;
/// Sign-in codes copied marked sensitive, and cleared after a while.
pub(crate) mod secret_clipboard;
pub(crate) mod ui;
#[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
pub use ui::{new_backend, run_on, run_recovery_on};
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub use ui::{run, run_profile_manager, run_recovery};
/// Picacho run from an AppImage: what starts it again, and its webview.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub(crate) mod appimage;
/// Starting Picacho in the background when the person signs in.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
mod autostart;
/// The command line: `picacho unread`, `search`, `sync`, `lock`, `compose`.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
pub mod cli;
/// Windows: started by the console shim (`picacho-cli`), which waits.
#[cfg(windows)]
pub mod console_shim;
/// One Picacho per data directory: later launches show its window.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub mod instance;
/// Open With… for attachments on macOS and Linux.
pub(crate) mod open_with;
/// The session bus starting Picacho in the background for a push.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub(crate) mod push_activation;
/// Picacho in the background: a small process without the window.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub mod resident;
/// The tray icon while Picacho runs in the background.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
mod tray;
/// Proton's human verification window (a process of its own).
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub mod verify;
/// What Windows needs of Picacho itself, and its delay-loaded DLLs.
#[cfg(windows)]
pub mod windows;

/// Emoji in the chosen font, wherever GPUI draws text.
pub(crate) mod emoji;
mod html;
/// Pictures no longer shown, released from the windows' atlases.
mod textures;

/// Message fields kept shared (`SharedStr`) shown as they are: GPUI takes
/// the shared text as its own, without a copy.
impl gpui::IntoElement for crate::manage::shared_str::SharedStr {
    type Element = gpui::SharedString;
    fn into_element(self) -> Self::Element {
        gpui::SharedString::from(self.to_arc())
    }
}
