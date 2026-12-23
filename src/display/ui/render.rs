use super::*;

impl MailApp {
    /// The emails' text zoom, as last set (1: their own size).
    pub(super) fn text_zoom(&self) -> f32 {
        self.backend
            .store
            .preference(TEXT_ZOOM)
            .and_then(|z| z.parse::<f32>().ok())
            .unwrap_or(1.)
    }
    /// Emails one zoom step larger (1), smaller (-1), or at their own size
    /// (0); the step is kept for every email.
    pub(super) fn step_text_zoom(&mut self, direction: i32, cx: &mut Context<Self>) {
        let next = next_text_zoom(self.text_zoom(), direction);
        let _ = self
            .backend
            .store
            .set_preference(TEXT_ZOOM, &next.to_string());
        self.html_view.update(cx, |v, cx| v.set_text_zoom(next, cx));
        self.notice(t!("ui-emails-at", round = (next * 100.).round()), false, cx);
    }
}

impl Render for MailApp {
    /// A frame; drawn again where it asked for a text field not made yet
    /// (`LazyInput`), once that field is made, so the frame shown has it.
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.drawn_with_fields(window, cx, |this, w, cx| {
            this.render_frame(w, cx).into_any_element()
        })
    }
}

impl MailApp {
    pub(super) fn render_frame(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        // Developer config fields, after its values changed under them.
        self.reshow_config(window, cx);
        // The print or attachment preview replaced by another modal (or
        // closed other than through `close_modal`): its pages, document
        // and renderer go.
        if self.print_preview.is_some() && self.modal != Some(Modal::PrintPreview) {
            self.print_preview = None;
            self.print_preview_subscription = None;
        }
        if self.attachment_preview.is_some() && self.modal != Some(Modal::AttachmentPreview) {
            self.attachment_preview = None;
            self.attachment_preview_subscription = None;
            self.attachment_preview_item = None;
        }
        self.signed_documents.left(self.selected.as_deref());
        // Settings closed (however it was) with the theme editor open: its
        // unsaved theme stops being previewed.
        if self.theme_editor.is_some()
            && self.modal != Some(Modal::Settings)
            && self.settings_window.is_none()
        {
            self.theme_editor = None;
            self.apply_theme(window, cx);
        }
        self.apply_reveal(window, cx);
        self.apply_pending_place(window, cx);
        self.sync_item_editors(window, cx);
        self.apply_pending_new_alias(window, cx);
        if std::mem::take(&mut self.pending_assist_settings) {
            self.handle(Action::Settings, window, cx);
            self.handle(Action::SettingsPage(Page::LocalAi), window, cx);
        }
        self.apply_pending_listed(cx);
        self.sort_in_background(cx);
        self.judge_in_background(cx);
        self.fetch_server_order(cx);
        self.keep_list_live(cx);
        if !self.lock.locked
            && let Some(link) = self.pending_link.take()
        {
            match link.strip_prefix("open:") {
                Some(id) => self.open_message_window(id.to_owned(), window, cx),
                None => self.compose_mailto(&link, window, cx),
            }
        }
        // What Picacho was opened with: `mailto:` addresses, email files,
        // files shared to it. Tests take them where they ask: the queue is
        // the process's, and views drawn by tests running at once took one
        // another's.
        if !self.onboarding && !self.retired && !cfg!(test) {
            self.take_launch_requests(window, cx);
        }
        self.sync_nickname_input(window, cx);
        if std::mem::take(&mut self.menu_focus_pending) && self.menu.is_some() {
            window.focus(&self.menu_focus, cx);
        }
        SPINNING.with(|s| s.set(false));
        if self.lock.locked {
            let screen = if self.lock.setup_required() {
                self.lock_setup_screen(window, cx)
            } else {
                self.lock_screen(window, cx)
            };
            return self.with_closing_cover(screen, window, cx);
        }
        if self.lock.obscured {
            let cover = self.privacy_cover(window);
            return self.with_closing_cover(cover, window, cx);
        }
        let root = if self.mobile.on {
            self.mobile_root(window, cx)
        } else {
            self.root(window, cx)
        };
        let root = self.with_closing_cover(root, window, cx);
        // The email's images, once the reader no longer paints it.
        self.html_view.update(cx, |view, _| view.release(window));
        // And a Local Folders message's, once it's closed.
        self.release_local_html(window, cx);
        // Pictures previewed, or pasted into drafts, no longer shown.
        crate::display::textures::release(window, cx);
        self.keep_spinning(cx);
        root
    }
}
impl MailApp {
    /// Draws again in a moment while a spinner is shown, to turn it.
    pub(super) fn keep_spinning(&mut self, cx: &mut Context<Self>) {
        if SPINNING.with(|s| s.get()) && !self.spin_scheduled {
            self.spin_scheduled = true;
            cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SPIN_STEP).await;
                let _ = this.update(cx, |this, cx| {
                    this.spin_scheduled = false;
                    cx.notify();
                });
            })
            .detach();
        }
    }
}
impl MailApp {
    /// The notice toast at the lower right. Drawn above the composers
    /// (which sit in the same corner and used to cover it), beside the
    /// ones in their usual places where there is room, else above them.
    pub(super) fn notice_toast(&self, window: &Window, cx: &Context<Self>) -> Option<AnyElement> {
        if self.modal.is_some() || self.status.is_empty() || self.onboarding {
            return None;
        }
        let c = self.colors();
        let width = window::content_size(window).width;
        let (beside, above) = self.composer_corner(window, cx);
        let height = f32::from(window::content_size(window).height);
        let (right, bottom) = if f32::from(width) - beside - 20. >= 320. {
            (beside, 20.)
        } else {
            // Above them, though never past the top: a composer as tall as
            // the window keeps it over the composer's top, drawn on top.
            (
                20.,
                (above + 20.).min(height - TITLEBAR_HEIGHT - 96.).max(20.),
            )
        };
        Some(
            div()
                .id("notice-toast")
                .debug_selector(|| "notice-toast".into())
                .absolute()
                .bottom(px(bottom))
                .right(px(right))
                .max_w(px(500.).min((width - px(right + 20.)).max(px(0.))))
                .flex()
                .items_center()
                .gap_3()
                .px_4()
                .py_3()
                .rounded(px(radius_sm()))
                .bg(rgb(c.raised))
                .border_1()
                .border_color(rgb(c.border))
                .shadow_lg()
                .text_size(c.ts(12.))
                .text_color(rgb(if self.error { c.danger } else { c.text }))
                // Found by screen readers' review, and read by its text; it
                // was announced when it appeared (`notice_with`), so it is
                // no live region itself.
                .role(Role::Status)
                .aria_label(self.status.clone())
                .child(div().flex_1().min_w_0().child(self.status.clone()))
                // Undo, then a gap and a rule before the close button.
                .when(self.undo.is_some() && !self.error, |d| {
                    d.child(
                        self.button("toast-undo", t!("ui-undo"), "", Action::Undo, false, cx)
                            .h(px(28.))
                            .text_color(rgb(c.accent))
                            .font_weight(FontWeight::SEMIBOLD)
                            .tooltip(|w, cx| {
                                Tooltip::new(shortcuts::tip(t!("ui-undo"), "undo", cx)).build(w, cx)
                            }),
                    )
                    .child(div().w(px(1.)).h(px(20.)).flex_shrink_0().bg(rgb(c.border)))
                })
                .child(self.button(
                    "dismiss",
                    t!("ui-dismiss-notification"),
                    "close",
                    Action::Dismiss,
                    false,
                    cx,
                ))
                .into_any_element(),
        )
    }
    pub(super) fn root(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        // A drag only lasts while the button is held: a move without it
        // means the release was missed, and the drag would otherwise stay,
        // swallowing clicks, until the next one.
        let this = cx.weak_entity();
        let stray_drags = canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                window.on_mouse_event(move |e: &MouseMoveEvent, phase, window, cx| {
                    if phase == DispatchPhase::Capture && cx.has_active_drag() && !e.dragging() {
                        let _ = this.update(cx, |this, cx| this.cancel_stray_drag(window, cx));
                    }
                });
            },
        )
        .absolute()
        .size_0();
        div()
            .id("mail-app")
            .child(stray_drags)
            // Shortcuts of keys typed as they are (Gmail's `e`) work only
            // while no dialog is open: `shortcuts::GUARD`.
            .key_context(if self.browsing() {
                "Mail Browse"
            } else {
                "Mail"
            })
            .track_focus(&self.focus)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(rgb(c.bg))
            .map(|d| window::window_frame(d, c, window))
            .text_color(rgb(c.text))
            .font_family(theme::ui_font())
            .text_size(c.ts(14.))
            // None while closing: the window is going.
            .map(|d| {
                if self.closing.is_none() {
                    self.app_actions(d, cx)
                } else {
                    d
                }
            })
            .when(self.onboarding, |d| d.child(self.onboarding(window, cx)))
            .when(!self.onboarding, |d| self.main(d, window, cx))
            .map(|d| self.track_resize(d, cx))
            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<ComposerDrag>, w, cx| {
                this.drag_composer(e, w, cx)
            }))
            .on_drag_move(
                cx.listener(|this, e: &DragMoveEvent<item_editors::ItemDrag>, w, cx| {
                    this.drag_item(e, w, cx)
                }),
            )
            .when(!self.onboarding, |d| {
                d.children(self.composer_layer(window, cx))
                    .children(self.item_editor_layer(window, cx))
            })
            .children(self.read_aloud_layer(window, cx))
            .children(self.notice_toast(window, cx))
            .when(self.modal.is_some(), |d| d.child(self.modal(window, cx)))
            .when(
                self.menu.as_ref().is_some_and(|m| m.window.is_none()),
                |d| d.child(self.popup_menu(window, cx)),
            )
            .children(self.palette_layer(window, cx))
            .children(announce::live_regions(window, cx))
    }
}
impl MailApp {
    /// The app's commands (menus and keyboard shortcuts), for the desktop
    /// window and the phone's alike: a tablet's hardware keyboard uses them.
    pub(super) fn app_actions(&self, d: Stateful<Div>, cx: &Context<Self>) -> Stateful<Div> {
        d.on_action(cx.listener(|this, _: &Compose, w, cx| this.new_compose(0, w, cx)))
            .on_action(cx.listener(|this, _: &ShowCommandPalette, w, cx| {
                this.handle(Action::Palette(palette::PaletteAction::Toggle), w, cx)
            }))
            .on_action(cx.listener(|this, _: &Quit, _, cx| this.quit_app(cx)))
            .map(android_clipboard)
            .on_action(cx.listener(|this, _: &CloseWindow, w, cx| {
                if this.modal.is_some() {
                    this.close(w, cx);
                    return;
                }
                #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
                if this.ask_to_close(w, cx) {
                    w.remove_window();
                }
                #[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
                if !this.sending {
                    this.persist_draft(cx);
                    w.remove_window();
                }
            }))
            .on_action(cx.listener(|this, _: &ShowHelp, w, cx| this.handle(Action::Help, w, cx)))
            .on_action(
                cx.listener(|this, _: &ShowAccounts, w, cx| this.handle(Action::Settings, w, cx)),
            )
            .on_action(cx.listener(|this, _: &Refresh, w, cx| this.handle(Action::Refresh, w, cx)))
            .on_action(cx.listener(|this, _: &Search, w, cx| {
                this.handle(Action::OpenSearch, w, cx);
            }))
            .on_action(cx.listener(|this, _: &FindInMessage, w, cx| {
                if this.modal.is_none() {
                    this.handle(Action::Tools(tools::ToolAction::FindOpen), w, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &ReadAloud, w, cx| {
                if this.modal.is_none() && !this.onboarding {
                    this.handle(
                        Action::ReadAloud(read_aloud::ReadAloudAction::Toggle),
                        w,
                        cx,
                    );
                }
            }))
            .on_action(cx.listener(|this, _: &StopReadingAloud, w, cx| {
                this.handle(Action::ReadAloud(read_aloud::ReadAloudAction::Stop), w, cx);
            }))
            .on_action(cx.listener(|this, _: &ReadAloudFaster, w, cx| {
                this.handle(
                    Action::ReadAloud(read_aloud::ReadAloudAction::Faster),
                    w,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &ReadAloudSlower, w, cx| {
                this.handle(
                    Action::ReadAloud(read_aloud::ReadAloudAction::Slower),
                    w,
                    cx,
                );
            }))
            .on_action(cx.listener(|this, _: &PrintMessage, w, cx| {
                if this.modal.is_some() {
                    return;
                }
                // Messages picked in the list are printed together.
                if this.selecting && !this.selection.is_empty() && !this.mobile.on {
                    this.handle(Action::Tools(tools::ToolAction::PrintSelection), w, cx);
                } else if let Some(id) = this.selected.clone() {
                    this.handle(Action::Tools(tools::ToolAction::Print(id)), w, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &SaveAsPdf, w, cx| {
                if this.modal.is_some() {
                    return;
                }
                // Messages picked in the list are saved together.
                if this.selecting && !this.selection.is_empty() {
                    let ids = this.selected_in_order();
                    this.handle(Action::Tools(tools::ToolAction::SavePdf(ids)), w, cx);
                } else if let Some(id) = this.selected.clone() {
                    this.handle(Action::Tools(tools::ToolAction::SavePdf(vec![id])), w, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &PrintConversation, w, cx| {
                if this.modal.is_none()
                    && let Some(id) = this.selected.clone()
                {
                    this.handle(
                        Action::Tools(tools::ToolAction::PrintConversation(id)),
                        w,
                        cx,
                    );
                }
            }))
            .on_action(cx.listener(|this, _: &SaveConversationAsPdf, w, cx| {
                if this.modal.is_none()
                    && let Some(id) = this.selected.clone()
                {
                    this.handle(
                        Action::Tools(tools::ToolAction::SaveConversationPdf(id)),
                        w,
                        cx,
                    );
                }
            }))
            .on_action(cx.listener(|this, _: &ShowAttachmentBrowser, w, cx| {
                if this.modal.is_none() && !this.onboarding {
                    use calendar_views::{AppView, CalAction};
                    let action = if this.app_view == Some(AppView::Attachments) {
                        CalAction::Close
                    } else {
                        CalAction::Open(AppView::Attachments)
                    };
                    this.handle(Action::Calendar(action), w, cx);
                    if this.mobile.on && this.app_view.is_some() {
                        this.mobile.mailboxes = false;
                        this.mobile_pushed(cx);
                    }
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleContactPanel, w, cx| {
                if this.modal.is_none() && !this.mobile.on {
                    this.handle(
                        Action::ContactPanel(contact_panel::PanelAction::Toggle),
                        w,
                        cx,
                    );
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleThreads, w, cx| {
                if this.modal.is_none() {
                    this.handle(Action::Organize(organize::OrgAction::ToggleThreaded), w, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Close, w, cx| this.close(w, cx)))
            .on_action(cx.listener(|this, _: &Next, _, cx| {
                if this.modal.is_none() {
                    this.next(1, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &Previous, _, cx| {
                if this.modal.is_none() {
                    this.next(-1, cx)
                }
            }))
            // Undo (the Edit menu, Cmd/Ctrl+Z) outside a text field: puts
            // back the last move or snooze while its notice offers that.
            // A focused field handles it first, undoing its own typing.
            .on_action(cx.listener(|this, _: &gpui_component::input::Undo, _, cx| {
                if this.modal.is_none() && this.undo.is_some() {
                    this.undo(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Archive, w, cx| {
                if this.modal.is_none() {
                    this.handle(Action::Move(Folder::Archive), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &DeleteMail, w, cx| {
                if this.modal.is_none() {
                    this.handle(Action::Move(Folder::Trash), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &Reply, w, cx| this.new_compose(1, w, cx)))
            .on_action(cx.listener(|this, _: &ToggleStar, w, cx| {
                if this.modal.is_some() {
                } else if !this.selection.is_empty() {
                    let star = !this.selection_all(|m| m.starred());
                    this.handle(Action::ApplySelection(Change::Star(star)), w, cx)
                } else if let Some(id) = this.selected.clone() {
                    this.handle(Action::Star(id), w, cx)
                }
            }))
            .on_action(
                cx.listener(|this, _: &ToggleTheme, w, cx| this.handle(Action::Theme, w, cx)),
            )
            .on_action(cx.listener(|this, _: &ToggleSidebar, w, cx| {
                if !this.onboarding {
                    this.handle(Action::ToggleSidebar, w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &SelectAllMail, w, cx| {
                if this.modal.is_none() && !this.onboarding {
                    this.handle(Action::SelectAll, w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &ShowAbout, w, cx| this.handle(Action::About, w, cx)))
            .on_action(
                cx.listener(|this, _: &AddAccount, w, cx| this.handle(Action::Connect, w, cx)),
            )
            .on_action(cx.listener(|this, _: &ReplyAll, w, cx| this.new_compose(2, w, cx)))
            .on_action(cx.listener(|this, _: &ReplyList, w, cx| {
                if this.modal.is_none() {
                    this.new_compose(compose::REPLY_LIST, w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &ForwardMail, w, cx| this.new_compose(3, w, cx)))
            .on_action(cx.listener(|this, _: &RedirectMail, w, cx| {
                if this.modal.is_none()
                    && let Some(id) = this.selected.clone()
                {
                    this.handle(Action::Redirect(id), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &EditAsNew, w, cx| {
                if this.modal.is_none() {
                    this.new_compose(compose::EDIT_AS_NEW, w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleRead, w, cx| {
                if this.modal.is_some() {
                } else if !this.selection.is_empty() {
                    let read = !this.selection_all(|m| !m.unread());
                    this.handle(Action::ApplySelection(Change::Read(read)), w, cx)
                } else if let Some(id) = this.selected.clone() {
                    this.handle(Action::Read(id), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &MoveToSpam, w, cx| {
                if this.modal.is_none() {
                    this.handle(Action::Move(Folder::Junk), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &MarkAllRead, w, cx| {
                if let Some(id) = this.account.clone() {
                    let mailbox = this.mailbox();
                    this.handle(Action::MarkAllRead(id, mailbox), w, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &GoInbox, w, cx| this.go(Folder::Inbox, w, cx)))
            .on_action(cx.listener(|this, _: &GoStarred, w, cx| this.go(Folder::Starred, w, cx)))
            .on_action(cx.listener(|this, _: &GoSent, w, cx| this.go(Folder::Sent, w, cx)))
            .on_action(cx.listener(|this, _: &GoDrafts, w, cx| this.go(Folder::Drafts, w, cx)))
            .on_action(cx.listener(|this, _: &GoArchive, w, cx| this.go(Folder::Archive, w, cx)))
            .on_action(cx.listener(|this, _: &GoSpam, w, cx| this.go(Folder::Junk, w, cx)))
            .on_action(cx.listener(|this, _: &GoTrash, w, cx| this.go(Folder::Trash, w, cx)))
            .on_action(cx.listener(|this, _: &GoAllMail, w, cx| this.go(Folder::All, w, cx)))
            .on_action(cx.listener(|this, _: &NewTab, w, cx| {
                this.handle(Action::Tabs(tabs::TabAction::New(None)), w, cx)
            }))
            .on_action(cx.listener(|this, _: &CloseTab, w, cx| {
                this.handle(Action::Tabs(tabs::TabAction::CloseActive), w, cx)
            }))
            .on_action(cx.listener(|this, _: &NextTab, w, cx| {
                this.handle(Action::Tabs(tabs::TabAction::Cycle(true)), w, cx)
            }))
            .on_action(cx.listener(|this, _: &PreviousTab, w, cx| {
                this.handle(Action::Tabs(tabs::TabAction::Cycle(false)), w, cx)
            }))
            .on_action(cx.listener(|this, _: &NextWorkspace, w, cx| {
                this.handle(Action::Workspaces(workspaces::WsAction::Cycle(true)), w, cx)
            }))
            .on_action(cx.listener(|this, _: &PreviousWorkspace, w, cx| {
                this.handle(
                    Action::Workspaces(workspaces::WsAction::Cycle(false)),
                    w,
                    cx,
                )
            }))
            .on_action(cx.listener(|this, _: &ShowAllMail, w, cx| {
                this.handle(Action::SetFilter(Filter::All), w, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowUnread, w, cx| {
                this.handle(Action::SetFilter(Filter::Unread), w, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowStarred, w, cx| {
                this.handle(Action::SetFilter(Filter::Starred), w, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowAttachments, w, cx| {
                this.handle(Action::SetFilter(Filter::Attachments), w, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleQuickFilter, w, cx| {
                if this.modal.is_none() {
                    this.handle(
                        Action::QuickFilter(quick_filter::QuickAction::ToggleBar),
                        w,
                        cx,
                    )
                }
            }))
            .on_action(cx.listener(|this, _: &OpenInWindow, w, cx| {
                if this.modal.is_none()
                    && let Some(id) = this.selected.clone()
                {
                    this.handle(Action::OpenWindow(id), w, cx)
                }
            }))
            .on_action(cx.listener(|_, _: &Minimize, w, _| w.minimize_window()))
            .on_action(cx.listener(|_, _: &Zoom, w, _| w.zoom_window()))
            .on_action(cx.listener(|this, _: &LockApp, w, cx| {
                this.handle(Action::Lock(applock::LockAction::LockNow), w, cx)
            }))
            .on_action(cx.listener(|this, _: &ShowWidget, w, cx| {
                #[cfg(not(any(
                    target_os = "android",
                    target_os = "ios",
                    target_family = "wasm"
                )))]
                this.open_widget_window(w, cx);
                #[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
                let _ = (this, w, cx);
            }))
            .on_action(cx.listener(|this, _: &ZoomIn, _, cx| this.step_text_zoom(1, cx)))
            .on_action(cx.listener(|this, _: &ZoomOut, _, cx| this.step_text_zoom(-1, cx)))
            .on_action(cx.listener(|this, _: &ActualSize, _, cx| this.step_text_zoom(0, cx)))
    }
}
/// GPUI's Android clipboard is the app's own: text fields' Paste first takes
/// what other apps copied, and their Copy and Cut hand it on (see
/// `android::clipboard_from_system`). Elsewhere GPUI uses the system's.
pub(super) fn android_clipboard(d: Stateful<Div>) -> Stateful<Div> {
    #[cfg(target_os = "android")]
    {
        use gpui_component::input::{Copy, Cut, Paste};
        d.capture_action(|_: &Paste, _, cx| crate::android::clipboard_from_system(cx))
            .capture_action(|_: &Copy, _, cx| cx.defer(crate::android::clipboard_to_system))
            .capture_action(|_: &Cut, _, cx| cx.defer(crate::android::clipboard_to_system))
    }
    #[cfg(not(target_os = "android"))]
    d
}
impl MailApp {
    pub(super) fn main(
        &self,
        d: Stateful<Div>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        // The frame's width: in a window drawing its own decorations, the
        // window's is wider by its shadow band and borders, and panes sized
        // to it ran past the frame, cutting off the reader's right edge.
        let width = window::content_size(window).width;
        let single = width < px(900.);
        let compact = width < px(1180.);
        self.compact.set(compact);
        // Panes that paint their own background round the window's lower
        // corners they touch; GPUI clips children only to rectangles.
        let corners = window::window_corners(window);
        let show_sidebar = !(single && self.selected.is_some() && width < px(480.));
        // Subscriptions list senders in the middle and one sender's mail
        // (or a message of it) on the right.
        let open = if self.subs_open {
            self.subs_mail_open()
        } else {
            self.selected.is_some()
        };
        // The Summary, Calendar and Contacts take the list's and the
        // reader's place.
        let app_view = self.app_view.filter(|_| !self.summary_open);
        let show_list = (!single || !open) && !self.summary_open && app_view.is_none();
        let show_reader = (!single || open) && !self.summary_open && app_view.is_none();
        let list_corners = Corners {
            bottom_left: if show_sidebar {
                px(0.)
            } else {
                corners.bottom_left
            },
            bottom_right: if show_reader {
                px(0.)
            } else {
                corners.bottom_right
            },
            ..Corners::default()
        };
        let reader_corners = Corners {
            bottom_left: if show_sidebar || show_list {
                px(0.)
            } else {
                corners.bottom_left
            },
            bottom_right: corners.bottom_right,
            ..Corners::default()
        };
        let layout = self.layout(f32::from(width), compact);
        self.window_width.set(f32::from(width));
        let resizable = !single;
        // Settings → Rules & Layout: the reader below the list.
        let below = !single
            && !self.subs_open
            && !self.summary_open
            && app_view.is_none()
            && self.org.layout == crate::manage::organize::ReaderLayout::Below;
        let content_height = window::content_size(window).height - px(TITLEBAR_HEIGHT);
        d.child(self.topbar(window, cx)).child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .when(show_sidebar, |d| {
                    d.child(self.sidebar(layout.sidebar, layout.sidebar_collapsed, cx))
                })
                .when(show_sidebar && resizable && !compact, |d| {
                    d.child(self.resize_handle(Pane::Sidebar, cx))
                })
                .when(self.summary_open, |d| {
                    let corners = Corners {
                        bottom_left: if show_sidebar {
                            px(0.)
                        } else {
                            corners.bottom_left
                        },
                        bottom_right: corners.bottom_right,
                        ..Corners::default()
                    };
                    d.child(self.summary_page(single, corners, cx))
                })
                .when_some(app_view, |d, view| {
                    let corners = Corners {
                        bottom_left: if show_sidebar {
                            px(0.)
                        } else {
                            corners.bottom_left
                        },
                        bottom_right: corners.bottom_right,
                        ..Corners::default()
                    };
                    d.child(self.app_view_page(view, corners, cx))
                })
                .when(below, |d| {
                    let list_height = (content_height * 0.42).max(px(180.));
                    d.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .h(list_height)
                                    .flex_shrink_0()
                                    .flex()
                                    .border_b_1()
                                    .border_color(rgb(c.border))
                                    .child(self.message_list(true, Corners::default(), cx)),
                            )
                            .child(div().flex_1().min_h_0().flex().child(self.reader_pane(
                                None,
                                reader_corners,
                                window,
                                cx,
                            ))),
                    )
                })
                .when(show_list && !below, |d| {
                    d.child(if self.subs_open {
                        self.subscription_list(single, list_corners, cx)
                            .into_any_element()
                    } else {
                        self.message_list(single, list_corners, cx)
                            .into_any_element()
                    })
                })
                .when(show_reader && resizable && !below, |d| {
                    d.child(self.resize_handle(Pane::Reader, cx))
                })
                .when(show_reader && !below, |d| {
                    d.child(if self.subs_open {
                        // A collapsed reader still gives a sender's mail room.
                        let room = if self.reader_collapsed {
                            (f32::from(width) - layout.sidebar - LIST_MIN).max(panes::READER_MIN)
                        } else {
                            layout.reader
                        };
                        self.subscription_mail_pane(
                            resizable.then_some(room),
                            reader_corners,
                            single,
                            window,
                            cx,
                        )
                    } else {
                        self.reader_pane(
                            resizable.then_some(layout.reader),
                            reader_corners,
                            window,
                            cx,
                        )
                    })
                }),
        )
    }
}
