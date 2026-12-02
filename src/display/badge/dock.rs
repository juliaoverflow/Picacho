//! macOS: the unread count on Picacho's Dock icon (`NSDockTile`'s badge
//! label), as Mail shows its own. Main thread only, as AppKit wants.
use objc2::MainThreadMarker;
use objc2_app_kit::NSApplication;
use objc2_foundation::NSString;

/// Shows `count` on the Dock icon, or no badge for none. Does nothing off
/// the main thread.
pub(super) fn show(count: usize) {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let tile = NSApplication::sharedApplication(mtm).dockTile();
    let label = (count > 0).then(|| NSString::from_str(&count.to_string()));
    tile.setBadgeLabel(label.as_deref());
}
