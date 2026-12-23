//! The app's identity on the Linux desktop. GPUI cannot give a window its own
//! icon there: Wayland compositors and X11 docks look the window's app ID up
//! in a desktop entry and take the icon from it. So every window carries
//! [`APP_ID`], and [`register`] installs a desktop entry and icon under that
//! name for the current user. Failures are ignored: a missing icon must never
//! stop the app.

/// The window app ID (Wayland) and WM_CLASS (X11), and the desktop entry's
/// and icon's name. Matches the macOS bundle identifier.
pub const APP_ID: &str = "tech.pinal.picacho";

/// Installs the desktop entry and icon in `$XDG_DATA_HOME` (by default
/// `~/.local/share`), or updates them when this build differs. Skipped when
/// a system package already provides the entry, or inside a sandbox that
/// ships its own.
pub fn register() {
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    crate::sys::thread::spawn(|| {
        let _ = install();
    });
}

/// Ensures the desktop entry is written synchronously before asking `xdg-mime`
/// or `xdg-settings` to make Picacho the default email app.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub fn register_sync() {
    let _ = install();
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn install() -> std::io::Result<()> {
    const ICON: &[u8] = include_bytes!("../../assets/brand/icon.png");
    if std::env::var_os("FLATPAK_ID").is_some() || std::env::var_os("SNAP").is_some() {
        return Ok(());
    }
    let Some(base) = directories::BaseDirs::new() else {
        return Ok(());
    };
    let data = base.data_dir();
    let system = system_data_dirs(data, std::env::var("XDG_DATA_DIRS").ok().as_deref());
    let _ = install_plasmoids(data, &system);
    // KRunner finds Picacho's search (`system_search::desktop_search`)
    // here; GNOME reads only the system's folders, which packages fill.
    let runner = format!("krunner/dbusplugins/{APP_ID}.desktop");
    if system.iter().any(|dir| dir.join(&runner).is_file()) {
        // A package's: the copy here would answer twice.
        let _ = crate::sys::fs::remove_file(data.join(&runner));
    } else {
        let _ = write_if_changed(
            &data.join(&runner),
            include_bytes!("../../packaging/linux/tech.pinal.picacho.krunner.desktop"),
        );
    }

    let entry = format!("applications/{APP_ID}.desktop");
    if system.iter().any(|dir| dir.join(&entry).exists()) {
        // A package's entry: one Picacho wrote here before would hide it,
        // starting the build that wrote it.
        remove_own_entry(&data.join(&entry));
        return Ok(());
    }
    // The AppImage file, when Picacho runs from one: the folder it mounts
    // (where this executable is) changes each time.
    let exe = crate::display::appimage::launcher()?;
    // A line break in the path would end the Exec key and start keys of
    // its own; such a path gets no entry.
    if exe.to_string_lossy().contains(['\n', '\r']) {
        return Ok(());
    }
    let desktop = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Picacho\n\
         {}\
         Exec={} %U\n\
         Icon={APP_ID}\n\
         StartupNotify=true\n\
         StartupWMClass={APP_ID}\n\
         Terminal=false\n\
         Categories=Network;Email;\n\
         MimeType=x-scheme-handler/mailto;x-scheme-handler/picacho;message/rfc822;application/vnd.ms-outlook;\n\
         {GENERATED}=true\n",
        localized_keys(),
        exec_quote(&exe.to_string_lossy()),
    );
    write_if_changed(
        &data.join(format!("icons/hicolor/256x256/apps/{APP_ID}.png")),
        ICON,
    )?;
    write_if_changed(&data.join(entry), desktop.as_bytes())
}

/// Marks the desktop entries Picacho writes for itself, so that one is
/// removed (`remove_own_entry`) but never one a person made or edited
/// (with a menu editor, which writes to the same place).
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
const GENERATED: &str = "X-Picacho-Generated";

/// Removes the desktop entry at `path` if Picacho wrote it.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn remove_own_entry(path: &std::path::Path) {
    // Ours are a few KiB; anything larger isn't one.
    let Ok(meta) = crate::sys::fs::symlink_metadata(path) else {
        return;
    };
    if !meta.is_file() || meta.len() > 64 * 1024 {
        return;
    }
    let marker = format!("{GENERATED}=true");
    let ours = crate::sys::fs::read_to_string(path)
        .is_ok_and(|text| text.lines().any(|line| line.trim() == marker));
    if ours {
        let _ = crate::sys::fs::remove_file(path);
    }
}

/// The desktop entry's GenericName, Comment and Keywords lines: in English,
/// then in each language Picacho has that words them otherwise (`Key[ll_CC]`),
/// for app menus to show in their reader's language.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn localized_keys() -> String {
    use std::fmt::Write;
    let words = || {
        [
            ("GenericName", t!("desktop-generic-name")),
            ("Comment", t!("desktop-comment")),
            ("Keywords", t!("desktop-keywords")),
        ]
    };
    // A line break would end the key and start keys of its own.
    let one_line = |text: &str| text.replace(['\n', '\r'], " ");
    let english = crate::i18n::in_source(words);
    let mut lines = String::new();
    for (key, text) in english {
        let _ = writeln!(lines, "{key}={}", one_line(text));
    }
    for &(code, _) in crate::i18n::languages() {
        // Desktop entries name locales as POSIX does: pt_BR, not pt-BR.
        let locale = code.replace('-', "_");
        for ((key, text), (_, source)) in crate::i18n::in_language(code, words)
            .into_iter()
            .zip(english)
        {
            if text != source {
                let _ = writeln!(lines, "{key}[{locale}]={}", one_line(text));
            }
        }
    }
    lines
}

/// Picacho's KDE Plasma 6 widgets (`packaging/linux/plasmoids/`): each
/// widget's folder under `plasma/plasmoids/`, and its files there. Native
/// packages install the same folders in `/usr/share/plasma/plasmoids/`
/// (`scripts/package-linux.sh`).
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
macro_rules! plasmoids {
    ($($widget:literal => [$($file:literal),* $(,)?]),* $(,)?) => {
        &[$((
            concat!("tech.pinal.picacho.", $widget),
            &[$((
                $file,
                include_bytes!(concat!(
                    "../../packaging/linux/plasmoids/tech.pinal.picacho.",
                    $widget,
                    "/",
                    $file
                )) as &[u8],
            )),*],
        )),*]
    };
}

/// Each widget's id, and its files (path in its folder, contents).
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
type Plasmoid = (&'static str, &'static [(&'static str, &'static [u8])]);

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
const PLASMOIDS: &[Plasmoid] = plasmoids![
    "inbox" => [
        "metadata.json",
        "contents/config/main.xml",
        "contents/config/config.qml",
        "contents/ui/configGeneral.qml",
        "contents/ui/main.qml",
    ],
    "unread" => [
        "metadata.json",
        "contents/config/main.xml",
        "contents/config/config.qml",
        "contents/ui/configGeneral.qml",
        "contents/ui/main.qml",
    ],
    "calendar" => [
        "metadata.json",
        "contents/ui/main.qml",
    ],
    "packages" => [
        "metadata.json",
        "contents/config/main.xml",
        "contents/config/config.qml",
        "contents/ui/configGeneral.qml",
        "contents/ui/main.qml",
    ],
    "receipts" => [
        "metadata.json",
        "contents/config/main.xml",
        "contents/config/config.qml",
        "contents/ui/configGeneral.qml",
        "contents/ui/main.qml",
    ],
    "trips" => [
        "metadata.json",
        "contents/config/main.xml",
        "contents/config/config.qml",
        "contents/ui/configGeneral.qml",
        "contents/ui/main.qml",
    ],
];

/// Installs Picacho's KDE Plasma 6 desktop & panel widgets into
/// `$XDG_DATA_HOME/plasma/plasmoids/` so Plasma users can add them directly
/// from "Add Widgets…". Their words come with the snapshot they show
/// (`widgets::labels`), in the language Picacho shows; their names and
/// descriptions get each language's in `metadata.json` (`named`).
///
/// A widget a system package installs (in `/usr/share/plasma/plasmoids/`)
/// is left to it: the copy here would hide the package's, and stay as this
/// build left it after the package is updated, so it is removed.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn install_plasmoids(data: &std::path::Path, system: &[std::path::PathBuf]) -> std::io::Result<()> {
    for (id, files) in PLASMOIDS {
        let folder = data.join("plasma/plasmoids").join(id);
        let packaged = format!("plasma/plasmoids/{id}/metadata.json");
        if system.iter().any(|dir| dir.join(&packaged).is_file()) {
            remove_own_copy(&folder, "metadata.json");
            continue;
        }
        for (rel, bytes) in *files {
            let path = folder.join(rel);
            if *rel == "metadata.json" {
                write_if_changed(&path, &named(bytes))?;
            } else {
                write_if_changed(&path, bytes)?;
            }
        }
    }
    Ok(())
}

/// Removes `folder`, a copy of something Picacho installed here that a
/// system package now installs, if it holds `marker` (Picacho's files).
/// `remove_dir_all` doesn't follow links out of it.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn remove_own_copy(folder: &std::path::Path, marker: &str) {
    let is_folder = crate::sys::fs::symlink_metadata(folder).is_ok_and(|m| m.is_dir());
    if is_folder && folder.join(marker).is_file() {
        let _ = crate::sys::fs::remove_dir_all(folder);
    }
}

/// The system's data folders (`$XDG_DATA_DIRS`, by default `/usr/local/share`
/// and `/usr/share`), where packages install desktop entries, widgets and
/// plugins, less `data` itself (some sessions list the user's own folder
/// there too, which would make what Picacho writes look packaged).
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn system_data_dirs(data: &std::path::Path, value: Option<&str>) -> Vec<std::path::PathBuf> {
    use std::path::{Path, PathBuf};
    let own = crate::sys::fs::canonicalize(data).unwrap_or_else(|_| data.to_owned());
    value
        .filter(|dirs| !dirs.is_empty())
        .unwrap_or("/usr/local/share:/usr/share")
        .split(':')
        .map(Path::new)
        // Relative entries are to be ignored (XDG Base Directory spec).
        .filter(|dir| dir.is_absolute())
        .filter(|dir| {
            let dir = crate::sys::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
            dir != own
        })
        .map(PathBuf::from)
        .collect()
}

/// A widget's metadata.json with its name and description in each language
/// Picacho has (`Name[de]`), for Plasma's widget list.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn named(metadata: &[u8]) -> Vec<u8> {
    let Ok(mut json) = serde_json::from_slice::<serde_json::Value>(metadata) else {
        return metadata.to_vec();
    };
    let id = json["KPlugin"]["Id"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let Some(words) = plasmoid_words(&id) else {
        return metadata.to_vec();
    };
    let english = crate::i18n::in_source(words);
    let plugin = &mut json["KPlugin"];
    // This build's: Plasma reloads a widget whose version changed.
    plugin["Version"] = env!("CARGO_PKG_VERSION").into();
    for &(code, _) in crate::i18n::languages() {
        let locale = code.replace('-', "_");
        let (name, description) = crate::i18n::in_language(code, words);
        if name != english.0 {
            plugin[format!("Name[{locale}]")] = name.into();
        }
        if description != english.1 {
            plugin[format!("Description[{locale}]")] = description.into();
        }
    }
    serde_json::to_vec_pretty(&json).unwrap_or_else(|_| metadata.to_vec())
}

/// A widget's name and description, by its id.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn plasmoid_words(id: &str) -> Option<fn() -> (&'static str, &'static str)> {
    Some(match id {
        "tech.pinal.picacho.inbox" => || {
            (
                t!("widgets-plasmoid-inbox"),
                t!("widgets-plasmoid-inbox-about"),
            )
        },
        "tech.pinal.picacho.unread" => || {
            (
                t!("widgets-plasmoid-unread"),
                t!("widgets-plasmoid-unread-about"),
            )
        },
        "tech.pinal.picacho.calendar" => || {
            (
                t!("widgets-plasmoid-calendar"),
                t!("widgets-plasmoid-calendar-about"),
            )
        },
        "tech.pinal.picacho.packages" => || {
            (
                t!("widgets-plasmoid-packages"),
                t!("widgets-plasmoid-packages-about"),
            )
        },
        "tech.pinal.picacho.receipts" => || {
            (
                t!("widgets-plasmoid-receipts"),
                t!("widgets-plasmoid-receipts-about"),
            )
        },
        "tech.pinal.picacho.trips" => || {
            (
                t!("widgets-plasmoid-trips"),
                t!("widgets-plasmoid-trips-about"),
            )
        },
        _ => return None,
    })
}

/// Writes `bytes` to `path` unless it already holds them, so launchers do
/// not reload on every start.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub(super) fn write_if_changed(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    if crate::sys::fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        crate::sys::fs::create_dir_all(dir)?;
    }
    // Write beside it and rename, so a launcher never reads half a file.
    let partial = path.with_extension("partial");
    crate::sys::fs::write(&partial, bytes)?;
    crate::sys::fs::rename(&partial, path)
}

/// Quotes a path for a desktop entry's Exec key.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub(super) fn exec_quote(path: &str) -> String {
    let mut out = String::from("\"");
    for ch in path.chars() {
        match ch {
            // Escaped for the Exec quoting, then the backslash itself is
            // escaped for the desktop entry's string value.
            '"' | '`' | '$' | '\\' => {
                out.push_str("\\\\");
                out.push(ch);
            }
            '%' => out.push_str("%%"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

#[cfg(all(test, any(target_os = "linux", target_os = "freebsd")))]
mod tests {
    #[test]
    fn exec_quote_escapes_reserved_characters() {
        assert_eq!(
            super::exec_quote("/opt/Pi cacho/picacho"),
            "\"/opt/Pi cacho/picacho\""
        );
        assert_eq!(super::exec_quote("/a$b%c"), "\"/a\\\\$b%%c\"");
    }

    #[test]
    fn plasmoids_are_named_as_their_metadata_names_them() {
        for (id, files) in super::PLASMOIDS {
            let (_, file) = files
                .iter()
                .find(|(rel, _)| *rel == "metadata.json")
                .unwrap();
            let json: serde_json::Value = serde_json::from_slice(&super::named(file)).unwrap();
            assert_eq!(json["KPlugin"]["Id"], *id);
            let (name, about) = crate::i18n::in_source(super::plasmoid_words(id).unwrap());
            assert_eq!(json["KPlugin"]["Name"], name, "{id}");
            assert_eq!(json["KPlugin"]["Description"], about, "{id}");
            // Plasma reads each version as the package's.
            assert_eq!(
                json["KPlugin"]["Version"],
                env!("CARGO_PKG_VERSION"),
                "{id}"
            );
        }
    }

    /// Every file in packaging/linux/plasmoids is installed, and every
    /// widget there is: a file left out would leave its widget broken.
    #[test]
    fn every_plasmoid_file_is_installed() {
        fn walk(dir: &std::path::Path, root: &std::path::Path, out: &mut Vec<String>) {
            for entry in crate::sys::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, root, out);
                } else {
                    out.push(
                        path.strip_prefix(root)
                            .unwrap()
                            .to_string_lossy()
                            .into_owned(),
                    );
                }
            }
        }
        let root =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("packaging/linux/plasmoids");
        let mut on_disk = Vec::new();
        walk(&root, &root, &mut on_disk);
        on_disk.sort();
        let mut listed: Vec<String> = super::PLASMOIDS
            .iter()
            .flat_map(|(id, files)| files.iter().map(move |(rel, _)| format!("{id}/{rel}")))
            .collect();
        listed.sort();
        assert_eq!(listed, on_disk);
    }

    #[test]
    fn a_packaged_plasmoid_replaces_the_copy_picacho_installed() {
        let scratch = crate::sys::temp_dir().join(format!(
            "picacho-plasmoids-{}-{:?}",
            std::process::id(),
            crate::sys::thread::current().id()
        ));
        let _ = crate::sys::fs::remove_dir_all(&scratch);
        let (data, system) = (scratch.join("data"), scratch.join("system"));
        super::install_plasmoids(&data, std::slice::from_ref(&system)).unwrap();
        let unread = data.join("plasma/plasmoids/tech.pinal.picacho.unread");
        assert!(unread.join("contents/ui/main.qml").is_file());
        // A package installs the Unread widget: Picacho's copy goes.
        let packaged = system.join("plasma/plasmoids/tech.pinal.picacho.unread");
        crate::sys::fs::create_dir_all(&packaged).unwrap();
        crate::sys::fs::write(packaged.join("metadata.json"), b"{}").unwrap();
        super::install_plasmoids(&data, std::slice::from_ref(&system)).unwrap();
        assert!(!unread.exists());
        assert!(
            data.join("plasma/plasmoids/tech.pinal.picacho.inbox/metadata.json")
                .is_file()
        );
        let _ = crate::sys::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn only_entries_picacho_wrote_are_removed() {
        let scratch = crate::sys::temp_dir().join(format!(
            "picacho-entries-{}-{:?}",
            std::process::id(),
            crate::sys::thread::current().id()
        ));
        crate::sys::fs::create_dir_all(&scratch).unwrap();
        let ours = scratch.join("ours.desktop");
        let edited = scratch.join("edited.desktop");
        crate::sys::fs::write(
            &ours,
            "[Desktop Entry]\nName=Picacho\nX-Picacho-Generated=true\n",
        )
        .unwrap();
        crate::sys::fs::write(&edited, "[Desktop Entry]\nName=My Picacho\n").unwrap();
        super::remove_own_entry(&ours);
        super::remove_own_entry(&edited);
        assert!(!ours.exists());
        assert!(edited.exists());
        let _ = crate::sys::fs::remove_dir_all(&scratch);
    }

    #[test]
    fn system_data_dirs_leave_out_the_users_own_and_relative_ones() {
        let data = std::path::Path::new("/home/someone/.local/share");
        assert_eq!(
            super::system_data_dirs(data, None),
            [
                std::path::PathBuf::from("/usr/local/share"),
                "/usr/share".into()
            ]
        );
        assert_eq!(
            super::system_data_dirs(
                data,
                Some("/home/someone/.local/share:relative/share:/opt/share")
            ),
            [std::path::PathBuf::from("/opt/share")]
        );
    }

    #[test]
    fn localized_keys_are_one_line_each() {
        let keys = super::localized_keys();
        assert!(
            keys.starts_with(
                "GenericName=Email Client\nComment=Fast, native email for every inbox you have\n"
            ),
            "{keys}"
        );
        assert!(
            keys.contains("\nKeywords=mail;email;inbox;imap;\n"),
            "{keys}"
        );
        assert!(
            keys.lines()
                .all(|line| line.split_once('=').is_some_and(|(key, _)| !key.is_empty()))
        );
    }
}
