//! The macOS App Group container Picacho shares with its extensions: the
//! WidgetKit widgets (`PicachoWidgets.appex`), which read the snapshot
//! `widgets` copies there, and the Share extension (`PicachoShare.appex`),
//! which leaves what was shared there for `shares`.
//!
//! The group is the one `scripts/bundle.sh` names in the app's Info.plist
//! (`PicachoAppGroup`, "<TEAM ID>.tech.pinal.picacho"): macOS grants a
//! team-prefixed group only to apps signed by that team, so a build without
//! it (ad-hoc signed, `cargo run`) has no container and no extensions.
use std::path::PathBuf;

/// The container's folder, if this build names a group. Looked up once:
/// Info.plist doesn't change while Picacho runs.
pub fn path() -> Option<PathBuf> {
    static PATH: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    PATH.get_or_init(lookup).clone()
}

fn lookup() -> Option<PathBuf> {
    use objc2_foundation::{NSBundle, NSFileManager, NSString};
    let group_id = NSBundle::mainBundle()
        .objectForInfoDictionaryKey(&NSString::from_str("PicachoAppGroup"))
        .and_then(|value| value.downcast::<NSString>().ok())
        .map(|value| value.to_string())
        .map(|value| value.trim().to_owned())
        // An unexpanded build setting is no group.
        .filter(|value| !value.is_empty() && !value.starts_with("$("))?;
    NSFileManager::defaultManager()
        .containerURLForSecurityApplicationGroupIdentifier(&NSString::from_str(&group_id))
        .and_then(|url| url.path())
        .map(|p| PathBuf::from(p.to_string()))
}
