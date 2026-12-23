use super::*;
// `gpui::*` exports a `test` macro that would shadow the built-in one.
use std::prelude::v1::test;

#[test]
fn original_splits_headers_and_html() {
    let raw = b"From: a@example.com\r\nSubject: Hi\r\nContent-Type: multipart/alternative; boundary=X\r\n\r\n--X\r\nContent-Type: text/plain\r\n\r\nHello\r\n--X\r\nContent-Type: text/html\r\n\r\n<p>Hello</p>\r\n--X--\r\n";
    let o = Original::new(Default::default(), raw);
    let (headers, _) = o.view(SourceView::Headers).unwrap();
    assert!(headers.starts_with("From: a@example.com"));
    assert!(headers.contains("boundary=X"));
    assert!(!headers.contains("Hello"));
    let (html, _) = o.view(SourceView::Html).unwrap();
    assert_eq!(html.trim(), "<p>Hello</p>");
    let (source, _) = o.view(SourceView::Original).unwrap();
    assert_eq!(source.as_bytes(), raw);
    let plain = Original::new(Default::default(), b"Subject: Hi\r\n\r\nJust text\r\n");
    assert!(plain.view(SourceView::Html).is_none());
}

#[gpui::test]
fn every_key_binding_parses(cx: &mut TestAppContext) {
    // Launch binds these; a keystroke gpui can't parse panics there.
    cx.update(|cx| {
        assert!(!app_bindings(cx).is_empty());
        shortcuts::defaults_all_load(cx);
    });
}

pub(super) fn open(
    store: Arc<Store>,
    cx: &mut TestAppContext,
) -> (Entity<MailApp>, &mut VisualTestContext) {
    // Emails lay out on their own threads (html/worker.rs), whose
    // updates wake the window from outside the test scheduler.
    cx.executor().allow_parking();
    cx.update(gpui_component::init);
    let mut app = None;
    let window = cx.add_window(|w, cx| {
        let view = cx.new(|cx| MailApp::new(store, w, cx));
        app = Some(view.clone());
        Root::new(view, w, cx)
    });
    let cx = VisualTestContext::from_window(window.into(), cx).into_mut();
    cx.run_until_parked();
    (app.unwrap(), cx)
}
/// Times what the window does on its own thread with a real cache
/// (`PICACHO_BENCH_DIR`, a copy of a data folder; run offline). Not a
/// check: `cargo test --release bench_window_thread -- --ignored --nocapture`.
#[gpui::test]
#[ignore]
fn bench_window_thread(cx: &mut TestAppContext) {
    let Some(dir) = std::env::var_os("PICACHO_BENCH_DIR") else {
        return;
    };
    let store = Arc::new(Store::open(std::path::Path::new(&dir)).unwrap());
    let t = web_time::Instant::now();
    let (view, cx) = open(store, cx);
    eprintln!("BENCH open+parked {:?}", t.elapsed());
    let time = |label: &str,
                view: &Entity<MailApp>,
                cx: &mut VisualTestContext,
                f: &dyn Fn(&mut MailApp, &mut Context<MailApp>)| {
        let mut best = Duration::MAX;
        for _ in 0..3 {
            let t = web_time::Instant::now();
            view.update(cx, |this, cx| f(this, cx));
            best = best.min(t.elapsed());
        }
        eprintln!("BENCH {label:<28} {best:?}");
    };
    let n = view.read_with(cx, |this, _| {
        (
            this.messages.len(),
            this.visible.len(),
            this.account.clone(),
        )
    });
    eprintln!("BENCH listed {n:?}");
    let t = web_time::Instant::now();
    frame(cx);
    eprintln!("BENCH frame {:?}", t.elapsed());
    time("apply_filter", &view, cx, &|this, cx| this.apply_filter(cx));
    time("sort_listed", &view, cx, &|this, _| {
        drop(this.sort_listed(false))
    });
    time("organize_rows", &view, cx, &|this, _| this.organize_rows());
    view.update(cx, |this, _| {
        this.sorting.tab = categories::Tab::Is(crate::manage::categories::Category::Primary)
    });
    time("apply_filter (Primary tab)", &view, cx, &|this, cx| {
        this.apply_filter(cx)
    });
    let shown = view.read_with(cx, |this, _| this.visible.len());
    eprintln!("BENCH primary rows {shown}");
    view.update(cx, |this, _| this.sorting.tab = categories::Tab::All);
    time("set_messages(clone)", &view, cx, &|this, cx| {
        let ms = this.messages.reusable();
        this.set_messages(ms, cx)
    });
    time("clone messages", &view, cx, &|this, _| {
        drop(this.messages.clone())
    });
    time("with_readable_previews", &view, cx, &|this, _| {
        drop(
            this.backend
                .with_readable_previews(this.messages.reusable()),
        )
    });
    time("replace_account_lists", &view, cx, &|this, cx| {
        let Some(first) = this.scope.accounts.first().cloned() else {
            return;
        };
        let mine: Vec<MailRow> = this
            .messages
            .iter()
            .filter(|m| m.account == first)
            .cloned()
            .collect();
        let generation = this.load_generation;
        let built = views::Readying::holding_all().build(mine);
        let ok = this.replace_account_lists(generation, vec![(first, (0, 0), built)], cx);
        assert!(ok || this.listed.is_none());
    });
    time("refresh_counts", &view, cx, &|this, cx| {
        this.refresh_counts(cx)
    });
    time("note_inbox", &view, cx, &|this, _| {
        let Some(a) = this.accounts.first().cloned() else {
            return;
        };
        let ms: Vec<Mail> = this
            .messages
            .iter()
            .filter(|m| m.account == a.id)
            .take(100)
            .map(|m| m.to_mail())
            .collect();
        drop(this.note_inbox(&a.id, &ms));
    });
    for _ in 0..3 {
        let t = web_time::Instant::now();
        frame(cx);
        eprintln!("BENCH frame {:?}", t.elapsed());
    }
    // Sort the inbox into categories, off and on again.
    for round in 0..2 {
        let t = web_time::Instant::now();
        view.update_in(cx, |this, w, cx| {
            this.handle(
                Action::Categories(categories::CatAction::ToggleEnabled),
                w,
                cx,
            )
        });
        let toggled = t.elapsed();
        let t = web_time::Instant::now();
        frame(cx);
        let drawn = t.elapsed();
        let t = web_time::Instant::now();
        cx.run_until_parked();
        let parked = t.elapsed();
        let t = web_time::Instant::now();
        frame(cx);
        eprintln!(
            "BENCH toggle {round}: handle {toggled:?}, frame {drawn:?}, parked {parked:?}, frame {:?}, on {}",
            t.elapsed(),
            view.read_with(cx, |this, _| this.sorting.prefs().enabled)
        );
    }
    // The same while the inbox category model looks closely at the
    // list in the background, as after launch.
    let (wanted, ai) = view.read_with(cx, |this, _| {
        let wanted: Vec<Mail> = this
            .messages
            .iter()
            .take(20_000)
            .map(|m| m.to_mail())
            .collect();
        (Arc::new(wanted), this.sorting.sorter.model())
    });
    eprintln!("BENCH model {}", ai.is_some());
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let looking = (0..2)
        .map(|_| {
            let (wanted, ai, stop) = (wanted.clone(), ai.clone(), stop.clone());
            crate::sys::thread::spawn(move || {
                while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                    for part in wanted.chunks(4000) {
                        drop(crate::manage::categories::look_closely(
                            &refs(part),
                            ai.as_deref(),
                        ));
                        if stop.load(std::sync::atomic::Ordering::Relaxed) {
                            break;
                        }
                    }
                }
            })
        })
        .collect::<Vec<_>>();
    crate::sys::thread::sleep(Duration::from_millis(500));
    time("LOOKING apply_filter", &view, cx, &|this, cx| {
        this.apply_filter(cx)
    });
    time("LOOKING set_messages(clone)", &view, cx, &|this, cx| {
        let ms = this.messages.reusable();
        this.set_messages(ms, cx)
    });
    time("LOOKING clone messages", &view, cx, &|this, _| {
        drop(this.messages.clone())
    });
    for _ in 0..3 {
        let t = web_time::Instant::now();
        frame(cx);
        eprintln!("BENCH LOOKING frame {:?}", t.elapsed());
    }
    let t = web_time::Instant::now();
    crate::manage::memory::release_unused();
    eprintln!("BENCH LOOKING malloc_trim {:?}", t.elapsed());
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    for t in looking {
        let _ = t.join();
    }
    let t = web_time::Instant::now();
    crate::manage::memory::release_unused();
    eprintln!("BENCH malloc_trim {:?}", t.elapsed());
}
/// A new, empty store. Its inbox isn't sorted into categories: tests
/// of everything else count every inbox row, and the sample mail's
/// newsletters would be in other tabs. Categories' own tests
/// (`categories_tests.rs`) turn them on.
pub(super) fn store() -> Arc<Store> {
    let dir = crate::sys::temp_dir().join(format!("mail-ui-{}", uuid::Uuid::new_v4()));
    let store = Arc::new(Store::open(&dir).unwrap());
    let off = crate::manage::categories::Categorizing {
        enabled: false,
        ..Default::default()
    };
    store
        .set_preference(
            crate::manage::categories::PREFERENCE,
            &serde_json::to_string(&off).unwrap(),
        )
        .unwrap();
    store
}
pub(super) fn act(view: &Entity<MailApp>, action: Action, cx: &mut VisualTestContext) {
    view.update_in(cx, |this, w, cx| this.handle(action, w, cx));
    cx.run_until_parked();
}
fn type_email(view: &Entity<MailApp>, email: &str, cx: &mut VisualTestContext) {
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.form[EMAIL], email.to_owned(), w, cx)
    });
}

#[gpui::test]
fn proton_is_bridge_alone_without_directs_registration(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    act(&view, Action::Start, cx);
    view.update(cx, |this, _| this.proton_direct = false);
    act(&view, Action::ChooseService(Service::Proton), cx);
    view.read_with(cx, |this, _| {
        assert!(this.step == Step::Credentials);
        assert_eq!(this.service, Service::ProtonBridge);
    });
    // The Direct tab can't be chosen either.
    act(&view, Action::ProtonMode(Service::Proton), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.service, Service::ProtonBridge)
    });
}

#[gpui::test]
fn onboarding_offers_services_then_discovers_others(cx: &mut TestAppContext) {
    let (view, cx) = open(store(), cx);
    view.read_with(cx, |this, _| {
        assert!(this.onboarding);
        assert!(this.step == Step::Welcome);
    });
    act(&view, Action::Start, cx);
    view.read_with(cx, |this, _| assert!(this.step == Step::Provider));
    frame(cx);
    assert_eq!(
        cx.debug_bounds("service-Pinal").is_some(),
        cfg!(feature = "pinal"),
        "Pinal Mail is offered only with the pinal feature"
    );
    // Proton Mail is one item; Bridge is a tab inside it.
    assert!(cx.debug_bounds("service-Proton").is_some());
    assert!(cx.debug_bounds("service-ProtonBridge").is_none());
    // Password services use fixed servers and never ask for them.
    act(&view, Action::ChooseService(Service::ICloud), cx);
    view.read_with(cx, |this, cx| {
        assert!(this.step == Step::Credentials && !this.manual);
        assert_eq!(
            MailApp::value(&this.form[IMAP_HOST], cx),
            "imap.mail.me.com"
        );
        assert_eq!(this.setup_account(cx).smtp_port, 587);
    });
    // Validation stops before any network connection is attempted.
    act(&view, Action::SubmitAccount, cx);
    view.read_with(cx, |this, _| assert!(!this.connecting && this.error));
    // Proton Mail: Direct (Proton's API) first, with Bridge a tab away.
    act(&view, Action::SetupBack, cx);
    act(&view, Action::ChooseService(Service::Proton), cx);
    type_email(&view, "me@proton.me", cx);
    frame(cx);
    assert!(cx.debug_bounds("proton-mode-0").is_some());
    assert!(cx.debug_bounds("proton-mode-1").is_some());
    view.read_with(cx, |this, cx| {
        assert!(this.step == Step::Credentials && !this.manual);
        let a = this.setup_account(cx);
        assert_eq!(a.provider, Provider::Proton);
        assert_eq!(a.service, Service::Proton);
        assert!(!a.incoming_starttls && !a.oauth);
        assert!(a.validate().is_ok());
    });
    // No password: stopped here, before Proton is asked anything.
    act(&view, Action::SubmitAccount, cx);
    view.read_with(cx, |this, _| assert!(!this.connecting && this.error));
    act(&view, Action::ProtonMode(Service::ProtonBridge), cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(this.service, Service::ProtonBridge);
        assert_eq!(MailApp::value(&this.form[EMAIL], cx), "me@proton.me");
        let a = this.setup_account(cx);
        assert!(a.incoming_starttls && a.incoming_port == 1143 && a.smtp_port == 1025);
        assert!(a.validate().is_ok());
    });
    act(&view, Action::ProtonMode(Service::Proton), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.service, Service::Proton);
        assert!(this.step == Step::Credentials);
    });
    // The steps after the password replace the form, and Back leaves them.
    view.update(cx, |this, _| {
        this.proton_stage = Some(ProtonStage::SecondFactor {
            code: true,
            key: true,
            pin: false,
        })
    });
    frame(cx);
    // The step names itself in the card's title, and the setup's own
    // link goes back to the password.
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.proton_heading().map(|h| h.0),
            Some("Two-factor authentication")
        )
    });
    let first = KeyMethod::offered()[0];
    assert!(
        cx.debug_bounds(format!("proton-key-{first:?}").leak())
            .is_some()
    );
    view.read_with(cx, |this, _| {
        assert_eq!(this.proton_submit_label(), Some("Verify"))
    });
    // With a key alone, the key's buttons are the way on.
    view.update(cx, |this, _| {
        this.proton_stage = Some(ProtonStage::SecondFactor {
            code: false,
            key: true,
            pin: false,
        })
    });
    view.read_with(cx, |this, _| assert_eq!(this.proton_submit_label(), None));
    act(&view, Action::SetupBack, cx);
    view.read_with(cx, |this, _| {
        assert!(this.proton_stage.is_none());
        assert!(
            this.step == Step::Credentials,
            "Back from a step returns to the password"
        );
    });
    // Another provider: look the address up.
    act(&view, Action::SetupBack, cx);
    act(&view, Action::ChooseService(Service::Other), cx);
    view.read_with(cx, |this, _| assert!(this.step == Step::Email));
    type_email(&view, "not an address", cx);
    act(&view, Action::Discover, cx);
    view.read_with(cx, |this, _| {
        assert!(this.step == Step::Email, "invalid email must not advance");
        assert!(this.error);
    });
    // A Gmail address gets Gmail's sign-in; without a built-in Google
    // client that is an app password.
    type_email(&view, "someone@gmail.com", cx);
    act(&view, Action::Discover, cx);
    view.read_with(cx, |this, cx| {
        assert!(this.step == Step::Credentials);
        assert!(this.service == Service::Gmail && !this.manual);
        assert_eq!(MailApp::value(&this.form[IMAP_HOST], cx), "imap.gmail.com");
    });
    act(&view, Action::SetupBack, cx);
    // A Fastmail address gets Fastmail, over JMAP.
    act(&view, Action::ChooseService(Service::Other), cx);
    type_email(&view, "someone@fastmail.com", cx);
    act(&view, Action::Discover, cx);
    view.read_with(cx, |this, cx| {
        assert!(this.service == Service::Fastmail && this.provider == Provider::Jmap);
        let a = this.setup_account(cx);
        assert_eq!(a.provider, Provider::Jmap);
        assert_eq!(a.incoming_host, "api.fastmail.com");
        assert!(a.validate().is_ok());
    });
    act(&view, Action::SetupBack, cx);
    view.read_with(cx, |this, _| assert!(this.step == Step::Provider));
    act(&view, Action::ChooseService(Service::Other), cx);
    type_email(&view, "someone@no-such-domain.invalid", cx);
    act(&view, Action::Discover, cx);
    view.read_with(cx, |this, cx| {
        assert!(this.step == Step::Credentials);
        assert!(this.manual, "failed discovery shows server settings");
        assert!(this.provider == Provider::Imap);
        assert_eq!(
            MailApp::value(&this.form[IMAP_HOST], cx),
            "imap.no-such-domain.invalid"
        );
    });
    act(&view, Action::Protocol(Provider::Pop3), cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(MailApp::value(&this.form[IMAP_PORT], cx), "995")
    });
    act(&view, Action::SubmitAccount, cx);
    view.read_with(cx, |this, _| {
        assert!(!this.connecting);
        assert!(this.error && this.onboarding);
    });
}

#[gpui::test]
fn settings_change_theme_and_mailbox_sync(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    act(&view, Action::Settings, cx);
    frame(cx);
    assert!(cx.debug_bounds("settings-general").is_some());
    act(&view, Action::SetAccent(Accent::Purple), cx);
    act(&view, Action::SetAppearance(Appearance::Dark), cx);
    view.read_with(cx, |this, _| {
        assert!(this.dark);
        assert_eq!(this.colors().accent, Accent::Purple.colors(true).0);
    });
    assert_eq!(store.preference("accent").as_deref(), Some("purple"));
    assert_eq!(store.preference("theme").as_deref(), Some("dark"));
    act(&view, Action::AccountSettings(first.clone()), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.page, Page::Account(first.clone()))
    });
    let sync = SyncSettings {
        days: 30,
        refresh_minutes: 15,
        notify: false,
        offline_days: 365,
        offline_attachments: true,
        offline_trim: true,
        proton_events_seconds: 60,
        proton_push: true,
        proton_alt_routing: false,
        subscribed_only: true,
        pop_delete_after_days: Some(14),
        pop_delete_with_local: true,
    };
    act(&view, Action::SetSync(first.clone(), sync), cx);
    let saved = store.accounts().unwrap();
    assert_eq!(saved.iter().find(|a| a.id == first).unwrap().sync, sync);
    // Adding an account opens the same provider list in a dialog.
    act(&view, Action::Connect, cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Connect));
        assert!(this.step == Step::Provider);
    });
    frame(cx);
    assert_eq!(
        cx.debug_bounds("service-Pinal").is_some(),
        cfg!(feature = "pinal")
    );
    assert!(cx.debug_bounds("service-Gmail").is_some());
}

pub(super) fn two_accounts(
    cx: &mut TestAppContext,
) -> (Entity<MailApp>, &mut VisualTestContext, Arc<Store>) {
    let store = store();
    for (name, email) in [("Work", "work@example.com"), ("Home", "home@example.com")] {
        let mut a = Account::new(Provider::Imap);
        a.name = name.into();
        a.email = email.into();
        store.save_account(&a).unwrap();
        let mut mails = demo_mail();
        for m in &mut mails {
            m.account = a.id.as_str().into();
            m.id = format!("{}:{}", a.id, m.id);
        }
        store.save_messages(&mails).unwrap();
        store
            .save_folders(
                &a.id,
                &[RemoteFolder {
                    name: "INBOX/Receipts".into(),
                    label: "Receipts".into(),
                    depth: 0,
                    nestable: true,
                    subscribed: None,
                }],
            )
            .unwrap();
    }
    let (view, cx) = open(store.clone(), cx);
    (view, cx, store)
}
/// Draws a fresh frame. The app no longer redraws on its own while idle,
/// so ask for one, then dispatch a no-op mouse move: test windows draw
/// before dispatching input.
pub(super) fn frame(cx: &mut VisualTestContext) {
    cx.update(|w, _| w.refresh());
    cx.simulate_event(MouseMoveEvent {
        position: point(px(1.), px(1.)),
        pressed_button: None,
        modifiers: Modifiers::none(),
    });
}
pub(super) fn center(cx: &mut VisualTestContext, selector: &'static str) -> Point<Pixels> {
    frame(cx);
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} was not rendered"))
        .center()
}

#[gpui::test]
fn only_server_folders_offer_deleting(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let labels = |mailbox: Mailbox, cx: &mut VisualTestContext| {
        view.read_with(cx, |this, _| {
            this.mailbox_entries(&id, mailbox)
                .into_iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label.to_string()),
                    Entry::Separator => None,
                })
                .collect::<Vec<_>>()
        })
    };
    let receipts = labels(Mailbox::Remote("INBOX/Receipts".into()), cx);
    assert_eq!(receipts.last().map(String::as_str), Some("Delete Folder…"));
    for standard in [Folder::Inbox, Folder::Sent, Folder::Trash] {
        assert!(!labels(standard.into(), cx).contains(&"Delete Folder…".to_owned()));
    }
    // Choosing it asks in the app's own dialog; Cancel changes nothing.
    act(
        &view,
        Action::DeleteRemoteFolder(id.clone(), "INBOX/Receipts".into()),
        cx,
    );
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::DeleteFolder(id.clone(), "INBOX/Receipts".into())))
    });
    for part in [
        "modal-panel",
        "delete-folder",
        "delete-folder-confirm",
        "delete-folder-cancel",
    ] {
        assert!(cx.debug_bounds(part).is_some(), "{part}");
    }
    act(&view, Action::Close, cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal.is_none());
        assert!(this.deleting_folders.is_empty());
    });
    // Standard folders don't open it.
    act(
        &view,
        Action::DeleteRemoteFolder(id.clone(), "INBOX".into()),
        cx,
    );
    view.read_with(cx, |this, _| assert!(this.modal.is_none()));
    // POP mailboxes have no folders on the server to delete.
    view.update(cx, |this, _| this.accounts[0].provider = Provider::Pop3);
    assert!(
        !labels(Mailbox::Remote("INBOX/Receipts".into()), cx)
            .contains(&"Delete Folder…".to_owned())
    );
}

/// JMAP folders: Move Folder To… offers the top level and the folders
/// that take folders, but not the folder itself, those inside it, nor
/// where it is; Subscribed shows the server's subscription; with Only
/// Subscribed Folders, the sidebar and pickers leave out the others;
/// and a moved folder is followed to its new path. IMAP folders are
/// subscribed to from their menus too, but not moved.
#[gpui::test]
fn jmap_folders_move_and_subscribe_from_their_menus(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let items = |entries: Vec<Entry>| {
        entries
            .into_iter()
            .filter_map(|e| match e {
                Entry::Item { label, checked, .. } => Some((label.to_string(), checked)),
                Entry::Separator => None,
            })
            .collect::<Vec<_>>()
    };
    let labels = |mailbox: Mailbox, cx: &mut VisualTestContext| {
        view.read_with(cx, |this, _| {
            items(this.mailbox_entries(&id, mailbox))
                .into_iter()
                .map(|(l, _)| l)
                .collect::<Vec<_>>()
        })
    };
    let receipts = labels(Mailbox::Remote("INBOX/Receipts".into()), cx);
    assert!(
        !receipts.iter().any(|l| l == "Move Folder To…"),
        "{receipts:?}"
    );
    assert!(receipts.iter().any(|l| l == "Subscribed"), "{receipts:?}");
    let folder = |name: &str, nestable: bool, subscribed: Option<bool>| RemoteFolder {
        name: name.into(),
        label: name.rsplit('/').next().unwrap().into(),
        depth: name.matches('/').count(),
        nestable,
        subscribed,
    };
    view.update(cx, |this, _| {
        this.accounts[0].provider = Provider::Jmap;
        this.folders.insert(
            id.clone(),
            vec![
                folder("Personal", true, Some(true)),
                folder("Reports", false, Some(true)),
                folder("Work", true, Some(true)),
                folder("Work/Clients", true, Some(false)),
            ],
        );
    });
    let clients = view.read_with(cx, |this, _| {
        items(this.mailbox_entries(&id, Mailbox::Remote("Work/Clients".into())))
    });
    assert!(clients.iter().any(|(l, _)| l == "Move Folder To…"));
    assert!(
        clients.contains(&("Subscribed".to_owned(), false)),
        "{clients:?}"
    );
    let work = view.read_with(cx, |this, _| {
        items(this.mailbox_entries(&id, Mailbox::Remote("Work".into())))
    });
    assert!(work.contains(&("Subscribed".to_owned(), true)), "{work:?}");
    view.read_with(cx, |this, _| {
        let destinations = |name: &str| {
            items(this.move_destinations(&id, name))
                .into_iter()
                .map(|(l, _)| l)
                .collect::<Vec<_>>()
        };
        // Not Work (where it is), nor Reports (which takes no folders).
        assert_eq!(destinations("Work/Clients"), ["Top Level", "Personal"]);
        // Already at the top, and not inside itself.
        assert_eq!(destinations("Work"), ["Personal"]);
    });
    // Refused here, nothing asked of the server: inside itself, a
    // folder that takes none, or where it already is.
    for parent in [Some("Work/Clients"), Some("Reports"), None] {
        act(
            &view,
            Action::RemoteFolders(remote_folders::FolderAction::Move(
                id.clone(),
                "Work".into(),
                parent.map(str::to_owned),
            )),
            cx,
        );
        view.read_with(cx, |this, _| assert_eq!(this.busy, 0, "{parent:?}"));
    }
    // Only Subscribed Folders leaves Work/Clients out of the sidebar
    // and the folder picker, unless it's the one open.
    let names = |this: &MailApp| -> Vec<String> {
        this.folder_rows(&id)
            .into_iter()
            .filter_map(|r| match r {
                tree::FolderRow::Folder(f) => Some(f.name),
                tree::FolderRow::New { .. } => None,
            })
            .collect()
    };
    view.update(cx, |this, _| {
        assert!(names(this).contains(&"Work/Clients".to_owned()));
        this.accounts[0].sync.subscribed_only = true;
        assert!(this.hides_unsubscribed(&id));
        assert!(!names(this).contains(&"Work/Clients".to_owned()));
        // None subscribed to: all are shown.
        for f in this.folders.get_mut(&id).unwrap() {
            f.subscribed = Some(false);
        }
        assert!(!this.hides_unsubscribed(&id));
        assert_eq!(names(this).len(), 4);
    });
    // Moved under Personal: its place, favorites and the open folder
    // follow it.
    view.update_in(cx, |this, w, cx| {
        this.open_mailbox(
            Some(id.clone()),
            Mailbox::Remote("Work/Clients".into()),
            w,
            cx,
        );
        let change = crate::manage::backend::FolderChange {
            moved: vec![("Work/Clients".into(), "Personal/Clients".into())],
            folders: vec![
                folder("Personal", true, Some(true)),
                folder("Personal/Clients", true, Some(true)),
                folder("Reports", false, Some(true)),
                folder("Work", true, Some(true)),
            ],
        };
        this.folders_renamed(&id, &FolderEdit::Rename("Work/Clients".into()), &change, cx);
        this.unplace_folder(&id, "Personal/Clients");
        assert_eq!(this.mailbox(), Mailbox::Remote("Personal/Clients".into()));
        assert!(
            this.folders[&id]
                .iter()
                .any(|f| f.name == "Personal/Clients")
        );
        assert!(
            !this
                .folder_order
                .get(&id)
                .is_some_and(|o| o.iter().any(|n| n == "Personal/Clients"))
        );
    });
}

#[gpui::test]
fn server_folders_can_be_made_and_renamed(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let labels = |mailbox: Mailbox, cx: &mut VisualTestContext| {
        view.read_with(cx, |this, _| {
            this.mailbox_entries(&id, mailbox)
                .into_iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label.to_string()),
                    Entry::Separator => None,
                })
                .collect::<Vec<_>>()
        })
    };
    let has = |labels: &[String], label: &str| labels.iter().any(|l| l == label);
    // The same entries as top folders: New Folder, Rename…, New Folder Inside.
    assert!(has(&labels(Folder::Inbox.into(), cx), "New Folder"));
    assert!(!has(&labels(Folder::Sent.into(), cx), "New Folder"));
    let receipts = labels(Mailbox::Remote("INBOX/Receipts".into()), cx);
    assert!(
        has(&receipts, "Rename…") && has(&receipts, "New Folder Inside"),
        "{receipts:?}"
    );
    // Renaming edits the name in place in the sidebar, with no dialog.
    act(
        &view,
        Action::RenameRemoteFolder(id.clone(), "INBOX/Receipts".into()),
        cx,
    );
    frame(cx);
    let rename = FolderEdit::Rename("INBOX/Receipts".into());
    view.read_with(cx, |this, cx| {
        assert!(this.modal.is_none());
        assert!(this.editing_folder(&id, &rename));
        assert_eq!(MailApp::value(&this.rename_input, cx), "Receipts");
    });
    assert!(
        cx.debug_bounds(Box::leak(
            format!("nav-{id}-remote:INBOX/Receipts").into_boxed_str()
        ))
        .is_some()
    );
    // Escape keeps the name; nothing goes to the server.
    act(&view, Action::Close, cx);
    view.read_with(cx, |this, _| {
        assert!(this.folder_edit.is_none() && this.folder_saving.is_none());
        assert!(this.tree_ui.renaming.is_none());
    });
    // A new folder appears in place as "New Folder", its name selected.
    view.update(cx, |this, _| this.collapsed.insert(format!("folders:{id}")));
    act(&view, Action::NewRemoteFolder(id.clone(), None), cx);
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert!(this.modal.is_none());
        assert!(this.editing_folder(&id, &FolderEdit::New(None)));
        assert_eq!(MailApp::value(&this.rename_input, cx), "New Folder");
        // Its folders opened to show it.
        assert!(!this.collapsed.contains(&format!("folders:{id}")));
    });
    assert!(
        cx.debug_bounds(Box::leak(format!("new-folder-{id}").into_boxed_str()))
            .is_some()
    );
    // Enter makes it on the server; the row shows the name meanwhile.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.rename_input, "Travel", w, cx);
        this.commit_rename(w, cx);
        assert_eq!(
            this.folder_saving,
            Some((id.clone(), FolderEdit::New(None), "Travel".into()))
        );
        assert!(this.tree_ui.renaming.is_none());
    });
    // Draw without running tasks: the attempt would finish first.
    cx.update(|w, _| w.refresh());
    assert!(
        cx.debug_bounds(Box::leak(format!("new-folder-{id}").into_boxed_str()))
            .is_some()
    );
    // This account has no server here: the attempt ends, and says why.
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.folder_saving.is_none());
        assert!(this.error && this.status.contains("Couldn't create the folder"));
    });
    // Escape on a new folder still makes it, with its starting name, as
    // a top folder made with New Folder stays.
    view.update_in(cx, |this, w, cx| {
        this.handle(
            Action::NewRemoteFolder(id.clone(), Some("INBOX/Receipts".into())),
            w,
            cx,
        );
        assert!(this.editing_folder(&id, &FolderEdit::New(Some("INBOX/Receipts".into()))));
        this.handle(Action::Close, w, cx);
        assert_eq!(
            this.folder_saving,
            Some((
                id.clone(),
                FolderEdit::New(Some("INBOX/Receipts".into())),
                "New Folder".into()
            ))
        );
    });
    cx.run_until_parked();
    // A new folder's row is where it stays: at the end of its level,
    // like a top folder's, not where its name sorts.
    let names = |this: &MailApp| -> Vec<String> {
        this.ordered_folders(&id)
            .into_iter()
            .map(|f| f.name)
            .collect()
    };
    let folder = |name: &str| RemoteFolder {
        name: name.into(),
        label: name.rsplit('/').next().unwrap().into(),
        depth: 0,
        nestable: true,
        subscribed: None,
    };
    view.update_in(cx, |this, w, cx| {
        this.folders
            .get_mut(&id)
            .unwrap()
            .push(folder("INBOX/Zebra"));
        this.handle(Action::NewRemoteFolder(id.clone(), None), w, cx);
        let rows = this.folder_rows(&id);
        assert!(matches!(
            rows.last(),
            Some(tree::FolderRow::New {
                parent: None,
                depth: 0
            })
        ));
        this.cancel_rename(w, cx);
        // The server made "Aardvark", which sorts first; it stays last.
        let change = crate::manage::backend::FolderChange {
            folders: vec![
                folder("INBOX/Receipts"),
                folder("INBOX/Zebra"),
                folder("INBOX/Aardvark"),
            ],
            moved: vec![],
        };
        this.place_folders(&id, &FolderEdit::New(None), &change);
        this.folders.insert(id.clone(), change.folders);
        this.folder_saving = None;
        assert_eq!(
            names(this),
            ["INBOX/Receipts", "INBOX/Zebra", "INBOX/Aardvark"]
        );
        // Renamed, a folder keeps its place.
        let change = crate::manage::backend::FolderChange {
            folders: vec![
                folder("INBOX/Zzz"),
                folder("INBOX/Zebra"),
                folder("INBOX/Aardvark"),
            ],
            moved: vec![("INBOX/Receipts".into(), "INBOX/Zzz".into())],
        };
        this.place_folders(&id, &FolderEdit::Rename("INBOX/Receipts".into()), &change);
        this.folders.insert(id.clone(), change.folders);
        assert_eq!(names(this), ["INBOX/Zzz", "INBOX/Zebra", "INBOX/Aardvark"]);
        // And it's remembered.
        let saved = this
            .backend
            .store
            .preference(&format!("folder_order:{id}"))
            .unwrap();
        assert_eq!(saved, r#"["INBOX/Zzz","INBOX/Zebra","INBOX/Aardvark"]"#);
    });
    // Standard folders can't be renamed.
    act(
        &view,
        Action::RenameRemoteFolder(id.clone(), "INBOX".into()),
        cx,
    );
    view.read_with(cx, |this, _| assert!(this.folder_edit.is_none()));
    // POP mailboxes have no folders on the server.
    view.update(cx, |this, _| this.accounts[0].provider = Provider::Pop3);
    assert!(!has(&labels(Folder::Inbox.into(), cx), "New Folder"));
    assert!(!has(
        &labels(Mailbox::Remote("INBOX/Receipts".into()), cx),
        "Rename…"
    ));
    act(&view, Action::NewRemoteFolder(id.clone(), None), cx);
    view.read_with(cx, |this, _| assert!(this.folder_edit.is_none()));
}

/// The list keeps the body of the open message only: one read before
/// gives its text back, to be read from the cache when opened again.
#[gpui::test]
fn the_list_keeps_only_the_open_message_body(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let work = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let read = |id: &str, account: &str| Mail {
        id: id.into(),
        account: account.into(),
        body: "Read before".into(),
        html: "<p>Read before</p>".into(),
        ..Mail::default()
    };
    view.update(cx, |this, _| {
        this.messages = vec![read("w1", &work), read("w2", &work), read("demo", "nobody")].into();
        this.forget_bodies("w2");
        let bodies: Vec<bool> = this.messages.iter().map(|m| m.body.is_some()).collect();
        // w1 can be read again; w2 is open; "demo" has no account to read it from.
        assert_eq!(bodies, [false, true, true]);
        assert!(this.messages[0].html.is_none());
    });
}

#[gpui::test]
fn mail_moves_into_server_folders_from_menus(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let (work, home) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    let mail = |id: &str, account: &str, mailbox: Mailbox| {
        let mut m = Mail {
            id: id.into(),
            account: account.into(),
            from: "news@example.com".into(),
            ..Mail::default()
        };
        m.folder = mailbox.folder();
        if let Mailbox::Remote(name) = mailbox {
            m.remote_folder = name.into();
        }
        m
    };
    view.update(cx, |this, _| {
        this.folders.get_mut(&work).unwrap().push(RemoteFolder {
            name: "INBOX/Receipts/2026".into(),
            label: "2026".into(),
            depth: 1,
            nestable: true,
            subscribed: None,
        });
        this.messages = vec![
            mail("w1", &work, Folder::Inbox.into()),
            mail("w2", &work, Folder::Inbox.into()),
            mail("w3", &work, Mailbox::Remote("INBOX/Receipts".into())),
            mail("h1", &home, Folder::Inbox.into()),
        ]
        .into();
    });
    let labels = |entries: Vec<Entry>| -> Vec<String> {
        entries
            .into_iter()
            .filter_map(|e| match e {
                Entry::Item { label, .. } => Some(label.to_string()),
                Entry::Separator => None,
            })
            .collect()
    };
    let has = |labels: &[String], label: &str| labels.iter().any(|l| l == label);
    view.read_with(cx, |this, _| {
        // One message: its menu offers the folders, nested as in the sidebar.
        assert!(has(&labels(this.mail_entries_all("w1")), "Move to Folder…"));
        let target = MoveTarget::Mail(vec!["w1".into()]);
        assert_eq!(
            labels(this.move_folder_entries(&target)),
            ["Receipts", "\u{2003}2026"]
        );
        match &this.move_folder_entries(&target)[0] {
            Entry::Item {
                action: Action::Apply(ids, change),
                ..
            } => {
                assert_eq!(ids, &["w1".to_owned()]);
                assert_eq!(change, &Change::MoveTo("INBOX/Receipts".into()));
            }
            _ => panic!("not a move"),
        }
        // Not the folder it is already in.
        let inside = MoveTarget::Mail(vec!["w3".into()]);
        assert_eq!(labels(this.move_folder_entries(&inside)), ["\u{2003}2026"]);
        // The other account has its own folders.
        assert!(has(&labels(this.mail_entries_all("h1")), "Move to Folder…"));
        // A subscription's mail moves all at once.
        let sub = MailSubscription {
            account: work.clone(),
            address: "news@example.com".into(),
            ..MailSubscription::default()
        };
        let entries = labels(this.subscription_entries(&sub));
        assert_eq!(
            entries.last().map(String::as_str),
            Some("Move All to Folder…")
        );
        match &this.move_folder_entries(&MoveTarget::Subscription(Box::new(sub.clone())))[0] {
            Entry::Item {
                action: Action::ChangeSubscription(s, change),
                ..
            } => {
                assert_eq!(s.as_ref(), &sub);
                assert_eq!(change, &Change::MoveTo("INBOX/Receipts".into()));
            }
            _ => panic!("not a move"),
        }
    });
    // Several selected messages from one account move together.
    view.update(cx, |this, _| {
        this.selection = ["w1".to_owned(), "w2".to_owned()].into_iter().collect();
    });
    view.read_with(cx, |this, _| {
        assert!(has(
            &labels(this.mail_entries_all("w1")),
            "Move 2 to Folder…"
        ));
        assert!(matches!(
            &this.move_folder_entries(&MoveTarget::Selection)[0],
            Entry::Item {
                action: Action::ApplySelection(Change::MoveTo(_)),
                ..
            }
        ));
    });
    // Folders belong to one account: a selection across two has none.
    view.update(cx, |this, _| {
        this.selection = ["w1".to_owned(), "h1".to_owned()].into_iter().collect();
    });
    view.read_with(cx, |this, _| {
        assert!(!has(
            &labels(this.mail_entries_all("w1")),
            "Move 2 to Folder…"
        ));
        assert!(this.move_folder_entries(&MoveTarget::Selection).is_empty());
    });
    // Choosing a folder moves the message out of the list at once.
    view.update(cx, |this, _| this.selection.clear());
    act(
        &view,
        Action::Apply(vec!["w1".into()], Change::MoveTo("INBOX/Receipts".into())),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(!this.messages.iter().any(|m| m.id == "w1"))
    });
    // POP mailboxes have no server folders.
    view.update(cx, |this, _| this.accounts[0].provider = Provider::Pop3);
    view.read_with(cx, |this, _| {
        assert!(!has(
            &labels(this.mail_entries_all("w2")),
            "Move to Folder…"
        ));
    });
}

#[gpui::test]
fn mail_copies_into_server_folders_from_menus(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let (work, home) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    let mail = |id: &str, account: &str, mailbox: Mailbox| {
        let mut m = Mail {
            id: id.into(),
            account: account.into(),
            from: "news@example.com".into(),
            ..Mail::default()
        };
        m.folder = mailbox.folder();
        if let Mailbox::Remote(name) = mailbox {
            m.remote_folder = name.into();
        }
        m
    };
    view.update(cx, |this, cx| {
        this.load_generation += 1;
        this.folders.get_mut(&work).unwrap().push(RemoteFolder {
            name: "INBOX/Receipts/2026".into(),
            label: "2026".into(),
            depth: 1,
            nestable: true,
            subscribed: None,
        });
        this.messages = vec![
            mail("w1", &work, Folder::Inbox.into()),
            mail("w2", &work, Folder::Inbox.into()),
            mail("w3", &work, Mailbox::Remote("INBOX/Receipts".into())),
            mail("h1", &home, Folder::Inbox.into()),
        ]
        .into();
        this.filter(cx);
    });
    let labels = |entries: Vec<Entry>| -> Vec<String> {
        entries
            .into_iter()
            .filter_map(|e| match e {
                Entry::Item { label, .. } => Some(label.to_string()),
                Entry::Separator => None,
            })
            .collect()
    };
    let has = |labels: &[String], label: &str| labels.iter().any(|l| l == label);
    view.read_with(cx, |this, _| {
        // One message: its menu offers copying, into the folders nested
        // as in the sidebar.
        assert!(has(&labels(this.mail_entries_all("w1")), "Copy to Folder…"));
        let target = MoveTarget::Mail(vec!["w1".into()]);
        assert_eq!(
            labels(this.copy_folder_entries(&target)),
            ["Receipts", "\u{2003}2026"]
        );
        match &this.copy_folder_entries(&target)[0] {
            Entry::Item {
                action: Action::CopyToFolder(t, name),
                ..
            } => {
                assert_eq!(t, &target);
                assert_eq!(name, "INBOX/Receipts");
            }
            _ => panic!("not a copy"),
        }
        // Not into the folder it is already in.
        let inside = MoveTarget::Mail(vec!["w3".into()]);
        assert_eq!(labels(this.copy_folder_entries(&inside)), ["\u{2003}2026"]);
        // A subscription's mail is only moved.
        let sub = MailSubscription {
            account: work.clone(),
            address: "news@example.com".into(),
            ..MailSubscription::default()
        };
        let sub = MoveTarget::Subscription(Box::new(sub));
        assert!(this.copy_folder_entries(&sub).is_empty());
        assert!(this.copy_folder_entry("Copy", sub).is_none());
    });
    // Several selected messages from one account are copied together.
    view.update(cx, |this, _| {
        this.selection = ["w1".to_owned(), "w2".to_owned()].into_iter().collect();
    });
    view.read_with(cx, |this, _| {
        assert!(has(
            &labels(this.mail_entries_all("w1")),
            "Copy 2 to Folder…"
        ));
        assert!(matches!(
            &this.copy_folder_entries(&MoveTarget::Selection)[0],
            Entry::Item {
                action: Action::CopyToFolder(MoveTarget::Selection, _),
                ..
            }
        ));
    });
    // A selection across two accounts has no folders to copy into.
    view.update(cx, |this, _| {
        this.selection = ["w1".to_owned(), "h1".to_owned()].into_iter().collect();
    });
    view.read_with(cx, |this, _| {
        assert!(!has(
            &labels(this.mail_entries_all("w1")),
            "Copy 2 to Folder…"
        ));
        assert!(this.copy_folder_entries(&MoveTarget::Selection).is_empty());
    });
    view.update(cx, |this, _| {
        this.selection.clear();
        this.status.clear();
    });
    // A folder the account doesn't have is ignored.
    act(
        &view,
        Action::CopyToFolder(MoveTarget::Mail(vec!["w1".into()]), "INBOX/Gone".into()),
        cx,
    );
    view.read_with(cx, |this, _| assert!(this.status.is_empty()));
    // So is copying mail into the folder it's in.
    act(
        &view,
        Action::CopyToFolder(MoveTarget::Mail(vec!["w3".into()]), "INBOX/Receipts".into()),
        cx,
    );
    view.read_with(cx, |this, _| assert!(this.status.is_empty()));
    // Choosing a folder copies: the message stays in the list.
    act(
        &view,
        Action::CopyToFolder(MoveTarget::Mail(vec!["w1".into()]), "INBOX/Receipts".into()),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.messages.iter().any(|m| m.id == "w1"));
        assert!(
            this.status.contains("Receipts") || this.status.starts_with("Couldn't copy"),
            "{}",
            this.status
        );
    });
    // POP mailboxes have no server folders.
    view.update(cx, |this, _| this.accounts[0].provider = Provider::Pop3);
    view.read_with(cx, |this, _| {
        assert!(!has(
            &labels(this.mail_entries_all("w2")),
            "Copy to Folder…"
        ));
    });
}

#[gpui::test]
fn trash_labels_and_account_sending_settings(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let (work, home) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    let mail = |id: &str, account: &str, folder: Folder, labels: &[&str]| {
        let mut m = Mail {
            id: id.into(),
            account: account.into(),
            folder,
            ..Mail::default()
        };
        m.set_labels(labels.iter().map(|l| (*l).into()).collect());
        m
    };
    view.update(cx, |this, cx| {
        // Not this view's mail: nothing reloads it from the cache.
        this.load_generation += 1;
        this.messages = vec![
            mail("t1", &work, Folder::Trash, &["Work"]),
            mail("t2", &work, Folder::Trash, &[]),
            mail("i1", &work, Folder::Inbox, &["Work", "Later"]),
            mail("h1", &home, Folder::Trash, &[]),
        ]
        .into();
        this.filter(cx);
    });
    let labels = |entries: Vec<Entry>| -> Vec<(String, bool)> {
        entries
            .into_iter()
            .filter_map(|e| match e {
                Entry::Item { label, checked, .. } => Some((label.to_string(), checked)),
                Entry::Separator => None,
            })
            .collect()
    };
    let names = |entries: Vec<Entry>| -> Vec<String> {
        labels(entries).into_iter().map(|(l, _)| l).collect()
    };
    view.read_with(cx, |this, _| {
        // Mail in Trash can be deleted for good; mail elsewhere can't.
        assert!(names(this.mail_entries("t1")).contains(&"Delete Permanently…".to_owned()));
        assert!(!names(this.mail_entries("i1")).contains(&"Delete Permanently…".to_owned()));
        // Trash and Spam can be emptied.
        assert!(
            names(this.mailbox_entries(&work, Folder::Trash.into()))
                .contains(&"Empty Trash…".to_owned())
        );
        assert!(
            names(this.mailbox_entries(&work, Folder::Junk.into()))
                .contains(&"Empty Spam…".to_owned())
        );
        assert!(
            !names(this.mailbox_entries(&work, Folder::Inbox.into()))
                .iter()
                .any(|l| l.starts_with("Empty"))
        );
        // Labels in use are offered, checked where the message has them.
        assert!(names(this.mail_entries("i1")).contains(&"Labels…".to_owned()));
        let picker = labels(this.label_entries(&MoveTarget::Mail(vec!["t1".into()])));
        assert!(picker.contains(&("Work".to_owned(), true)), "{picker:?}");
        assert!(picker.contains(&("New Label…".to_owned(), false)));
    });
    // Several selected messages in Trash.
    view.update(cx, |this, _| {
        this.selection = ["t1".to_owned(), "t2".to_owned()].into_iter().collect();
    });
    view.read_with(cx, |this, _| {
        let menu = names(this.mail_entries("t1"));
        assert!(
            menu.contains(&"Delete 2 Permanently…".to_owned()),
            "{menu:?}"
        );
        assert!(menu.contains(&"Label 2…".to_owned()));
    });
    // Deleting asks first, in the app's own dialog.
    act(&view, Action::DeleteForever(vec!["t1".into()]), cx);
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Erase(Erase::Mail(vec!["t1".into()]))));
    });
    for part in ["erase", "erase-confirm", "erase-cancel"] {
        assert!(cx.debug_bounds(part).is_some(), "{part}");
    }
    act(&view, Action::Close, cx);
    act(&view, Action::EmptyMailbox(work.clone(), Folder::Trash), cx);
    view.read_with(cx, |this, _| {
        assert!(this.modal == Some(Modal::Erase(Erase::Mailbox(work.clone(), Folder::Trash))));
    });
    act(&view, Action::Close, cx);
    // A new label is named in a dialog; names keywords can't hold are refused there.
    view.update(cx, |this, _| this.selection.clear());
    act(
        &view,
        Action::NewLabel(MoveTarget::Mail(vec!["i1".into()])),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("new-label-name").is_some());
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.label_input, "two words", w, cx);
        this.handle(Action::SaveLabel, w, cx);
        assert!(this.error);
        assert!(matches!(this.modal, Some(Modal::NewLabel(_))));
        MailApp::set(&this.label_input, "Urgent", w, cx);
        this.handle(Action::SaveLabel, w, cx);
        assert!(this.modal.is_none());
        let m = this.messages.iter().find(|m| m.id == "i1").unwrap();
        assert!(m.has_label("Urgent"));
    });
    // The account page has the sign-in name, Reply-To and receipts.
    act(&view, Action::AccountSettings(work.clone()), cx);
    frame(cx);
    for part in ["account-login", "account-reply-to", "account-storage"] {
        assert!(cx.debug_bounds(part).is_some(), "{part}");
    }
    // The receipts switches sit inside the page, their captions wrapping.
    let page = cx.debug_bounds("settings-page").unwrap();
    for kind in ["read", "delivery"] {
        let selector: &'static str = Box::leak(format!("{kind}-receipts-{work}").into_boxed_str());
        let switch = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("{selector}"));
        assert!(
            switch.left() >= page.left() && switch.right() <= page.right(),
            "{kind} receipts switch {switch:?} outside the page {page:?}"
        );
        assert!(switch.size.width >= px(38.), "{switch:?}");
    }
    view.update_in(cx, |this, w, cx| {
        // Typed, so the field has focus.
        {
            let focus = this.login_input.read(cx).focus_handle(cx);
            focus.focus(w, cx);
        }
        MailApp::set(&this.login_input, "work-user", w, cx);
    });
    frame(cx);
    // Typing alone changes nothing: each change would sign out.
    view.read_with(cx, |this, _| {
        let a = this.accounts.iter().find(|a| a.id == work).unwrap();
        assert_ne!(a.login(), "work-user");
    });
    // Enter applies it.
    view.update(cx, |this, cx| {
        this.login_input.update(cx, |_, cx| {
            cx.emit(InputEvent::PressEnter {
                secondary: false,
                shift: false,
            })
        });
    });
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.reply_to_input, "desk@example.com", w, cx);
        this.handle(Action::ToggleReadReceipts(work.clone()), w, cx);
    });
    view.read_with(cx, |this, _| {
        let a = this.accounts.iter().find(|a| a.id == work).unwrap();
        assert_eq!(a.login(), "work-user");
        assert_eq!(a.reply_to, "desk@example.com");
        assert!(a.read_receipts && !a.delivery_receipts);
        let saved = this.backend.store.accounts().unwrap();
        let saved = saved.iter().find(|s| s.id == work).unwrap();
        assert_eq!(saved.username, "work-user");
        assert!(saved.read_receipts);
    });
    // Left unfinished, what was typed stays in the field (the page
    // refreshes fields from the account it shows), and applies once
    // typing has paused.
    view.update_in(cx, |this, w, cx| {
        {
            let focus = this.login_input.read(cx).focus_handle(cx);
            focus.focus(w, cx);
        }
        MailApp::set(&this.login_input, "work-user2", w, cx);
    });
    frame(cx);
    view.update_in(cx, |this, w, cx| this.focus.focus(w, cx));
    frame(cx);
    view.read_with(cx, |this, cx| {
        assert_eq!(MailApp::value(&this.login_input, cx), "work-user2");
        let a = this.accounts.iter().find(|a| a.id == work).unwrap();
        assert_eq!(a.login(), "work-user");
    });
    cx.executor().advance_clock(LOGIN_PAUSE);
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let a = this.accounts.iter().find(|a| a.id == work).unwrap();
        assert_eq!(a.login(), "work-user2");
    });
    // A nickname shows as it is typed, and is saved once typing pauses,
    // not on every keystroke.
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.nickname_input, "Desk", w, cx);
    });
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.accounts
                .iter()
                .find(|a| a.id == work)
                .unwrap()
                .nickname,
            "Desk"
        );
        let saved = this.backend.store.accounts().unwrap();
        assert_ne!(
            saved.iter().find(|s| s.id == work).unwrap().nickname,
            "Desk",
            "not yet"
        );
    });
    cx.executor().advance_clock(LOGIN_PAUSE);
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let saved = this.backend.store.accounts().unwrap();
        assert_eq!(
            saved.iter().find(|s| s.id == work).unwrap().nickname,
            "Desk"
        );
    });
    // POP mailboxes: deleting for good, but no labels.
    view.update(cx, |this, cx| {
        this.accounts[0].provider = Provider::Pop3;
        this.load_generation += 1;
        this.messages = vec![mail("t2", &work, Folder::Trash, &[])].into();
        this.filter(cx);
    });
    view.read_with(cx, |this, _| {
        let menu = names(this.mail_entries("t2"));
        assert!(menu.contains(&"Delete Permanently…".to_owned()));
        assert!(!menu.contains(&"Labels…".to_owned()));
    });
}

#[gpui::test]
fn unlisted_mail_holds_its_rows_as_placeholders(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let a = view.read_with(cx, |this, _| this.accounts[0].clone());
    // The server has 500 more messages than are listed here.
    view.update_in(cx, |this, w, cx| {
        this.backend
            .set_test_layout(&a, &Folder::Inbox.into(), "INBOX", 7, (1..=500).collect());
        this.open_mailbox(Some(a.id.clone()), Folder::Inbox.into(), w, cx);
    });
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.messages.len(), 510);
        assert_eq!(
            this.visible.len(),
            510,
            "the scrollbar covers the whole mailbox"
        );
        // Newest first, by arrival: placeholders keep their places.
        assert!(this.messages[this.visible[0]].pending);
        assert_eq!(this.messages[this.visible[0]].uid, 500);
    });
    assert!(cx.debug_bounds("placeholder-row").is_some());
    // Placeholders cannot be opened or selected, and filters skip them.
    let pending = view.read_with(cx, |this, _| this.messages[this.visible[0]].id.clone());
    act(&view, Action::Select(pending), cx);
    act(&view, Action::SelectAll, cx);
    view.update(cx, |this, cx| {
        assert!(this.selected.is_none());
        assert_eq!(this.selection.len(), 10);
        this.quick.criteria.set_only(Filter::Unread);
        this.apply_filter(cx);
        assert!(this.visible.iter().all(|i| !this.messages[*i].pending));
    });
    // Listing a placeholder puts the message in its row.
    view.update(cx, |this, cx| {
        this.quick.criteria.clear();
        this.apply_filter(cx);
        let id = this.messages[this.visible[0]].id.clone();
        let mut listed = demo_mail().remove(0);
        listed.id = id;
        listed.uid = 500;
        listed.subject = "Listed now".into();
        assert!(this.place(vec![listed], cx));
        let row = &this.messages[this.visible[0]];
        assert!(!row.pending);
        assert_eq!(row.subject, "Listed now");
    });
}

#[gpui::test]
fn sidebar_lists_accounts_with_folders(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let (first, second) = view.read_with(cx, |this, _| {
        assert!(!this.onboarding);
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    view.read_with(cx, |this, _| {
        assert_eq!(this.account.as_ref(), Some(&first));
        assert_eq!(this.messages.len(), 10, "cached inbox shows before syncing");
        assert_eq!(this.unread_for(&first, &Folder::Inbox.into()), 3);
    });
    // Every account's folders are listed; clicking another account's
    // server folder opens it.
    let receipts = Mailbox::Remote("INBOX/Receipts".into());
    let target = view.read_with(cx, |_, _| format!("nav-{second}-{}", receipts.key()));
    let at = center(cx, Box::leak(target.into_boxed_str()));
    cx.simulate_click(at, Modifiers::none());
    view.read_with(cx, |this, _| {
        assert_eq!(this.account.as_ref(), Some(&second));
        assert_eq!(this.mailbox(), receipts);
        assert_eq!(this.mailbox_label(), "Receipts");
    });
    // Collapsing an account hides its folders.
    let other_inbox: &'static str = Box::leak(format!("nav-{second}-inbox").into_boxed_str());
    let before = center(cx, other_inbox);
    act(&view, Action::ToggleAccount(first.clone()), cx);
    let after = center(cx, other_inbox);
    assert!(after.y < before.y - px(150.), "{before:?} -> {after:?}");
    // The collapsed sidebar keeps icons and draws the download ring.
    act(&view, Action::ToggleSidebar, cx);
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        assert!(this.sidebar_collapsed);
        assert_eq!(this.download.total, 20);
        assert_eq!(this.download.missing, 20);
    });
    assert!(cx.debug_bounds("download-ring").is_some());
}

#[gpui::test]
fn a_setting_that_cannot_be_saved_says_so_and_is_put_back(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    store.fail_preference_writes_for_test();
    let before = view.read_with(cx, |this, _| this.reading_defaults);
    let changed = ReadingOptions {
        html: !before.html,
        ..before
    };
    act(&view, Action::SetReadingDefaults(changed), cx);
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(this.error, "an error is shown: {}", this.status);
        assert!(this.status.contains("Couldn't save"), "{}", this.status);
        assert_eq!(this.reading_defaults, before, "the old setting is back");
    });
}

#[gpui::test]
fn a_drag_whose_release_was_missed_ends_on_the_next_move(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let first = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    let from = center(cx, Box::leak(format!("account-{first}").into_boxed_str()));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for i in 1..=4 {
        let at = point(from.x, from.y + px(10. * i as f32));
        cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
    }
    cx.update(|_, cx| assert!(cx.has_active_drag(), "dragging while held"));
    // The release never arrives; the pointer moves on with no button.
    cx.simulate_event(MouseMoveEvent {
        position: point(from.x + px(40.), from.y + px(60.)),
        pressed_button: None,
        modifiers: Modifiers::none(),
    });
    cx.run_until_parked();
    cx.update(|_, cx| assert!(!cx.has_active_drag(), "the drag ended"));
    view.read_with(cx, |this, _| {
        assert!(this.tree_ui.dragging.is_none() && this.tree_ui.drop_at.is_none());
    });
}

#[gpui::test]
fn sidebar_folders_hold_dragged_accounts(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let (first, second) = view.read_with(cx, |this, _| {
        (this.accounts[0].id.clone(), this.accounts[1].id.clone())
    });
    // A new folder goes at the end and starts with its name selected.
    act(&view, Action::NewFolder(None), cx);
    let folder = view.read_with(cx, |this, _| {
        let key = this.tree.last().unwrap().key().to_owned();
        assert_eq!(this.tree_ui.renaming.as_ref(), Some(&key));
        key
    });
    view.update_in(cx, |this, w, cx| {
        MailApp::set(&this.rename_input, "Personal", w, cx);
        this.commit_rename(w, cx);
    });
    // Collapse the second account so the folder sits right below it.
    act(&view, Action::ToggleAccount(second.clone()), cx);
    let from = center(cx, Box::leak(format!("account-{first}").into_boxed_str()));
    let to = center(cx, Box::leak(format!("folder-{folder}").into_boxed_str()));
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::none());
    for i in 1..=8 {
        let t = i as f32 / 8.;
        let at = point(from.x + (to.x - from.x) * t, from.y + (to.y - from.y) * t);
        cx.simulate_mouse_move(at, MouseButton::Left, Modifiers::none());
    }
    view.read_with(cx, |this, _| {
        assert_eq!(
            this.tree_ui.drop_at,
            Some(tree::DropAt::Into(folder.clone())),
            "the folder's middle takes the account"
        );
    });
    cx.simulate_mouse_up(to, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let Some(tree::Node::Folder { name, children, .. }) = tree::find(&this.tree, &folder)
        else {
            panic!("the folder is kept");
        };
        assert_eq!(name, "Personal");
        assert_eq!(children.len(), 1);
        assert_eq!(children[0].key(), first);
        assert_eq!(
            tree::account_order(&this.tree),
            [second.clone(), first.clone()]
        );
    });
    // The arrangement is saved.
    let saved = store.preference("sidebar_tree").unwrap();
    assert!(saved.contains("Personal") && saved.contains(&first));

    // The rail shows each account's folders by its own open state, not
    // by which account is current.
    act(&view, Action::ToggleSidebar, cx);
    cx.run_until_parked();
    frame(cx);
    assert!(
        cx.debug_bounds(Box::leak(format!("rail-{second}-inbox").into_boxed_str()))
            .is_none()
    );
    assert!(
        cx.debug_bounds(Box::leak(format!("rail-{first}-inbox").into_boxed_str()))
            .is_some()
    );
    act(&view, Action::ToggleAccount(second.clone()), cx);
    frame(cx);
    assert!(
        cx.debug_bounds(Box::leak(format!("rail-{second}-inbox").into_boxed_str()))
            .is_some()
    );
    // Deleting the folder keeps its account.
    act(&view, Action::DeleteFolder(folder.clone()), cx);
    view.read_with(cx, |this, _| {
        assert!(tree::find(&this.tree, &folder).is_none());
        assert_eq!(
            tree::account_order(&this.tree),
            [second.clone(), first.clone()]
        );
    });
    // Settings lists the mailboxes in the sidebar's order, though they
    // were added the other way round.
    act(&view, Action::Settings, cx);
    frame(cx);
    frame(cx);
    let top = |cx: &mut VisualTestContext, id: &str| {
        cx.debug_bounds(Box::leak(format!("settings-account-{id}").into_boxed_str()))
            .expect("listed in Settings")
            .top()
    };
    assert!(top(cx, &second) < top(cx, &first));
}

#[gpui::test]
fn background_settings_are_saved_and_shown_in_general(cx: &mut TestAppContext) {
    use crate::manage::background;
    let (view, cx, store) = two_accounts(cx);
    view.read_with(cx, |this, _| {
        assert!(this.background, "runs in the background by default");
        assert!(!this.tray_icon, "no tray icon while open by default");
    });
    assert!(background::enabled(&store) && !background::tray_while_open(&store));
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::General), cx);
    frame(cx);
    frame(cx);
    assert!(cx.debug_bounds("background").is_some());
    assert!(cx.debug_bounds("tray-icon").is_some());
    act(&view, Action::SetBackground(false), cx);
    act(&view, Action::SetTrayIcon(true), cx);
    view.read_with(cx, |this, _| assert!(!this.background && this.tray_icon));
    store.flush();
    // Saved: the shell reads them when the window closes, and the next
    // window starts from them.
    assert!(!background::enabled(&store) && background::tray_while_open(&store));
    // Starting at sign-in: off by default, and it brings running in the
    // background back, which the background process needs.
    assert!(cx.debug_bounds("start-in-background").is_some());
    view.read_with(cx, |this, _| assert!(!this.start_in_background));
    act(&view, Action::SetStartInBackground(true), cx);
    view.read_with(cx, |this, _| {
        assert!(this.start_in_background && this.background)
    });
    store.flush();
    assert!(background::enabled(&store) && background::starts_at_login(&store));
    // Turning the background off turns it off too.
    act(&view, Action::SetBackground(false), cx);
    view.read_with(cx, |this, _| {
        assert!(!this.start_in_background && !this.background)
    });
    store.flush();
    assert!(!background::starts_at_login(&store));
    act(&view, Action::SetStartInBackground(true), cx);
    store.flush();
    // Without the background it doesn't count, whatever was saved.
    let _ = store.set_preference(background::PREFERENCE, "false");
    assert!(!background::starts_at_login(&store));
}

#[gpui::test]
fn the_app_icons_unread_count_is_a_setting_on_by_default(cx: &mut TestAppContext) {
    use crate::display::badge;
    let (view, cx, store) = two_accounts(cx);
    view.read_with(cx, |this, _| assert!(this.app_badge));
    assert!(badge::enabled(&store));
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::General), cx);
    frame(cx);
    frame(cx);
    assert!(cx.debug_bounds("app-badge").is_some());
    act(&view, Action::SetAppBadge(false), cx);
    view.read_with(cx, |this, _| assert!(!this.app_badge));
    store.flush();
    assert!(!badge::enabled(&store));
    act(&view, Action::SetAppBadge(true), cx);
    store.flush();
    assert!(badge::enabled(&store));
}

#[gpui::test]
fn closing_covers_the_window(cx: &mut TestAppContext) {
    let (view, cx, _store) = two_accounts(cx);
    frame(cx);
    assert!(cx.debug_bounds("closing-cover").is_none());
    for kind in [Closing::Quit, Closing::Background] {
        view.update(cx, |this, cx| {
            this.closing = Some(kind);
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("closing-cover").is_some(), "{kind:?}");
    }
}

/// The cover's spinner keeps turning while Picacho closes: the window
/// is drawn again on the spinner's clock.
#[gpui::test]
fn the_closing_cover_keeps_turning(cx: &mut TestAppContext) {
    let (view, cx, _store) = two_accounts(cx);
    frame(cx);
    view.update(cx, |this, cx| {
        this.closing = Some(Closing::Quit);
        cx.notify();
    });
    frame(cx);
    let drawn = std::rc::Rc::new(std::cell::Cell::new(0));
    let counted = drawn.clone();
    let _counting =
        cx.update(|_, cx| cx.observe(&view, move |_, _| counted.set(counted.get() + 1)));
    for _ in 0..4 {
        cx.executor().advance_clock(SPIN_STEP);
        cx.run_until_parked();
    }
    assert!(drawn.get() >= 3, "drawn again {} times", drawn.get());
}

/// Adding Proton's own aliases says it's loading the account's Proton
/// addresses and aliases while it does, with a spinner, instead of
/// showing the emptied form again.
#[gpui::test]
fn adding_protons_aliases_says_it_is_loading(cx: &mut TestAppContext) {
    let (view, cx, _store) = two_accounts(cx);
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Forwarding), cx);
    act(&view, Action::AddForwarding, cx);
    act(
        &view,
        Action::ForwardingService(ForwardingService::Proton),
        cx,
    );
    frame(cx);
    assert!(cx.debug_bounds("forwarding-proton-loading").is_none());
    view.update(cx, |this, cx| {
        this.fwd_busy.insert("connect".into());
        cx.notify();
    });
    frame(cx);
    assert!(cx.debug_bounds("forwarding-proton-loading").is_some());
    assert!(
        cx.debug_bounds("forwarding-pass-password").is_none(),
        "not the form again"
    );
}

/// Deleting a draft offers Undo, which keeps it; otherwise it's
/// discarded once Undo is no longer offered.
#[gpui::test]
fn a_deleted_draft_can_be_kept(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let account = view.read_with(cx, |this, _| this.accounts[0].id.clone());
    for id in ["d-kept", "d-gone"] {
        store
            .save_draft(&Draft {
                id: id.into(),
                account: account.clone(),
                subject: id.into(),
                ..Default::default()
            })
            .unwrap();
    }
    act(
        &view,
        Action::OpenMailbox(account.clone(), Folder::Drafts.into()),
        cx,
    );
    cx.run_until_parked();
    let listed = |view: &Entity<MailApp>, cx: &mut VisualTestContext, id: &str| {
        view.read_with(cx, |this, _| this.messages.contains(id))
    };
    assert!(listed(&view, cx, "d-kept") && listed(&view, cx, "d-gone"));
    act(&view, Action::DeleteDraft("d-kept".into()), cx);
    assert!(!listed(&view, cx, "d-kept"), "gone from the list at once");
    assert!(view.read_with(cx, |this, _| this.undo.is_some()));
    act(&view, Action::Undo, cx);
    cx.run_until_parked();
    assert!(listed(&view, cx, "d-kept"), "back");
    act(&view, Action::DeleteDraft("d-gone".into()), cx);
    cx.executor()
        .advance_clock(UNDO_SHOWN + Duration::from_secs(1));
    cx.run_until_parked();
    composer::wait_for_draft_writes(None);
    assert!(store.draft("d-gone").unwrap().is_none(), "discarded");
    assert!(store.draft("d-kept").unwrap().is_some(), "kept");
    assert!(!listed(&view, cx, "d-gone"));
}

/// A tapped notification for mail that's cached but not in the list
/// (listed before it arrived) opens it, rather than leaving the inbox.
#[gpui::test]
fn a_tapped_notification_opens_mail_the_list_lacks(cx: &mut TestAppContext) {
    let (view, cx, _store) = two_accounts(cx);
    frame(cx);
    let m = view.read_with(cx, |this, _| {
        this.visible
            .first()
            .map(|&i| this.messages[i].clone())
            .expect("mail")
    });
    // Its own mailbox open, as when the notification is tapped.
    act(
        &view,
        Action::OpenMailbox(m.account.to_string(), m.mailbox()),
        cx,
    );
    cx.run_until_parked();
    frame(cx);
    let (m, mailbox) = view.update(cx, |this, cx| {
        assert_eq!(this.account.as_deref(), Some(m.account.as_str()));
        // As though listed before it came.
        this.messages.retain(|x| *x.id != *m.id);
        this.filter(cx);
        this.selected = None;
        (m.clone(), this.mailbox())
    });
    view.update_in(cx, |this, w, cx| {
        this.open_notified(
            crate::display::notify::Target {
                account: m.account.to_string(),
                mailbox: mailbox.clone(),
                message: Some(m.id.clone()),
                messages: Vec::new(),
                action: None,
                join: None,
                link: None,
                reminder: None,
            },
            w,
            cx,
        )
    });
    cx.run_until_parked();
    frame(cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.selected.as_deref(), Some(m.id.as_str()), "opened");
        assert!(this.messages.contains(&m.id), "listed");
        assert!(this.open_listed.is_none(), "no longer waited for");
    });
}

/// Settings → Reading: saying the system's proxy blocks the local
/// network is kept, and offered (once on) to be turned off again.
#[gpui::test]
fn the_proxy_setting_is_kept(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.proxy_blocks_local, "off by default")
    });
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Reading), cx);
    act(&view, Action::SetProxyBlocksLocalNetwork(true), cx);
    frame(cx);
    frame(cx);
    assert!(cx.debug_bounds("proxy-blocks-local").is_some());
    cx.run_until_parked();
    store.flush();
    assert_eq!(
        store
            .preference(crate::sync::public_net::PROXY_PREFERENCE)
            .as_deref(),
        Some("true")
    );
    assert!(crate::sync::public_net::proxy_setting(&store));
    act(&view, Action::SetProxyBlocksLocalNetwork(false), cx);
    cx.run_until_parked();
    store.flush();
    assert!(!crate::sync::public_net::proxy_setting(&store));
}

#[gpui::test]
fn links_lose_their_tracking_until_turned_off(cx: &mut TestAppContext) {
    let (view, cx, store) = two_accounts(cx);
    let id = view.update(cx, |this, _| {
        assert!(this.clean_links, "on by default");
        let mut m = this.messages.edit(0);
        m.html = crate::manage::model::OptText::NONE;
        m.body = "Order: https://shop.example/o?id=7&utm_source=mail&fbclid=x".into();
        m.id.clone()
    });
    act(&view, Action::Select(id.clone()), cx);
    let body = |view: &Entity<MailApp>, cx: &mut VisualTestContext| {
        view.read_with(cx, |this, _| {
            let m = this.messages.find(&id).unwrap();
            this.plain_body(m).0.to_string()
        })
    };
    let shown = body(&view, cx);
    assert!(shown.contains("/o?id=7"), "{shown}");
    assert!(
        !shown.contains("utm_source") && !shown.contains("fbclid"),
        "{shown}"
    );
    // Settings → Reading turns it off, and it stays off.
    act(&view, Action::Settings, cx);
    act(&view, Action::SettingsPage(Page::Reading), cx);
    frame(cx);
    frame(cx);
    assert!(cx.debug_bounds("clean-links").is_some());
    act(&view, Action::SetCleanLinks(false), cx);
    assert!(body(&view, cx).contains("utm"));
    cx.run_until_parked();
    store.flush();
    assert_eq!(store.preference("clean_links").as_deref(), Some("false"));
}

#[gpui::test]
fn an_empty_all_mail_says_it_is_still_fetching(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    // A test window alternates between two frames; draw both.
    let redraw = |cx: &mut VisualTestContext| {
        frame(cx);
        frame(cx);
    };
    // All Accounts' spam is empty in the cache; both accounts are asked.
    view.update_in(cx, |this, w, cx| {
        this.open_mailbox(Some(ALL_MAIL.into()), Folder::Junk.into(), w, cx)
    });
    // Let the real syncs it starts (on other threads) finish first, so
    // none lands in the middle of the states set below.
    for _ in 0..200 {
        cx.run_until_parked();
        let idle = view.read_with(cx, |this, _| {
            !this.cache_loading
                && this.sync_requests.is_empty()
                && this.retrying.is_empty()
                && this.cataloging.is_empty()
                && this.busy == 0
        });
        if idle {
            break;
        }
        crate::sys::thread::sleep(std::time::Duration::from_millis(10));
    }
    let (ids, key) = view.read_with(cx, |this, _| {
        assert!(this.visible.is_empty());
        let ids: Vec<String> = this.accounts.iter().map(|a| a.id.clone()).collect();
        (ids, this.mailbox().key())
    });
    // One account still being fetched: the list says so, not "No mail".
    view.update(cx, |this, cx| {
        this.account_issues.clear();
        this.sync_requests.insert((ids[1].clone(), key.clone()));
        cx.notify();
    });
    redraw(cx);
    view.read_with(cx, |this, _| {
        assert!(this.mailbox_loading());
        assert_eq!(this.fetching_accounts().len(), 1);
        assert!(this.checking_server());
    });
    assert!(cx.debug_bounds("empty-list-detail").is_some());
    // (Test frames keep the bounds of elements drawn before, as the
    // Refresh button may have been while the real syncs failed.)
    // Done, but that account failed: it says which, with a way to retry.
    view.update(cx, |this, cx| {
        this.sync_requests.clear();
        this.account_result::<()>(
            &ids[1],
            IssueSource::Sync(key.clone()),
            &Err(anyhow::anyhow!("connection reset")),
            cx,
        );
        cx.notify();
    });
    redraw(cx);
    view.read_with(cx, |this, _| {
        assert!(!this.mailbox_loading());
        assert_eq!(this.unreachable_accounts().len(), 1);
    });
    assert!(cx.debug_bounds("empty-list-retry").is_some());
    // Every account answered with nothing: it is simply empty.
    view.update(cx, |this, cx| {
        this.account_issues.clear();
        cx.notify();
    });
    // (Test frames keep the bounds of elements drawn before, so this
    // checks the state the list is drawn from.)
    view.read_with(cx, |this, _| {
        assert!(!this.mailbox_loading());
        assert!(this.unreachable_accounts().is_empty());
    });
}

#[gpui::test]
fn selecting_doesnt_pick_the_open_message(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let open = view.read_with(cx, |this, _| this.messages[0].id.clone());
    act(&view, Action::Select(open.clone()), cx);
    view.read_with(cx, |this, _| {
        assert_eq!(this.selected.as_ref(), Some(&open))
    });
    act(&view, Action::ToggleSelectMode, cx);
    view.read_with(cx, |this, _| {
        assert!(this.selecting);
        assert!(this.selection.is_empty(), "nothing is picked until clicked");
    });
}

/// A message's menu keeps the common actions and puts the rest in
/// submenus: no submenu is empty or holds one entry, and nothing the
/// submenus offer is also offered beside them.
#[gpui::test]
fn message_menu_groups_the_rarer_actions(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    view.read_with(cx, |this, _| {
        let id = this.messages[0].id.clone();
        let top = this.mail_entries(&id);
        let items = |entries: &[Entry]| {
            entries
                .iter()
                .filter_map(|e| match e {
                    Entry::Item { label, action, .. } => Some((label.to_string(), action.clone())),
                    Entry::Separator => None,
                })
                .collect::<Vec<_>>()
        };
        let shown = items(&top);
        assert!(shown.len() <= 20, "{} entries", shown.len());
        for want in ["Reply", "Forward", "Move to Trash", "Select"] {
            assert!(shown.iter().any(|(l, _)| l == want), "{want}");
        }
        let mut groups = 0;
        for (label, action) in &shown {
            let Action::MailGroup(of, group) = action else {
                continue;
            };
            groups += 1;
            let inner = items(&this.mail_group(of.as_deref(), *group));
            assert!(inner.len() > 1, "{label} holds {}", inner.len());
            for (l, _) in &inner {
                assert!(!shown.iter().any(|(s, _)| s == l), "{l} twice");
            }
        }
        assert!(groups >= 4, "{groups} submenus");
        assert!(
            items(&this.mail_entries_all(&id))
                .iter()
                .any(|(l, _)| l == "Show Mail From Sender")
        );
        // No separator leads, trails or doubles.
        assert!(!matches!(top.first(), Some(Entry::Separator)));
        assert!(!matches!(top.last(), Some(Entry::Separator)));
        assert!(
            !top.windows(2)
                .any(|w| matches!(w, [Entry::Separator, Entry::Separator]))
        );
    });
}

#[gpui::test]
fn select_button_summary_and_sender_searches(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    // The list's Select button shows the checkboxes before anything is picked.
    frame(cx);
    assert!(cx.debug_bounds("select-toggle").is_some());
    act(&view, Action::ToggleSelectMode, cx);
    view.read_with(cx, |this, _| {
        assert!(this.selecting);
        assert!(this.selection.is_empty());
    });
    frame(cx);
    assert!(cx.debug_bounds("select-all").is_some());
    assert!(
        cx.debug_bounds("bulk-archive").is_none(),
        "no tools for nothing"
    );
    // A plain click picks rather than opens.
    let (a, b) = view.read_with(cx, |this, _| {
        (this.messages[1].id.clone(), this.messages[2].id.clone())
    });
    for id in [&a, &b] {
        let at = center(cx, Box::leak(format!("row-{id}").into_boxed_str()));
        cx.simulate_click(at, Modifiers::none());
    }
    view.read_with(cx, |this, _| {
        assert_eq!(this.selection.len(), 2);
        assert!(this.selected.is_none());
    });
    // The reader sums the selection up and acts on all of it.
    frame(cx);
    assert!(cx.debug_bounds("selection-summary").is_some());
    assert!(cx.debug_bounds("summary-star").is_some());
    act(&view, Action::ToggleSelectMode, cx);
    view.read_with(cx, |this, _| {
        assert!(!this.selecting);
        assert!(this.selection.is_empty());
    });
    // Every listed message from one sender, at once.
    let (row, from, total) = view.read_with(cx, |this, _| {
        let m = &this.messages[0];
        let total = this.messages.iter().filter(|o| o.from == m.from).count();
        (m.id.clone(), m.from.clone(), total)
    });
    act(&view, Action::SelectFromSender(row.clone()), cx);
    view.read_with(cx, |this, _| assert_eq!(this.selection.len(), total));
    act(&view, Action::StopSelecting, cx);
    // The menu searches by sender, and by Reply-To where it differs.
    view.update(cx, |this, cx| {
        this.messages.edit(0).reply_to = "List <replies@lists.example>".into();
        this.apply_filter(cx);
    });
    let labels = view.read_with(cx, |this, _| {
        this.mail_entries_all(&row)
            .into_iter()
            .filter_map(|e| match e {
                Entry::Item { label, .. } => Some(label.to_string()),
                _ => None,
            })
            .collect::<Vec<_>>()
    });
    assert!(labels.iter().any(|l| l == "Show Mail From Sender"));
    assert!(labels.iter().any(|l| l == "Show Mail With This Reply-To"));
    act(
        &view,
        Action::SearchFor("reply-to:replies@lists.example".into()),
        cx,
    );
    view.read_with(cx, |this, cx| {
        assert!(this.search_open);
        assert_eq!(
            MailApp::value(&this.search, cx),
            "reply-to:replies@lists.example"
        );
        assert_eq!(this.visible.len(), 1);
        assert_eq!(this.messages[this.visible[0]].id, row);
    });
    act(&view, Action::SearchFor(format!("from:{from}")), cx);
    view.read_with(cx, |this, _| assert_eq!(this.visible.len(), total));
    // Hints show while the search is empty.
    act(&view, Action::SearchFor(String::new()), cx);
    frame(cx);
    assert!(cx.debug_bounds("search-hint-reply-to:").is_some());
}

#[test]
fn menus_keep_clear_of_a_client_decorated_windows_shadow() {
    // A window drawing its own decorations: a 20px transparent shadow
    // band on every side, as gpui-component draws it.
    let viewport = size(px(1000.), px(700.));
    let band = Edges::all(px(20.));
    let menu = size(px(220.), px(160.));
    // The Add button sits near the bottom left. Opened 10px above the
    // frame's bottom, the menu used to run 150px past it.
    let at = point(px(40.), px(670.));
    assert_eq!(
        menu_origin(at, menu, viewport, band, false),
        point(px(40.), px(512.))
    );
    // Near the right edge, it moves left to clear the band.
    let at = point(px(900.), px(100.));
    assert_eq!(
        menu_origin(at, menu, viewport, band, false),
        point(px(752.), px(100.))
    );
    // Room where it opens: it stays at the pointer.
    let at = point(px(300.), px(200.));
    assert_eq!(menu_origin(at, menu, viewport, band, false), at);
    // Maximized or tiled: no band, just the margin.
    let at = point(px(40.), px(695.));
    let none = Edges::all(px(0.));
    assert_eq!(
        menu_origin(at, menu, viewport, none, false),
        point(px(40.), px(532.))
    );
    // Too big for the frame: its top left stays in view.
    let huge = size(px(1200.), px(900.));
    assert_eq!(
        menu_origin(at, huge, viewport, band, false),
        point(px(28.), px(28.))
    );
    // Right to left, a menu opens to the left of the pointer: where its
    // top right corner goes, kept in view the same way.
    let at = point(px(300.), px(200.));
    assert_eq!(menu_origin(at, menu, viewport, band, true), at);
    let at = point(px(100.), px(200.));
    assert_eq!(
        menu_origin(at, menu, viewport, band, true),
        point(px(248.), px(200.))
    );
    let at = point(px(990.), px(200.));
    assert_eq!(
        menu_origin(at, menu, viewport, band, true),
        point(px(972.), px(200.))
    );
}

#[gpui::test]
fn menus_opened_near_an_edge_stay_inside_the_window_frame(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let size = cx.update(|w, _| w.viewport_size());
    let insets = cx.update(|w, _| window::frame_insets(w));
    let margins = insets.map(|i| *i + px(MENU_MARGIN));
    // The Add menu opens at the pointer; the button sits low in the
    // sidebar, so try every corner of the window.
    for at in [
        point(px(4.), size.height - px(4.)),
        point(size.width - px(4.), size.height - px(4.)),
        point(size.width - px(4.), px(4.)),
        point(px(4.), px(4.)),
    ] {
        view.update(cx, |this, cx| {
            let entries = this.create_entries(None);
            this.open_menu(at, entries, cx)
        });
        // Past the opening animation, which nudges the panel.
        cx.executor().advance_clock(Duration::from_millis(200));
        frame(cx);
        let panel = cx.debug_bounds("menu-panel").expect("the menu is shown");
        assert!(panel.top() >= margins.top, "{at:?}: {panel:?}");
        assert!(panel.left() >= margins.left, "{at:?}: {panel:?}");
        assert!(
            panel.bottom() <= size.height - margins.bottom,
            "{at:?}: {panel:?}"
        );
        assert!(
            panel.right() <= size.width - margins.right,
            "{at:?}: {panel:?}"
        );
    }
}

#[gpui::test]
fn context_menus_and_bulk_selection(cx: &mut TestAppContext) {
    let (view, cx, _) = two_accounts(cx);
    let row = view.read_with(cx, |this, _| this.messages[1].id.clone());
    let selector = Box::leak(format!("row-{row}").into_boxed_str());
    let at = center(cx, selector);
    cx.simulate_event(MouseDownEvent {
        button: MouseButton::Right,
        position: at,
        modifiers: Modifiers::none(),
        click_count: 1,
        first_mouse: false,
    });
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        let menu = this.menu.as_ref().expect("right-click opens a menu");
        assert!(
            menu.entries
                .iter()
                .any(|e| matches!(e, Entry::Item { label, .. } if label.as_ref() == "Archive"))
        );
    });
    // A trackpad's two-finger click sends a tiny scroll with it; the menu stays.
    cx.simulate_event(ScrollEvent {
        position: at,
        delta: ScrollDelta::Pixels(point(px(0.), px(1.))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Started,
        source: Default::default(),
    });
    view.read_with(cx, |this, _| assert!(this.menu.is_some()));
    // Choosing "Select" from the menu starts selection mode.
    let select = view.read_with(cx, |this, _| {
        this.menu
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .position(|e| matches!(e, Entry::Item { label, .. } if label.as_ref() == "Select"))
            .unwrap()
    });
    let item = center(
        cx,
        Box::leak(format!("menu-item-{select}").into_boxed_str()),
    );
    cx.simulate_click(item, Modifiers::none());
    view.read_with(cx, |this, _| {
        assert!(this.menu.is_none());
        assert!(this.selecting);
        assert!(this.selection.contains(&row));
    });
    frame(cx);
    assert!(
        cx.debug_bounds("bulk-archive").is_some(),
        "selection bar is shown"
    );
    // Shift-click extends the selection.
    let last = view.read_with(cx, |this, _| this.messages[3].id.clone());
    let at = center(cx, Box::leak(format!("row-{last}").into_boxed_str()));
    cx.simulate_click(at, Modifiers::shift());
    view.read_with(cx, |this, _| assert_eq!(this.selection.len(), 3));
    // The avatar doubles as a checkbox and never opens the message.
    let fourth = view.read_with(cx, |this, _| this.messages[5].id.clone());
    let lead = center(cx, Box::leak(format!("lead-{fourth}").into_boxed_str()));
    cx.simulate_click(lead, Modifiers::none());
    view.read_with(cx, |this, _| {
        assert_eq!(this.selection.len(), 4);
        assert!(this.selected.is_none());
    });
    cx.simulate_click(lead, Modifiers::none());
    view.read_with(cx, |this, _| assert_eq!(this.selection.len(), 3));
    // Bulk star is applied optimistically before the server responds.
    view.update_in(cx, |this, w, cx| {
        this.handle(Action::ApplySelection(Change::Star(true)), w, cx)
    });
    view.read_with(cx, |this, _| {
        let starred = this
            .messages
            .iter()
            .filter(|m| this.selection.contains(&m.id) && m.starred)
            .count();
        assert_eq!(starred, 3);
    });
    // There are no credentials in tests, so the server rejects the change
    // and it is rolled back.
    cx.run_until_parked();
    view.read_with(cx, |this, _| {
        assert!(!this.error && this.status.is_empty());
        assert!(this.account_issues[&this.accounts[0].id].contains_key(&IssueSource::Change));
        assert!(!this.messages[1].starred);
    });
    // Clearing the selection leaves selection mode; then a checkbox click
    // alone starts it again.
    act(&view, Action::StopSelecting, cx);
    view.read_with(cx, |this, _| assert!(!this.selecting));
    let lead = center(cx, Box::leak(format!("lead-{fourth}").into_boxed_str()));
    cx.simulate_click(lead, Modifiers::none());
    view.read_with(cx, |this, _| {
        assert!(this.selecting);
        assert_eq!(this.selection.len(), 1);
    });
    act(&view, Action::Close, cx);
    view.read_with(cx, |this, _| {
        assert!(!this.selecting, "Escape clears the selection")
    });
    // Search is hidden behind a button, focused on open, cleared on close.
    view.read_with(cx, |this, _| {
        assert!(!this.search_open);
        assert_eq!(this.mailbox_unread(), 3);
    });
    act(&view, Action::OpenSearch, cx);
    view.update_in(cx, |this, w, cx| {
        assert!(this.search_open);
        assert!(this.search.read(cx).focus_handle(cx).is_focused(w));
        MailApp::set(&this.search, "linear", w, cx);
    });
    cx.run_until_parked();
    view.read_with(cx, |this, _| assert_eq!(this.visible.len(), 1));
    act(&view, Action::Close, cx);
    view.read_with(cx, |this, cx| {
        assert!(!this.search_open);
        assert!(MailApp::value(&this.search, cx).is_empty());
        assert_eq!(this.visible.len(), 10);
    });
    // Filter dropdown.
    act(&view, Action::FilterMenu, cx);
    view.read_with(cx, |this, _| assert!(this.menu.is_some()));
    act(&view, Action::SetFilter(Filter::Starred), cx);
    view.read_with(cx, |this, _| {
        assert!(this.menu.is_none());
        assert_eq!(this.visible.len(), 2);
    });
    act(&view, Action::SetFilter(Filter::Attachments), cx);
    view.read_with(cx, |this, _| assert_eq!(this.visible.len(), 1));
    act(&view, Action::SetFilter(Filter::All), cx);
    act(
        &view,
        Action::SortList(list_sort::ListSort {
            field: list_sort::SortField::Date,
            descending: false,
        }),
        cx,
    );
    view.read_with(cx, |this, _| {
        let first = &this.messages[this.visible[0]];
        assert!(this.messages.iter().all(|m| m.date >= first.date));
    });
    // Sorted by size, largest first; the setting kept.
    act(&view, Action::SortMenu, cx);
    view.read_with(cx, |this, _| assert!(this.menu.is_some()));
    act(
        &view,
        Action::SortList(list_sort::ListSort::by(list_sort::SortField::Size)),
        cx,
    );
    view.read_with(cx, |this, _| {
        assert!(this.menu.is_none());
        let sizes: Vec<u32> = this
            .visible
            .iter()
            .map(|&i| this.messages[i].size)
            .collect();
        assert!(sizes.windows(2).all(|w| w[0] >= w[1]), "{sizes:?}");
        assert_eq!(
            this.backend.store.preference("sort").as_deref(),
            Some("size:desc")
        );
    });
    // Back to newest first.
    act(&view, Action::SortList(list_sort::ListSort::default()), cx);
    view.read_with(cx, |this, _| {
        let first = &this.messages[this.visible[0]];
        assert!(this.messages.iter().all(|m| m.date <= first.date));
    });
}
