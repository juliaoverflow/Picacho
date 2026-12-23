//! Linux and the BSDs: the session bus starts Picacho's background process
//! (`picacho --pushed <data directory>`, see `resident`) when the
//! desktop's UnifiedPush distributor has a push for it and nothing of
//! Picacho's runs to take it (D-Bus activation). The distributor calls
//! Picacho by its bus name for the data directory
//! (`unified_push::bus_name`); a service file of that name in
//! `$XDG_DATA_HOME/dbus-1/services` says what to start.
//!
//! It's there only while instant notifications and running in the
//! background are both on (`unified_push`, Settings → General), and
//! quitting Picacho removes it: someone who quit doesn't have it started
//! again by mail arriving. A Flatpak can't write there; it exports one for
//! the default data directory instead (`packaging/flatpak`), and the
//! process it starts checks the same (`unified_push::starts_for_push`)
//! before running.
use std::path::{Path, PathBuf};

/// Has the session bus start the background process for `dir` when a push
/// comes for `name` (`on`), or no longer. Blocking: called off the window.
pub fn set(dir: &Path, name: &str, on: bool) {
    // Tests never touch the computer's session bus services; a Flatpak's
    // is exported with it.
    if cfg!(test) || std::env::var_os("FLATPAK_ID").is_some() {
        return;
    }
    match apply(dir, name, on) {
        Ok(true) => reload(),
        Ok(false) => {}
        Err(e) => {
            eprintln!("Picacho: instant notifications: couldn't update the bus's service: {e}")
        }
    }
}

/// Picacho quits for good: the bus no longer starts it for pushes, until it
/// runs again (`unified_push` writes the service again then).
pub fn forget(dir: &Path) {
    set(dir, &crate::manage::unified_push::bus_name(dir), false);
}

fn services_dir() -> std::io::Result<PathBuf> {
    let base = directories::BaseDirs::new()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no home folder"))?;
    Ok(base.data_dir().join("dbus-1").join("services"))
}

/// Whether `name` is one of Picacho's bus names, and so a file name of
/// its own in the services folder.
fn own_name(name: &str) -> bool {
    use crate::manage::unified_push::BUS_NAME;
    (name == BUS_NAME || name.starts_with(&format!("{BUS_NAME}.")))
        && name.len() <= 255
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_')
}

/// Writes or removes the service file; returns whether it changed.
fn apply(dir: &Path, name: &str, on: bool) -> std::io::Result<bool> {
    if !own_name(name) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "not one of Picacho's bus names",
        ));
    }
    let path = services_dir()?.join(format!("{name}.service"));
    if !on {
        return match crate::sys::fs::remove_file(&path) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        };
    }
    // The AppImage file, when Picacho runs from one: what it mounts is gone
    // once it ends.
    let exe = crate::display::appimage::launcher()?;
    let text = service(name, &exe, dir)?;
    if crate::sys::fs::read(&path).is_ok_and(|old| old == text.as_bytes()) {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        crate::sys::fs::create_dir_all(parent)?;
    }
    // Written beside it and renamed, so the bus never reads half a file.
    let partial = path.with_extension("partial");
    crate::sys::fs::write(&partial, text.as_bytes())?;
    crate::sys::fs::rename(&partial, &path)?;
    Ok(true)
}

/// The service file starting the background process for `dir` by `exe`.
fn service(name: &str, exe: &Path, dir: &Path) -> std::io::Result<String> {
    let (exe, dir) = (exe.to_string_lossy(), dir.to_string_lossy());
    // A line break would end the Exec key and start keys of its own; the
    // bus's own parser takes no other control characters either.
    if [&exe, &dir].iter().any(|s| s.chars().any(char::is_control)) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "a path with a control character",
        ));
    }
    Ok(format!(
        "[D-BUS Service]\nName={name}\nExec={} {} {}\n",
        quote(&exe),
        crate::display::resident::PUSHED_FLAG,
        quote(&dir),
    ))
}

/// Quotes an argument for a service file's Exec key, which the bus splits
/// as a shell would (dbus-daemon's and dbus-broker's parsers alike): in
/// single quotes, inside which nothing is special but the quote itself.
fn quote(arg: &str) -> String {
    format!("'{}'", arg.replace('\'', r"'\''"))
}

/// Has the session bus read its service files again (dbus-broker reads
/// them only when asked; dbus-daemon notices on its own, and is asked
/// anyway). Best effort.
fn reload() {
    let reloaded = zbus::blocking::Connection::session().and_then(|c| {
        c.call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "ReloadConfig",
            &(),
        )
        .map(drop)
    });
    if let Err(e) = reloaded {
        eprintln!("Picacho: instant notifications: the session bus didn't reload: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_files_start_the_background_process_with_quoted_paths() {
        let text = service(
            "tech.pinal.picacho.UnifiedPush",
            Path::new("/opt/Pi cacho/picacho"),
            Path::new("/home/ana/it's mail"),
        )
        .unwrap();
        assert_eq!(
            text,
            "[D-BUS Service]\nName=tech.pinal.picacho.UnifiedPush\n\
             Exec='/opt/Pi cacho/picacho' --pushed '/home/ana/it'\\''s mail'\n"
        );
        assert!(
            service(
                "tech.pinal.picacho.UnifiedPush",
                Path::new("/bin/picacho"),
                Path::new("/tmp/a\nExec=/bin/evil")
            )
            .is_err()
        );
    }

    #[test]
    fn only_picachos_own_names_become_files() {
        assert!(own_name("tech.pinal.picacho.UnifiedPush"));
        assert!(own_name("tech.pinal.picacho.UnifiedPush.P0123456789abcdef"));
        assert!(!own_name("tech.pinal.picacho.UnifiedPushX"));
        assert!(!own_name("tech.pinal.picacho.UnifiedPush./../../x"));
        assert!(!own_name("org.unifiedpush.Distributor.kde"));
        assert!(apply(Path::new("/tmp"), "../evil", true).is_err());
    }
}
