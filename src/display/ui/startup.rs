use super::*;

impl MailApp {
    /// A mail view with a backend of its own (tests).
    #[cfg(test)]
    pub fn new(store: Arc<Store>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::with_backend(new_backend(store), window, cx)
    }
    /// The mail view on an existing backend: the app's, which outlives each
    /// window on a desktop running in the background (see `shell`).
    pub fn with_backend(
        backend: Arc<Backend>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        LazyInput::prepare(window, cx);
        // Proton's check asked for mid-session may be shown from here on.
        crate::sync::proton::routing::shows_checks();
        let store = backend.store.clone();
        // The windows' direction, from the language `new_backend` read.
        apply_layout_direction(cx);
        let brand_marks = backend.brand_marks();
        let brand_auto = backend.brand_auto();
        let senders = sender_pictures::SenderPictures::load(&backend);
        let motion = motion::Motion::from_key(
            &store
                .preference(motion::Motion::PREFERENCE)
                .unwrap_or_default(),
        );
        let contrast = motion::Contrast::from_key(
            &store
                .preference(motion::Contrast::PREFERENCE)
                .unwrap_or_default(),
        );
        let accounts = store.accounts().unwrap_or_default();
        let forwarding = fwd::load(&store);
        let all_mail = fwd::all_mail_enabled(&store);
        let alias_routes = fwd::routes(&store);
        let reverse_contacts = Arc::new(fwd::reverse_contacts(&store));
        let clean_links = store.preference("clean_links").as_deref() != Some("false");
        let thread_tree = store.preference(THREAD_TREE_PREFERENCE).as_deref() == Some("true");
        let open_threads = thread::OpenThreads::from_preference(
            store.preference(thread::OPEN_THREADS_PREFERENCE).as_deref(),
        );
        let print_options = crate::manage::printing::PrintOptions::parse(
            store
                .preference(crate::manage::printing::PREFERENCE)
                .as_deref(),
        );
        let proxy_blocks_local = crate::sync::public_net::proxy_setting(&store);
        let link_safety = links::LinkSafety::load(&store);
        let sender_checks = impersonation::SenderChecks::load(&store);
        let translating = translate::Translating::new(&store);
        let summarizing = summarize::Summarizing::new(&store);
        let semantic = semantic::Semantic::new(&store);
        let writing = compose_assist::WritingHelp::new(&store);
        let read_aloud = read_aloud::ReadAloud::new(&store);
        let local_ai = crate::manage::local_ai::enabled(&store);
        let hide_codes = crate::manage::local_ai::otp_enabled(&store);
        let understand_dates = crate::manage::local_ai::when_enabled(&store);
        let find_parcels = crate::manage::local_ai::parcel_enabled(&store);
        let attachment_ocr = crate::manage::ocr::wanted(&store);
        let suggest_replies = crate::manage::local_ai::replies_enabled(&store);
        let reply_history = crate::manage::local_ai::reply_history(&store);
        if clean_links {
            crate::manage::tracking::warm_up();
        }
        // Fonts for the first email opened, found while the window opens.
        #[cfg(not(test))]
        super::super::html::warm_up();
        let tree = Self::load_tree(&store, &Self::tree_ids(&accounts, &forwarding));
        let account = tree::account_order(&tree)
            .into_iter()
            .find(|id| !fwd::is_view(id));
        let appearance = match store.preference("theme").as_deref() {
            Some("dark") => Appearance::Dark,
            Some("light") => Appearance::Light,
            _ => Appearance::System,
        };
        let dark = match appearance {
            Appearance::System => system_dark(window),
            a => a == Appearance::Dark,
        };
        let accent = Accent::from_key(&store.preference("accent").unwrap_or_default());
        let themes = theme::Library::load(&theme::dir_for(&store.path));
        let custom_theme = store.preference(theme::PREFERENCE).unwrap_or_default();
        let background = crate::manage::background::enabled(&store);
        let tray_icon = crate::manage::background::tray_while_open(&store);
        let app_badge = super::super::badge::enabled(&store);
        let start_in_background = crate::manage::background::starts_at_login(&store);
        #[cfg(target_os = "ios")]
        let instant_notifications = crate::manage::apns_push::enabled(&store);
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        let instant_notifications = crate::manage::unified_push::enabled(&store);
        #[cfg(any(target_os = "windows", target_os = "macos"))]
        let instant_notifications = crate::manage::backend::relay_push::enabled(&store);
        drop(store);
        let search = reworded(cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("ui-search-or-from-reply-to-is"))
                .input_action(TextInputAction::Search)
        }));
        let placeholders = [
            "you@example.com",
            t!("ui-password"),
            "imap.example.com",
            "993",
            "smtp.example.com",
            "587",
            t!("ui-same-as-the-email-address"),
            "123456",
            t!("ui-mailbox-password"),
            "PIN",
            "https://login.example.com/realms/mail",
            t!("ui-registered-by-picacho-when-allowed"),
        ];
        let form: Vec<_> = placeholders
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let masked = matches!(i, PASSWORD | MAILBOX_PASSWORD | KEY_PIN);
                input(p, masked, window, cx)
            })
            .collect();
        let mut subscriptions = vec![];
        for (i, state) in form.iter().enumerate() {
            subscriptions.push(
                cx.subscribe_in(state, window, move |this, _, event, w, cx| {
                    if i == EMAIL && matches!(event, InputEvent::Blur) {
                        this.find_exchange_issuer(w, cx);
                    }
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        let action = if let Some(Modal::Reconnect(id)) = &this.modal {
                            Action::SubmitReconnect(id.clone())
                        } else if let Some(Modal::PassSignIn(id)) = &this.modal {
                            Action::SubmitPassSignIn(id.clone())
                        } else if this.pass_form_active() {
                            // Signing in to Proton Pass, in Forwarding settings.
                            Action::ConnectForwarding
                        } else if this.step == Step::Email {
                            Action::Discover
                        } else {
                            Action::SubmitAccount
                        };
                        this.handle(action, w, cx);
                    }
                }),
            );
        }
        subscriptions.extend([cx.subscribe_in(&search, window, |this, _, event, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.handle(Action::SearchServer, w, cx);
            }
            if matches!(event, InputEvent::Change) {
                // A new search lists other mail: start from its top rather
                // than keeping the place in the old list.
                this.apply_filter(cx);
                this.scroll_list_to_top();
                this.load_mail_kinds(cx);
                this.search_texts_soon(cx);
                this.save_tabs(cx);
                cx.notify();
            }
        })]);
        let filter_inputs = filters::FilterInputs::new(window, cx);
        let org = crate::manage::organize::Organizing::load(&backend.store);
        let org_ui = organize::OrgUi::new(window, cx);
        let junk = junk::JunkUi::load(&backend.store);
        let labels = crate::manage::label_colors::LabelColors::load(&backend.store);
        let label_ui = label_colors::LabelUi::new(window, cx);
        let settings_find = settings_search::Finding::new(window, cx);
        subscriptions.push(cx.subscribe_in(
            &settings_find.input,
            window,
            |this, _, event, w, cx| match event {
                InputEvent::Change => this.settings_search_changed(cx),
                InputEvent::PressEnter { .. } => this.handle(
                    Action::SettingsSearch(settings_search::FindAction::OpenFirst),
                    w,
                    cx,
                ),
                _ => {}
            },
        ));
        for (input, enter) in [
            (&label_ui.name, label_colors::LabelAction::AddTyped),
            (&label_ui.hex, label_colors::LabelAction::ApplyCustom),
        ] {
            subscriptions.push(
                cx.subscribe_in(input, window, move |this, _, event, w, cx| {
                    if matches!(event, InputEvent::PressEnter { .. }) {
                        this.handle(Action::Labels(enter.clone()), w, cx);
                    }
                }),
            );
        }
        let retention = retention::RetentionUi::load(&backend.store);
        let offline = offline_policy::OfflineUi::load(&backend.store);
        let control = crate::manage::inbox_control::InboxControl::load(&backend.store);
        let control_ui = inbox_control::ControlUi::new(window, cx);
        let toolbars = crate::manage::toolbar::Toolbars::load(&backend.store);
        let mut workspaces = crate::manage::workspaces::Workspaces::load(&backend.store);
        {
            // Accounts removed while Picacho was closed.
            let ids: Vec<String> = accounts.iter().map(|a| a.id.clone()).collect();
            if !ids.is_empty() && workspaces.reconcile(&ids) {
                workspaces.save(&backend.store);
            }
        }
        let ws_ui =
            workspaces::WorkspaceUi::new(workspaces.current().map(|w| w.id.clone()), window, cx);
        // A workspace's name is saved as it's typed.
        subscriptions.push(
            cx.subscribe(&ws_ui.name, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.rename_workspace(cx);
                }
            }),
        );
        let sorting = categories::Sorting::load(&backend.store);
        let find = tools::Find::new(window, cx);
        subscriptions.push(cx.subscribe_in(
            &find.input,
            window,
            |this, _, event, w, cx| match event {
                InputEvent::Change => {
                    this.find.current = 0;
                    this.find.reveal.set(true);
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    this.tool_action(tools::ToolAction::FindNext, w, cx);
                }
                _ => {}
            },
        ));
        let templates = templates::TemplatesUi::new(window, cx);
        let tuta_templates = tuta_templates::TutaTemplatesUi::new(window, cx);
        let recipient_rules = recipient_rules::RulesUi::new(window, cx);
        let lock = applock::LockUi::new(&backend.store, window, cx);
        subscriptions.extend(lock.subscribe(window, cx));
        let network = network::NetworkUi::new(&backend.store, window, cx);
        subscriptions.extend(network.subscribe(window, cx));
        let configuration = developer::ConfigUi::new(window, cx);
        subscriptions.extend(configuration.subscribe(window, cx));
        let developer = diagnostics::DevUi::new(window, cx);
        subscriptions.extend(developer.subscribe(window, cx));
        // Developer config changed outside Picacho: said once the window is up.
        cx.defer_in(window, |this: &mut Self, _, cx| {
            this.warn_outside_config(cx)
        });
        let certificates = certificates::CertificatesUi::new(&backend.store, window, cx);
        subscriptions.extend(certificates.subscribe(window, cx));
        #[cfg(target_os = "android")]
        crate::android::set_recents_private(lock.settings.enabled());
        #[cfg(target_os = "ios")]
        crate::ios::set_privacy_cover(lock.settings.enabled());
        if !crate::display::biometric::QUICK {
            // Found off the UI thread (D-Bus, WinRT); asked for once found
            // if the lock screen is in front by then.
            cx.defer_in(window, |this: &mut Self, w, cx| {
                this.refresh_biometry(w, cx)
            });
        }
        // Which security keys keep the database's key, for Settings.
        cx.defer_in(window, |this: &mut Self, _, cx| {
            this.refresh_database_keys(cx)
        });
        // The organization's policy wants the database encrypted.
        cx.defer_in(window, |this: &mut Self, _, cx| {
            this.enforce_database_encryption(cx)
        });
        if lock.locked {
            // Biometrics are asked for once the window is up and in front.
            cx.defer_in(window, |this: &mut Self, w, cx| {
                if w.is_window_active() {
                    this.lock_appeared(w, cx);
                }
            });
        }
        let mut cal = calendar_views::CalViews::new(window, cx);
        cal.load_hidden(&backend.store);
        let tasks = tasks::TasksView::new(window, cx).with_saved_layout(&backend.store);
        // Enter in the second time zone's field shows the zone typed;
        // typing redraws the zones it may be.
        subscriptions.push(
            cx.subscribe_in(
                &cal.zone_input,
                window,
                |this, _, event, w, cx| match event {
                    InputEvent::PressEnter { .. } => this.set_second_zone(None, w, cx),
                    InputEvent::Change => cx.notify(),
                    _ => {}
                },
            ),
        );
        let library = attachments::Library::new(window, cx);
        let local_view = local_folders::LocalView::new(window, cx);
        subscriptions.extend(local_view.subscribe(cx));
        subscriptions.push(cx.subscribe(&local_view.search, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.local_search_changed(cx);
            }
        }));
        subscriptions.push(
            cx.subscribe_in(&local_view.name, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::Local(local_folders::LocalAction::SaveName), w, cx);
                }
            }),
        );
        subscriptions.push(cx.subscribe(&library.search, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.library_search_changed(cx);
            }
        }));
        let contact_panel = contact_panel::ContactPanel::new(&backend.store);
        let crm = relationships::Crm::new(&backend);
        let quick = quick_filter::QuickFilter::new(&backend.store, window, cx);
        subscriptions.push(cx.subscribe(&quick.input, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.quick_typed(cx);
                cx.notify();
            }
        }));
        let item_editors = item_editors::ItemEditors::new(&backend.store);
        let rename_input = input(t!("ui-folder-name"), false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&rename_input, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.commit_rename(w, cx);
                }
            }),
        );
        let parcel_input = input(t!("ui-name"), false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&parcel_input, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.commit_parcel_edit(w, cx);
                }
            }),
        );
        let parcel_search = input(t!("ui-search-packages"), false, window, cx);
        subscriptions.push(cx.subscribe(&parcel_search, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        let receipt_search = input(t!("ui-search-receipts"), false, window, cx);
        subscriptions.push(cx.subscribe(&receipt_search, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        let palette = palette::Palette::new(window, cx);
        subscriptions.push(
            cx.subscribe_in(&palette.input, window, |this, _, event, w, cx| {
                this.palette_input(event, w, cx)
            }),
        );
        let label_input = input(t!("ui-label-name"), false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&label_input, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::SaveLabel, w, cx);
                }
            }),
        );
        let redirect = redirect::RedirectDialog::new(window, cx);
        let ask_inbox = ask_inbox::AskInbox::new(&backend.store, window, cx);
        subscriptions.push(
            cx.subscribe_in(&ask_inbox.input, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::AskInbox(ask_inbox::AskInboxAction::Submit), w, cx);
                }
            }),
        );
        subscriptions.push(
            cx.subscribe_in(&redirect.input, window, |this, _, event, w, cx| {
                this.redirect_input_event(event, w, cx)
            }),
        );
        let patch_series = patch_series::PatchSeriesDialog::new(window, cx);
        subscriptions.push(cx.subscribe_in(
            &patch_series.range,
            window,
            |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let load = patch_series::PatchSeriesAction::LoadRange;
                    this.handle(Action::PatchSeries(load), w, cx);
                }
            },
        ));
        let mailbox_acl = mailbox_sharing::AclDialog::new(window, cx);
        subscriptions.push(
            cx.subscribe_in(&mailbox_acl.input, window, |this, _, event, w, cx| {
                this.mailbox_sharing_input_event(event, w, cx)
            }),
        );
        let unlock_input = input(t!("ui-pinal-password-or-recovery-key"), true, window, cx);
        subscriptions.push(
            cx.subscribe_in(&unlock_input, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::UnlockMail, w, cx);
                }
            }),
        );
        let encrypted = HashSet::new();
        let fwd_key = input(t!("ui-api-key"), true, window, cx);
        let fwd_pass_password = input(t!("ui-proton-pass-extra-password"), true, window, cx);
        let calendar_url = LazyInput::new(|| ("https://caldav.example.com").to_string(), false);
        let calendar_user = LazyInput::new(|| (t!("ui-user-name")).to_string(), false);
        let calendar_client_id = LazyInput::new(|| t!("ui-client-id-optional").to_string(), false);
        let calendar_password = input(t!("ui-password-or-app-password"), true, window, cx);
        subscriptions.push(
            cx.subscribe_in(&calendar_password, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::ConnectCalendar, w, cx);
                }
            }),
        );
        let calendar_feed_url = input("webcal://example.com/holidays.ics", false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&calendar_feed_url, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::SubscribeCalendarFeed, w, cx);
                }
            }),
        );
        let event_title = LazyInput::new(|| (t!("ui-title")).to_string(), false);
        let event_start = LazyInput::new(|| ("2026-11-24 10:00").to_string(), false);
        let event_end = LazyInput::new(|| ("2026-11-24 11:00").to_string(), false);
        let event_location = LazyInput::new(|| (t!("ui-where-optional")).to_string(), false);
        let event_notes = notes_field::notes_area(t!("ui-notes-optional"), window, cx);
        let event_zone = input(t!("ui-europe-berlin"), false, window, cx);
        subscriptions.push(cx.subscribe(&event_zone, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        let event_guests =
            multi_input::MultiInput::new(t!("multi-input-guest-placeholder"), window, cx);
        let key_check_input = LazyInput::new(|| (t!("ui-their-fingerprint")).to_string(), false);
        let key_lookup = LazyInput::new(|| ("name@example.com").to_string(), false);
        let autocrypt_reset = LazyInput::new(|| ("name@example.com").to_string(), false);
        let hw_pin = LazyInput::new(|| (t!("security-keys-pin-placeholder")).to_string(), true);
        // Left empty, the token is found by itself (`token::find`).
        let hw_module = LazyInput::new(
            || (t!("security-keys-module-placeholder")).to_string(),
            false,
        );
        let key_passphrase = LazyInput::new(
            || (t!("ui-passphrase-only-for-a-protected-secret")).to_string(),
            true,
        );
        let contact_name = LazyInput::new(|| (t!("ui-name")).to_string(), false);
        let contact_emails = multi_input::MultiInput::new("name@example.com", window, cx);
        let contact_phones =
            multi_input::MultiInput::new(t!("multi-input-phone-placeholder"), window, cx);
        let contact_org = LazyInput::new(|| (t!("ui-organization-optional")).to_string(), false);
        let contact_note = LazyInput::new(|| (t!("ui-note-optional")).to_string(), false);
        let notes_view = notes::NotesView::new(window, cx);
        subscriptions.push(cx.subscribe_in(
            &notes_view.editor,
            window,
            |this, _, event: &rich_editor::RichEvent, w, cx| this.note_editor_event(event, w, cx),
        ));
        subscriptions.push(cx.subscribe_in(
            &notes_view.link_input,
            window,
            |this, _, event, w, cx| this.link_input_event(event, w, cx),
        ));
        let everywhere_view = everywhere::EverywhereView::new(window, cx);
        subscriptions.push(cx.subscribe_in(
            &everywhere_view.input,
            window,
            |this, _, event, w, cx| this.everywhere_input(event, w, cx),
        ));
        subscriptions.push(cx.subscribe(&notes_view.search, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        subscriptions.push(cx.subscribe_in(
            &notes_view.notebook_name,
            window,
            |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::Notes(notes::NoteAction::SaveNotebook), w, cx);
                }
            },
        ));
        let contact_filter = input(t!("ui-find-a-contact"), false, window, cx);
        subscriptions.push(cx.subscribe(&contact_filter, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        }));
        let contacts_url = LazyInput::new(|| ("https://carddav.example.com").to_string(), false);
        let contacts_user = LazyInput::new(|| (t!("ui-user-name")).to_string(), false);
        let contacts_client_id = LazyInput::new(|| t!("ui-client-id-optional").to_string(), false);
        let contacts_password = input(t!("ui-password-or-app-password"), true, window, cx);
        subscriptions.push(
            cx.subscribe_in(&contacts_password, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::ConnectContacts, w, cx);
                }
            }),
        );
        let fwd_server = LazyInput::new(
            || (t!("ui-server-optional-for-self-hosted")).to_string(),
            false,
        );
        let fwd_note = input(t!("ui-description-optional"), false, window, cx);
        let fwd_prefix = input(t!("ui-random-prefix"), false, window, cx);
        subscriptions.push(cx.subscribe_in(
            &fwd_prefix,
            window,
            |this, _, event, w, cx| match event {
                InputEvent::PressEnter { .. } => {
                    if let Some(id) = this.fwd_creating.clone() {
                        this.handle(Action::CreateAlias(id), w, cx);
                    }
                }
                InputEvent::Change => cx.notify(),
                _ => {}
            },
        ));
        let fwd_description = input(t!("ui-description"), false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&fwd_description, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    this.handle(Action::SaveAliasEdit, w, cx);
                }
            }),
        );
        let fwd_contact_search = input(t!("ui-find-a-contact"), false, window, cx);
        subscriptions.push(cx.subscribe(&fwd_contact_search, |this, input, event, cx| {
            if matches!(event, InputEvent::Change) {
                let query = input.read(cx).value().to_string();
                this.filter_contacts(&query);
                this.fwd_contact_page = 0;
                cx.notify();
            }
        }));
        let fwd_contact_new = input(t!("ui-write-to-a-new-address"), false, window, cx);
        subscriptions.push(
            cx.subscribe_in(&fwd_contact_new, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. })
                    && let Some((id, alias)) =
                        this.fwd_reverse.as_ref().and_then(|k| k.split_once(':'))
                {
                    let action = Action::AddContact(id.to_owned(), alias.to_owned());
                    this.handle(action, w, cx);
                }
            }),
        );
        let fwd_search = input(t!("ui-find-an-alias"), false, window, cx);
        subscriptions.push(cx.subscribe(&fwd_search, |this, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                this.fwd_pages.clear();
                cx.notify();
            }
        }));
        for field in [&fwd_key, &fwd_pass_password] {
            subscriptions.push(cx.subscribe_in(field, window, |this, _, event, w, cx| {
                if matches!(event, InputEvent::PressEnter { .. }) {
                    let action = match &this.modal {
                        Some(Modal::PassSignIn(id)) => Action::SubmitPassSignIn(id.clone()),
                        _ => Action::ConnectForwarding,
                    };
                    this.handle(action, w, cx);
                }
            }));
        }
        subscriptions.push(cx.subscribe_in(&fwd_note, window, |this, _, event, w, cx| {
            if matches!(event, InputEvent::PressEnter { .. })
                && let Some(id) = this.fwd_creating.clone()
            {
                this.handle(Action::CreateAlias(id), w, cx);
            }
        }));
        subscriptions.push(cx.observe_window_appearance(window, |this, w, cx| {
            if this.appearance == Appearance::System {
                this.dark = system_dark(w);
                this.apply_theme(w, cx);
                cx.notify();
            }
        }));
        // On iOS Picacho is in front while any of its scenes is (an iPad
        // shows several windows): that comes from the host instead.
        #[cfg(not(target_os = "ios"))]
        subscriptions.push(cx.observe_window_activation(window, |this, w, cx| {
            this.activation_changed(w.is_window_active(), w, cx);
        }));
        // Brought forward while locked (another window's cover was tapped):
        // asks for Face ID or the passcode here.
        #[cfg(target_os = "ios")]
        subscriptions.push(cx.observe_window_activation(window, |this, w, cx| {
            if w.is_window_active() && this.lock.locked {
                this.lock_appeared(w, cx);
            }
        }));
        subscriptions.push(cx.on_app_quit(|this, cx| {
            this.discard_pending_drafts();
            this.redirect_pending_on_quit();
            this.patch_series_pending_on_quit();
            this.persist_draft(cx);
            this.save_unsaved_account(cx);
            // Preferences changed just before quitting are still written.
            this.backend.store.flush();
            // Gives back, once, the space compressed sources freed in a
            // database from before that was done as it goes. It holds the
            // cache while it runs (some seconds), so it waits for quitting,
            // when nothing is waiting on it. A failure is tried again in a
            // week; nothing is lost.
            let _ = this.backend.store.compact_on_quit();
            std::future::ready(())
        }));
        #[cfg(feature = "sample-data")]
        let demo = rows(demo_mail());
        #[cfg(not(feature = "sample-data"))]
        let demo = Vec::new();
        // A saved place is opened once the app is up; the first mailbox's
        // mail isn't read for it meanwhile.
        let restoring = backend.store.preference("last_place").is_some();
        let messages = if restoring {
            vec![]
        } else if let Some(id) = &account {
            backend
                .store
                .summaries(id, Folder::Inbox)
                .unwrap_or_default()
        } else {
            vec![]
        };
        let onboarding = accounts.is_empty();
        let folders = accounts
            .iter()
            .map(|a| (a.id.clone(), backend.store.folders(&a.id)))
            .collect();
        let folder_order = accounts
            .iter()
            .filter_map(|a| {
                let order = backend
                    .store
                    .preference(&format!("folder_order:{}", a.id))?;
                Some((a.id.clone(), serde_json::from_str(&order).ok()?))
            })
            .collect();
        let collapsed = backend
            .store
            .preference("collapsed_accounts")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let sidebar_collapsed = backend.store.preference("sidebar").as_deref() == Some("collapsed");
        let list_sort = list_sort::ListSort::parse(backend.store.preference("sort").as_deref());
        let sidebar_width = backend
            .store
            .preference("sidebar_width")
            .and_then(|w| w.parse::<f32>().ok())
            .map_or(SIDEBAR_WIDTH, |w| w.clamp(SIDEBAR_MIN, SIDEBAR_MAX));
        let reader_width = backend
            .store
            .preference("reader_width")
            .and_then(|w| w.parse::<f32>().ok())
            .map(|w| w.max(panes::READER_MIN));
        let reader_collapsed = backend.store.preference("reader").as_deref() == Some("collapsed");
        let reading_hides_inbox = newsletters::hides_inbox(&backend.store);
        let reading_defaults = backend
            .store
            .preference("reading_defaults")
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let remote_senders = crate::manage::reading::RemoteSenders::from_json(
            &backend
                .store
                .preference(crate::manage::reading::REMOTE_SENDERS_PREFERENCE)
                .unwrap_or_default(),
        );
        let remote_sender_input =
            LazyInput::new(|| (t!("ui-address-or-domain")).to_string(), false);
        let tracker_list = crate::manage::spy_pixels::TrackerList::from_json(
            &backend
                .store
                .preference(crate::manage::spy_pixels::BLOCKED_PREFERENCE)
                .unwrap_or_default(),
        );
        let tracker_input = LazyInput::new(|| (t!("reading-choices-site")).to_string(), false);
        let client_cert_password =
            LazyInput::new(|| (t!("ui-certificate-password-if-any")).to_string(), true);
        let compose_options: ComposeOptions = backend
            .store
            .preference(crate::manage::composing::PREFERENCE)
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        let cloud = cloud_settings::CloudUi::new(&compose_options.cloud, window, cx);
        let migration = migration::MigrationUi::new(&backend.store, window, cx);
        let signature_input = reworded_area(cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(t!("ui-your-name-title-phone"))
                .default_value(compose_options.signature.clone())
        }));
        subscriptions.push(cx.subscribe(&signature_input, |this, input, e, cx| {
            if matches!(e, InputEvent::Change) {
                let signature = input.read(cx).value().to_string();
                this.signature_revision += 1;
                let revision = this.signature_revision;
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(500))
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        if this.signature_revision == revision {
                            this.save_signature(signature, cx);
                        }
                    });
                })
                .detach();
            }
        }));
        let internal_domains_input = input(
            t!("settings-organization-domains-placeholder"),
            false,
            window,
            cx,
        );
        {
            let saved = compose_options.internal_domains.join(", ");
            internal_domains_input.update(cx, |s, cx| s.set_text(saved, window, cx));
        }
        subscriptions.push(cx.subscribe_in(
            &internal_domains_input,
            window,
            |this, input, e, window, cx| match e {
                // Saved once typing pauses, not on every key.
                InputEvent::Change => {
                    let typed = input.read(cx).value().to_string();
                    this.internal_domains_revision += 1;
                    let revision = this.internal_domains_revision;
                    cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(500))
                            .await;
                        let _ = this.update(cx, |this, cx| {
                            if this.internal_domains_revision == revision {
                                this.save_internal_domains(&typed, cx);
                            }
                        });
                    })
                    .detach();
                }
                // Left, the field shows the domains as they were kept.
                InputEvent::PressEnter { .. } | InputEvent::Blur => {
                    let typed = input.read(cx).value().to_string();
                    this.internal_domains_revision += 1;
                    this.save_internal_domains(&typed, cx);
                    let kept = this.compose_options.internal_domains.join(", ");
                    if kept != typed {
                        input.update(cx, |s, cx| s.set_text(kept, window, cx));
                    }
                }
                _ => {}
            },
        ));
        let nickname_input = input(t!("ui-nickname"), false, window, cx);
        subscriptions.push(cx.subscribe(&nickname_input, |this, input, e, cx| match e {
            InputEvent::Change => {
                if let Some(id) = this.nickname_for.clone() {
                    let nickname = input.read(cx).value().to_string();
                    this.set_nickname(&id, &nickname, cx);
                }
            }
            InputEvent::PressEnter { .. } | InputEvent::Blur => this.save_unsaved_account(cx),
            _ => {}
        }));
        let za_password_input = LazyInput::new(|| ("abcd2345-efgh6789-…").to_string(), true);
        let login_input = input(t!("ui-same-as-the-email-address"), false, window, cx);
        subscriptions.push(Self::sign_in_text_field(
            &login_input,
            SignInField::Login,
            cx,
        ));
        let act_as_input = input(t!("ui-your-own-mailbox"), false, window, cx);
        subscriptions.push(Self::sign_in_text_field(
            &act_as_input,
            SignInField::ActAs,
            cx,
        ));
        let reply_to_input = input(
            t!("ui-replies-come-to-the-sending-address"),
            false,
            window,
            cx,
        );
        subscriptions.push(Self::account_text_field(
            &reply_to_input,
            |a| &mut a.reply_to,
            cx,
        ));
        // The account's own address's automatic Cc and Bcc.
        let auto_cc_input = input(t!("ui-addresses-copied-on-each-message"), false, window, cx);
        subscriptions.push(Self::account_text_field(
            &auto_cc_input,
            |a| &mut a.auto_cc,
            cx,
        ));
        let auto_bcc_input = input(t!("ui-addresses-copied-on-each-message"), false, window, cx);
        subscriptions.push(Self::account_text_field(
            &auto_bcc_input,
            |a| &mut a.auto_bcc,
            cx,
        ));
        let identity_inputs = [
            input("name@example.com", false, window, cx),
            input(t!("ui-your-name-as-recipients-see-it"), false, window, cx),
            input(t!("ui-replies-come-to-this-address"), false, window, cx),
            input("smtp.example.com", false, window, cx),
            input("587", false, window, cx),
            input(t!("ui-same-as-the-address"), false, window, cx),
            input(t!("ui-password-or-app-password"), true, window, cx),
            input(t!("ui-addresses-copied-on-each-message"), false, window, cx),
            input(t!("ui-addresses-copied-on-each-message"), false, window, cx),
        ];
        let html_view = cx.new(HtmlView::new);
        // The person's text zoom for emails, as last set.
        if let Some(zoom) = backend
            .store
            .preference(TEXT_ZOOM)
            .and_then(|z| z.parse::<f32>().ok())
        {
            html_view.update(cx, |v, cx| v.set_text_zoom(zoom, cx));
        }
        subscriptions.push(
            cx.subscribe(&html_view, |this, _, menu: &HtmlContextMenu, cx| {
                this.html_menu(menu, cx)
            }),
        );
        subscriptions.push(
            cx.subscribe(&html_view, |this, _, link: &HtmlLink, cx| match link {
                HtmlLink::Hovered(url) => {
                    if this.links.hovered != *url {
                        this.links.hovered = url.clone();
                        cx.notify();
                    }
                }
                HtmlLink::Opened(url) => this.open_email_link(url.clone(), cx),
            }),
        );
        // A `#` link's target, or what Tab focused, in the reader.
        subscriptions.push(
            cx.subscribe(&html_view, |this, _, reveal: &HtmlReveal, cx| {
                super::super::html::scroll_to_reveal(&this.reader_scroll, reveal);
                cx.notify();
            }),
        );
        // Android's Back, from its back callback (see `platform_back`).
        #[cfg(target_os = "android")]
        {
            let mut backs = crate::android::back_events();
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt;
                while let Some(back) = backs.next().await {
                    if this
                        .update_in(cx, |this, w, cx| this.platform_back(back, w, cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        // The system bars and keyboard moved: lay out again (see
        // `android::system_insets`).
        #[cfg(target_os = "android")]
        {
            let mut changes = crate::android::insets_events();
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while changes.next().await.is_some() {
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        // A hardware keyboard was connected or went away: Settings and
        // the command palette follow (see `hardware_keyboard`).
        #[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
        {
            let mut changes = crate::display::hardware_keyboard::changes();
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while changes.next().await.is_some() {
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        // The system's dark mode changed (see `android::system_dark`).
        #[cfg(target_os = "android")]
        {
            let mut changes = crate::android::dark_events();
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt;
                while changes.next().await.is_some() {
                    let updated = this.update_in(cx, |this, w, cx| {
                        if this.appearance == Appearance::System {
                            this.dark = system_dark(w);
                            this.apply_theme(w, cx);
                            cx.notify();
                        }
                    });
                    if updated.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        // A notification tapped while the window is up opens its mail.
        {
            let mut clicks = crate::display::notify::clicks();
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt;
                // Buttons pressed before the window was up (Android's,
                // kept until something could act on them) first.
                let _ = this.update_in(cx, |this, w, cx| {
                    for (target, action) in crate::display::notify::take_quick() {
                        this.quick_action(target, &action, w, cx);
                    }
                });
                while clicks.next().await.is_some() {
                    let opened = this.update_in(cx, |this, w, cx| {
                        if let Some(target) = crate::display::notify::take_clicked() {
                            w.activate_window();
                            this.open_notified(target, w, cx);
                        }
                        for (target, action) in crate::display::notify::take_quick() {
                            this.quick_action(target, &action, w, cx);
                        }
                    });
                    if opened.is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        // Mail a push told of, fetched: listed now.
        {
            let mut arrivals = crate::display::notify::arrivals();
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while let Some(account) = arrivals.next().await {
                    if this
                        .update(cx, |this, cx| this.on_arrival(&account, cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        // iOS: Picacho came to the front (one of its scenes did) or left it
        // (the last of them did).
        #[cfg(target_os = "ios")]
        {
            let mut activity = crate::ios::scenes::app_activity();
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt;
                while let Some(active) = activity.next().await {
                    if this
                        .update_in(cx, |this, w, cx| this.activation_changed(active, w, cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        // Scenes an iPad restored (Picacho had ended), each asking for the
        // window it showed: those waiting from before this window opened,
        // then any later.
        #[cfg(target_os = "ios")]
        {
            let mut wakes = crate::display::scenes::wakes();
            cx.spawn_in(window, async move |this, cx| {
                use futures::StreamExt;
                loop {
                    let requests = crate::display::scenes::take_requests();
                    if !requests.is_empty()
                        && this
                            .update_in(cx, |this, w, cx| this.open_restored_scenes(requests, w, cx))
                            .is_err()
                    {
                        break;
                    }
                    if wakes.next().await.is_none() {
                        break;
                    }
                }
            })
            .detach();
        }
        // What later launches (or the system) ask Picacho to open: drawn
        // again, the window takes it.
        {
            let mut wakes = crate::display::launch::wakes();
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while wakes.next().await.is_some() {
                    if this.update(cx, |_, cx| cx.notify()).is_err() {
                        break;
                    }
                }
            })
            .detach();
        }
        let (pushed, mut pushes) = futures::channel::mpsc::unbounded::<(String, Mailbox)>();
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while let Some((id, mailbox)) = pushes.next().await {
                if this
                    .update(cx, |this, cx| this.on_push(id, mailbox, cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        let (directories_changed, mut changes) = futures::channel::mpsc::unbounded::<()>();
        cx.spawn(async move |this, cx| {
            use futures::StreamExt;
            while changes.next().await.is_some() {
                if this
                    .update(cx, |this, cx| this.on_directory_change(cx))
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        let mut listed: Listed = messages.into();
        listed.set_loader(Some(listed::Loader::of(&backend)));
        let team_state = team::Team::new(&backend, window, cx);
        subscriptions.push(cx.subscribe_in(
            &team_state.member_input,
            window,
            |this, _, e, w, cx| {
                if matches!(e, InputEvent::PressEnter { .. } | InputEvent::Blur) {
                    this.save_team_member(w, cx);
                }
            },
        ));
        let mut this = Self {
            backend,
            accounts,
            account,
            messages: listed,
            passes: Default::default(),
            list_people: None,
            row_capacity: HELD_ROWS,
            held_after_letting_go: 0,
            wanted_held: Vec::new(),
            reading_held: false,
            rows_read: false,
            demo,
            visible: vec![],
            selected: None,
            folder: Folder::Inbox,
            remote: String::new(),
            folders,
            folder_order,
            unread: HashMap::new(),
            collapsed,
            tree,
            tree_ui: tree::TreeUi::default(),
            rename_input,
            sidebar_collapsed,
            sidebar_anim: 0,
            sidebar_from: 0.,
            sidebar_since: None,
            sidebar_shown: Cell::new(0.),
            sidebar_width,
            compact: Cell::new(false),
            window_width: Cell::new(0.),
            window_height: Cell::new(0.),
            resizing: None,
            reader_width,
            reader_collapsed,
            reader_anim: 0,
            reader_from: 0.,
            reader_since: None,
            reader_shown: Cell::new(0.),
            avatars: HashMap::new(),
            brand_marks,
            brand_checked: HashSet::new(),
            brand_auto,
            senders,
            menu: None,
            filter_anchor: Rc::new(Cell::new(Bounds::default())),
            selecting: false,
            select_mode: false,
            selection: HashSet::new(),
            select_anchor: None,
            select_anim: 0,
            search_open: false,
            search_anim: 0,
            quick,
            list_sort,
            download: Download::default(),
            catalogs: HashMap::new(),
            cataloging: HashSet::new(),
            layout: None,
            wanted_rows: Vec::new(),
            filling: false,
            unfillable: HashSet::new(),
            search,
            focus: cx.focus_handle(),
            motion,
            contrast,
            menu_focus: cx.focus_handle(),
            menu_focus_pending: false,
            pending_link: None,
            #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
            widget_window: None,
            modal: None,
            dark,
            appearance,
            accent,
            themes,
            custom_theme,
            theme_editor: None,
            emoji: Default::default(),
            page: Page::General,
            active: true,
            last_check: HashMap::new(),
            account_issues: HashMap::new(),
            dismissed_issues: HashMap::new(),
            sync_requests: HashSet::new(),
            sync_again: HashMap::new(),
            downloading: HashSet::new(),
            retrying: HashSet::new(),
            manual_refresh: HashSet::new(),
            cli_syncs: Vec::new(),
            refresh_failures: None,
            known: HashMap::new(),
            busy: 0,
            syncing: false,
            cache_loading: false,
            status: String::new(),
            undo: None,
            moves_in_flight: HashMap::new(),
            discarding: HashSet::new(),
            undo_after_moves: Vec::new(),
            error: false,
            form,
            service: Service::Other,
            provider: Provider::Gmail,
            oauth: false,
            setup_token: false,
            reconnect_token: false,
            connecting: false,
            sign_in_retry: false,
            sign_in_step: SignInStep::Browser,
            sign_in_code: None,
            sign_in_device: None,
            setup_signing_key: None,
            proton_direct: crate::sync::proton::available(),
            proton_stage: None,
            key_method: None,
            key_prompt: KeyPrompt::Idle,
            tuta_approving: false,
            cancel: Arc::new(AtomicBool::new(false)),
            onboarding,
            step: Step::Welcome,
            discovering: false,
            manual: false,
            smtp_tls: None,
            incoming_starttls: false,
            setup_kerberos: false,
            setup_basic: false,
            setup_basic_offered: false,
            setup_api: false,
            setup_sso: false,
            sso_scope: String::new(),
            setup_issuer_for: None,
            setup_generation: 0,
            notice_generation: 0,
            drafts: vec![],
            composers: vec![],
            compose_options,
            outbox: vec![],
            outbox_generation: 0,
            outbox_items: vec![],
            inline_replies: HashMap::new(),
            composer_subscriptions: HashMap::new(),
            signature_input,
            signature_revision: 0,
            internal_domains_input,
            internal_domains_revision: 0,
            nickname_input,
            login_input,
            act_as_input,
            za_password_input,
            reply_to_input,
            auto_cc_input,
            auto_bcc_input,
            identity_edit: None,
            shared_mailboxes: None,
            identity_inputs,
            login_pending: None,
            login_revision: 0,
            account_unsaved: None,
            account_save_revision: 0,
            quotas: HashMap::new(),
            jmap_access: HashMap::new(),
            nickname_for: None,
            presets_for: None,
            settings_place: SettingsPlace::Dialog,
            settings_window: None,
            main_window: Some(window.window_handle()),
            pending_place: None,
            opening_as_new: HashSet::new(),
            sending: false,
            spin_scheduled: false,
            menu_anim: 0,
            counts_running: false,
            counts_again: false,
            reload_running: false,
            reload_again: false,
            recheck_again: false,
            contacts_cache: Default::default(),
            listed: None,
            loaded_unread: 0,
            options_cache: Default::default(),
            list_revision: 0,
            thread_cache: Default::default(),
            tree_cache: Default::default(),
            conversation_size_cache: Default::default(),
            print_note: None,
            selection_cache: Default::default(),
            quotes_open: false,
            thread_open: false,
            patch_open: false,
            thread_tree,
            quote_cache: Default::default(),
            prepared_html: Default::default(),
            thumbnail_html: Default::default(),
            plain_cache: Default::default(),
            patch_cache: Default::default(),
            _subscriptions: subscriptions,
            load_generation: 0,
            read_generation: 0,
            anim: 0,
            reading: None,
            open_anim: 0,
            details_anim: 0,
            open_at: None,
            details_at: None,
            reveal: None,
            reveal_waited: 0,
            preview_bounds: Rc::new(Cell::new(Bounds::default())),
            switch_id: None,
            switch_anim: 0,
            switch_at: None,
            details_open: false,
            sender_checking: None,
            source_view: SourceView::Original,
            subs_open: false,
            subs: Vec::new(),
            subs_loading: false,
            subs_generation: 0,
            subs_scroll: UniformListScrollHandle::new(),
            subs_tab: subscriptions::SubsTab::Subscribed,
            subs_sender: None,
            subs_stream: false,
            reading_hides_inbox,
            subs_sender_loading: false,
            subs_busy: HashSet::new(),
            deleting_folders: HashSet::new(),
            draft_syncs: HashSet::new(),
            scheduled_sending: HashSet::new(),
            scheduled_retry: HashMap::new(),
            merge_queue: None,
            merge_composer: None,
            pushed,
            directories_changed,
            draft_synced: HashMap::new(),
            label_input,
            redirect,
            abuse_report: Default::default(),
            patch_series,
            ask_inbox,
            mailbox_acl,
            palette,
            folder_edit: None,
            folder_saving: None,
            subs_return: Cell::new(None),
            unsubscribing: HashSet::new(),
            unsubscribed: Default::default(),
            details: None,
            original_scroll: UniformListScrollHandle::new(),
            list_scroll: UniformListScrollHandle::new(),
            table_scroll: ScrollHandle::new(),
            reader_scroll: ScrollHandle::new(),
            scroll_boxes: Default::default(),
            reader_to_end: Default::default(),
            reading_defaults,
            remote_senders,
            remote_sender_input,
            tracker_list,
            tracker_input,
            tracker_policy: Default::default(),
            client_cert_password,
            html_view,
            settings_scroll: ScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            rail_scroll: ScrollHandle::new(),
            onboarding_scroll: ScrollHandle::new(),
            modal_scroll: ScrollHandle::new(),
            unlock_input,
            encrypted,
            locked: HashSet::new(),
            unlocking: HashSet::new(),
            unlock_errors: HashMap::new(),
            forwarding,
            all_mail,
            alias_routes,
            reverse_contacts,
            contacts_fetched: HashSet::new(),
            contact_photos: Default::default(),
            contact_cards: Default::default(),
            reader_asked_unloaded: Default::default(),
            clean_links,
            proxy_blocks_local,
            links: link_safety,
            sender_checks,
            background,
            tray_icon,
            app_badge,
            start_in_background,
            #[cfg(any(
                target_os = "ios",
                target_os = "linux",
                target_os = "freebsd",
                target_os = "windows",
                target_os = "macos"
            ))]
            instant_notifications,
            retired: false,
            closing: None,
            translating,
            summarizing,
            semantic,
            writing,
            digests: digest::Digests::default(),
            read_aloud,
            local_ai,
            hide_codes,
            otp: None,
            otp_found: Default::default(),
            codes_shown: HashSet::new(),
            model_busy: false,
            model_error: None,
            model_progress: Arc::default(),
            model_confirm: None,
            understand_dates,
            when: None,
            when_busy: false,
            when_hints: Default::default(),
            when_error: None,
            when_progress: Arc::default(),
            find_parcels,
            attachment_ocr,
            parcel_model: None,
            parcel_busy: false,
            parcel_error: None,
            parcel_progress: Arc::default(),
            parcels_found: Default::default(),
            suggest_replies,
            reply_model: None,
            replies_busy: false,
            replies_error: None,
            replies_progress: Arc::default(),
            reply_history,
            reply_history_rev: 0,
            replies_found: Default::default(),
            summary_open: false,
            summary: Vec::new(),
            summary_loading: false,
            summary_generation: 0,
            summary_expanded: HashSet::new(),
            summary_lists: Default::default(),
            summary_rows: Default::default(),
            summary_packages: false,
            summary_show_hidden: false,
            parcel_editing: None,
            parcel_input,
            parcel_search,
            summary_search: false,
            parcel_texts: HashMap::new(),
            search_cache: Default::default(),
            parcel_texts_loading: false,
            parcel_texts_generation: 0,
            mail_kinds: None,
            mail_kinds_read: None,
            mail_kinds_loading: false,
            summary_downloads: None,
            summary_tried: HashSet::new(),
            summary_cancel: Arc::default(),
            summary_read: None,
            summary_again: false,
            summary_fetching: false,
            summary_scanned: 0,
            receipts: Vec::new(),
            receipts_scanned: 0,
            summary_receipts: false,
            summary_digest: false,
            summary_overview: overview::Overview::default(),
            receipts_show_hidden: false,
            receipt_search,
            receipts_search: false,
            trips: Vec::new(),
            trips_scanned: 0,
            summary_trips: false,
            trips_show_hidden: false,
            trips_past_shown: 0,
            trips_calendar: false,
            trips_in_calendar: HashSet::new(),
            summary_error: None,
            scope: fwd::Scope::default(),
            fwd_service: ForwardingService::default(),
            fwd_proton: None,
            fwd_pass_password,
            fwd_pass_login: None,
            fwd_pending_extra: Default::default(),
            fwd_pass_again: None,
            fwd_pass_expired: HashSet::new(),
            fwd_key,
            fwd_server,
            fwd_note,
            fwd_search,
            fwd_busy: HashSet::new(),
            fwd_error: None,
            contacts_url,
            contacts_user,
            contacts_client_id,
            contacts_kerberos: false,
            contacts_password,
            ldap_password: Default::default(),
            contacts_busy: false,
            address_books: None,
            contacts_quota: None,
            contact_duplicates: None,
            calendar_quota: None,
            account_extras: HashMap::new(),
            proton_ui: Default::default(),
            security_ui: Default::default(),
            drive_ui: Default::default(),
            pass_ui: Default::default(),
            tuta_calendars: Default::default(),
            dav_calendars: Default::default(),
            dav_invitations_asked: None,
            tuta_ui: Default::default(),
            tuta_security: Default::default(),
            tuta_templates,
            junk_filter_input: LazyInput::new(
                || (t!("server-extras-filter-name")).to_string(),
                false,
            ),
            relay_domains_input: LazyInput::new(|| ("example.org").to_string(), false),
            storage_limit_input: LazyInput::new(|| ("2048").to_string(), false),
            message_notes: HashMap::new(),
            reactions: Default::default(),
            note_editing: None,
            message_note_input: textarea(t!("server-extras-note"), window, cx),
            eo_reply: notes_field::notes_area(t!("proton-extras-eo-reply"), window, cx),
            team: team_state,
            note_keys: Default::default(),
            sharing: None,
            share_search: LazyInput::new(|| (t!("sharing-name-or-address")).to_string(), false),
            working_days: None,
            working_from: LazyInput::new(|| ("9:00").to_string(), false),
            working_until: LazyInput::new(|| ("17:00").to_string(), false),
            contacts_error: None,
            contact_editing: None,
            contact_name,
            contact_emails,
            contact_phones,
            contact_org,
            contact_note,
            contact_addresses: multi_input::MultiInput::new(
                t!("multi-input-address-placeholder"),
                window,
                cx,
            ),
            contact_birthday: LazyInput::new(|| (t!("ui-1990-01-31-or-01-31")).to_string(), false),
            contact_title: LazyInput::new(|| (t!("ui-job-title-optional")).to_string(), false),
            contact_nicknames: multi_input::MultiInput::new(
                t!("multi-input-nickname-placeholder"),
                window,
                cx,
            ),
            contact_links: multi_input::MultiInput::new(
                t!("multi-input-link-placeholder"),
                window,
                cx,
            ),
            contact_anniversary: LazyInput::new(
                || (t!("ui-2010-06-12-or-06-12")).to_string(),
                false,
            ),
            contact_members: multi_input::MultiInput::new(
                t!("multi-input-member-placeholder"),
                window,
                cx,
            ),
            contact_pronouns: multi_input::MultiInput::new(
                t!("multi-input-pronouns-placeholder"),
                window,
                cx,
            ),
            contact_gender: LazyInput::new(
                || (t!("contacts-gender-placeholder")).to_string(),
                false,
            ),
            contact_language: LazyInput::new(
                || (t!("contacts-language-placeholder")).to_string(),
                false,
            ),
            contact_social: multi_input::MultiInput::new(
                t!("multi-input-profile-placeholder"),
                window,
                cx,
            ),
            contact_birth_place: LazyInput::new(|| (t!("contacts-optional")).to_string(), false),
            contact_death_place: LazyInput::new(|| (t!("contacts-optional")).to_string(), false),
            contact_death_date: LazyInput::new(
                || (t!("ui-2010-06-12-or-06-12")).to_string(),
                false,
            ),
            contact_uris: multi_input::MultiInput::new(
                t!("multi-input-contact-form-placeholder"),
                window,
                cx,
            ),
            contact_extras: contact_fields::ContactExtras::new(window, cx),
            contact_filter,
            key_passphrase,
            key_error: None,
            key_lookup,
            autocrypt_reset,
            hw_pin,
            hw_module,
            hw: Default::default(),
            key_busy: false,
            key_checking: None,
            key_check_input,
            key_expiry: encryption::KeyExpiry::default(),
            key_version: crate::manage::openpgp::KeyVersion::default(),
            invitations: HashMap::new(),
            delivery_reports: HashMap::new(),
            tls_reports: HashMap::new(),
            dmarc_reports: HashMap::new(),
            feedback_reports: HashMap::new(),
            invitation_busy: None,
            proposing: None,
            calendar_url,
            calendar_user,
            calendar_client_id,
            calendar_password,
            calendar_feed_url,
            feed_interval: crate::sync::feed::DEFAULT_MINUTES,
            calendar_busy: false,
            calendar_error: None,
            event_editing: None,
            event_occurrence: None,
            event_all_repeats: false,
            event_proton_meet: false,
            event_meet_offered: false,
            event_repeat: calendar::Repeat::Never,
            event_title,
            event_start,
            event_end,
            event_location,
            event_notes,
            event_guests,
            event_extras: event_fields::EventExtras::new(window, cx),
            collection_name: LazyInput::new(|| (t!("ui-name")).to_string(), false),
            task_editing: None,
            tasks,
            notes: notes_view,
            everywhere: everywhere_view,
            task_title: LazyInput::new(|| (t!("ui-task")).to_string(), false),
            task_due: LazyInput::new(|| (t!("ui-2026-11-24-17-00-a")).to_string(), false),
            task_notes: notes_field::notes_area(t!("ui-notes"), window, cx),
            event_alarm: None,
            event_busy: true,
            event_travel: None,
            event_server: Default::default(),
            task_server: Default::default(),
            contact_server: Default::default(),
            note_server: Default::default(),
            free_busy: None,
            meetings: Default::default(),
            public_links: Default::default(),
            held: None,
            server_identities: None,
            server_identity_editor: None,
            threads_completed: Default::default(),
            thread_extras: Default::default(),
            thread_states: Default::default(),
            delivery_states: Default::default(),
            attached_previews: Default::default(),
            deliveries: Default::default(),
            trackable: Default::default(),
            event_zone,
            event_zone_chosen: None,
            fwd_confirm: None,
            fwd_creating: None,
            fwd_prefix,
            fwd_options: HashMap::new(),
            fwd_domain: None,
            fwd_format: None,
            fwd_mailbox: None,
            fwd_editing: None,
            fwd_description,
            pending_new_alias: None,
            pending_assist_settings: false,
            fwd_refreshed: HashMap::new(),
            fwd_reverse: None,
            fwd_contacts: HashMap::new(),
            fwd_contact_search,
            fwd_contact_new,
            fwd_reverse_scroll: ScrollHandle::new(),
            fwd_pages: HashMap::new(),
            fwd_contact_page: 0,
            fwd_open: HashSet::new(),
            fwd_adding: false,
            picker: None,
            picker_subscription: None,
            print_options,
            print_preview: None,
            print_preview_subscription: None,
            attachment_preview: None,
            attachment_preview_subscription: None,
            attachment_preview_item: None,
            snoozed: HashMap::new(),
            snooze_shared: None,
            follow_ups: HashMap::new(),
            follow_up_replies: HashMap::new(),
            follow_ups_checking: false,
            waiting_open: false,
            waking: HashSet::new(),
            server_search: None,
            server_order: None,
            server_order_check: false,
            server_order_wake: false,
            server_order_pending: false,
            server_order_unsupported: HashSet::new(),
            live_list: None,
            live_lists: 0,
            live_unsupported: HashSet::new(),
            filters: HashMap::new(),
            filter_inputs,
            org,
            org_ui,
            junk,
            labels,
            label_ui,
            settings_find,
            retention,
            storage_ui: storage::StorageUi::default(),
            offline,
            remote_folder_ui: remote_folders::RemoteFolderUi::default(),
            control,
            control_ui,
            toolbars,
            lens: inbox_control::Lens::Inbox,
            screened_waiting: 0,
            held_waiting: 0,
            delivery_from: None,
            workspaces,
            ws_ui,
            sorting,
            keys_ui: Default::default(),
            thread_counts: HashMap::new(),
            conversation_index: None,
            list_tree: HashMap::new(),
            open_threads,
            find,
            image_previews: HashMap::new(),
            signed_documents: Default::default(),
            voice_note: None,
            voice_note_ticking: false,
            body_matches: None,
            undownloaded_search: None,
            indexing: false,
            index_again: false,
            local_results: None,
            virtual_unread: HashMap::new(),
            within: None,
            applying_rules: false,
            templates,
            recipient_rules,
            cloud,
            network,
            configuration,
            developer,
            diag: Default::default(),
            dav_ui: Default::default(),
            pim_move: Default::default(),
            mail_move: Default::default(),
            certificates,
            migration,
            lock,
            app_view: None,
            cal,
            library,
            local_view,
            ext_view: extensions::ExtView::default(),
            contact_panel,
            crm,
            item_editors,
            server_notes: HashMap::new(),
            jmap_shared: HashMap::new(),
            shared_looking: HashSet::new(),
            mobile: mobile::Mobile::new(),
            open_listed: None,
            tabs: tabs::Tabs::new(),
        };
        // Favorites and virtual folders synced from another device find
        // this device's accounts.
        this.org.adopt_accounts(&this.accounts);
        this.update_scope();
        this.load_looks(cx);
        this.load_snoozed();
        this.load_follow_ups();
        this.load_unsubscribed();
        this.backfill_subscriptions(cx);
        this.refresh_previews(cx);
        this.backfill_sender_fields(cx);
        this.pack_saved_sources(cx);
        this.index_texts(cx);
        // Multilingual mail in the language read now, where it changed.
        this.follow_reading_languages(cx);
        this.fill_first_heard(cx);
        this.find_directory_permissions(cx);
        // Interrupted downloads and Sent copies a crash left, off this thread.
        this.task(
            cx,
            |b| {
                b.tidy_files();
                Ok(())
            },
            |_, _, _| {},
        );
        this.filter(cx);
        this.apply_theme(window, cx);
        this.watch_themes(window, cx);
        // A theme file may have changed while Picacho wasn't running.
        this.publish_theme_accent();
        #[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
        devdriver::start(window, cx);
        this.watch_inboxes();
        this.sync_contacts_at_start(cx);
        this.sync_calendar_at_start(cx);
        this.apply_motion(cx);
        this.listen_push_failures(cx);
        if this.account.is_some() {
            cx.defer_in(window, |this, w, cx| {
                this.refresh_counts(cx);
                // A tapped notification's mail (it opened Picacho), else
                // back where the person was, else the first mailbox.
                if let Some(target) = crate::display::notify::take_clicked() {
                    this.restore_tabs_only();
                    this.open_notified(target, w, cx);
                } else if this.restore_tabs(w, cx) || this.restore_place(w, cx) {
                } else if this.messages.is_empty() {
                    let first = this.account.clone();
                    this.open_mailbox(first, Folder::Inbox.into(), w, cx);
                } else {
                    this.refresh(cx);
                }
            });
        }
        for a in this.accounts.clone() {
            this.load_avatar(a, cx);
        }
        this.start_local_ai(cx);
        // The extensions a message's menu offers.
        this.load_extensions(cx);
        this.start_team(cx);
        // What waits in the Outbox, for the sidebar (sent by `send_due`).
        this.load_outbox(cx);
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_secs(20))
                    .await;
                let checked = this.update(cx, |this, cx| {
                    if this.retired {
                        return false;
                    }
                    this.watch_inboxes();
                    this.check_due(cx);
                    this.send_due(cx);
                    this.share_snoozed(cx);
                    this.share_notes(cx);
                    this.team_replies_tick(cx);
                    this.carry_team_folders(cx);
                    if let Some(m) = this.selected_ref().cloned() {
                        this.check_team(&m, cx);
                    }
                    this.migration_tick(cx);
                    this.retention_tick(cx);
                    this.wake_snoozed(cx);
                    this.check_follow_ups(cx);
                    this.keep_in_touch_tick(cx);
                    this.meetings_tick(cx);
                    this.digest_tick(cx);
                    this.refresh_aliases_due(views::ALIAS_REFRESH, cx);
                    this.show_due_reminders(cx);
                    this.refresh_pushed_pim(cx);
                    this.dav_invitations_tick(cx);
                    this.refresh_jmap_threads(cx);
                    // A workspace's schedule may have turned.
                    this.apply_workspace(true, cx);
                    // And a delivery time come (`manage::delivery`).
                    this.delivery_tick(cx);
                    true
                });
                if !checked.unwrap_or(false) {
                    break;
                }
            }
        })
        .detach();
        this
    }
}
