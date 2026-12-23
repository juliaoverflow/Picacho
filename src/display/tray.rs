//! The tray icon: in the notification area (Windows), the menu bar (macOS),
//! or as a StatusNotifierItem (Linux and BSD: KDE, and GNOME with the
//! AppIndicator extension). It shows while Picacho runs in the background,
//! and while a window is open too when Settings asks for it (see `shell`).
//! Its menu opens Picacho's window or quits. On every system it also says
//! how much unread inbox mail there is (the workspace's, `workspaces`), in
//! its tooltip, and switches workspaces, from the widget snapshots Picacho
//! publishes.
//!
//! The snapshots arrive on a thread of their own (`follow`). Linux's tray
//! lives on ksni's thread and is told from there; macOS's and Windows' live
//! on the main thread, so the change is sent there as
//! `TrayCommand::Refresh`, which the app hands back to `apply`.
//!
//! A tray that can't be shown (no tray on this desktop) is no error:
//! `create` returns `None` and Picacho runs on without one. Dropping the
//! returned `Tray` removes the icon.
use futures::channel::mpsc::UnboundedSender;

/// What the tray asks of the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TrayCommand {
    /// Show Picacho's window, opening it if it is closed.
    Open,
    /// Open or focus Picacho's compact Desktop Widget window.
    Widget,
    /// Turn a workspace on (`None`: everything).
    Workspace(Option<String>),
    /// The counts or workspaces changed: the app calls `apply` on its main
    /// thread, where macOS's and Windows' tray lives. (Linux's never sends it.)
    #[cfg_attr(any(target_os = "linux", target_os = "freebsd"), allow(dead_code))]
    Refresh,
    Quit,
}

const TOOLTIP: &str = "Picacho";

/// The most workspaces the menu lists: more would not fit on a screen.
const MAX_WORKSPACES: usize = 64;
/// The most characters of a workspace's name shown (in the menu and the
/// tooltip); longer ones end in an ellipsis.
const MAX_NAME_CHARS: usize = 48;

/// What the tray shows of the mail, from the latest widget snapshot.
#[derive(Clone, Debug, Default, PartialEq)]
struct Status {
    /// Unread inbox mail (the workspace's).
    unread: usize,
    /// The workspace on; empty for everything.
    workspace: String,
    /// Every workspace (the first `MAX_WORKSPACES`): (id, name, on).
    workspaces: Vec<(String, String, bool)>,
}
impl Status {
    fn of(snapshot: &crate::manage::widgets::Snapshot) -> Self {
        Self {
            unread: snapshot.total_unread,
            workspace: snapshot.workspace.clone(),
            workspaces: snapshot
                .workspaces
                .iter()
                .take(MAX_WORKSPACES)
                .map(|w| (w.id.clone(), w.name.clone(), w.on))
                .collect(),
        }
    }
    /// The tooltip's words: how much is unread, and in which workspace.
    fn description(&self) -> String {
        let unread = if self.unread == 0 {
            t!("tray-no-unread").to_owned()
        } else {
            t!("tray-unread", count = self.unread)
        };
        if self.workspace.is_empty() {
            unread
        } else {
            t!(
                "tray-in-workspace",
                unread = unread,
                name = name_label(&self.workspace)
            )
        }
    }
}

/// A workspace's name as the tray shows it: on one line, without controls
/// or text-direction overrides (which could make it read as another), and
/// at most `MAX_NAME_CHARS` long.
fn name_label(name: &str) -> String {
    let mut label = String::with_capacity(name.len().min(MAX_NAME_CHARS * 4));
    let mut chars = name
        .trim()
        .chars()
        .filter(|c| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .map(|c| if c.is_control() { ' ' } else { c });
    for c in chars.by_ref().take(MAX_NAME_CHARS) {
        label.push(c);
    }
    if chars.next().is_some() {
        label.truncate(label.trim_end().len());
        label.push('…');
    }
    label
}

/// The whole tooltip, "Picacho" over the description, for the systems
/// whose tooltip is one text. Windows keeps 127 UTF-16 units of it (and
/// tray-icon would cut one in half, or drop the terminating zero), so it is
/// cut short at a character, with an ellipsis, to fit.
#[cfg_attr(any(target_os = "linux", target_os = "freebsd"), allow(dead_code))]
fn tooltip_text(status: &Status) -> String {
    const MAX_UNITS: usize = 127;
    let full = format!("{TOOLTIP}\n{}", status.description());
    if full.encode_utf16().count() <= MAX_UNITS {
        return full;
    }
    let mut units = 0;
    let mut text = String::with_capacity(full.len());
    for c in full.chars() {
        units += c.len_utf16();
        // One unit is kept for the ellipsis.
        if units > MAX_UNITS - 1 {
            break;
        }
        text.push(c);
    }
    text.truncate(text.trim_end().len());
    text.push('…');
    text
}

static STATUS: std::sync::Mutex<Option<Status>> = std::sync::Mutex::new(None);

/// What the tray shows now.
fn status() -> Status {
    STATUS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_default()
}

/// Shows `snapshot`'s counts and workspaces in the tray.
fn show(snapshot: &crate::manage::widgets::Snapshot) {
    let next = Status::of(snapshot);
    let mut status = STATUS.lock().unwrap_or_else(|e| e.into_inner());
    if status.as_ref() != Some(&next) {
        *status = Some(next);
        drop(status);
        platform::refresh();
    }
}

/// Keeps the tray's counts up to date with the snapshots `store`'s
/// process publishes, starting from the one last written. Once per process.
pub(super) fn follow(store: &crate::manage::store::Store) {
    use futures::StreamExt;
    static FOLLOWING: std::sync::Once = std::sync::Once::new();
    if let Some(snapshot) = crate::manage::widgets::read_cached(&store.path) {
        show(&snapshot);
    }
    FOLLOWING.call_once(|| {
        let mut updates = crate::manage::widgets::subscribe();
        let _ = crate::sys::thread::Builder::new()
            .name("picacho-tray-status".into())
            .spawn(move || {
                while let Some(snapshot) = futures::executor::block_on(updates.next()) {
                    show(&snapshot);
                }
            });
    });
}

/// The app icon as RGBA pixels, `size` pixels square.
fn icon_rgba(size: u32) -> Option<Vec<u8>> {
    const ICON: &[u8] = include_bytes!("../../assets/brand/icon.png");
    let image = image::load_from_memory_with_format(ICON, image::ImageFormat::Png).ok()?;
    let image = image.resize_exact(size, size, image::imageops::FilterType::Lanczos3);
    Some(image.into_rgba8().into_raw())
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub(super) use platform::create_patient;
pub(super) use platform::{Tray, apply, create, relabel};

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
mod platform {
    use super::*;
    use ksni::blocking::TrayMethods;

    /// The icon's D-Bus service runs on a thread of ksni's; this handle
    /// ends it when dropped.
    pub(in crate::display) struct Tray {
        handle: ksni::blocking::Handle<Sni>,
    }

    impl Tray {
        /// Shows that Picacho's window is opening: the icon pulses (KDE
        /// Plasma draws items that need attention so) until it goes. Off the
        /// caller's thread: the bus must never hold up opening the window.
        pub(in crate::display) fn opening(&self) {
            let handle = self.handle.clone();
            crate::sys::thread::spawn(move || {
                handle.update(|sni| sni.opening = true);
            });
        }
    }

    impl Drop for Tray {
        fn drop(&mut self) {
            // Asks the service to end without waiting for it: the bus must
            // never hold up the window.
            drop(self.handle.shutdown());
            *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
    }

    /// The icon showing, for `relabel`.
    static SHOWN: std::sync::Mutex<Option<ksni::blocking::Handle<Sni>>> =
        std::sync::Mutex::new(None);

    /// Sends the menu again, in the language now shown (`menu` words it as
    /// it's asked). Off the main thread: the bus must never hold it up.
    pub(in crate::display) fn relabel() {
        if SHOWN.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
            return;
        }
        // One thread sends them, however many come (counts change often):
        // a stalled bus holds up that thread alone, and what came meanwhile
        // goes as one update once it's free.
        static WORKER: std::sync::Mutex<Option<std::sync::mpsc::Sender<()>>> =
            std::sync::Mutex::new(None);
        let mut worker = WORKER.lock().unwrap_or_else(|e| e.into_inner());
        if worker.as_ref().is_some_and(|tx| tx.send(()).is_ok()) {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let _ = tx.send(());
        let spawned = crate::sys::thread::Builder::new()
            .name("tray-update".into())
            .spawn(move || {
                while rx.recv().is_ok() {
                    while rx.try_recv().is_ok() {}
                    let shown = SHOWN.lock().unwrap_or_else(|e| e.into_inner()).clone();
                    if let Some(handle) = shown {
                        handle.update(|_| {});
                    }
                }
            });
        *worker = spawned.is_ok().then_some(tx);
    }

    /// Sends the tooltip and menu again, with the counts now known.
    pub(super) fn refresh() {
        relabel();
    }

    /// Nothing to do on the main thread: ksni's thread asks for the tooltip
    /// and menu itself (`refresh`).
    pub(in crate::display) fn apply() {}

    pub(in crate::display) struct Sni {
        commands: UnboundedSender<TrayCommand>,
        icons: Vec<ksni::Icon>,
        /// The window is opening (see `Tray::opening`).
        opening: bool,
    }

    impl Sni {
        fn send(&self, command: TrayCommand) {
            let _ = self.commands.unbounded_send(command);
        }
        /// Opens the window (or the widget) with the activation token the
        /// tray gave this click, so it comes to the front on Wayland.
        fn open(&self, command: TrayCommand) {
            if let Some(token) = click_token() {
                crate::display::instance::offer_activation(token);
            }
            self.send(command);
        }
    }

    /// The tray's activation token for the click being handled. KDE Plasma
    /// sends it just before the click; others may send it a moment after,
    /// or never.
    fn click_token() -> Option<String> {
        for _ in 0..25 {
            if let Some(token) = ksni::current_xdg_activation_token() {
                return Some(token);
            }
            crate::sys::thread::sleep(std::time::Duration::from_millis(1));
        }
        None
    }

    impl ksni::Tray for Sni {
        fn id(&self) -> String {
            crate::display::desktop::APP_ID.into()
        }
        fn title(&self) -> String {
            TOOLTIP.into()
        }
        fn icon_pixmap(&self) -> Vec<ksni::Icon> {
            self.icons.clone()
        }
        fn status(&self) -> ksni::Status {
            if self.opening {
                ksni::Status::NeedsAttention
            } else {
                ksni::Status::Active
            }
        }
        fn attention_icon_pixmap(&self) -> Vec<ksni::Icon> {
            self.icons.clone()
        }
        fn tool_tip(&self) -> ksni::ToolTip {
            ksni::ToolTip {
                title: TOOLTIP.into(),
                description: status().description(),
                ..Default::default()
            }
        }
        fn activate(&mut self, _x: i32, _y: i32) {
            self.open(TrayCommand::Open);
        }
        fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
            use ksni::menu::{MenuItem, RadioGroup, RadioItem, StandardItem, SubMenu};
            let status = status();
            // The workspaces, to switch between, once there are any.
            let workspaces: Vec<MenuItem<Self>> = if status.workspaces.is_empty() {
                vec![]
            } else {
                let mut ids: Vec<Option<String>> = vec![None];
                let mut options = vec![RadioItem {
                    label: name_label(t!("workspaces-everything")).replace('_', "__"),
                    ..Default::default()
                }];
                let mut selected = 0;
                for (i, (id, name, on)) in status.workspaces.iter().enumerate() {
                    ids.push(Some(id.clone()));
                    options.push(RadioItem {
                        label: name_label(name).replace('_', "__"),
                        ..Default::default()
                    });
                    if *on {
                        selected = i + 1;
                    }
                }
                vec![
                    SubMenu {
                        label: t!("tray-workspace").into(),
                        submenu: vec![
                            RadioGroup {
                                selected,
                                select: Box::new(move |this: &mut Self, i: usize| {
                                    if let Some(id) = ids.get(i) {
                                        this.send(TrayCommand::Workspace(id.clone()));
                                    }
                                }),
                                options,
                            }
                            .into(),
                        ],
                        ..Default::default()
                    }
                    .into(),
                    MenuItem::Separator,
                ]
            };
            workspaces
                .into_iter()
                .chain([
                    StandardItem {
                        label: t!("tray-open-picacho").into(),
                        activate: Box::new(|this: &mut Self| this.open(TrayCommand::Open)),
                        ..Default::default()
                    }
                    .into(),
                    StandardItem {
                        label: t!("tray-desktop-widget").into(),
                        activate: Box::new(|this: &mut Self| this.open(TrayCommand::Widget)),
                        ..Default::default()
                    }
                    .into(),
                    MenuItem::Separator,
                    StandardItem {
                        label: t!("tray-quit-picacho").into(),
                        icon_name: "application-exit".into(),
                        activate: Box::new(|this: &mut Self| this.send(TrayCommand::Quit)),
                        ..Default::default()
                    }
                    .into(),
                ])
                .collect()
        }
    }

    /// Registers the icon with the desktop's tray. Talks to the session
    /// bus, so it runs off the main thread (see `shell`).
    pub(in crate::display) fn create(commands: UnboundedSender<TrayCommand>) -> Option<Tray> {
        spawn(commands, false)
    }

    /// As `create`, for the background process, which may start with the
    /// session (Settings → General), before the panel's tray is up: the
    /// icon then appears once a tray does, rather than never.
    pub(in crate::display) fn create_patient(
        commands: UnboundedSender<TrayCommand>,
    ) -> Option<Tray> {
        spawn(commands, true)
    }

    fn spawn(commands: UnboundedSender<TrayCommand>, patient: bool) -> Option<Tray> {
        let icons = [32, 64]
            .into_iter()
            .filter_map(|size| {
                let mut data = icon_rgba(size)?;
                // StatusNotifierItem wants ARGB, most significant byte first.
                for pixel in data.as_chunks_mut::<4>().0 {
                    pixel.rotate_right(1);
                }
                Some(ksni::Icon {
                    width: size as i32,
                    height: size as i32,
                    data,
                })
            })
            .collect();
        let tray = Sni {
            commands,
            icons,
            opening: false,
        };
        // A sandbox may not own the well-known name the specification
        // asks for; trays find the icon without it.
        let sandboxed =
            std::env::var_os("FLATPAK_ID").is_some() || std::env::var_os("SNAP").is_some();
        match tray
            .disable_dbus_name(sandboxed)
            .assume_sni_available(patient)
            .spawn()
        {
            Ok(handle) => {
                *SHOWN.lock().unwrap_or_else(|e| e.into_inner()) = Some(handle.clone());
                Some(Tray { handle })
            }
            Err(e) => {
                eprintln!("Picacho: no tray icon: {e}");
                None
            }
        }
    }
}

#[cfg(any(target_os = "macos", windows))]
mod platform {
    use super::*;
    use std::{
        cell::RefCell,
        marker::PhantomData,
        sync::{
            Mutex, Once,
            atomic::{AtomicBool, AtomicU64, Ordering},
        },
    };
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
        menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu},
    };

    const OPEN_ID: &str = "picacho-open";
    const WIDGET_ID: &str = "picacho-widget";
    const QUIT_ID: &str = "picacho-quit";
    const WORKSPACES_ID: &str = "picacho-workspaces";
    /// The workspace menu's "Everything".
    const EVERYTHING_ID: &str = "picacho-workspace-everything";
    /// Starts the id of each workspace's item; the workspace's id follows.
    const WORKSPACE_PREFIX: &str = "picacho-workspace:";

    /// Where the tray's events go. tray-icon takes its event handlers only
    /// once per process, so they read the current sender from here. `None`
    /// while no icon shows.
    static COMMANDS: Mutex<Option<UnboundedSender<TrayCommand>>> = Mutex::new(None);

    /// Sends `command` to the app; false when there's nowhere to send it.
    fn send(command: TrayCommand) -> bool {
        COMMANDS
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .is_some_and(|commands| commands.unbounded_send(command).is_ok())
    }

    /// A `TrayCommand::Refresh` is on its way to the main thread: further
    /// changes meanwhile need none of their own, as `apply` reads the
    /// status once it gets there. However fast snapshots come, the main
    /// thread is woken at most once for them at a time.
    static PENDING: AtomicBool = AtomicBool::new(false);

    /// Asks the main thread to show the status now known (`apply`).
    pub(super) fn refresh() {
        if PENDING.swap(true, Ordering::SeqCst) {
            return;
        }
        // No icon to update: the next one starts from the status.
        if !send(TrayCommand::Refresh) {
            PENDING.store(false, Ordering::SeqCst);
        }
    }

    /// Shows the status now known in the icon's tooltip and menu. On the
    /// main thread, as the app's answer to `TrayCommand::Refresh`.
    pub(in crate::display) fn apply() {
        // First, so a change from here on asks again rather than being missed.
        PENDING.store(false, Ordering::SeqCst);
        let status = status();
        SHOWN.with_borrow_mut(|shown| {
            if let Some(shown) = shown {
                shown.update(&status);
            }
        });
    }

    /// Owns the system's icon, which goes when this is dropped. On the main
    /// thread only (the icon lives in its thread-local `SHOWN`).
    pub(in crate::display) struct Tray {
        generation: u64,
        _main_thread: PhantomData<*const ()>,
    }

    impl Drop for Tray {
        fn drop(&mut self) {
            let generation = self.generation;
            let shown = SHOWN.with_borrow_mut(|shown| {
                if shown.as_ref().is_some_and(|s| s.generation == generation) {
                    shown.take()
                } else {
                    None
                }
            });
            if shown.is_some() {
                // No icon, no events: snapshots no longer wake the main thread.
                *COMMANDS.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }
            // Removes the icon, outside the borrow: the system may send its
            // window messages meanwhile.
            drop(shown);
        }
    }

    /// Numbers each icon made, so dropping an old `Tray` never removes a
    /// newer icon.
    static GENERATION: AtomicU64 = AtomicU64::new(0);

    thread_local! {
        /// The icon showing and its menu, on the main thread, where they live.
        static SHOWN: RefCell<Option<Shown>> = const { RefCell::new(None) };
    }

    /// A menu's words with `&` (which both systems take to mark the
    /// access key) shown as itself.
    fn escape(words: &str) -> String {
        words.replace('&', "&&")
    }

    /// A workspace's name as its item shows it.
    fn menu_text(name: &str) -> String {
        escape(&name_label(name))
    }

    /// The icon, its menu's items, and what they show.
    struct Shown {
        generation: u64,
        icon: TrayIcon,
        menu: Menu,
        open: MenuItem,
        widget: MenuItem,
        quit: MenuItem,
        /// "Workspace", with "Everything" and each workspace; in the menu
        /// (followed by `separator`) while there are workspaces.
        workspaces: Submenu,
        separator: PredefinedMenuItem,
        everything: CheckMenuItem,
        /// Each workspace's item, by the workspace's id.
        items: Vec<(String, CheckMenuItem)>,
        /// The workspaces' ids and names `items` were made for.
        listed: Vec<(String, String)>,
        /// `workspaces` is in the menu.
        attached: bool,
        /// The tooltip set (empty: none yet).
        tooltip: String,
    }

    impl Shown {
        /// Shows `status`, changing only what differs from what shows.
        fn update(&mut self, status: &Status) {
            let tooltip = tooltip_text(status);
            if tooltip != self.tooltip {
                if let Err(e) = self.icon.set_tooltip(Some(&tooltip)) {
                    eprintln!("Picacho: could not update the tray's tooltip: {e}");
                }
                self.tooltip = tooltip;
            }
            let same_list =
                self.listed.len() == status.workspaces.len()
                    && self.listed.iter().zip(&status.workspaces).all(
                        |((id, name), (new_id, new_name, _))| id == new_id && name == new_name,
                    );
            if !same_list {
                self.list(status);
            }
            self.attach(!status.workspaces.is_empty());
            // Every check, each time: a click turns its item's check over
            // itself, which may not be what the status then says.
            let on = |id: &str| status.workspaces.iter().any(|(w, _, on)| *on && w == id);
            self.everything
                .set_checked(!status.workspaces.iter().any(|(_, _, on)| *on));
            for (id, item) in &self.items {
                item.set_checked(on(id));
            }
        }

        /// Makes the workspace menu's items for `status`'s workspaces.
        fn list(&mut self, status: &Status) {
            for (_, item) in self.items.drain(..) {
                let _ = self.workspaces.remove(&item);
            }
            for (id, name, on) in &status.workspaces {
                let item = CheckMenuItem::with_id(
                    format!("{WORKSPACE_PREFIX}{id}"),
                    menu_text(name),
                    true,
                    *on,
                    None,
                );
                match self.workspaces.append(&item) {
                    Ok(()) => self.items.push((id.clone(), item)),
                    Err(e) => eprintln!("Picacho: could not list a workspace in the tray: {e}"),
                }
            }
            self.listed = status
                .workspaces
                .iter()
                .map(|(id, name, _)| (id.clone(), name.clone()))
                .collect();
        }

        /// Puts the workspace menu at the top of the menu, or takes it out.
        fn attach(&mut self, wanted: bool) {
            if wanted == self.attached {
                return;
            }
            let done = if wanted {
                self.menu
                    .insert(&self.workspaces, 0)
                    .and_then(|_| self.menu.insert(&self.separator, 1))
            } else {
                self.menu
                    .remove(&self.workspaces)
                    .and_then(|_| self.menu.remove(&self.separator))
            };
            match done {
                Ok(()) => self.attached = wanted,
                Err(e) => {
                    eprintln!("Picacho: could not change the tray's workspace menu: {e}");
                    // Neither half left behind; tried again with the next change.
                    let _ = self.menu.remove(&self.workspaces);
                    let _ = self.menu.remove(&self.separator);
                    self.attached = false;
                }
            }
        }

        /// Words the menu and tooltip in the language now shown.
        fn relabel(&mut self) {
            self.open.set_text(escape(t!("tray-open-picacho")));
            self.widget.set_text(escape(t!("tray-desktop-widget")));
            self.quit.set_text(escape(t!("tray-quit-picacho")));
            self.workspaces.set_text(escape(t!("tray-workspace")));
            self.everything
                .set_text(escape(t!("workspaces-everything")));
            self.tooltip.clear();
            self.update(&status());
        }
    }

    /// Words the menu and tooltip in the language now shown. On the main thread.
    pub(in crate::display) fn relabel() {
        SHOWN.with_borrow_mut(|shown| {
            if let Some(shown) = shown {
                shown.relabel();
            }
        });
    }

    /// Turns a workspace on from its item.
    fn choose(id: Option<String>) {
        send(TrayCommand::Workspace(id));
        // The click turned the item's check over; the checks show the
        // status again until the switch has changed it.
        refresh();
    }

    /// Acts on the menu item chosen. Ids come only from the menu made here;
    /// a workspace no longer there is ignored where it's switched.
    fn chosen(event: MenuEvent) {
        match event.id.0.as_str() {
            OPEN_ID => {
                send(TrayCommand::Open);
            }
            WIDGET_ID => {
                send(TrayCommand::Widget);
            }
            QUIT_ID => {
                send(TrayCommand::Quit);
            }
            EVERYTHING_ID => choose(None),
            id => {
                if let Some(workspace) = id.strip_prefix(WORKSPACE_PREFIX) {
                    choose(Some(workspace.to_owned()));
                }
            }
        }
    }

    /// Adds the icon. On the main thread, with the app's event loop running.
    pub(in crate::display) fn create(commands: UnboundedSender<TrayCommand>) -> Option<Tray> {
        static HANDLERS: Once = Once::new();
        HANDLERS.call_once(|| {
            MenuEvent::set_event_handler(Some(std::sync::Arc::new(chosen)));
            // Windows: a click on the icon opens the window; the menu is on
            // the right button. macOS shows the menu for any click.
            TrayIconEvent::set_event_handler(Some(|event: TrayIconEvent| {
                if cfg!(windows)
                    && let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                {
                    send(TrayCommand::Open);
                }
            }));
        });
        let menu = Menu::new();
        let open = MenuItem::with_id(OPEN_ID, escape(t!("tray-open-picacho")), true, None);
        let widget = MenuItem::with_id(WIDGET_ID, escape(t!("tray-desktop-widget")), true, None);
        let quit = MenuItem::with_id(QUIT_ID, escape(t!("tray-quit-picacho")), true, None);
        let workspaces = Submenu::with_id(WORKSPACES_ID, escape(t!("tray-workspace")), true);
        let everything = CheckMenuItem::with_id(
            EVERYTHING_ID,
            escape(t!("workspaces-everything")),
            true,
            true,
            None,
        );
        let built = workspaces
            .append(&everything)
            .and_then(|_| menu.append(&open))
            .and_then(|_| menu.append(&widget))
            .and_then(|_| menu.append(&PredefinedMenuItem::separator()))
            .and_then(|_| menu.append(&quit));
        if let Err(e) = built {
            eprintln!("Picacho: no tray menu: {e}");
            return None;
        }
        let size = 64;
        let icon = icon_rgba(size).and_then(|rgba| Icon::from_rgba(rgba, size, size).ok())?;
        let status = status();
        let tooltip = tooltip_text(&status);
        let built = TrayIconBuilder::new()
            .with_menu(Box::new(menu.clone()))
            .with_icon(icon)
            .with_tooltip(&tooltip)
            .with_menu_on_left_click(cfg!(target_os = "macos"))
            .build();
        let icon = match built {
            Ok(icon) => icon,
            Err(e) => {
                eprintln!("Picacho: no tray icon: {e}");
                return None;
            }
        };
        let generation = GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
        let mut shown = Shown {
            generation,
            icon,
            menu,
            open,
            widget,
            quit,
            workspaces,
            separator: PredefinedMenuItem::separator(),
            everything,
            items: Vec::new(),
            listed: Vec::new(),
            attached: false,
            tooltip,
        };
        shown.update(&status);
        // The icon a `Tray` dropped meanwhile left (none, in practice) goes.
        let previous = SHOWN.replace(Some(shown));
        drop(previous);
        // From here, menu events and changes of status reach the app; a
        // change since `status` above is applied once this returns.
        *COMMANDS.lock().unwrap_or_else(|e| e.into_inner()) = Some(commands);
        refresh();
        Some(Tray {
            generation,
            _main_thread: PhantomData,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::widgets::{Snapshot, WidgetWorkspace};

    #[test]
    fn the_tooltip_counts_the_workspaces_unread_mail() {
        let mut snap = Snapshot::empty("green", 0);
        assert_eq!(Status::of(&snap).description(), "No unread mail");
        snap.total_unread = 3;
        assert_eq!(Status::of(&snap).description(), "3 unread messages");
        snap.workspace = "Office".into();
        snap.workspaces = vec![WidgetWorkspace {
            id: "w".into(),
            name: "Office".into(),
            on: true,
            unread: 3,
        }];
        let status = Status::of(&snap);
        assert_eq!(status.description(), "3 unread messages in Office");
        assert_eq!(
            status.workspaces,
            [("w".to_owned(), "Office".to_owned(), true)]
        );
        assert_eq!(
            tooltip_text(&status),
            "Picacho\n3 unread messages in Office"
        );
    }

    #[test]
    fn workspace_names_show_on_one_line_without_direction_overrides() {
        assert_eq!(name_label("  Work\n\tHome "), "Work  Home");
        assert_eq!(name_label("abc\u{202e}def\u{2066}"), "abcdef");
        let long = "x".repeat(MAX_NAME_CHARS + 10);
        let label = name_label(&long);
        assert_eq!(label.chars().count(), MAX_NAME_CHARS + 1);
        assert!(label.ends_with('…'));
        assert_eq!(
            name_label(&"y".repeat(MAX_NAME_CHARS)),
            "y".repeat(MAX_NAME_CHARS)
        );
    }

    #[test]
    fn the_tooltip_fits_windows_and_never_splits_a_character() {
        let status = Status {
            unread: 2,
            // Each a surrogate pair in UTF-16; `name_label` keeps 48.
            workspace: "😀".repeat(200),
            workspaces: vec![],
        };
        let tip = tooltip_text(&status);
        assert!(tip.encode_utf16().count() <= 127, "{}", tip.len());
        assert!(tip.starts_with("Picacho\n2 unread messages in "));
        assert!(tip.ends_with("😀…"));
        // Short ones are kept whole.
        let status = Status::default();
        assert_eq!(tooltip_text(&status), "Picacho\nNo unread mail");
    }

    #[test]
    fn the_menu_lists_a_bounded_number_of_workspaces() {
        let mut snap = Snapshot::empty("green", 0);
        snap.workspaces = (0..MAX_WORKSPACES + 5)
            .map(|i| WidgetWorkspace {
                id: i.to_string(),
                name: format!("W{i}"),
                on: false,
                unread: 0,
            })
            .collect();
        assert_eq!(Status::of(&snap).workspaces.len(), MAX_WORKSPACES);
    }
}
