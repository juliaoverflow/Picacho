//! Picacho run from an AppImage (`scripts/package-linux.sh appimage`).
//!
//! An AppImage is one file that mounts itself (with FUSE) on a temporary
//! folder and runs the Picacho inside, `$APPDIR/usr/bin/picacho`, which
//! `std::env::current_exe` names. That folder goes away once the process the
//! AppImage started ends, so what outlives it (the background process, the
//! login item, the desktop entry) must start the AppImage file itself,
//! `$APPIMAGE`: [`launcher`].
//!
//! Proton's verification window (`display::verify`) is the only part of
//! Picacho that runs GTK and WebKitGTK, which the AppImage carries with
//! their helper processes and modules: [`prepare_webview`] points that
//! process, and it alone, at them (nothing else Picacho starts, such as a
//! browser, inherits the AppImage's libraries).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

/// The AppImage this Picacho runs from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppImage {
    /// The `.AppImage` file, to start Picacho again from.
    pub file: PathBuf,
    /// Where it is mounted, holding `usr/bin/picacho`.
    pub dir: PathBuf,
}

/// The AppImage Picacho runs from, if it does.
pub fn current() -> Option<&'static AppImage> {
    static CURRENT: std::sync::OnceLock<Option<AppImage>> = std::sync::OnceLock::new();
    CURRENT
        .get_or_init(|| {
            if !cfg!(target_os = "linux") {
                return None;
            }
            let exe = std::env::current_exe().ok()?;
            detect(
                std::env::var_os("APPIMAGE").as_deref(),
                std::env::var_os("APPDIR").as_deref(),
                &exe,
            )
        })
        .as_ref()
}

/// The AppImage named by the runtime's `APPIMAGE` and `APPDIR`, when this
/// executable is the one inside it. Both must be absolute, the file a file
/// and the folder the one `exe` is in: a variable left over from another
/// AppImage that started this Picacho (as a program it opened) is no reason
/// to start that other file.
fn detect(appimage: Option<&OsStr>, appdir: Option<&OsStr>, exe: &Path) -> Option<AppImage> {
    let file = PathBuf::from(appimage?);
    let dir = PathBuf::from(appdir?);
    if !file.is_absolute() || !dir.is_absolute() {
        return None;
    }
    // A line break would end a desktop entry's Exec key (`desktop`,
    // `autostart`), and starts keys of its own.
    if file
        .as_os_str()
        .as_encoded_bytes()
        .iter()
        .any(|&b| b == b'\n' || b == b'\r')
    {
        return None;
    }
    let canonical = |p: &Path| crate::sys::fs::canonicalize(p).ok();
    let (dir, exe) = (canonical(&dir)?, canonical(exe)?);
    if !exe.starts_with(&dir) || !crate::sys::fs::metadata(&file).ok()?.is_file() {
        return None;
    }
    Some(AppImage { file, dir })
}

/// What starts Picacho again as a process of its own that may outlive this
/// one: the AppImage file when Picacho runs from one, else this executable.
pub fn launcher() -> std::io::Result<PathBuf> {
    match current() {
        Some(image) => Ok(image.file.clone()),
        None => std::env::current_exe(),
    }
}

/// Points Proton's verification window, started by `command`, at the GTK
/// and WebKitGTK the AppImage carries: their modules, and the helper
/// processes WebKit starts. The AppImage's WebKitGTK looks for those at
/// `././lib/…/webkit2gtk-4.1` (patched from `/usr/lib/…` by
/// `scripts/release/appdir.py`), relative to the working folder, which is
/// therefore the AppImage's `usr`. Outside an AppImage, nothing changes.
pub fn prepare_webview(command: &mut std::process::Command) {
    if let Some(image) = current() {
        for (key, value) in webview_environment(&image.dir, cache_dir().as_deref()) {
            command.env(key, value);
        }
        command.current_dir(image.dir.join("usr"));
        // GStreamer would otherwise add plugins the system has, built
        // against its own libraries.
        command.env_remove("GST_PLUGIN_PATH_1_0");
        command.env_remove("GST_PLUGIN_PATH");
    }
}

/// The variables `prepare_webview` sets, for what the AppImage at `dir`
/// holds (`scripts/release/appdir.py` lays it out).
fn webview_environment(dir: &Path, cache: Option<&Path>) -> Vec<(&'static str, PathBuf)> {
    let usr = dir.join("usr");
    let mut vars = Vec::new();
    let mut set = |key: &'static str, path: PathBuf| {
        if path.exists() {
            vars.push((key, path));
        }
    };
    // glib-networking (TLS for WebKit's network process) and the rest of
    // GIO's modules: never the system's, built against its own GLib.
    set("GIO_MODULE_DIR", usr.join("lib/gio/modules"));
    set(
        "GDK_PIXBUF_MODULE_FILE",
        usr.join("lib/gdk-pixbuf-2.0/loaders.cache"),
    );
    set("GSETTINGS_SCHEMA_DIR", usr.join("share/glib-2.0/schemas"));
    set("GST_PLUGIN_SYSTEM_PATH_1_0", usr.join("lib/gstreamer-1.0"));
    set(
        "GST_PLUGIN_SCANNER_1_0",
        usr.join("libexec/gstreamer-1.0/gst-plugin-scanner"),
    );
    // The plugins' registry, apart from the system's GStreamer's (which
    // would find plugins in a folder that's gone once the AppImage ends).
    if let Some(cache) = cache
        && vars
            .iter()
            .any(|(key, _)| *key == "GST_PLUGIN_SYSTEM_PATH_1_0")
    {
        vars.push(("GST_REGISTRY_1_0", cache.join("gstreamer-1.0-registry.bin")));
    }
    vars
}

/// Picacho's cache folder (`$XDG_CACHE_HOME/picacho`).
fn cache_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|base| base.cache_dir().join("picacho"))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = crate::sys::fs::remove_dir_all(&self.0);
        }
    }

    fn scratch(name: &str) -> Scratch {
        let dir = crate::sys::temp_dir().join(format!(
            "picacho-appimage-{name}-{}-{:?}",
            std::process::id(),
            crate::sys::thread::current().id()
        ));
        let _ = crate::sys::fs::remove_dir_all(&dir);
        crate::sys::fs::create_dir_all(dir.join("mount/usr/bin")).unwrap();
        crate::sys::fs::write(dir.join("mount/usr/bin/picacho"), b"").unwrap();
        crate::sys::fs::write(dir.join("Picacho.AppImage"), b"").unwrap();
        Scratch(dir)
    }

    #[test]
    fn an_appimage_is_its_file_when_this_executable_is_inside_it() {
        let s = scratch("inside");
        let file = s.0.join("Picacho.AppImage");
        let dir = s.0.join("mount");
        let exe = dir.join("usr/bin/picacho");
        let found = detect(Some(file.as_os_str()), Some(dir.as_os_str()), &exe).unwrap();
        assert_eq!(found.file, file);
        assert_eq!(found.dir, crate::sys::fs::canonicalize(&dir).unwrap());
    }

    #[test]
    fn another_appimages_variables_are_ignored() {
        let s = scratch("other");
        let file = s.0.join("Picacho.AppImage");
        let dir = s.0.join("mount");
        // Picacho installed elsewhere, started by a program an AppImage ran.
        let elsewhere = s.0.join("picacho");
        crate::sys::fs::write(&elsewhere, b"").unwrap();
        assert_eq!(
            detect(Some(file.as_os_str()), Some(dir.as_os_str()), &elsewhere),
            None
        );
        // Relative, missing or not a file.
        let exe = dir.join("usr/bin/picacho");
        assert_eq!(
            detect(
                Some(OsStr::new("Picacho.AppImage")),
                Some(dir.as_os_str()),
                &exe
            ),
            None
        );
        assert_eq!(detect(None, Some(dir.as_os_str()), &exe), None);
        assert_eq!(detect(Some(file.as_os_str()), None, &exe), None);
        assert_eq!(
            detect(Some(dir.as_os_str()), Some(dir.as_os_str()), &exe),
            None
        );
        let gone = s.0.join("Gone.AppImage");
        assert_eq!(
            detect(Some(gone.as_os_str()), Some(dir.as_os_str()), &exe),
            None
        );
    }

    #[test]
    fn a_file_name_with_a_line_break_is_refused() {
        let s = scratch("newline");
        let file = s.0.join("Pi\ncacho.AppImage");
        crate::sys::fs::write(&file, b"").unwrap();
        let dir = s.0.join("mount");
        let exe = dir.join("usr/bin/picacho");
        assert_eq!(
            detect(Some(file.as_os_str()), Some(dir.as_os_str()), &exe),
            None
        );
    }

    #[test]
    fn the_webview_gets_what_the_appimage_holds() {
        let s = scratch("webview");
        let dir = s.0.join("mount");
        let cache = s.0.join("cache");
        assert!(webview_environment(&dir, Some(&cache)).is_empty());
        crate::sys::fs::create_dir_all(dir.join("usr/lib/gio/modules")).unwrap();
        crate::sys::fs::create_dir_all(dir.join("usr/lib/gstreamer-1.0")).unwrap();
        let vars = webview_environment(&dir, Some(&cache));
        let keys: Vec<&str> = vars.iter().map(|(key, _)| *key).collect();
        assert_eq!(
            keys,
            [
                "GIO_MODULE_DIR",
                "GST_PLUGIN_SYSTEM_PATH_1_0",
                "GST_REGISTRY_1_0"
            ]
        );
        assert_eq!(vars[0].1, dir.join("usr/lib/gio/modules"));
        assert_eq!(vars[2].1, cache.join("gstreamer-1.0-registry.bin"));
    }
}
