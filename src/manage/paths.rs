//! Where Picacho keeps its files on computers.
//!
//! On Linux and the BSDs (Flatpak included, whose sandbox sets the same
//! variables to its own folders) it follows the XDG base directories:
//!
//! - `$XDG_DATA_HOME/picacho` (`~/.local/share/picacho`): accounts, the mail
//!   cache and everything else the store keeps, Local AI's `models/`, and
//!   `fonts/` (`emoji_fonts`);
//! - `$XDG_CONFIG_HOME/picacho` (`~/.config/picacho`): keyboard shortcuts
//!   (`shortcuts.txt`) and `themes/`;
//! - `$XDG_CACHE_HOME/picacho` (`~/.cache/picacho`): what can be fetched or
//!   made again: opened attachments' copies, senders' logos (BIMI) and
//!   fetched certificate revocation lists;
//! - `$XDG_STATE_HOME/picacho` (`~/.local/state/picacho`): logs.
//!
//! On macOS and Windows it keeps one folder of its own,
//! `~/Library/Application Support/Picacho` or `%LOCALAPPDATA%\Picacho`, with
//! `data/`, `config/`, `models/` and `fonts/` in it; logs go to `Picacho` in the
//! user's temporary folder.
//!
//! `PICACHO_HOME` names such a folder anywhere (development, isolated
//! tests), with `logs/` in it too; `PICACHO_DATA_DIR` or `--data-dir` put
//! only the data elsewhere.
//!
//! Phones have none of these: Android and iOS give the app its own data
//! directory, and keep everything there.
use std::path::{Path, PathBuf};

/// Overrides the folder (for development and isolated tests).
pub const HOME_ENV: &str = "PICACHO_HOME";

/// How Picacho's files are laid out on this computer.
enum Layout {
    /// One folder of Picacho's own (macOS, Windows, `PICACHO_HOME`).
    Home(PathBuf),
    /// The XDG base directories (Linux and the BSDs). Boxed: on Windows
    /// the type is much larger than a path, though never used there.
    Xdg(Box<directories::ProjectDirs>),
}

fn home_env() -> Option<PathBuf> {
    std::env::var_os(HOME_ENV)
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
}

/// This computer's layout, or `None` on phones (and where no home folder is
/// known).
fn layout() -> Option<Layout> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    return None;
    #[allow(unreachable_code)]
    if let Some(dir) = home_env() {
        return Some(Layout::Home(dir));
    }
    #[cfg(target_os = "macos")]
    return directories::BaseDirs::new().map(|d| Layout::Home(d.data_dir().join("Picacho")));
    #[cfg(windows)]
    return directories::BaseDirs::new().map(|d| Layout::Home(d.data_local_dir().join("Picacho")));
    #[allow(unreachable_code)]
    directories::ProjectDirs::from("tech", "pinal", "picacho")
        .map(|dirs| Layout::Xdg(Box::new(dirs)))
}

/// The data directory, unless `PICACHO_DATA_DIR` (or the older
/// `PINAL_MAIL_DATA_DIR`) names another.
pub fn data_dir() -> Option<PathBuf> {
    data_dir_from_env().or_else(default_data_dir)
}

/// The data directory `PICACHO_DATA_DIR` (or the older
/// `PINAL_MAIL_DATA_DIR`) names, if either does.
pub fn data_dir_from_env() -> Option<PathBuf> {
    std::env::var_os("PICACHO_DATA_DIR")
        .or_else(|| std::env::var_os("PINAL_MAIL_DATA_DIR"))
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
}

/// The data directory a launch naming none opens: `PICACHO_DATA_DIR`'s,
/// else the profile that starts by default (`manage::profiles`), else
/// Picacho's own.
pub fn start_data_dir() -> Option<PathBuf> {
    data_dir_from_env()
        .or_else(|| super::profiles::Registry::load().map(|r| r.start_profile().path))
        .or_else(default_data_dir)
}

/// Picacho's own data directory.
pub fn default_data_dir() -> Option<PathBuf> {
    Some(match layout()? {
        Layout::Home(root) => root.join("data"),
        Layout::Xdg(dirs) => dirs.data_dir().to_owned(),
    })
}

/// Picacho's settings folder (shortcuts and themes).
pub fn config_dir() -> Option<PathBuf> {
    Some(match layout()? {
        Layout::Home(root) => root.join("config"),
        Layout::Xdg(dirs) => dirs.config_dir().to_owned(),
    })
}

/// Where profiles other than the default one keep their data directories
/// (`manage::profiles`): `profiles/` in Picacho's own folder on macOS and
/// Windows (and in `PICACHO_HOME`), `$XDG_DATA_HOME/picacho-profiles` on
/// Linux and the BSDs. Beside the default data directory, never inside it,
/// so nothing done to one profile's folder reaches another's.
pub fn profiles_dir() -> Option<PathBuf> {
    Some(match layout()? {
        Layout::Home(root) => root.join("profiles"),
        Layout::Xdg(dirs) => {
            let data = dirs.data_dir();
            match data.parent() {
                Some(parent) => parent.join("picacho-profiles"),
                None => data.join("profiles"),
            }
        }
    })
}

/// Where Local AI's models are kept for the store in `data`: `models/` in
/// Picacho's own folder for its data directory on macOS and Windows, and
/// for profiles kept in `profiles_dir` (which share the default profile's
/// models rather than downloading their own); otherwise inside the data
/// directory (on Linux, another `--data-dir`, tests and phones alike).
pub fn models_dir_for(data: &Path) -> PathBuf {
    shared_dir_for(data, "models")
}

/// Where the fonts Picacho downloads (`emoji_fonts`) are kept: `fonts/`
/// beside `models_dir_for`'s folder.
pub fn fonts_dir_for(data: &Path) -> PathBuf {
    shared_dir_for(data, "fonts")
}

fn shared_dir_for(data: &Path, name: &str) -> PathBuf {
    #[cfg(not(test))]
    {
        let in_profiles = profiles_dir()
            .is_some_and(|dir| data.parent().is_some_and(|parent| same_path(parent, &dir)));
        match layout() {
            Some(Layout::Home(root)) if in_profiles || same_path(data, &root.join("data")) => {
                return root.join(name);
            }
            Some(Layout::Xdg(dirs)) if in_profiles => return dirs.data_dir().join(name),
            _ => {}
        }
    }
    data.join(name)
}

/// Where the store in `data` keeps what can be fetched or made again
/// (opened attachments' copies, senders' logos, revocation lists): the XDG
/// cache folder for Picacho's own data directory on Linux; otherwise the
/// data directory itself.
pub fn cache_dir_for(data: &Path) -> PathBuf {
    #[cfg(not(test))]
    if let Some(Layout::Xdg(dirs)) = layout()
        && same_path(data, dirs.data_dir())
    {
        return dirs.cache_dir().to_owned();
    }
    data.to_owned()
}

/// Where the store in `data` keeps its settings file (`settings.json`):
/// Picacho's settings folder for its own data directory; otherwise the data
/// directory itself (another `--data-dir`, tests, phones).
pub fn config_dir_for(data: &Path) -> PathBuf {
    #[cfg(not(test))]
    if default_data_dir().is_some_and(|own| same_path(data, &own))
        && let Some(dir) = config_dir()
    {
        return dir;
    }
    data.to_owned()
}

/// Where the store in `data` keeps how the window was left (`state.json`):
/// the XDG state folder on Linux and the settings folder elsewhere, for
/// Picacho's own data directory; otherwise the data directory itself.
pub fn state_dir_for(data: &Path) -> PathBuf {
    #[cfg(not(test))]
    if default_data_dir().is_some_and(|own| same_path(data, &own)) {
        match layout() {
            Some(Layout::Xdg(dirs)) => return xdg_state_dir(&dirs),
            Some(Layout::Home(root)) => return root.join("config"),
            None => {}
        }
    }
    data.to_owned()
}

/// `$XDG_STATE_HOME/picacho`.
fn xdg_state_dir(dirs: &directories::ProjectDirs) -> PathBuf {
    match dirs.state_dir() {
        Some(dir) => dir.to_owned(),
        None => directories::BaseDirs::new()
            .map(|d| d.home_dir().join(".local/state/picacho"))
            .unwrap_or_else(|| dirs.data_dir().join("state")),
    }
}

/// The folders under the cache directory (see `cache_dir_for`).
const CACHED: [&str; 4] = ["attachments", "bimi", "crls-fetched", "senders"];

#[cfg_attr(test, allow(dead_code))]
fn same_path(a: &Path, b: &Path) -> bool {
    a == b
        || matches!(
            (crate::sys::fs::canonicalize(a), crate::sys::fs::canonicalize(b)),
            (Ok(a), Ok(b)) if a == b
        )
}

/// The folder logs go to, made if needed: `$XDG_STATE_HOME/picacho` on
/// Linux, `logs/` in `PICACHO_HOME`, and on macOS and Windows `Picacho` in
/// the user's own temporary folder. `None` when it can't be made.
pub fn logs_dir() -> Option<PathBuf> {
    let dir = match layout()? {
        Layout::Xdg(dirs) => xdg_state_dir(&dirs),
        Layout::Home(root) if home_env().is_some() => root.join("logs"),
        Layout::Home(_) => crate::sys::temp_dir().join("Picacho"),
    };
    create_private(&dir).ok()?;
    Some(dir)
}

/// Creates Picacho's folders (this user's alone) and moves what earlier
/// versions kept elsewhere into them. Nothing is moved over what is there
/// already, nor into a folder `PICACHO_HOME` names. Best effort: what can't
/// be moved stays where it was, and is said on standard error.
pub fn prepare() {
    let Some(layout) = layout() else { return };
    let elsewhere = home_env().is_some();
    match layout {
        Layout::Xdg(dirs) => prepare_xdg(&dirs),
        Layout::Home(root) => prepare_home(&root, elsewhere),
    }
}

/// Linux: data and settings have been in the XDG folders all along, but for
/// the `com.pinal.Picacho` and Pinal Mail data directories before them.
/// What the cache folder holds moves out of the data directory.
fn prepare_xdg(dirs: &directories::ProjectDirs) {
    let data = dirs.data_dir();
    let config = dirs.config_dir();
    let cache = dirs.cache_dir();
    for app in ["Picacho", "PinalMail"] {
        if let Some(old) = directories::ProjectDirs::from("com", "pinal", app) {
            move_into(old.data_dir(), data);
        }
    }
    for name in CACHED {
        move_into(&data.join(name), &cache.join(name));
    }
    let state = xdg_state_dir(dirs);
    for dir in [data, config, cache, &state] {
        if let Err(e) = create_private(dir) {
            eprintln!("Picacho: couldn't create {}: {e}", dir.display());
        }
    }
}

/// macOS and Windows: the data directory and settings folder
/// `directories::ProjectDirs` chose (`~/Library/Application
/// Support/tech.pinal.picacho`, `%APPDATA%\pinal\picacho`), and before those
/// the `com.pinal.Picacho` and Pinal Mail ones, move into Picacho's folder,
/// and models from inside the data directory to `models/`.
fn prepare_home(root: &Path, elsewhere: bool) {
    if let Err(e) = create_private(root) {
        eprintln!("Picacho: couldn't create {}: {e}", root.display());
        return;
    }
    let data = root.join("data");
    let config = root.join("config");
    let models = root.join("models");
    for (qualifier, org, app) in [
        ("tech", "pinal", "picacho"),
        ("com", "pinal", "Picacho"),
        ("com", "pinal", "PinalMail"),
    ] {
        if elsewhere {
            break;
        }
        let Some(old) = directories::ProjectDirs::from(qualifier, org, app) else {
            continue;
        };
        // Settings first: on macOS the settings folder is the data
        // directory itself.
        let old_config = old.config_dir();
        for name in ["shortcuts.txt", "themes"] {
            move_into(&old_config.join(name), &config.join(name));
        }
        move_into(old.data_dir(), &data);
        // Emptied by the moves above (Windows keeps settings apart).
        let _ = crate::sys::fs::remove_dir(old_config);
        let _ = crate::sys::fs::remove_dir(old.data_dir());
    }
    move_into(&data.join("models"), &models);
    for dir in [&data, &config, &models] {
        if let Err(e) = create_private(dir) {
            eprintln!("Picacho: couldn't create {}: {e}", dir.display());
        }
    }
}

/// The largest a log grows to before it is set aside as `<name>.old.log`
/// (replacing the one set aside before) and started again.
const LOG_LIMIT: u64 = 4 * 1024 * 1024;

/// Sends standard error (Picacho's messages, and panics) to
/// `<name>.log` in `logs_dir()`, unless it goes to a terminal already.
pub fn start_log(name: &str) {
    use std::io::IsTerminal as _;
    if std::io::stderr().is_terminal() {
        return;
    }
    let Some(dir) = logs_dir() else { return };
    let path = dir.join(format!("{name}.log"));
    if crate::sys::fs::metadata(&path).is_ok_and(|m| m.len() > LOG_LIMIT) {
        let _ = crate::sys::fs::rename(&path, dir.join(format!("{name}.old.log")));
    }
    let Ok(file) = crate::sys::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    else {
        return;
    };
    redirect_stderr(file);
    eprintln!(
        "--- Picacho {} started {} (process {}) ---",
        env!("CARGO_PKG_VERSION"),
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S %z"),
        std::process::id()
    );
}

#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "macos"))]
fn redirect_stderr(file: crate::sys::fs::File) {
    use std::os::fd::AsRawFd as _;
    // SAFETY: both descriptors are open; standard error now refers to the
    // log, which stays open after `file` is dropped.
    unsafe {
        libc::dup2(file.as_raw_fd(), libc::STDERR_FILENO);
    }
}

#[cfg(windows)]
fn redirect_stderr(file: crate::sys::fs::File) {
    use std::os::windows::io::IntoRawHandle as _;
    // Rust's standard error asks for the handle on every write. The handle
    // is kept open for the rest of the process.
    unsafe {
        windows_sys::Win32::System::Console::SetStdHandle(
            windows_sys::Win32::System::Console::STD_ERROR_HANDLE,
            file.into_raw_handle() as _,
        );
    }
}

#[cfg(not(any(
    windows,
    target_os = "linux",
    target_os = "freebsd",
    target_os = "macos"
)))]
fn redirect_stderr(_file: crate::sys::fs::File) {}

/// Creates `dir` (and its parents), readable by this user alone.
pub(crate) fn create_private(dir: &Path) -> std::io::Result<()> {
    crate::sys::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        crate::sys::fs::set_permissions(dir, crate::sys::fs::Permissions::from_mode(0o700))?;
    }
    #[cfg(windows)]
    let _ = crate::display::windows::restrict_to_user(dir);
    Ok(())
}

/// Moves `from` to `to` when `from` exists and `to` doesn't, copying it
/// when the two are on different disks.
fn move_into(from: &Path, to: &Path) {
    if !from.exists() || to.exists() || from == to {
        return;
    }
    if let Some(parent) = to.parent()
        && let Err(e) = create_private(parent)
    {
        eprintln!("Picacho: couldn't create {}: {e}", parent.display());
        return;
    }
    if crate::sys::fs::rename(from, to).is_ok() {
        return;
    }
    match copy_all(from, to) {
        Ok(()) => {
            let removed = if from.is_dir() {
                crate::sys::fs::remove_dir_all(from)
            } else {
                crate::sys::fs::remove_file(from)
            };
            if let Err(e) = removed {
                eprintln!(
                    "Picacho: copied {} but couldn't remove it: {e}",
                    from.display()
                );
            }
        }
        Err(e) => {
            // Half a copy would hide the original from the next try.
            let _ = crate::sys::fs::remove_dir_all(to).or_else(|_| crate::sys::fs::remove_file(to));
            eprintln!(
                "Picacho: couldn't move {} to {}: {e}",
                from.display(),
                to.display()
            );
        }
    }
}

fn copy_all(from: &Path, to: &Path) -> std::io::Result<()> {
    if !from.is_dir() {
        crate::sys::fs::copy(from, to)?;
        return Ok(());
    }
    crate::sys::fs::create_dir_all(to)?;
    for entry in crate::sys::fs::read_dir(from)? {
        let entry = entry?;
        copy_all(&entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_keep_what_is_there_and_cross_into_new_folders() -> std::io::Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-paths-{}", uuid::Uuid::new_v4()));
        let old = dir.join("old");
        crate::sys::fs::create_dir_all(old.join("models/tbs"))?;
        crate::sys::fs::write(old.join("mail.sqlite3"), "mail")?;
        crate::sys::fs::write(old.join("models/tbs/model.bin"), "model")?;
        move_into(&old, &dir.join("root/data"));
        move_into(&dir.join("root/data/models"), &dir.join("root/models"));
        assert!(!old.exists());
        assert_eq!(
            crate::sys::fs::read_to_string(dir.join("root/data/mail.sqlite3"))?,
            "mail"
        );
        assert_eq!(
            crate::sys::fs::read_to_string(dir.join("root/models/tbs/model.bin"))?,
            "model"
        );
        assert!(!dir.join("root/data/models").exists());

        // Never over what is there.
        crate::sys::fs::write(dir.join("other"), "other")?;
        move_into(&dir.join("other"), &dir.join("root/data/mail.sqlite3"));
        assert_eq!(
            crate::sys::fs::read_to_string(dir.join("root/data/mail.sqlite3"))?,
            "mail"
        );
        assert!(dir.join("other").exists());

        // A copy, as across disks, removes what it copied.
        crate::sys::fs::create_dir_all(dir.join("copy/a"))?;
        crate::sys::fs::write(dir.join("copy/a/b"), "b")?;
        copy_all(&dir.join("copy"), &dir.join("copied"))?;
        assert_eq!(crate::sys::fs::read_to_string(dir.join("copied/a/b"))?, "b");

        crate::sys::fs::remove_dir_all(&dir)
    }

    #[test]
    fn tests_keep_models_in_their_data_directory() {
        let data = Path::new("/tmp/picacho-store");
        assert_eq!(models_dir_for(data), data.join("models"));
    }
}
