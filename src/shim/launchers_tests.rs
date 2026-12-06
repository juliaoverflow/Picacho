use super::Scratch;
use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// A file of the repository's packaging.
fn packaged(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)
}

/// Held while a file is open for writing and while a process starts: a
/// process forked meanwhile (by another test's thread) would hold the file
/// open too, and running it would fail as busy (ETXTBSY).
static SPAWNING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Writes an executable at `path`.
fn executable(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    {
        let _held = SPAWNING.lock().unwrap_or_else(|e| e.into_inner());
        fs::write(path, text).unwrap();
    }
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

/// Copies the packaged `rel` to `path`, executable.
fn install(rel: &str, path: &Path) {
    executable(path, &fs::read_to_string(packaged(rel)).unwrap());
}

/// A stand-in for Picacho that prints its name, arguments and first line
/// of standard input, says something on standard error, and exits with 3.
fn stand_in(name: &str) -> String {
    format!(
        "#!/bin/sh\nprintf '{name}'\nfor a in \"$@\"; do printf '|%s' \"$a\"; done\n\
         read -r line || true\n\
         printf '|in=%s\\n' \"$line\"\necho complaint >&2\nexit 3\n"
    )
}

/// Runs `program` with `args`, `input` on standard input, and only the
/// environment given (PATH included).
fn run(program: &Path, args: &[&str], env: &[(&str, &str)], input: &str) -> Output {
    let held = SPAWNING.lock().unwrap_or_else(|e| e.into_inner());
    let mut child = Command::new(program)
        .args(args)
        .env_clear()
        .envs(env.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(held);
    {
        use std::io::Write as _;
        let mut stdin = child.stdin.take().unwrap();
        let _ = stdin.write_all(input.as_bytes());
    }
    child.wait_with_output().unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The system's tools, for scripts run with a cleared environment.
const SYSTEM_PATH: &str = "/usr/bin:/bin";

/// A Picacho.app laid out as scripts/bundle.sh makes it, with a stand-in
/// program. Returns the app's folder.
fn mac_app(scratch: &Scratch) -> PathBuf {
    let app = scratch.0.join("Applications/Picacho.app");
    executable(&app.join("Contents/MacOS/picacho"), &stand_in("app"));
    install(
        "packaging/macos/picacho-cli",
        &app.join("Contents/Resources/bin/picacho"),
    );
    install(
        "packaging/macos/install-cli.sh",
        &app.join("Contents/Resources/install-cli.sh"),
    );
    app
}

#[test]
fn macos_launcher_follows_links_to_the_app() {
    let scratch = Scratch::new("mac-links");
    let app = mac_app(&scratch);
    let launcher = app.join("Contents/Resources/bin/picacho");
    // A relative link to an absolute one, as an installer and a person
    // might leave them.
    let links = scratch.0.join("links");
    fs::create_dir_all(&links).unwrap();
    symlink(&launcher, links.join("picacho-real")).unwrap();
    let bin = scratch.0.join("bin");
    fs::create_dir_all(&bin).unwrap();
    symlink("../links/picacho-real", bin.join("picacho")).unwrap();
    let out = run(
        &bin.join("picacho"),
        &["mcp", "--profile", "Work Mail", ""],
        &[("PATH", SYSTEM_PATH)],
        "{\"jsonrpc\":\"2.0\"}\n",
    );
    assert_eq!(out.status.code(), Some(3), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "app|mcp|--profile|Work Mail||in={\"jsonrpc\":\"2.0\"}\n"
    );
    assert_eq!(stderr(&out), "complaint\n");
}

#[test]
fn macos_launcher_opens_the_app_without_arguments() {
    let scratch = Scratch::new("mac-open");
    let app = mac_app(&scratch);
    let tools = scratch.0.join("tools");
    executable(
        &tools.join("open"),
        "#!/bin/sh\nprintf 'open'\nfor a in \"$@\"; do printf '|%s' \"$a\"; done\necho\n",
    );
    let path = format!("{}:{SYSTEM_PATH}", tools.display());
    let launcher = app.join("Contents/Resources/bin/picacho");
    let out = run(&launcher, &[], &[("PATH", &path)], "");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), format!("open|{}\n", app.display()));
    // Unless told to run the program here.
    let out = run(
        &launcher,
        &[],
        &[("PATH", &path), ("PICACHO_CLI_NO_OPEN", "1")],
        "",
    );
    assert_eq!(stdout(&out), "app|in=\n");
}

#[test]
fn macos_launcher_says_when_the_app_is_gone() {
    let scratch = Scratch::new("mac-gone");
    let app = mac_app(&scratch);
    fs::remove_file(app.join("Contents/MacOS/picacho")).unwrap();
    let out = run(
        &app.join("Contents/Resources/bin/picacho"),
        &["unread"],
        &[("PATH", SYSTEM_PATH)],
        "",
    );
    assert_eq!(out.status.code(), Some(127));
    assert!(stdout(&out).is_empty());
    assert!(stderr(&out).contains("Picacho.app's program isn't beside"));
}

#[test]
fn macos_install_links_replaces_its_own_and_uninstalls() {
    let scratch = Scratch::new("mac-install");
    let app = mac_app(&scratch);
    let installer = app.join("Contents/Resources/install-cli.sh");
    let launcher = app.join("Contents/Resources/bin/picacho");
    let bin = scratch.0.join("bin");
    fs::create_dir_all(&bin).unwrap();
    let dir = bin.to_str().unwrap();
    let home = scratch.0.to_str().unwrap();
    let env = [("PATH", SYSTEM_PATH), ("HOME", home)];
    let link = bin.join("picacho");

    let out = run(&installer, &[dir], &env, "");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(fs::read_link(&link).unwrap(), launcher);
    assert!(stdout(&out).contains("isn't on PATH"));
    // The link runs the app.
    let out = run(&link, &["status"], &env, "");
    assert_eq!(stdout(&out), "app|status|in=\n");

    // Another Picacho.app's link (the app moved) is replaced.
    fs::remove_file(&link).unwrap();
    symlink("/Old/Picacho.app/Contents/Resources/bin/picacho", &link).unwrap();
    let out = run(&installer, &[dir], &env, "");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(fs::read_link(&link).unwrap(), launcher);

    // Something else is left alone, unless forced.
    fs::remove_file(&link).unwrap();
    fs::write(&link, "someone else's").unwrap();
    let out = run(&installer, &[dir], &env, "");
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("isn't Picacho's"));
    assert_eq!(fs::read_to_string(&link).unwrap(), "someone else's");
    let out = run(&installer, &["--uninstall", dir], &env, "");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(fs::read_to_string(&link).unwrap(), "someone else's");
    let out = run(&installer, &["--force", dir], &env, "");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(fs::read_link(&link).unwrap(), launcher);

    let out = run(&installer, &["--uninstall", dir], &env, "");
    assert_eq!(out.status.code(), Some(0));
    assert!(fs::symlink_metadata(&link).is_err());

    // Nonsense is refused.
    for args in [&["--force", "--uninstall"][..], &["a", "b"], &["--bogus"]] {
        assert_eq!(run(&installer, args, &env, "").status.code(), Some(2));
    }
}

#[test]
fn macos_installer_runs_only_inside_the_app() {
    let scratch = Scratch::new("mac-outside");
    let installer = scratch.0.join("install-cli.sh");
    install("packaging/macos/install-cli.sh", &installer);
    let out = run(
        &installer,
        &[scratch.0.to_str().unwrap()],
        &[("PATH", SYSTEM_PATH), ("HOME", scratch.0.to_str().unwrap())],
        "",
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("inside Picacho.app"));
}

/// The Flatpak wrapper, with a stand-in `flatpak` that prints what it was
/// given, one argument a line.
fn flatpak_env(scratch: &Scratch) -> (PathBuf, String) {
    let wrapper = scratch.0.join("bin/picacho");
    install("packaging/linux/picacho-flatpak", &wrapper);
    let tools = scratch.0.join("tools");
    executable(
        &tools.join("flatpak"),
        "#!/bin/sh\nfor a in \"$@\"; do printf '%s\\n' \"$a\"; done\nread -r line || true\n\
         printf 'in=%s\\n' \"$line\"\nexit 4\n",
    );
    (wrapper, format!("{}:{SYSTEM_PATH}", tools.display()))
}

#[test]
fn flatpak_wrapper_runs_picacho_in_the_sandbox() {
    let scratch = Scratch::new("flatpak");
    let (wrapper, path) = flatpak_env(&scratch);
    let out = run(
        &wrapper,
        &["search", "from:ana", "--json", "", "--user"],
        &[("PATH", &path)],
        "line\n",
    );
    assert_eq!(out.status.code(), Some(4), "{}", stderr(&out));
    assert_eq!(
        stdout(&out),
        "run\n--die-with-parent\n--command=picacho\ntech.pinal.picacho\n\
         search\nfrom:ana\n--json\n\n--user\nin=line\n"
    );
    let out = run(
        &wrapper,
        &["mcp"],
        &[
            ("PATH", &path),
            ("PICACHO_FLATPAK_BRANCH", "beta"),
            ("PICACHO_FLATPAK_INSTALLATION", "system"),
        ],
        "",
    );
    assert_eq!(
        stdout(&out),
        "run\n--die-with-parent\n--system\n--branch=beta\n--command=picacho\n\
         tech.pinal.picacho\nmcp\nin=\n"
    );
}

#[test]
fn flatpak_wrapper_refuses_settings_flatpak_would_misread() {
    let scratch = Scratch::new("flatpak-bad");
    let (wrapper, path) = flatpak_env(&scratch);
    for (key, value) in [
        ("PICACHO_FLATPAK_BRANCH", "--filesystem=host"),
        ("PICACHO_FLATPAK_BRANCH", "beta stable"),
        ("PICACHO_FLATPAK_BRANCH", "a/b"),
        ("PICACHO_FLATPAK_INSTALLATION", "--filesystem=host"),
        ("PICACHO_FLATPAK_ID", "-x"),
        ("PICACHO_FLATPAK_ID", "tech.pinal.picacho --filesystem=host"),
    ] {
        let out = run(&wrapper, &["unread"], &[("PATH", &path), (key, value)], "");
        assert_eq!(out.status.code(), Some(2), "{key}={value:?}");
        assert!(stdout(&out).is_empty(), "{key}={value:?}");
    }
    // No Flatpak at all.
    let out = run(&wrapper, &["unread"], &[("PATH", "/nonexistent")], "");
    assert_eq!(out.status.code(), Some(127));
    assert!(stderr(&out).contains("Flatpak isn't installed"));
}

/// An AppDir laid out as scripts/release/appdir.py makes it, with a
/// stand-in Picacho; and a stand-in AppImage, at a path with a space and
/// a quote, that runs AppRun as the AppImage's runtime would.
fn appimage(scratch: &Scratch) -> (PathBuf, PathBuf) {
    let appdir = scratch.0.join("mount");
    install("packaging/linux/AppRun", &appdir.join("AppRun"));
    executable(&appdir.join("usr/bin/picacho"), &stand_in("appimage"));
    for name in ["appimage-cli.sh", "picacho-appimage"] {
        install(
            &format!("packaging/linux/{name}"),
            &appdir.join("usr/share/picacho/cli").join(name),
        );
    }
    let file = scratch.0.join("My Apps/Pi'cacho $x.AppImage");
    executable(
        &file,
        &format!(
            "#!/bin/sh\nAPPDIR='{}' APPIMAGE=\"$0\" exec '{}/AppRun' \"$@\"\n",
            appdir.display(),
            appdir.display()
        ),
    );
    (appdir, file)
}

#[test]
fn appimage_installs_a_command_line_that_runs_it() {
    let scratch = Scratch::new("appimage");
    let (_, file) = appimage(&scratch);
    let bin = scratch.0.join("home/.local/bin");
    let home = scratch.0.join("home");
    let env = [("PATH", SYSTEM_PATH), ("HOME", home.to_str().unwrap())];

    // Without --install-cli, the AppImage is Picacho.
    let out = run(&file, &["unread", "--json"], &env, "x\n");
    assert_eq!(stdout(&out), "appimage|unread|--json|in=x\n");

    let out = run(&file, &["--install-cli"], &env, "");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let wrapper = bin.join("picacho");
    assert!(
        fs::read_to_string(&wrapper)
            .unwrap()
            .lines()
            .nth(1)
            .unwrap()
            .starts_with("# picacho-appimage-cli:")
    );
    let out = run(
        &wrapper,
        &["mcp", "a b", ""],
        &env,
        "{\"jsonrpc\":\"2.0\"}\n",
    );
    assert_eq!(out.status.code(), Some(3), "{}", stderr(&out));
    assert_eq!(stdout(&out), "appimage|mcp|a b||in={\"jsonrpc\":\"2.0\"}\n");
    assert_eq!(stderr(&out), "complaint\n");

    // Installing again replaces its own wrapper.
    let out = run(&file, &["--install-cli"], &env, "");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));

    // The AppImage gone: the wrapper says so.
    let moved = scratch.0.join("moved.AppImage");
    fs::rename(&file, &moved).unwrap();
    let out = run(&wrapper, &["unread"], &env, "");
    assert_eq!(out.status.code(), Some(127));
    assert!(stderr(&out).contains("isn't there any more"));
    // PICACHO_APPIMAGE names another, by its full path only.
    let named = [
        ("PATH", SYSTEM_PATH),
        ("PICACHO_APPIMAGE", moved.to_str().unwrap()),
    ];
    assert_eq!(
        stdout(&run(&wrapper, &["status"], &named, "")),
        "appimage|status|in=\n"
    );
    let relative = [
        ("PATH", SYSTEM_PATH),
        ("PICACHO_APPIMAGE", "moved.AppImage"),
    ];
    assert_eq!(
        run(&wrapper, &["status"], &relative, "").status.code(),
        Some(127)
    );
    fs::rename(&moved, &file).unwrap();

    let out = run(&file, &["--uninstall-cli"], &env, "");
    assert_eq!(out.status.code(), Some(0));
    assert!(fs::symlink_metadata(&wrapper).is_err());
}

#[test]
fn appimage_leaves_someone_elses_picacho_alone() {
    let scratch = Scratch::new("appimage-other");
    let (_, file) = appimage(&scratch);
    let bin = scratch.0.join("bin");
    let dir = bin.to_str().unwrap();
    let env = [("PATH", SYSTEM_PATH), ("HOME", scratch.0.to_str().unwrap())];
    let target = bin.join("picacho");
    fs::create_dir_all(&bin).unwrap();
    fs::write(&target, "#!/bin/sh\n# mine\n").unwrap();
    let out = run(&file, &["--install-cli", dir], &env, "");
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("isn't Picacho's"));
    let out = run(&file, &["--uninstall-cli", dir], &env, "");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(fs::read_to_string(&target).unwrap(), "#!/bin/sh\n# mine\n");
    // A link there is replaced, not followed, when forced.
    let elsewhere = scratch.0.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::remove_file(&target).unwrap();
    symlink(&elsewhere, &target).unwrap();
    let out = run(&file, &["--install-cli", "--force", dir], &env, "");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(fs::symlink_metadata(&target).unwrap().is_file());
    assert_eq!(fs::read_dir(&elsewhere).unwrap().count(), 0);
    // Nonsense is refused.
    for args in [
        &["--uninstall-cli", "--force"][..],
        &["--install-cli", "a", "b"],
    ] {
        assert_eq!(run(&file, args, &env, "").status.code(), Some(2));
    }
}

#[test]
fn appimage_install_needs_the_appimage() {
    let scratch = Scratch::new("appimage-bare");
    let (appdir, _) = appimage(&scratch);
    // AppRun started without the runtime's APPIMAGE (an extracted AppDir).
    let out = run(
        &appdir.join("AppRun"),
        &["--install-cli", scratch.0.join("bin").to_str().unwrap()],
        &[("PATH", SYSTEM_PATH), ("APPDIR", appdir.to_str().unwrap())],
        "",
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).contains("is for the AppImage"));
    assert!(!scratch.0.join("bin/picacho").exists());
}
