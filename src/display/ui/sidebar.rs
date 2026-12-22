use super::*;

impl MailApp {
    pub(super) fn nav_row(
        &self,
        account: &str,
        mailbox: Mailbox,
        label: String,
        icon: &'static str,
        indent: f32,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let active = self.account.as_deref() == Some(account)
            && self.mailbox() == mailbox
            && !self.subs_open
            && !self.summary_open
            && !self.waiting_open;
        let count = self.unread_for(account, &mailbox);
        let entries = self.mailbox_entries(account, mailbox.clone());
        let action = Action::OpenMailbox(account.to_owned(), mailbox.clone());
        let tab_target = (account.to_owned(), mailbox.clone());
        let middle_target = tab_target.clone();
        let selector = format!("nav-{account}-{}", mailbox.key());
        // A server folder is renamed in place, as top folders are.
        let rename = match &mailbox {
            Mailbox::Remote(name) => Some(FolderEdit::Rename(name.clone())),
            Mailbox::Standard(_) => None,
        };
        let editing = rename
            .as_ref()
            .is_some_and(|edit| self.editing_folder(account, edit));
        let saving = rename.as_ref().and_then(|edit| {
            self.folder_saving
                .as_ref()
                .filter(|(a, e, _)| a == account && e == edit)
                .map(|(_, _, name)| name.clone())
        });
        let label_text = label.clone();
        let label_el = if editing {
            self.rename_field()
        } else {
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(c.ts(13.))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .when(saving.is_some(), |d| d.opacity(0.6))
                .child(saving.unwrap_or(label))
                .into_any_element()
        };
        let renamable =
            matches!(&mailbox, Mailbox::Remote(name) if self.folder_deletable(account, name));
        let double = match &mailbox {
            Mailbox::Remote(name) if renamable => {
                Some(Action::RenameRemoteFolder(account.to_owned(), name.clone()))
            }
            _ => None,
        };
        let spoken_nav = match count {
            0 => label_text.clone(),
            1 => t!("ui-1-unread", label_text = label_text),
            n => t!("ui-unread-2", label_text = label_text, n = n),
        };
        div()
            .id(SharedString::from(selector.clone()))
            .debug_selector(|| selector)
            .role(Role::TreeItem)
            .aria_label(spoken_nav)
            .aria_selected(active)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .h(px(30.))
            .pl(px(if self.sidebar_collapsed { 10. } else { 30. } + indent))
            .pr_2()
            .rounded(px(radius_sm()))
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .when(active, |d| d.bg(rgb(c.soft)))
            .hover(move |s| s.bg(rgb(if active { c.soft } else { c.surface })))
            .text_color(rgb(if active { c.text } else { c.muted }))
            .child(icon_el(icon, 16., if active { c.accent } else { c.muted }))
            .child(label_el)
            .when(count > 0, |d| {
                d.child(
                    div()
                        .text_size(c.ts(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(if active { c.accent } else { c.muted }))
                        .child(fmt_count(count)),
                )
            })
            // Messages dragged from the list move here.
            .drag_over::<organize::MailDrag>(move |s, _, _, _| {
                s.bg(rgb(c.soft)).text_color(rgb(c.accent))
            })
            .on_drop({
                let account = account.to_owned();
                let mailbox = mailbox.clone();
                cx.listener(move |this, d: &organize::MailDrag, _, cx| {
                    this.drop_mail(&account, &mailbox, d, cx)
                })
            })
            .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
                if editing {
                    return;
                }
                // Double-clicking a server folder renames it, as with top folders.
                match &double {
                    Some(rename) if e.click_count() >= 2 => this.handle(rename.clone(), w, cx),
                    // ⌘/Ctrl-click opens it in a new tab, as in a browser.
                    _ if e.modifiers().secondary(cx) && !this.mobile.on => {
                        let target = Some(tab_target.clone());
                        this.handle(Action::Tabs(tabs::TabAction::New(target)), w, cx)
                    }
                    _ => this.handle(action.clone(), w, cx),
                }
            }))
            // So does the middle button.
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(move |this, _, w, cx| {
                    if !editing && !this.mobile.on {
                        let target = Some(middle_target.clone());
                        this.handle(Action::Tabs(tabs::TabAction::New(target)), w, cx)
                    }
                }),
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    this.open_menu(e.position, entries.clone(), cx)
                }),
            )
    }
    pub(super) fn sidebar_tree(&self, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let list = div()
            .id("sidebar-accounts")
            .track_scroll(&self.sidebar_scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(2.))
            .px_2()
            .pb_2();
        let mut list = self.tree_list(list, &self.sidebar_scroll, cx);
        list = list.children(self.workspace_switcher(cx));
        // Favorite folders first, above the accounts.
        list = list.children(self.favorites_sidebar(cx));
        let row = Cell::new(0);
        if self.shows_all_mail()
            && let Some(el) = self.view_block(ALL_MAIL, 0, &row, false, cx)
        {
            list = list.child(el);
        }
        let tree = self.shown_tree();
        for el in self.sidebar_nodes(&tree, 0, &row, cx) {
            list = list.child(el);
        }
        #[cfg(feature = "sample-data")]
        if self.accounts.is_empty() {
            for folder in Folder::ALL {
                list = list.child(self.nav_row(
                    "",
                    folder.into(),
                    folder.label().into(),
                    folder_icon(folder),
                    0.,
                    cx,
                ));
            }
        }
        list = list.child(
            div()
                .id("sidebar-add-account")
                .mt_2()
                .h(px(30.))
                .px_2()
                .rounded(px(radius_sm()))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .text_size(c.ts(13.))
                .text_color(rgb(c.muted))
                .hover(move |s| s.bg(rgb(c.surface)).text_color(rgb(c.text)))
                .child(div().size(px(12.)))
                .child(
                    div()
                        .size(px(22.))
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(c.border))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon_el("plus", 12., c.muted)),
                )
                .child(t!("ui-add"))
                .tooltip(|w, cx| {
                    Tooltip::new(t!("ui-add-an-account-folder-or-separator")).build(w, cx)
                })
                .on_click(cx.listener(|this, _, w, cx| this.handle(Action::AddMenu, w, cx))),
        );
        list = list.child(self.app_view_links(false, cx));
        list = list.children(self.control_sidebar(cx));
        list = list.children(self.saved_searches_sidebar(cx));
        list = list.child(self.tree_end("sidebar-end", cx));
        div()
            .flex_1()
            .min_h_0()
            .w(px(self.sidebar_width))
            .flex()
            .flex_col()
            .child(
                div()
                    .px_3()
                    .pt_3()
                    .pb_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        self.button(
                            "compose",
                            t!("ui-compose"),
                            "compose",
                            Action::Compose,
                            true,
                            cx,
                        )
                        .flex_1()
                        .min_w_0()
                        .h(px(38.))
                        .rounded(px(radius_md())),
                    )
                    .child(
                        self.sidebar_toggle(false, cx)
                            .size(px(38.))
                            .rounded(px(radius_md())),
                    ),
            )
            .child(panes::scroll_frame(list, &self.sidebar_scroll))
    }
    pub(super) fn rail_button(
        &self,
        id: String,
        tooltip: String,
        child: AnyElement,
        active: bool,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id(SharedString::from(id))
            .size(px(36.))
            .flex_shrink_0()
            .rounded(px(radius_md()))
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when(active, |d| d.bg(rgb(c.soft)))
            .hover(move |s| s.bg(rgb(if active { c.soft } else { c.surface })))
            .child(child)
            .tooltip(move |w, cx| Tooltip::new(tooltip.clone()).build(w, cx))
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
    }
    pub(super) fn sidebar_rail(&self, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let rail = div()
            .id("sidebar-rail")
            .track_scroll(&self.rail_scroll)
            .flex_1()
            .min_h_0()
            .w(px(SIDEBAR_RAIL))
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .items_center()
            .gap_1()
            .pt_3()
            .when(!self.compact.get(), |d| {
                d.child(
                    self.sidebar_toggle(true, cx)
                        .size(px(36.))
                        .rounded(px(radius_md())),
                )
            })
            .child(
                self.button(
                    "compose",
                    &shortcuts::tip(t!("ui-new-message-2"), "new-message", cx),
                    "compose",
                    Action::Compose,
                    true,
                    cx,
                )
                .size(px(36.))
                .rounded(px(radius_md())),
            )
            .child(div().h(px(1.)).w(px(28.)).my_1().bg(rgb(c.border)));
        let mut rail = self.tree_list(rail, &self.rail_scroll, cx);
        rail = rail.children(self.workspace_rail(cx));
        // Favorite folders first, as in the open sidebar.
        rail = rail.children(self.favorites_rail(cx));
        let row = Cell::new(0);
        if self.shows_all_mail()
            && let Some(el) = self.rail_view(ALL_MAIL, &row, false, cx)
        {
            rail = rail.child(el);
        }
        let tree = self.shown_tree();
        for el in self.rail_nodes(&tree, &row, cx) {
            rail = rail.child(el);
        }
        rail = rail.child(self.app_view_links(true, cx));
        panes::scroll_frame(
            rail.child(
                self.rail_button(
                    "rail-add-account".into(),
                    t!("ui-add-an-account-folder-or-separator").into(),
                    icon_el("plus", 16., c.muted).into_any_element(),
                    false,
                    Action::AddMenu,
                    cx,
                )
                .mt(px(4.)),
            )
            .child(self.tree_end("rail-end", cx)),
            &self.rail_scroll,
        )
        .w(px(SIDEBAR_RAIL))
    }
    pub(super) fn download_status(&self, collapsed: bool, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let d = &self.download;
        if d.total == 0 {
            return div().into_any_element();
        }
        let done = d.total - d.missing;
        let progress = done as f32 / d.total as f32;
        if collapsed {
            let tooltip = if d.missing == 0 {
                t!(
                    "ui-all-messages-downloaded",
                    shown = fmt_count(d.total),
                    count = d.total
                )
            } else {
                t!(
                    "ui-of-downloaded-left",
                    done = fmt_count(done),
                    total = fmt_count(d.total),
                    left = fmt_count(d.missing)
                )
            };
            let inner = if d.missing == 0 {
                icon_el("check", 12., c.accent).into_any_element()
            } else {
                div()
                    .text_size(c.ts(9.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(c.muted))
                    .child(format!("{}", (progress * 100.).floor() as u32))
                    .into_any_element()
            };
            return div()
                .id("download-ring")
                .debug_selector(|| "download-ring".into())
                .flex_shrink_0()
                .w(px(SIDEBAR_RAIL))
                .h(px(56.))
                .flex()
                .items_center()
                .justify_center()
                .border_t_1()
                .border_color(rgb(c.border))
                .child(
                    div()
                        .relative()
                        .size(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(ring(progress, c.border, c.accent).absolute().inset_0())
                        .child(inner),
                )
                .tooltip(move |w, cx| Tooltip::new(tooltip.clone()).build(w, cx))
                .when(d.paused, |el| {
                    el.cursor_pointer().on_click(
                        cx.listener(|this, _, w, cx| this.handle(Action::Download, w, cx)),
                    )
                })
                .into_any_element();
        }
        let mut panel = div()
            .id("download-status")
            .flex_shrink_0()
            .w(px(self.sidebar_width))
            .px_4()
            .py_3()
            .flex()
            .flex_col()
            .gap(px(6.))
            .border_t_1()
            .border_color(rgb(c.border))
            .text_size(c.ts(11.))
            .text_color(rgb(c.muted));
        if d.missing == 0 {
            panel = panel.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("check", 12., c.accent))
                    .child(t!(
                        "ui-messages-downloaded",
                        shown = fmt_count(d.total),
                        count = d.total
                    )),
            );
            return panel.into_any_element();
        }
        panel = panel
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_1()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(c.text))
                            .child(if d.active {
                                t!("ui-downloading")
                            } else if d.paused {
                                t!("ui-download-paused")
                            } else {
                                t!("ui-waiting-to-download")
                            }),
                    )
                    .child(format!("{} / {}", fmt_count(done), fmt_count(d.total))),
            )
            .child(
                div()
                    .h(px(4.))
                    .w_full()
                    .rounded_full()
                    .bg(rgb(c.border))
                    .child(
                        div()
                            .h_full()
                            .w(relative(progress.max(0.02)))
                            .rounded_full()
                            .bg(rgb(c.accent)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .child(div().flex_1().min_w_0().child(t!(
                        "ui-not-downloaded",
                        shown = fmt_count(d.missing),
                        count = d.missing
                    )))
                    .when(d.paused, |row| {
                        row.child(self.link(
                            "download-resume",
                            t!("ui-resume"),
                            Action::Download,
                            cx,
                        ))
                    }),
            );
        panel.into_any_element()
    }
}
