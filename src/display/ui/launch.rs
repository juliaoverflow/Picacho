use super::*;

/// The app's backend for `store`, announcing the provider's own notices
/// (Proton's) as the window and the background monitor run it, and
/// Proton's pushes for the accounts that receive them. Every process that
/// opens the app's store (the window's, the background one, Android's
/// service) comes here, so pushes resume with the saved registration
/// whenever one starts.
pub fn new_backend(store: Arc<Store>) -> Arc<Backend> {
    let settings = store.clone();
    let backend = plain_backend(store);
    let fetching = Arc::downgrade(&backend);
    backend.on_proton_notice(|a, title, body| {
        if a.sync.notify {
            crate::display::notify::account_notice(&a.email, &a.id, title, body);
        }
    });
    backend.on_proton_push(move |a, pushed| match pushed {
        crate::manage::backend::ProtonPushed::NewMail {
            message,
            sender,
            subject,
        } => {
            // The push comes before the mail is synced: fetched now (off
            // the push's thread), it's in the inbox by the time the
            // notification is tapped, which then opens it rather than
            // waiting for the next check.
            //
            // The push names only the sender and subject, which can't tell
            // a watched conversation's reply: kept quiet by what they say,
            // it's looked at again once fetched (`late`, sent below with
            // the organizing settings and the subject to show when it is
            // to be checked again; dropped unsent when not).
            let (late, recheck) =
                std::sync::mpsc::sync_channel::<(crate::manage::organize::Organizing, String)>(1);
            let (backend, account, id) = (fetching.clone(), a.clone(), message.to_owned());
            let _ = crate::sys::thread::Builder::new()
                .name("proton-pushed-mail".into())
                .spawn(move || {
                    let Some(backend) = backend.upgrade() else {
                        return;
                    };
                    let Ok(Some(fetched)) = backend.fetch_notified(&account, &id) else {
                        return;
                    };
                    crate::display::notify::arrived(&account.id);
                    let Ok((org, subject)) = recheck.recv() else {
                        return;
                    };
                    if !fetched.unread || !org.forces(&fetched) {
                        return;
                    }
                    let gate = crate::manage::inbox_control::Gate::load(
                        &backend,
                        std::slice::from_ref(&account),
                    );
                    if gate.announces_with(&fetched, true, || {
                        crate::manage::categories::Content::quick(&fetched)
                    }) {
                        crate::display::notify::new_mail(
                            &account.email,
                            &account.id,
                            &id,
                            &[id.as_str()],
                            (&fetched.sender, &subject),
                            1,
                        );
                    }
                });
            // With codes hidden, a pushed subject never shows one (on the
            // lock screen): those the model finds in it, or, where it can't
            // load, every string shaped like a code, are hidden.
            let masked;
            let subject = if crate::manage::local_ai::otp_enabled(&settings) {
                let detector = crate::manage::local_ai::otp_detector(&settings).ok();
                let codes =
                    crate::manage::local_ai::otp::codes_to_hide(detector.as_ref(), subject, "");
                masked = crate::manage::local_ai::otp::mask(subject, &codes).into_owned();
                masked.as_str()
            } else {
                subject
            };
            // Blocked, muted, or filed away by a rule: not announced. (The
            // rules themselves apply once the inbox is checked.)
            let org = crate::manage::organize::Organizing::load(&settings);
            // Pushed as it arrives in the inbox: dated now, for scheduled
            // delivery (`manage::delivery`), which holds it till its time.
            let pushed = crate::manage::model::Mail {
                id: message.to_owned(),
                account: a.id.as_str().into(),
                sender: sender.to_owned().into(),
                from: sender.to_owned().into(),
                subject: subject.to_owned(),
                folder: crate::manage::model::Folder::Inbox,
                date: chrono::Utc::now().timestamp(),
                unread: true,
                ..Default::default()
            };
            // Kept quiet, but perhaps a watched conversation's reply: asked
            // again once fetched (blocked senders' and junk never are).
            let quiet_for_now = |org: crate::manage::organize::Organizing| {
                if !org.watched.is_empty() {
                    let _ = late.try_send((org, subject.to_owned()));
                }
            };
            if org.is_blocked(sender) {
                return;
            }
            if org.silenced(&pushed) {
                quiet_for_now(org);
                return;
            }
            // First-time senders wait in the Screener; VIPs, categories
            // kept silent and quiet hours decide the rest, the category
            // from what the sender and subject say.
            if let Some(backend) = fetching.upgrade() {
                // Junk, as the junk filter judges it from the sender and
                // subject: not announced (moved once the inbox is checked).
                let judge = crate::manage::junk::Judge::new(&backend);
                if judge
                    .judge_all(std::slice::from_ref(&pushed))
                    .contains(&pushed.id)
                {
                    return;
                }
                let gate =
                    crate::manage::inbox_control::Gate::load(&backend, std::slice::from_ref(a));
                // Held for its delivery: announced then, with what else
                // waited.
                if gate.holds(&pushed) {
                    crate::manage::delivery::note_held(&backend.store, [&pushed], pushed.date);
                    crate::manage::delivery::reschedule(&backend);
                    return;
                }
                if !gate.announces(&pushed, || {
                    crate::manage::categories::Content::quick(&pushed)
                }) {
                    quiet_for_now(org);
                    return;
                }
            }
            crate::display::notify::new_mail(
                &a.email,
                &a.id,
                message,
                &[message],
                (sender, subject),
                1,
            )
        }
        crate::manage::backend::ProtonPushed::Notice { from, body, url } => {
            crate::display::notify::account_notice_at(&a.email, &a.id, from, body, url)
        }
    });
    backend.reconcile_proton_push();
    backend
}

/// The backend for `store` with the settings every process that shows
/// something reads (what notifications may say, the interface's language),
/// but none of Proton's pushes: for a process that runs only a moment (the
/// command line's check while Picacho isn't running).
pub fn plain_backend(store: Arc<Store>) -> Arc<Backend> {
    // What notifications may say (Settings → Privacy), for every process
    // that shows them.
    crate::manage::applock::load_hiding(&store);
    // The interface's language, as Settings chose it (or the system's).
    crate::i18n::set_preference(store.preference(crate::i18n::PREFERENCE).as_deref());
    crate::i18n::set_outgoing(
        store
            .preference(crate::i18n::OUTGOING_PREFERENCE)
            .as_deref(),
    );
    crate::i18n::set_direction(
        store
            .preference(crate::i18n::DIRECTION_PREFERENCE)
            .as_deref(),
    );
    Arc::new(Backend::new(store))
}

/// This system's own GPUI platform, with emoji in the chosen font.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
fn application() -> Application {
    Application::with_platform(crate::display::emoji::platform(
        gpui_platform::current_platform(false),
    ))
}

/// Runs the app on this system's own GPUI platform. `instance` answers
/// later launches of Picacho (see `instance`).
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub fn run(store: Arc<Store>, instance: Option<super::super::instance::Listener>) {
    // Closing the last window may leave Picacho running in the background;
    // the shell decides, and quits when it doesn't.
    let app = application().with_quit_mode(QuitMode::Explicit);
    app.on_reopen(shell::open);
    start(app, move |cx| shell::launch(store, instance, cx));
}

/// Runs the recovery window (`recovery`) when the store in `path` couldn't
/// be opened, with `error`; once it opens, Picacho starts as `run` does.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub fn run_recovery(
    path: std::path::PathBuf,
    error: anyhow::Error,
    instance: Option<super::super::instance::Listener>,
) {
    let app = application().with_quit_mode(QuitMode::Explicit);
    let dir = path.clone();
    let mut instance = Some(instance);
    let opener: recovery::Opener = Box::new(move || {
        let store = Arc::new(Store::open(&dir)?);
        let instance = instance.take().flatten();
        Ok(Box::new(move |cx: &mut App| shell::launch(store, instance, cx)) as recovery::Start)
    });
    // Once Picacho has started (its shell is up), as `run` does.
    app.on_reopen(|cx| {
        if cx.has_global::<shell::Shell>() {
            shell::open(cx);
        }
    });
    start(app, move |cx| {
        let opened = recovery::open(path, error, opener, cx);
        cx.spawn(async move |cx| {
            if let Err(e) = opened.await {
                eprintln!("Picacho: {e:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}

/// Runs the Profile Manager (`profiles`) before Picacho starts: once a
/// profile is chosen, Picacho starts on it as `run` does (or hands it to a
/// Picacho already running it). `requests` go to the profile started.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub fn run_profile_manager(registry: crate::manage::profiles::Registry, requests: Vec<String>) {
    let app = application().with_quit_mode(QuitMode::Explicit);
    app.on_reopen(|cx| {
        if cx.has_global::<shell::Shell>() {
            shell::open(cx);
        }
    });
    start(app, move |cx| {
        let opened = profiles::open(registry, requests, cx);
        cx.spawn(async move |cx| {
            if let Err(e) = opened.await {
                eprintln!("Picacho: {e:#}");
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
}

/// Runs the app on `app`'s platform (a phone's comes from its activity or
/// app delegate) with `backend`. On iOS this returns once the window is set
/// up to open; the host app's delegate then opens it
/// (`gpui_ios_did_finish_launching`).
#[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
pub fn run_on(app: Application, backend: Arc<Backend>) {
    start(app, move |cx| open_app_window(backend, cx));
}

/// Runs the recovery window (`recovery`) on a phone's platform when its
/// store couldn't be opened, with `error`. `open` tries again, and on
/// success gives the backend Picacho then opens with.
#[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
pub fn run_recovery_on(
    app: Application,
    path: std::path::PathBuf,
    error: anyhow::Error,
    mut open: impl FnMut() -> anyhow::Result<Arc<Backend>> + 'static,
) {
    let opener: recovery::Opener = Box::new(move || {
        let backend = open()?;
        Ok(Box::new(move |cx: &mut App| open_app_window(backend, cx)) as recovery::Start)
    });
    start(app, move |cx| {
        let opened = recovery::open(path, error, opener, cx);
        cx.spawn(async move |_| {
            if let Err(e) = opened.await {
                log::error!("could not show the recovery window: {e:#}");
            }
        })
        .detach();
    });
}

/// Opens a phone's mail window; the app ends with it.
#[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
pub(super) fn open_app_window(backend: Arc<Backend>, cx: &mut App) {
    let opened = open_main_window(backend, cx);
    cx.spawn(async move |_| {
        opened.await.expect("Could not open the mail window");
        // The page takes its loading screen away.
        #[cfg(target_family = "wasm")]
        crate::web::page::ready();
    })
    .detach();
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            cx.quit();
        }
    })
    .detach();
    cx.activate(true);
}

/// Sets up the app, then runs `open` to open its window.
pub(super) fn start(app: Application, open: impl FnOnce(&mut App) + 'static) {
    let app = app.with_assets(crate::display::assets::Assets);
    app.on_open_urls(crate::display::launch::opened);
    // A message chosen in Spotlight opens here, as a link to it would.
    #[cfg(target_os = "macos")]
    crate::manage::system_search::spotlight::handle_activities(
        c"GPUIApplicationDelegate",
        |link| {
            if let Some(request) = crate::display::launch::request(&link) {
                crate::display::launch::push(request);
            }
        },
    );
    super::super::desktop::register();
    #[cfg(windows)]
    super::super::windows::register_default_app_if_unclaimed();
    let launch = move |cx: &mut gpui::App| {
        gpui_component::init(cx);
        // The browser's fonts and storage (`web::page`).
        #[cfg(target_family = "wasm")]
        crate::web::page::init(cx);
        prompt::install(cx);
        shortcuts::save_base(cx);
        #[cfg(all(feature = "stalls", target_os = "linux"))]
        stalls::start(cx);
        // What was kept of a window goes with it: its title, and what an
        // iPad's scene needed of it.
        cx.on_window_closed(|_, id| {
            window::forget_title(id);
            crate::display::scenes::forget(id);
        })
        .detach();
        cx.on_action(|_: &Hide, cx| cx.hide());
        cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
        cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
        cx.set_menus(menus());
        // `secondary` is Command on macOS and Control elsewhere. Bound the
        // way a changed shortcuts file is bound again, so the two never differ.
        shortcuts::reload(cx);
        // Phones have no shortcuts file to edit.
        #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
        shortcuts::watch(cx);
        open(cx);
    };
    // UIKit owns iOS's run loop, so `run` returns at once there; keep the
    // app alive for as long as the process runs.
    #[cfg(target_os = "ios")]
    std::mem::forget(app.run_embedded(launch));
    #[cfg(not(target_os = "ios"))]
    app.run(launch);
}

/// The version About shows: "Beta Build" for the rolling beta (built with
/// `PICACHO_CHANNEL=beta`), otherwise "Version X.Y.Z".
pub(crate) fn version_label() -> String {
    match option_env!("PICACHO_CHANNEL") {
        Some("beta") => t!("ui-beta-build").into(),
        _ => t!("ui-version", version = env!("CARGO_PKG_VERSION")),
    }
}

/// Picacho's open source repository.
pub(crate) const REPO_URL: &str = "https://github.com/pinaltech/Picacho";
/// Picacho's website.
pub(crate) const WEBSITE_URL: &str = "https://pinal.tech/apps/picacho";

/// Opens the main window with a new mail view on `backend`.
pub(super) fn open_main_window(
    backend: Arc<Backend>,
    cx: &mut App,
) -> Task<anyhow::Result<(AnyWindowHandle, WeakEntity<MailApp>)>> {
    // A desktop previewing the phone presentation opens phone-sized.
    let (width, height) = if mobile::desktop_preview() {
        (390., 844.)
    } else {
        (1280., 820.)
    };
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let created: Rc<std::cell::RefCell<Option<WeakEntity<MailApp>>>> = Rc::default();
    let view_slot = created.clone();
    let window = cx.open_window(
        WindowOptions {
            // A phone's window is the whole screen.
            window_bounds: (!cfg!(any(
                target_os = "android",
                target_os = "ios",
                target_family = "wasm"
            )))
            .then_some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(360.), px(320.))),
            titlebar: Some(TitlebarOptions {
                title: Some("Picacho".into()),
                // macOS draws the window buttons over the app's own bar.
                appears_transparent: cfg!(target_os = "macos"),
                traffic_light_position: Some(point(px(13.), px(12.))),
            }),
            // Draw the title bar ourselves on Linux so the topbar is the
            // window's title bar (GNOME never offers server decorations).
            window_decorations: cfg!(any(target_os = "linux", target_os = "freebsd"))
                .then_some(WindowDecorations::Client),
            app_id: Some(super::super::desktop::APP_ID.into()),
            ..Default::default()
        },
        move |window, cx| {
            let view = cx.new(|cx| MailApp::with_backend(backend, window, cx));
            *view_slot.borrow_mut() = Some(view.downgrade());
            {
                let focus = view.read(cx).focus.clone();
                focus.focus(window, cx);
            }
            let close_view = view.downgrade();
            #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
            window.on_window_should_close(cx, move |window, cx| {
                close_view
                    .update(cx, |this, cx| this.ask_to_close(window, cx))
                    .unwrap_or(true)
            });
            #[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
            window.on_window_should_close(cx, move |_, cx| {
                close_view
                    .update(cx, |this, cx| {
                        if this.sending {
                            this.notice(t!("ui-wait-for-the-current-message-to"), true, cx);
                            false
                        } else {
                            this.persist_draft(cx);
                            true
                        }
                    })
                    .unwrap_or(true)
            });
            cx.new(|cx| Root::new(view, window, cx))
        },
    );
    cx.spawn(async move |_| {
        let window = window.await?;
        let view = created
            .borrow_mut()
            .take()
            .ok_or_else(|| anyhow::anyhow!("the mail window opened without its view"))?;
        Ok((window.into(), view))
    })
}

/// The topbar's logo and name: Picacho's, or in a web page the site's
/// (`picachoHost.brand`), such as Pinal Mail's.
pub(super) fn brand() -> (&'static str, &'static str) {
    #[cfg(target_family = "wasm")]
    {
        let host = crate::web::page::host();
        (host.brand_icon.as_str(), host.brand_name.as_str())
    }
    #[cfg(not(target_family = "wasm"))]
    ("brand/picacho.svg", "Picacho")
}
/// Room kept at the topbar's trailing end for a web page's own controls.
pub(super) fn topbar_inset() -> f32 {
    #[cfg(target_family = "wasm")]
    return crate::web::page::topbar_inset();
    #[cfg(not(target_family = "wasm"))]
    0.
}

/// The menu bar. On macOS the first menu is the application menu.
pub(super) fn menus() -> Vec<Menu> {
    use gpui_component::input;
    let menu = |name: &str, items: Vec<MenuItem>| Menu {
        name: name.to_owned().into(),
        items,
        disabled: false,
    };
    vec![
        menu(
            "Picacho",
            vec![
                MenuItem::action(t!("ui-about-picacho-2"), ShowAbout),
                MenuItem::separator(),
                MenuItem::action(t!("ui-settings-2"), ShowAccounts),
                MenuItem::action(t!("ui-add-account-2"), AddAccount),
                MenuItem::separator(),
                MenuItem::action(t!("ui-lock-picacho"), LockApp),
                MenuItem::separator(),
                MenuItem::os_submenu(t!("ui-services"), SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action(t!("ui-hide-picacho"), Hide),
                MenuItem::action(t!("ui-hide-others"), HideOthers),
                MenuItem::action(t!("ui-show-all"), ShowAll),
                MenuItem::separator(),
                MenuItem::action(t!("ui-quit-picacho"), Quit),
            ],
        ),
        menu(
            t!("ui-file"),
            vec![
                MenuItem::action(t!("ui-new-message-3"), Compose),
                MenuItem::action(t!("ui-add-account-2"), AddAccount),
                MenuItem::separator(),
                MenuItem::action(t!("ui-check-for-new-mail"), Refresh),
                MenuItem::separator(),
                MenuItem::action(t!("ui-print"), PrintMessage),
                MenuItem::action(t!("print-print-conversation"), PrintConversation),
                MenuItem::action(t!("ui-save-as-pdf"), SaveAsPdf),
                MenuItem::action(t!("print-save-conversation-as-pdf"), SaveConversationAsPdf),
                MenuItem::separator(),
                MenuItem::action(t!("ui-close-window"), CloseWindow),
            ],
        ),
        menu(
            t!("ui-edit"),
            vec![
                MenuItem::os_action(t!("ui-undo"), input::Undo, OsAction::Undo),
                MenuItem::os_action(t!("ui-redo"), input::Redo, OsAction::Redo),
                MenuItem::separator(),
                MenuItem::os_action(t!("ui-cut"), input::Cut, OsAction::Cut),
                MenuItem::os_action(t!("ui-copy"), input::Copy, OsAction::Copy),
                MenuItem::os_action(t!("ui-paste"), input::Paste, OsAction::Paste),
                MenuItem::os_action(t!("ui-select-all"), input::SelectAll, OsAction::SelectAll),
                MenuItem::separator(),
                MenuItem::action(t!("ui-find-in-message-2"), FindInMessage),
                MenuItem::action(t!("ui-search-mailbox"), Search),
            ],
        ),
        menu(
            t!("ui-view"),
            vec![
                MenuItem::action(t!("ui-all-messages"), ShowAllMail),
                MenuItem::action(t!("ui-unread"), ShowUnread),
                MenuItem::action(t!("ui-starred"), ShowStarred),
                MenuItem::action(t!("ui-has-attachments"), ShowAttachments),
                MenuItem::action(t!("quick-filter-quick-filter-bar"), ToggleQuickFilter),
                MenuItem::separator(),
                MenuItem::action(t!("ui-group-by-conversation"), ToggleThreads),
                MenuItem::separator(),
                MenuItem::action(t!("ui-toggle-sidebar"), ToggleSidebar),
                MenuItem::action(t!("ui-toggle-contact-panel"), ToggleContactPanel),
                MenuItem::action(t!("ui-browse-attachments"), ShowAttachmentBrowser),
                MenuItem::action(t!("ui-toggle-dark-mode"), ToggleTheme),
                MenuItem::separator(),
                MenuItem::action(t!("palette-command-palette-menu"), ShowCommandPalette),
                MenuItem::separator(),
                MenuItem::action(t!("ui-zoom-in"), ZoomIn),
                MenuItem::action(t!("ui-zoom-out"), ZoomOut),
                MenuItem::action(t!("ui-actual-size"), ActualSize),
            ],
        ),
        menu(
            t!("ui-mailbox"),
            vec![
                MenuItem::action(t!("ui-inbox"), GoInbox),
                MenuItem::action(t!("ui-starred"), GoStarred),
                MenuItem::action(t!("ui-sent"), GoSent),
                MenuItem::action(t!("ui-drafts"), GoDrafts),
                MenuItem::action(t!("ui-archive-2"), GoArchive),
                MenuItem::action(t!("ui-spam"), GoSpam),
                MenuItem::action(t!("ui-trash"), GoTrash),
                MenuItem::action(t!("ui-all-mail"), GoAllMail),
                MenuItem::separator(),
                MenuItem::action(t!("ui-mark-all-as-read"), MarkAllRead),
                MenuItem::action(t!("ui-refresh"), Refresh),
                MenuItem::separator(),
                MenuItem::action(t!("tabs-new-tab"), NewTab),
                MenuItem::action(t!("tabs-close-tab"), CloseTab),
                MenuItem::action(t!("tabs-next-tab"), NextTab),
                MenuItem::action(t!("tabs-previous-tab"), PreviousTab),
            ],
        ),
        menu(
            t!("ui-message"),
            vec![
                MenuItem::action(t!("ui-reply"), Reply),
                MenuItem::action(t!("ui-reply-all"), ReplyAll),
                MenuItem::action(t!("ui-reply-list"), ReplyList),
                MenuItem::action(t!("ui-forward"), ForwardMail),
                MenuItem::action(t!("redirect-menu"), RedirectMail),
                MenuItem::action(t!("ui-edit-as-new"), EditAsNew),
                MenuItem::separator(),
                MenuItem::action(t!("ui-mark-as-read-unread"), ToggleRead),
                MenuItem::action(t!("ui-star-unstar"), ToggleStar),
                MenuItem::separator(),
                MenuItem::action(t!("ui-archive-2"), Archive),
                MenuItem::action(t!("ui-move-to-spam-2"), MoveToSpam),
                MenuItem::action(t!("ui-move-to-trash-2"), DeleteMail),
                MenuItem::separator(),
                MenuItem::action(t!("ui-next-message"), Next),
                MenuItem::action(t!("ui-previous-message"), Previous),
                MenuItem::separator(),
                MenuItem::action(t!("ui-send"), SendMail),
            ],
        ),
        menu(
            t!("ui-window"),
            vec![
                MenuItem::action(t!("ui-minimize"), Minimize),
                MenuItem::action(t!("ui-zoom"), Zoom),
                MenuItem::separator(),
                MenuItem::action(t!("ui-desktop-widget"), ShowWidget),
            ],
        ),
        menu(
            t!("ui-help"),
            vec![MenuItem::action(t!("ui-keyboard-shortcuts"), ShowHelp)],
        ),
    ]
}
