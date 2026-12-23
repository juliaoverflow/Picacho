use super::*;

impl MailApp {
    pub(super) fn popup_menu(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some(menu) = &self.menu else {
            return div().into_any_element();
        };
        // The whole menu fits in the window where it can: rows get shorter
        // when there are many, and only a menu that still doesn't fit (a
        // long folder list) scrolls.
        // The menu is placed here rather than by `anchored`'s snapping,
        // which only moves what crosses the window's edge: on a window with
        // its own decorations, a menu ending in the transparent shadow band
        // around the frame stayed put and was cut off by the frame. Its size
        // is known up front, so it is kept inside the visible frame.
        let viewport = window.viewport_size();
        let insets = window::frame_insets(window);
        let frame = viewport.height - insets.top - insets.bottom;
        let (height, row) = menu_size(&menu.entries, f32::from(frame));
        let width = menu_width(&menu.entries, window);
        let origin = menu_origin(
            menu.position,
            size(px(width), px(height)),
            viewport,
            insets,
            window.layout_direction().is_rtl(),
        );
        let items = menu
            .entries
            .iter()
            .filter(|e| matches!(e, Entry::Item { .. }))
            .count();
        let mut position = 0;
        let mut panel = div()
            .id("menu-panel")
            .debug_selector(|| "menu-panel".into())
            .role(Role::Menu)
            .track_focus(&self.menu_focus)
            // Long addresses end in an ellipsis rather than widen the menu.
            .w(px(width))
            .max_h(px(height))
            .overflow_y_scroll()
            // Scrolling the menu scrolls it, rather than closing it as a
            // scroll elsewhere does.
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .p_1()
            .flex()
            .flex_col()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .shadow_lg()
            .text_size(c.ts(13.))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation());
        let any_checks = menu
            .entries
            .iter()
            .any(|e| matches!(e, Entry::Item { icon: "", .. }));
        for (i, e) in menu.entries.iter().enumerate() {
            match e {
                Entry::Separator => {
                    panel = panel.child(
                        div()
                            .flex_shrink_0()
                            .h(px(1.))
                            .mx_2()
                            .my_1()
                            .bg(rgb(c.border)),
                    );
                }
                Entry::Item {
                    label,
                    icon,
                    action,
                    checked,
                    danger,
                    swatch,
                } => {
                    let action = action.clone();
                    let color = if *danger { c.danger } else { c.text };
                    position += 1;
                    let checkable = icon.is_empty() && any_checks;
                    panel = panel.child(
                        div()
                            .id(("menu-item", i))
                            .debug_selector(|| format!("menu-item-{i}"))
                            .role(if checkable {
                                Role::MenuItemCheckBox
                            } else {
                                Role::MenuItem
                            })
                            .aria_label(label.clone())
                            .when(checkable, |d| {
                                d.aria_toggled(if *checked {
                                    Toggled::True
                                } else {
                                    Toggled::False
                                })
                            })
                            .aria_position_in_set(position)
                            .aria_size_of_set(items)
                            .focusable()
                            .tab_stop(true)
                            .focus_visible(move |s| s.bg(rgb(c.soft)))
                            .flex_shrink_0()
                            .h(px(row))
                            .px_2()
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(px(radius_sm()))
                            .cursor_pointer()
                            .text_color(rgb(color))
                            .hover(move |s| s.bg(rgb(c.soft)))
                            .child(
                                div()
                                    .size(px(16.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(if icon.is_empty() {
                                        if *checked && any_checks {
                                            icon_el("check", 14., c.accent).into_any_element()
                                        } else {
                                            div().into_any_element()
                                        }
                                    } else {
                                        icon_el(icon, 15., if *danger { c.danger } else { c.muted })
                                            .into_any_element()
                                    }),
                            )
                            .when_some(*swatch, |d, color| d.child(swatch_dot(color, 12., c)))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .pr_4()
                                    .child(label.clone()),
                            )
                            .when(opens_menu(&action), |d| {
                                d.child(icon_el("chevron-right", 14., c.muted))
                            })
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.menu = None;
                                this.handle(action.clone(), w, cx)
                            })),
                    );
                }
            }
        }
        // A press outside the panel closes it. A left press is consumed, like
        // a native menu; a right press goes on, so right-clicking another row
        // or folder opens its menu at once.
        let panel = panel.on_mouse_down_out(cx.listener(|this, e: &MouseDownEvent, _, cx| {
            this.menu = None;
            if e.button == MouseButton::Left {
                cx.stop_propagation();
            }
            cx.notify();
        }));
        div()
            .id("menu-backdrop")
            .absolute()
            .inset_0()
            .on_scroll(cx.listener(|this, e: &ScrollEvent, _, cx| {
                let moved = match e.delta {
                    ScrollDelta::Pixels(d) => d.x.abs().max(d.y.abs()) > px(3.),
                    ScrollDelta::Lines(d) => d.x.abs().max(d.y.abs()) > 0.2,
                };
                let settled = this
                    .menu
                    .as_ref()
                    .is_some_and(|m| m.opened.elapsed() > Duration::from_millis(250));
                if moved && settled && !matches!(e.touch_phase, TouchPhase::Ended) {
                    this.menu = None;
                    cx.notify();
                }
            }))
            .child(anchored().position(origin).child(panel.with_animation(
                ("popup-menu", menu.key),
                Animation::new(Duration::from_millis(120)).with_easing(|t| 1. - (1. - t).powi(3)),
                |d, t| d.opacity(t).mt(px((1. - t) * -4.)),
            )))
            .into_any_element()
    }
    pub(super) fn remove_modal(&self, id: &str) -> AnyElement {
        let c = self.colors();
        let email = self
            .accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.email.clone())
            .unwrap_or_default();
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!("ui-remove", email = email)),
            )
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("ui-its-local-mail-and-drafts-are")),
            )
            .into_any_element()
    }
    pub(super) fn link_warning_modal(&self, link: &str) -> AnyElement {
        let c = self.colors();
        let parsed = url::Url::parse(link).ok();
        let mut dangers: Vec<String> = parsed
            .as_ref()
            .map(links::link_dangers)
            .unwrap_or_default()
            .into_iter()
            .map(str::to_owned)
            .collect();
        // The host as the browser will show it, its registered name bold.
        let host = parsed
            .as_ref()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_default();
        // Its text names another site than the one it goes to.
        if let Some(shown) = self.links.says_for(link) {
            dangers.push(t!(
                "links-its-text-shows-but-it-goes-to",
                shown = shown,
                site = parsed
                    .as_ref()
                    .and_then(links::site)
                    .unwrap_or_else(|| host.clone())
            ));
        }
        // As the phone's warning: what comes before the registered name
        // is anyone's to choose, so only the name itself is stressed.
        let (lead, named) = links::split_registered(&host);
        div()
            .id("link-warning")
            .debug_selector(|| "link-warning".into())
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .id("link-warning-host")
                    .debug_selector(|| "link-warning-host".into())
                    .flex()
                    .flex_wrap()
                    .text_size(c.ts(15.))
                    .child(
                        div()
                            .min_w_0()
                            .text_color(rgb(c.muted))
                            .child(lead.to_owned()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .font_weight(FontWeight::BOLD)
                            .child(named.to_owned()),
                    ),
            )
            .child(
                div()
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .child(link.chars().take(300).collect::<String>()),
            )
            .children(dangers.into_iter().map(|d| {
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.5))
                    .child(icon_el("warning", 14., c.danger))
                    .child(d)
            }))
            .into_any_element()
    }
    pub(super) fn alias_gone_modal(&self, why: &str, from: &str) -> AnyElement {
        let c = self.colors();
        div()
            .id("alias-gone")
            .debug_selector(|| "alias-gone".into())
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(icon_el("warning", 16., c.danger))
                    .child(why.to_owned()),
            )
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("ui-your-message-wasnt-sent-and-is", from = from)),
            )
            .into_any_element()
    }
    pub(super) fn setup_submit(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let busy = self.discovering || self.connecting;
        let (label, action) = if self.step == Step::Credentials {
            (
                if let Some(label) = self
                    .proton_submit_label()
                    .filter(|_| self.service.sign_in().stepped())
                {
                    label
                } else if self.connecting && self.sign_in_step == SignInStep::Verifying {
                    t!("ui-waiting-for-protons-check")
                } else if self.connecting {
                    t!("ui-connecting")
                } else if !self.sign_in().typed() && !self.signs_in_with_service_account() {
                    t!("ui-open-browser-again")
                } else {
                    t!("ui-connect")
                },
                Action::SubmitAccount,
            )
        } else {
            (
                if self.discovering {
                    t!("ui-looking-up")
                } else {
                    t!("ui-continue")
                },
                Action::Discover,
            )
        };
        let fg = c.on_accent;
        self.button("setup-submit", label, "", action, true, cx)
            .min_w(px(120.))
            .when(busy, |d| d.opacity(0.7).child(spinner(14., fg)))
            .when(!busy, |d| d.child(icon_el("arrow-right", 14., fg)))
            .when(busy, |d| d.bg(rgb(c.accent)))
            .into_any_element()
    }
    pub(super) fn modal(&self, window: &Window, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let modal = self.modal.as_ref().unwrap();
        let title = match modal {
            Modal::Connect => t!("ui-add-account"),
            Modal::Reconnect(_) => t!("ui-sign-in-again"),
            Modal::Settings => t!("ui-settings"),
            Modal::About => t!("ui-about-picacho-2"),
            Modal::RemoveAccount(_) => t!("ui-remove-account-2"),
            Modal::DeleteFolder(..) => t!("ui-delete-folder-2"),
            Modal::Erase(Erase::Mail(_)) => t!("ui-delete-permanently-3"),
            Modal::Erase(Erase::Mailbox(_, Folder::Junk)) => t!("ui-empty-spam-2"),
            Modal::Erase(Erase::Mailbox(..)) => t!("ui-empty-trash-2"),
            Modal::NewLabel(_) => t!("ui-new-label-2"),
            Modal::Redirect => t!("redirect-title"),
            Modal::AbuseReport => t!("abuse-report-title"),
            Modal::MailboxSharing => t!("mailbox-sharing-title"),
            Modal::Outbox => t!("outbox-title"),
            Modal::AskInbox => t!("ask-inbox-ask-your-inbox"),
            Modal::PatchSeries => t!("patch-series-title"),
            Modal::Original => match self.source_view {
                SourceView::Headers => t!("ui-message-headers"),
                SourceView::Html => t!("ui-message-html"),
                SourceView::Original => t!("ui-raw-message-2"),
            },
            Modal::AvatarPresets(_) => t!("ui-choose-a-picture"),
            Modal::AliasGone(..) => t!("ui-alias-no-longer-exists"),
            Modal::Snooze(ids) if ids.len() > 1 => t!("ui-snooze-messages"),
            Modal::Snooze(_) => t!("ui-snooze-3"),
            Modal::FollowUp(_) => t!("ui-remind-me-if-no-reply"),
            Modal::LinkWarning(_) => t!("ui-check-this-link"),
            Modal::PassSignIn(_) => t!("ui-sign-in-to-proton-pass"),
            Modal::Confirm(_) => "",
            Modal::PrintPreview => t!("print-preview-title"),
            Modal::AttachmentPreview => "",
            Modal::Local(m) => self.local_modal_title(m),
        };
        let title: SharedString = match modal {
            Modal::Confirm(confirm) => confirm.title.clone().into(),
            // The attachment's name.
            Modal::AttachmentPreview => self
                .attachment_preview
                .as_ref()
                .map(|p| SharedString::from(p.read(cx).shown_name().to_owned()))
                .unwrap_or_default(),
            _ => title.into(),
        };
        let content = match modal {
            Modal::Connect => self.setup_view(cx),
            Modal::Reconnect(id) => self.reconnect_form(id, cx),
            Modal::Settings => self.settings_modal(window, cx),
            Modal::About => self.about_modal(cx),
            Modal::RemoveAccount(id) => self.remove_modal(id),
            Modal::DeleteFolder(id, name) => self.delete_folder_modal(id, name),
            Modal::Erase(erase) => self.erase_modal(erase),
            Modal::NewLabel(target) => self.new_label_modal(target),
            Modal::Redirect => self.redirect_modal(cx),
            Modal::AbuseReport => self.abuse_report_modal(cx),
            Modal::MailboxSharing => self.mailbox_sharing_modal(cx),
            Modal::Outbox => self.outbox_modal(cx),
            Modal::AskInbox => self.ask_inbox_modal(cx),
            Modal::PatchSeries => self.patch_series_modal(cx),
            Modal::Local(m) => self.local_modal(m, cx),
            Modal::Original => self.original_modal(cx),
            Modal::AvatarPresets(id) => self.presets_modal(id, cx),
            Modal::AliasGone(why, from) => self.alias_gone_modal(why, from),
            Modal::Snooze(_) => self.snooze_modal(),
            Modal::FollowUp(_) => self.follow_up_modal(),
            Modal::LinkWarning(url) => self.link_warning_modal(url),
            Modal::PassSignIn(id) => self.pass_sign_in_form(id, cx),
            Modal::PrintPreview => match &self.print_preview {
                Some(preview) => preview.clone().into_any_element(),
                None => div().into_any_element(),
            },
            Modal::AttachmentPreview => match &self.attachment_preview {
                Some(preview) => preview.clone().into_any_element(),
                None => div().into_any_element(),
            },
            Modal::Confirm(confirm) => div()
                .id("confirm-body")
                .debug_selector(|| "confirm-body".into())
                .text_size(px(if self.mobile.on { 15. } else { 13. }))
                .line_height(relative(1.45))
                .child(confirm.body.clone())
                .into_any_element(),
        };
        // Dialogs are laid out inside the window's frame, which is smaller
        // than the window while Picacho draws its own decorations.
        let frame = window::content_size(window);
        let available_height = (frame.height - px(32.)).max(px(0.));
        let available_width = (frame.width - px(32.)).max(px(0.));
        let mut panel = div()
            .id("modal-panel")
            .debug_selector(|| "modal-panel".into())
            .flex()
            .flex_col()
            .w(px(match modal {
                Modal::Connect => 680.,
                Modal::AvatarPresets(_) => 560.,
                Modal::Snooze(_) | Modal::FollowUp(_) => 600.,
                Modal::Redirect
                | Modal::AbuseReport
                | Modal::Local(local_folders::LocalModal::Archive) => 460.,
                Modal::MailboxSharing | Modal::Outbox => 560.,
                Modal::AskInbox | Modal::PatchSeries => 640.,
                Modal::Local(_) => 400.,
                Modal::RemoveAccount(_)
                | Modal::DeleteFolder(..)
                | Modal::Erase(_)
                | Modal::NewLabel(_)
                | Modal::Reconnect(_)
                | Modal::About
                | Modal::AliasGone(..)
                | Modal::LinkWarning(_)
                | Modal::PassSignIn(_)
                | Modal::Confirm(_) => 400.,
                Modal::Settings | Modal::Original => 820.,
                Modal::PrintPreview => 1000.,
                Modal::AttachmentPreview => attachment_preview::MODAL_WIDTH,
            }))
            .max_w(available_width)
            .when(*modal == Modal::Settings, |d| {
                if self.settings_place == SettingsPlace::Maximized {
                    // Like a full-size composer: below the title bar, which
                    // stays visible and usable, with an even margin all round.
                    let edge = px(2. * MAXIMIZED_MARGIN);
                    d.w((frame.width - edge).max(px(0.)))
                        .h((frame.height - px(TITLEBAR_HEIGHT) - edge).max(px(0.)))
                } else {
                    d.h(px(600.).min(available_height))
                }
            })
            .when(*modal == Modal::Original, |d| {
                d.h(px(760.).min(available_height))
            })
            .when(*modal == Modal::PrintPreview, |d| {
                d.h(px(720.).min(available_height))
            })
            .when(*modal == Modal::AttachmentPreview, |d| {
                d.h(px(attachment_preview::MODAL_HEIGHT).min(available_height))
            })
            .max_h(available_height)
            .rounded(px(radius_xl()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.surface))
            .shadow_2xl()
            .overflow_hidden()
            // A phone shows dialogs as sheets from the bottom edge.
            .when(self.mobile.on, |d| {
                self.mobile_sheet_panel(d, modal, window)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .px_5()
                    .py_3()
                    .flex_shrink_0()
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(c.ts(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .when(*modal == Modal::Settings, |d| {
                        d.child(self.settings_place_controls(cx))
                    })
                    // A phone's sheets say Close in words, as its bars'
                    // Done and Cancel do.
                    .child(if self.mobile.on {
                        self.button(
                            "modal-close",
                            t!("ui-close-sheet"),
                            "",
                            Action::Close,
                            false,
                            cx,
                        )
                        .text_color(rgb(c.accent))
                        .bg(rgb(c.surface))
                    } else {
                        self.button(
                            "modal-close",
                            t!("ui-close-dialog"),
                            "close",
                            Action::Close,
                            false,
                            cx,
                        )
                    }),
            )
            .child(match modal {
                // Settings scrolls its own sections beside a fixed sidebar;
                // the original source scrolls its own lines.
                // A phone's picker keeps its own buttons in view and
                // scrolls only what is between them.
                Modal::Snooze(_) | Modal::FollowUp(_) if self.mobile.on => div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .px(px(mobile::GUTTER))
                    .pt_3()
                    .pb_3()
                    .flex()
                    .flex_col()
                    .child(content)
                    .into_any_element(),
                Modal::Settings
                | Modal::Original
                | Modal::PrintPreview
                | Modal::AttachmentPreview => div()
                    .id("modal-body")
                    .debug_selector(|| "modal-body".into())
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .flex()
                    // A phone's Original stacks its parts; as a row, the
                    // source's longest line set the width.
                    .when(self.mobile.on && *modal == Modal::Original, |d| {
                        d.flex_col()
                    })
                    .child(content)
                    .into_any_element(),
                Modal::Connect => panes::scroll_frame(
                    div()
                        .id("modal-content")
                        .track_scroll(&self.modal_scroll)
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .p_4()
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(content),
                    &self.modal_scroll,
                )
                .into_any_element(),
                _ => panes::scroll_frame(
                    div()
                        .id("modal-content")
                        .track_scroll(&self.modal_scroll)
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .overflow_y_scroll()
                        .p_5()
                        .child(content),
                    &self.modal_scroll,
                )
                .into_any_element(),
            });
        if !self.status.is_empty() && *modal != Modal::Connect {
            panel = panel.child(
                div()
                    .id("modal-status")
                    .max_h(px(48.))
                    .flex_shrink_0()
                    .overflow_y_scroll()
                    .px_5()
                    .pb_3()
                    .text_size(c.ts(12.))
                    .text_color(rgb(if self.error { c.danger } else { c.accent }))
                    .child(self.status.clone()),
            );
        }
        let mut footer = div()
            .flex_shrink_0()
            .flex_wrap()
            .border_t_1()
            .border_color(rgb(c.border))
            .px_5()
            .py_3()
            .flex()
            .items_center()
            .gap_2();
        if matches!(
            modal,
            Modal::Connect
                | Modal::Settings
                | Modal::Snooze(_)
                | Modal::FollowUp(_)
                | Modal::PrintPreview
                | Modal::AttachmentPreview
        ) {
            // These carry their own buttons.
            return self.modal_frame(panel, window, cx);
        } else if let Modal::LinkWarning(url) = modal {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "link-warning-copy",
                    t!("ui-copy-link"),
                    "",
                    Action::CopyText(url.clone()),
                    false,
                    cx,
                ))
                .child(self.button(
                    "link-warning-cancel",
                    t!("ui-go-back"),
                    "",
                    Action::Close,
                    true,
                    cx,
                ))
                .child(
                    self.button(
                        "link-warning-open",
                        t!("ui-open-anyway"),
                        "",
                        Action::OpenUrl(url.clone()),
                        false,
                        cx,
                    )
                    .text_color(rgb(c.danger)),
                );
        } else if let Modal::Confirm(confirm) = modal {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "confirm-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(self.danger_button("confirm-ok", &confirm.label, "", Action::Confirmed, cx));
        } else if let Modal::RemoveAccount(id) = modal {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "remove-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(self.danger_button(
                    "remove-confirm",
                    t!("ui-remove-2"),
                    "",
                    Action::Remove(id.clone()),
                    cx,
                ));
        } else if let Modal::DeleteFolder(id, name) = modal {
            let deleting = self.deleting_folders.contains(&(id.clone(), name.clone()));
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "delete-folder-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(
                    self.danger_button(
                        "delete-folder-confirm",
                        if deleting {
                            t!("ui-deleting")
                        } else {
                            t!("ui-delete-2")
                        },
                        "",
                        Action::ConfirmDeleteFolder(id.clone(), name.clone()),
                        cx,
                    )
                    .when(deleting, |d| d.opacity(0.7)),
                );
        } else if let Modal::Erase(erase) = modal {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "erase-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(self.danger_button(
                    "erase-confirm",
                    match erase {
                        Erase::Mail(_) => t!("ui-delete-2"),
                        Erase::Mailbox(_, Folder::Junk) => t!("ui-empty-spam-2"),
                        Erase::Mailbox(..) => t!("ui-empty-trash-2"),
                    },
                    "",
                    Action::ConfirmErase(erase.clone()),
                    cx,
                ));
        } else if *modal == Modal::Redirect {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "redirect-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(self.button(
                    "redirect-send",
                    t!("redirect-send"),
                    "corner-up-right",
                    Action::SendRedirect,
                    true,
                    cx,
                ));
        } else if *modal == Modal::AbuseReport {
            footer = self.abuse_report_footer(footer, cx);
        } else if let Modal::Local(m) = modal {
            footer = self.local_modal_footer(footer, m, cx);
        } else if *modal == Modal::MailboxSharing {
            footer = self.mailbox_sharing_footer(footer, cx);
        } else if *modal == Modal::PatchSeries {
            footer = self.patch_series_footer(footer, cx);
        } else if matches!(modal, Modal::NewLabel(_)) {
            footer = footer
                .child(div().flex_1())
                .child(self.button(
                    "new-label-cancel",
                    t!("ui-cancel"),
                    "",
                    Action::Close,
                    false,
                    cx,
                ))
                .child(self.button(
                    "new-label-save",
                    t!("ui-add-label"),
                    "",
                    Action::SaveLabel,
                    true,
                    cx,
                ));
        } else if let Modal::PassSignIn(id) = modal {
            // As signing in to a Proton Mail account again: Back past the
            // password, and the step's own button.
            footer = footer.child(div().flex_1());
            if self.proton_stage.is_some() {
                footer = footer.child(self.button(
                    "pass-sign-in-back",
                    if self.connecting {
                        t!("ui-cancel")
                    } else {
                        t!("ui-back")
                    },
                    "",
                    Action::ProtonBack,
                    false,
                    cx,
                ));
            }
            let label = if self.fwd_busy.contains(&format!("pass:{id}")) {
                Some(t!("proton-login-signing-in"))
            } else {
                self.proton_submit_label()
            };
            if let Some(label) = label {
                footer = footer.child(self.button(
                    "pass-sign-in-submit",
                    label,
                    "",
                    Action::SubmitPassSignIn(id.clone()),
                    true,
                    cx,
                ));
            }
        } else if let Modal::Reconnect(id) = modal {
            footer = footer.child(div().flex_1());
            if self.sign_in_retry && !self.connecting {
                footer = footer.child(self.button(
                    "reconnect-retry",
                    t!("ui-try-again"),
                    "",
                    Action::RetrySignIn,
                    false,
                    cx,
                ));
            }
            if self.proton_reconnecting().is_some() && self.proton_stage.is_some() {
                footer = footer.child(self.button(
                    "proton-back",
                    if self.connecting {
                        t!("ui-cancel")
                    } else {
                        t!("ui-back")
                    },
                    "",
                    Action::ProtonBack,
                    false,
                    cx,
                ));
            }
            let proton = self
                .proton_reconnecting()
                .and_then(|_| self.proton_submit_label().map(|l| (l, true)))
                .or_else(|| self.proton_reconnecting().map(|_| ("", false)));
            if proton == Some(("", false)) {
                // A security key alone: its own buttons.
            } else if let Some((label, _)) = proton {
                footer = footer.child(self.button(
                    "reconnect-submit",
                    label,
                    "",
                    Action::SubmitReconnect(id.clone()),
                    true,
                    cx,
                ));
            } else {
                footer = footer.child(self.button(
                    "reconnect-submit",
                    if !self.connecting {
                        t!("ui-sign-in-2")
                    } else if self.sign_in_step == SignInStep::Browser {
                        t!("ui-signing-in")
                    } else {
                        self.sign_in_step.label()
                    },
                    "",
                    Action::SubmitReconnect(id.clone()),
                    true,
                    cx,
                ));
            }
        } else {
            footer = footer.child(div().flex_1()).child(self.button(
                "done",
                t!("ui-done"),
                "",
                Action::Close,
                true,
                cx,
            ));
        }
        panel = panel.child(footer);
        self.modal_frame(panel, window, cx)
    }
    pub(super) fn modal_frame(
        &self,
        panel: Stateful<Div>,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        if self.mobile.on {
            return self.mobile_sheet_frame(panel, window, cx);
        }
        let corners = window::window_corners(window);
        let below_titlebar =
            self.modal == Some(Modal::Settings) && self.settings_place == SettingsPlace::Maximized;
        div()
            .occlude()
            .on_mouse_down(MouseButton::Left, swallow_press)
            .absolute()
            .inset_0()
            .when(below_titlebar, |d| d.top(px(TITLEBAR_HEIGHT)))
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .bg(rgba(SCRIM))
            .flex()
            .items_center()
            .justify_center()
            .p(px(if below_titlebar {
                MAXIMIZED_MARGIN
            } else {
                16.
            }))
            .child(panel.with_animation(
                ("modal-enter", self.anim),
                Animation::new(Duration::from_millis(180)).with_easing(|t| 1. - (1. - t).powi(3)),
                |d, t| d.opacity(t).mt(px((1. - t) * 16.)),
            ))
            .into_any_element()
    }
}
