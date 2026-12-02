// A Windows app rather than a console one: launching it opens no console
// window. Debug builds keep the console for their output.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

/// The system's allocator, which in a PAC file's own process (see below)
/// is held to a memory limit; elsewhere it only passes calls on.
#[global_allocator]
static ALLOCATOR: sync::proxy::LimitedAllocator = sync::proxy::LimitedAllocator;

// First: `t!` (the interface's text) is for every module after it.
#[macro_use]
mod i18n;
mod display;
mod manage;
mod sync;

fn main() -> anyhow::Result<()> {
    // Before any other thread starts. The background process (see below)
    // keeps fewer of the allocator's arenas than the window's.
    let background = std::env::args_os()
        .nth(1)
        .is_some_and(|a| a == display::resident::FLAG || a == display::resident::PUSHED_FLAG);
    manage::memory::configure(!background);
    // Before any window, tray icon or notification.
    #[cfg(windows)]
    display::windows::set_app_identity();
    // Started by a Proton sign-in to show its human verification page.
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    // Started by Settings → Network's proxy auto-configuration, to run a
    // PAC file in a process of its own (`sync::proxy`).
    if first.as_deref() == Some(std::ffi::OsStr::new(sync::proxy::PAC_WORKER_FLAG)) {
        sync::proxy::pac_worker();
        return Ok(());
    }
    if first.as_deref() == Some(std::ffi::OsStr::new(sync::proton::VERIFY_FLAG)) {
        // On standard input, not in the arguments (see `proton::verify_human`).
        let mut url = String::new();
        let _ = std::io::BufRead::read_line(&mut std::io::stdin().lock(), &mut url);
        display::verify::run(url.trim());
    }
    // Started by the window's process as it quits, to check mail in the
    // background with a small process of its own (`display::resident`).
    if first.as_deref() == Some(std::ffi::OsStr::new(display::resident::FLAG)) {
        if let Some(dir) = args.next() {
            manage::paths::start_log("background");
            return display::resident::run(std::path::Path::new(&dir));
        }
        return Ok(());
    }
    // Started by the session bus for a push from the desktop's UnifiedPush
    // distributor (`display::push_activation`): the background process, if
    // a push may start it. Without a directory (a Flatpak's exported
    // service), the default one.
    if first.as_deref() == Some(std::ffi::OsStr::new(display::resident::PUSHED_FLAG)) {
        let dir = args
            .next()
            .map(std::path::PathBuf::from)
            .or_else(manage::paths::data_dir);
        if let Some(dir) = dir {
            manage::paths::start_log("background");
            return display::resident::run_pushed(&dir);
        }
        return Ok(());
    }
    // Widget snapshot helpers for external Linux bars/scripts (Waybar, Polybar,
    // Eww, Conky, etc.): print JSON and exit without touching the running app.
    let widget_json_flag = first.as_deref() == Some(std::ffi::OsStr::new("--widget-json"));
    let widget_waybar_flag = first.as_deref() == Some(std::ffi::OsStr::new("--widget-waybar"));
    if widget_json_flag || widget_waybar_flag {
        let path = manage::paths::start_data_dir().ok_or_else(|| {
            anyhow::anyhow!(t!("main-cannot-find-the-application-data-directory"))
        })?;
        // The snapshot the app (or its background process) keeps up to date.
        // The mail store isn't opened here: Picacho may be running, and only
        // one process opens it (see `display::instance`). Before the first
        // snapshot is written, an empty one is printed.
        let snap = manage::widgets::read_cached(&path).unwrap_or_else(|| {
            manage::widgets::Snapshot::empty("green", chrono::Utc::now().timestamp())
        });
        if widget_waybar_flag {
            println!("{}", manage::widgets::waybar_json(&snap));
        } else {
            println!("{}", serde_json::to_string(&snap)?);
        }
        return Ok(());
    }
    // Picacho's folder (`~/.picacho` on Linux; see `manage::paths`), with
    // what earlier versions kept elsewhere moved into it.
    manage::paths::prepare();
    manage::paths::start_log("picacho");
    // The background process opens the window on the directory it used, and
    // direct launches may pass `mailto:` links or `.eml`/`.msg` files, and
    // name a profile (`--profile`) or ask for the Profile Manager.
    let args = display::launch::parse_args(std::env::args_os().skip(1));
    let requests = args.requests;
    let mut registry = manage::profiles::Registry::load();
    let path = match args.data_dir.or_else(manage::paths::data_dir_from_env) {
        Some(path) => path,
        None => {
            let asked = args.profiles.with_environment();
            match &registry {
                Some(registry) if asked.profile.is_some() => {
                    let name = asked.profile.unwrap_or_default();
                    match registry.find(&name) {
                        Some(profile) => profile.path,
                        None => {
                            let known: Vec<String> =
                                registry.list().into_iter().map(|p| p.name).collect();
                            anyhow::bail!(t!(
                                "main-no-such-profile",
                                name = name,
                                profiles = known.join(", ")
                            ));
                        }
                    }
                }
                Some(chosen) if asked.manager || chosen.ask_at_start => {
                    if let Some(registry) = registry.take() {
                        display::run_profile_manager(registry, requests);
                    }
                    return Ok(());
                }
                Some(registry) => registry.start_profile().path,
                None => manage::paths::data_dir().ok_or_else(|| {
                    anyhow::anyhow!(t!("main-cannot-find-the-application-data-directory"))
                })?,
            }
        }
    };
    if let Some(registry) = registry.as_mut() {
        registry.touch(&path);
    }
    // Picacho may be running already, perhaps with no window (in the
    // background): show that one rather than open the cache twice.
    let listener = match display::instance::claim(&path, &requests) {
        Some(display::instance::Claim::Forwarded) => return Ok(()),
        // Running already but not answering: opening the cache too would
        // have two processes check the same accounts.
        Some(display::instance::Claim::Busy) => {
            anyhow::bail!(t!("main-picacho-is-already-running-but-isnt"))
        }
        Some(display::instance::Claim::Primary(listener)) => Some(listener),
        None => None,
    };
    for r in display::launch::load_pending(&path) {
        display::launch::push(r);
    }
    for r in requests {
        display::launch::push(r);
    }
    match manage::store::Store::open(&path) {
        Ok(store) => display::run(std::sync::Arc::new(store), listener),
        // An encrypted database whose key is gone, a keychain that refused:
        // a window says so and offers what can be done, rather than the
        // app quitting with a message nobody sees.
        Err(e) => {
            eprintln!("Picacho: {e:#}");
            display::run_recovery(path, e, listener);
        }
    }
    Ok(())
}
