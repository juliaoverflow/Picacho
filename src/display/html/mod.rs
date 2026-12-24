//! Reusable HTML renderer. No dependency on MailApp, accounts, storage or sync.
//! Callers supply HTML and a remote-content policy; this component owns its lifecycle.
mod accessible;
mod document;
mod fonts;
mod pdf_scene;
pub mod print;
/// Windows' print dialog and print system, for Print.
#[cfg(windows)]
pub mod print_windows;
#[cfg(test)]
mod rendering_tests;
mod resources;
pub(crate) mod svg_guard;
#[cfg(test)]
mod tests;
mod view;
mod worker;

// Called at startup, not in tests.
pub(super) use document::to_straight_bgra;
#[cfg_attr(test, allow(unused_imports))]
pub use document::warm_up;
#[cfg(test)]
pub(super) use fonts::tests::font as test_font;
pub(super) use fonts::{emoji_families, installed_font, set_emoji_font, svg_fonts};
pub use resources::BlockedTrackers;
pub use view::{HtmlContextMenu, HtmlLink, HtmlReveal, HtmlView, scroll_to_reveal, thumbnail};

/// An address from an email that may be handed to the system to open: a web
/// page, or an email link. Anything else (`file:`, `smb:`, UNC paths, an
/// app's own scheme) could open or run something on this computer or the
/// network, so it is refused.
pub fn openable_url(url: &str) -> Option<url::Url> {
    let url = url::Url::parse(url.trim()).ok()?;
    (resources::remote_url(&url) || url.scheme() == "mailto").then_some(url)
}
