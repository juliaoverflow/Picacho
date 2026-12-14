//! The mailboxes screen: the bottom of the navigation stack, in place of
//! the desktop's sidebar. Every account (and view) with its folders, server
//! folders and subscriptions; a long press on any of them opens the same
//! actions as the sidebar's context menus.
use super::chrome::{Tap, act};
use super::*;

impl MailApp {
    pub(super) fn mobile_mailboxes(
        &mut self,
        insets: Insets,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let mut body = div()
            .id("mobile-mailboxes")
            .debug_selector(|| "mobile-mailboxes".into())
            .track_scroll(&self.mobile.mailboxes_scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .restrict_scroll_to_axis()
            .pl(px(insets.left + GUTTER))
            .pr(px(insets.right + GUTTER))
            .pb_6()
            .flex()
            .flex_col();
        if self.mobile.reordering {
            body = body.child(self.mobile_reorder_list(cx));
        } else {
            body = self.mobile_mailbox_sections(body, cx);
        }
        let settings = self.bar_icon(
            "mobile-settings",
            "settings",
            t!("mobile-mailboxes-settings"),
            Rc::new(
                |this: &mut MailApp, w: &mut Window, cx: &mut Context<MailApp>| {
                    this.mobile_open_settings(w, cx)
                },
            ),
            cx,
        );
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c.bg))
            .child(
                self.nav_bar(
                    "mobile-mailboxes-bar",
                    insets,
                    None,
                    t!("mobile-mailboxes-mailboxes"),
                    None,
                    (!self.mobile.reordering)
                        .then(|| self.palette_button(cx))
                        .into_iter()
                        .chain(self.mobile_reorder_button(cx))
                        .collect(),
                ),
            )
            .child(super::super::panes::scroll_frame(
                body,
                &self.mobile.mailboxes_scroll,
            ))
            .child(self.tool_row(
                "mobile-mailboxes-toolbar",
                insets,
                vec![settings],
                Some(self.mobile_status_line()),
                vec![self.compose_button(cx)],
            ))
            .into_any_element()
    }

    /// Every account (and view) with its folders, then Add Account.
    fn mobile_mailbox_sections(
        &self,
        mut body: Stateful<Div>,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        // The workspace on, to switch from, once there's one.
        if !self.workspaces.list.is_empty() {
            let (name, lead) = match self.workspace() {
                Some(w) => (w.name.clone(), workspaces::badge(w, 24.).into_any_element()),
                None => (
                    t!("workspaces-everything").to_owned(),
                    icon_el("workspace", 22., c.accent).into_any_element(),
                ),
            };
            body = body.child(div().pt_4().child(self.group(vec![
                self.cell(
                    "mobile-workspace",
                    lead,
                    name,
                    Some(t!("workspaces-switch-workspace").to_owned()),
                    true,
                    false,
                    act(Action::Workspaces(workspaces::WsAction::Menu)),
                    cx,
                )
                .into_any_element(),
            ])));
        }
        // The Outbox, while messages sent offline wait there.
        body = body.children(self.mobile_outbox_section(cx));
        // Favorite folders first, as atop the desktop's sidebar.
        body = body.children(self.mobile_favorites_section(cx));
        if self.shows_all_mail() {
            body = body.child(self.mobile_view_section(ALL_MAIL, cx));
        }
        // The sidebar's arrangement: its folders and separators too, so
        // accounts grouped on the desktop stay grouped here.
        let shown = self.shown_tree();
        body = body.children(self.mobile_tree_sections(&shown, cx));
        // Accounts the sidebar's tree doesn't hold yet.
        for (index, a) in self.accounts.iter().enumerate() {
            if !tree::account_order(&self.tree).contains(&a.id) && self.in_workspace(&a.id) {
                body = body.child(self.mobile_account_section(a, index, cx));
            }
        }
        // The sample inbox (development builds) has its folders but no account.
        #[cfg(feature = "sample-data")]
        if self.accounts.is_empty() && !self.messages.is_empty() {
            let rows = Folder::ALL
                .into_iter()
                .map(|f| {
                    self.mobile_folder_cell("", f.into(), f.label().into(), folder_icon(f), 0., cx)
                })
                .collect();
            body = body.child(div().pt_4().child(self.group(rows)));
        }
        // The inbox's VIPs and Screener, while there are VIPs or it's on.
        let mut control = Vec::new();
        if !self.control.vips.is_empty() {
            control.push(
                self.cell(
                    "mobile-open-vips",
                    icon_el("vip", 22., Hue::Amber.ink(c)).into_any_element(),
                    t!("inbox-control-vips"),
                    None,
                    true,
                    false,
                    super::chrome::push(Action::Control(inbox_control::ControlAction::Lens(
                        inbox_control::Lens::Vips,
                    ))),
                    cx,
                )
                .into_any_element(),
            );
        }
        if self.control.screener.enabled {
            control.push(
                self.cell(
                    "mobile-open-screener",
                    icon_el("screener", 22., c.accent).into_any_element(),
                    t!("inbox-control-screener"),
                    None,
                    true,
                    false,
                    super::chrome::push(Action::Control(inbox_control::ControlAction::Lens(
                        inbox_control::Lens::Screener,
                    ))),
                    cx,
                )
                .into_any_element(),
            );
        }
        if !control.is_empty() {
            body = body.child(div().pt_6().child(self.group(control)));
        }
        body = body.children(self.mobile_saved_searches_section(cx));
        let view_icon = |view: calendar_views::AppView| {
            icon_el(view.icon(), 22., view.hue().ink(c)).into_any_element()
        };
        body = body.child(div().pt_6().child(self.group(vec![
            self.cell(
                "mobile-open-calendar",
                view_icon(calendar_views::AppView::Calendar),
                t!("mobile-mailboxes-calendar"),
                None,
                true,
                false,
                super::chrome::push(Action::Calendar(calendar_views::CalAction::Open(
                    calendar_views::AppView::Calendar,
                ))),
                cx,
            )
            .into_any_element(),
            self.cell(
                "mobile-open-tasks",
                view_icon(calendar_views::AppView::Tasks),
                t!("calendar-views-tasks"),
                // Due today or overdue, as the sidebar counts them.
                self.badge(self.tasks_due_now()),
                true,
                false,
                super::chrome::push(Action::Calendar(calendar_views::CalAction::Open(
                    calendar_views::AppView::Tasks,
                ))),
                cx,
            )
            .into_any_element(),
            self.cell(
                "mobile-open-notes",
                view_icon(calendar_views::AppView::Notes),
                t!("notes-notes"),
                None,
                true,
                false,
                super::chrome::push(Action::Calendar(calendar_views::CalAction::Open(
                    calendar_views::AppView::Notes,
                ))),
                cx,
            )
            .into_any_element(),
            self.cell(
                "mobile-open-contacts",
                view_icon(calendar_views::AppView::Contacts),
                t!("mobile-mailboxes-contacts"),
                None,
                true,
                false,
                super::chrome::push(Action::Calendar(calendar_views::CalAction::Open(
                    calendar_views::AppView::Contacts,
                ))),
                cx,
            )
            .into_any_element(),
            self.cell(
                "mobile-open-attachments",
                view_icon(calendar_views::AppView::Attachments),
                t!("attachments-attachments"),
                None,
                true,
                false,
                super::chrome::push(Action::Calendar(calendar_views::CalAction::Open(
                    calendar_views::AppView::Attachments,
                ))),
                cx,
            )
            .into_any_element(),
            self.cell(
                "mobile-open-local-folders",
                view_icon(calendar_views::AppView::LocalFolders),
                t!("local-folders-title"),
                None,
                true,
                false,
                super::chrome::push(Action::Calendar(calendar_views::CalAction::Open(
                    calendar_views::AppView::LocalFolders,
                ))),
                cx,
            )
            .into_any_element(),
            self.cell(
                "mobile-open-search-everything",
                view_icon(calendar_views::AppView::Search),
                t!("everywhere-title"),
                None,
                true,
                false,
                super::chrome::push(Action::Calendar(calendar_views::CalAction::Open(
                    calendar_views::AppView::Search,
                ))),
                cx,
            )
            .into_any_element(),
        ])));
        body = body.child(div().pt_6().child(self.group(vec![
                    self.cell(
                        "mobile-add-account",
                        icon_el("plus", 20., c.accent).into_any_element(),
                        t!("mobile-mailboxes-add-account"),
                        None,
                        false,
                        false,
                        act(Action::Connect),
                        cx,
                    )
                    .into_any_element(),
                ])));
        body
    }

    /// The sidebar's tree as sections: accounts (and views), its folders
    /// as headings that open and close with their accounts under them,
    /// and its separators as rules.
    fn mobile_tree_sections(&self, nodes: &[tree::Node], cx: &Context<Self>) -> Vec<AnyElement> {
        let c = self.colors();
        nodes
            .iter()
            .filter_map(|node| match node {
                tree::Node::Account { id } if fwd::is_view(id) => {
                    Some(self.mobile_view_section(id, cx))
                }
                tree::Node::Account { id } => self
                    .accounts
                    .iter()
                    .enumerate()
                    .find(|(_, a)| &a.id == id)
                    .map(|(index, a)| self.mobile_account_section(a, index, cx)),
                tree::Node::Separator { id } => Some(
                    div()
                        .debug_selector({
                            let id = id.clone();
                            move || format!("mobile-separator-{id}")
                        })
                        .pt_6()
                        .child(div().h(px(1.)).bg(rgb(c.border)))
                        .into_any_element(),
                ),
                tree::Node::Folder { id, name, children } => {
                    let open = self.open(id);
                    let toggle = id.clone();
                    let header = div()
                        .id(SharedString::from(format!("mobile-group-{id}")))
                        .debug_selector({
                            let id = id.clone();
                            move || format!("mobile-group-{id}")
                        })
                        .role(Role::Button)
                        .aria_label(name.clone())
                        .aria_expanded(open)
                        .pt_6()
                        .min_h(px(TOUCH))
                        .flex()
                        .items_center()
                        .gap_2()
                        .cursor_pointer()
                        .child(icon_el(
                            if open { "folder-open" } else { "folder-closed" },
                            20.,
                            c.muted,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(c.muted))
                                .child(name.clone()),
                        )
                        .child(icon_el(
                            if open {
                                "chevron-down"
                            } else {
                                "chevron-right"
                            },
                            18.,
                            c.muted,
                        ))
                        .on_click(self.tap_listener(act(Action::ToggleGroup(toggle)), cx));
                    let inner = self.mobile_tree_sections(children, cx);
                    Some(
                        div()
                            .flex()
                            .flex_col()
                            .child(header)
                            .when(open && !inner.is_empty(), |d| {
                                d.child(
                                    div()
                                        .pl_3()
                                        .border_l_2()
                                        .border_color(rgb(c.border))
                                        .flex()
                                        .flex_col()
                                        .children(inner),
                                )
                            })
                            .into_any_element(),
                    )
                }
            })
            .collect()
    }

    /// Opens Settings at its list of pages.
    pub(super) fn mobile_open_settings(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.handle(Action::Settings, w, cx);
        self.mobile.settings_page = false;
        self.mobile.settings_seen = true;
        self.mobile.settings_last = Some(self.page.clone());
        self.mobile_pushed(cx);
    }

    /// Opens a mailbox and slides its messages in.
    fn mobile_open_mailbox(account: String, mailbox: Mailbox) -> Tap {
        Rc::new(move |this, w, cx| {
            this.mobile.mailboxes = false;
            this.handle(Action::OpenMailbox(account.clone(), mailbox.clone()), w, cx);
            this.mobile_pushed(cx);
        })
    }

    /// A folder's row: its icon, name and unread count.
    fn mobile_folder_cell(
        &self,
        account: &str,
        mailbox: Mailbox,
        label: String,
        icon: &'static str,
        indent: f32,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        // Only beside an open list (a wide screen) is the open one marked.
        let active = self.mobile.split
            && self.account.as_deref() == Some(account)
            && self.mailbox() == mailbox
            && !self.subs_open
            && !self.summary_open
            && !self.waiting_open;
        let count = self.unread_for(account, &mailbox);
        let selector = format!("mobile-nav-{account}-{}", mailbox.key());
        let menu_account = account.to_owned();
        let menu_mailbox = mailbox.clone();
        self.cell(
            selector,
            div()
                .pl(px(indent))
                .child(icon_el(icon, 22., c.accent))
                .into_any_element(),
            label,
            self.badge(count),
            true,
            active,
            Self::mobile_open_mailbox(account.to_owned(), mailbox),
            cx,
        )
        .relative()
        .child(self.press_menu(
            move |this| this.mailbox_entries(&menu_account, menu_mailbox.clone()),
            cx,
        ))
        .into_any_element()
    }

    /// The favorite folders still here, in their order.
    fn mobile_favorites_section(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let rows: Vec<AnyElement> = self
            .org
            .favorites
            .iter()
            .enumerate()
            .filter(|(_, f)| self.place_exists(&f.account, &f.mailbox))
            .map(|(i, f)| {
                let (label, icon) = self.mailbox_title(&f.account, &f.mailbox);
                let label = if self.accounts.len() > 1 || fwd::is_view(&f.account) {
                    format!("{label} · {}", self.owner_title(&f.account))
                } else {
                    label
                };
                let active = self.mobile.split
                    && self.account.as_deref() == Some(f.account.as_str())
                    && self.mailbox() == f.mailbox
                    && self.local_results.is_none()
                    && !self.subs_open
                    && !self.summary_open
                    && !self.waiting_open;
                let (menu_account, menu_mailbox) = (f.account.clone(), f.mailbox.clone());
                self.cell(
                    format!("mobile-favorite-{i}"),
                    icon_el(icon, 22., c.accent).into_any_element(),
                    label,
                    self.badge(self.unread_for(&f.account, &f.mailbox)),
                    true,
                    active,
                    Self::mobile_open_mailbox(f.account.clone(), f.mailbox.clone()),
                    cx,
                )
                .relative()
                .child(self.press_menu(
                    move |this| this.mailbox_entries(&menu_account, menu_mailbox.clone()),
                    cx,
                ))
                .into_any_element()
            })
            .collect();
        if rows.is_empty() {
            return None;
        }
        Some(
            div()
                .pt_4()
                .debug_selector(|| "mobile-favorites".into())
                .child(
                    div()
                        .px_4()
                        .pb_1()
                        .text_size(c.ts(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(c.muted))
                        .child(t!("organize-favorites")),
                )
                .child(self.group(rows))
                .into_any_element(),
        )
    }

    /// Saved searches and virtual folders, each opening its results.
    fn mobile_saved_searches_section(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.org.saved_searches.is_empty() {
            return None;
        }
        let c = self.colors();
        let rows = self
            .org
            .saved_searches
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let tap: Tap = Rc::new(move |this, w, cx| {
                    this.mobile.mailboxes = false;
                    this.handle(
                        Action::Organize(organize::OrgAction::OpenSavedSearch(i)),
                        w,
                        cx,
                    );
                    this.mobile_pushed(cx);
                });
                self.cell(
                    format!("mobile-saved-search-{i}"),
                    icon_el(
                        if s.scoped() {
                            "folder-search"
                        } else {
                            "search"
                        },
                        22.,
                        c.accent,
                    )
                    .into_any_element(),
                    s.name.clone(),
                    self.badge(self.saved_search_count(s)),
                    true,
                    self.mobile.split && self.saved_search_open(s),
                    tap,
                    cx,
                )
                .relative()
                .child(self.press_menu(move |this| this.saved_search_entries(i), cx))
                .into_any_element()
            })
            .collect();
        Some(
            div()
                .pt_6()
                .child(
                    div()
                        .px_4()
                        .pb_1()
                        .text_size(c.ts(12.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(c.muted))
                        .child(t!("organize-saved-searches")),
                )
                .child(self.group(rows))
                .into_any_element(),
        )
    }

    /// The row opening the Outbox, as the desktop's sidebar says what
    /// waits there: messages sent offline, and those the server refused.
    fn mobile_outbox_section(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.outbox_items.is_empty() {
            return None;
        }
        let c = self.colors();
        let failed = self
            .outbox_items
            .iter()
            .filter(|d| !d.send_error.is_empty())
            .count();
        let cell = self.cell(
            "mobile-outbox",
            icon_el("send", 22., if failed > 0 { c.danger } else { c.accent }).into_any_element(),
            t!("outbox-title").to_owned(),
            self.badge(self.outbox_items.len()),
            true,
            false,
            act(Action::Outbox(outbox::OutboxAction::Show)),
            cx,
        );
        Some(
            div()
                .pt_4()
                .child(self.group(vec![cell.into_any_element()]))
                .into_any_element(),
        )
    }

    /// The row opening an account's subscriptions, or every account's.
    fn mobile_subscriptions_cell(&self, id: &str, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        // Only beside an open list (a wide screen) is the open one marked.
        let active = self.mobile.split
            && self.subs_open
            && !self.subs_stream
            && self.account.as_deref() == Some(id);
        self.cell(
            format!("mobile-subscriptions-{id}"),
            icon_el("subscriptions", 22., c.accent).into_any_element(),
            t!("mobile-mailboxes-subscriptions"),
            None,
            true,
            active,
            super::chrome::push(Action::OpenSubscriptions(id.to_owned())),
            cx,
        )
        .into_any_element()
    }

    /// The row opening an account's Reading, or every account's.
    fn mobile_reading_cell(&self, id: &str, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let active = self.mobile.split
            && self.subs_open
            && self.subs_stream
            && self.account.as_deref() == Some(id);
        self.cell(
            format!("mobile-reading-{id}"),
            icon_el("book-open", 22., c.accent).into_any_element(),
            t!("subscriptions-reading"),
            None,
            true,
            active,
            super::chrome::push(Action::OpenReading(id.to_owned())),
            cx,
        )
        .into_any_element()
    }

    /// The row opening the sent mail an account (or every account) waits
    /// on a reply to: there while something is waited on, or it is open.
    fn mobile_waiting_cell(&self, id: &str, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let open = self.waiting_open && self.account.as_deref() == Some(id);
        let (all, overdue) = self.waiting_counts(id);
        if all == 0 && !open {
            return None;
        }
        let account = id.to_owned();
        Some(
            self.cell(
                format!("mobile-waiting-{id}"),
                icon_el("waiting", 22., Hue::Blue.ink(c)).into_any_element(),
                t!("mobile-mailboxes-waiting-for"),
                self.badge(if overdue > 0 { overdue } else { all }),
                true,
                self.mobile.split && open,
                Rc::new(move |this, w, cx| {
                    this.mobile.mailboxes = false;
                    this.handle(Action::OpenWaiting(account.clone()), w, cx);
                    this.mobile_pushed(cx);
                }),
                cx,
            )
            .into_any_element(),
        )
    }

    /// The row opening an account's Summary.
    fn mobile_summary_cell(&self, id: &str, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let active = self.mobile.split && self.summary_open && self.account.as_deref() == Some(id);
        self.cell(
            format!("mobile-summary-{id}"),
            icon_el("summary", 22., c.accent).into_any_element(),
            t!("mobile-mailboxes-summary"),
            None,
            true,
            active,
            super::chrome::push(Action::OpenSummary(id.to_owned())),
            cx,
        )
        .into_any_element()
    }

    /// An account: its picture and name, then its folders.
    fn mobile_account_section(&self, a: &Account, index: usize, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let id = a.id.clone();
        let issue = self
            .account_issues
            .get(&a.id)
            .is_some_and(|issues| !issues.is_empty());
        let mut rows = vec![];
        for folder in Folder::ALL {
            rows.push(self.mobile_folder_cell(
                &a.id,
                folder.into(),
                folder.label().into(),
                folder_icon(folder),
                0.,
                cx,
            ));
            if folder == Folder::Inbox {
                for row in self.folder_rows(&a.id) {
                    if let tree::FolderRow::Folder(f) = row {
                        rows.push(self.mobile_folder_cell(
                            &a.id,
                            Mailbox::Remote(f.name.clone()),
                            f.label.clone(),
                            "folder",
                            12. + f.depth as f32 * 12.,
                            cx,
                        ));
                    }
                }
                rows.push(self.mobile_summary_cell(&a.id, cx));
            }
        }
        if a.provider != Provider::Pop3 {
            rows.push(self.mobile_subscriptions_cell(&id, cx));
            rows.push(self.mobile_reading_cell(&id, cx));
        }
        rows.extend(self.mobile_waiting_cell(&id, cx));
        let menu_id = id.clone();
        let header = div()
            .id(SharedString::from(format!("mobile-account-{id}")))
            .debug_selector({
                let id = id.clone();
                move || format!("mobile-account-{id}")
            })
            .relative()
            .pt_6()
            .pb_2()
            .flex()
            .items_center()
            .gap_3()
            .child(self.account_avatar(a, index, 32.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(a.label().to_owned()),
                    )
                    .when(a.label() != a.email, |d| {
                        d.child(
                            div()
                                .truncate()
                                .text_size(px(13.))
                                .text_color(rgb(c.muted))
                                .child(a.email.clone()),
                        )
                    }),
            )
            // The sidebar's warning: red when the account can't work,
            // yellow when only something didn't, each saying which.
            .when(issue, |d| {
                let critical = self.issues_critical(&id);
                d.child(self.touch_icon_tinted(
                    SharedString::from(format!("mobile-issue-{id}")),
                    "warning",
                    if critical { c.danger } else { c.warning },
                    if critical {
                        t!("accounts-mailbox-needs-attention-show-details")
                    } else {
                        t!("accounts-something-didnt-work-show-details")
                    },
                    super::chrome::push(Action::AccountSettings(id.clone())),
                    cx,
                ))
            })
            .child(self.fold_button(&id, cx))
            .child(self.touch_icon(
                SharedString::from(format!("mobile-account-menu-{id}")),
                "ellipsis",
                t!("mobile-mailboxes-account-actions"),
                Rc::new(
                    move |this: &mut MailApp, w: &mut Window, cx: &mut Context<MailApp>| {
                        let entries = without_folding(this.account_entries(&menu_id, false));
                        this.open_menu_here(entries, w, cx)
                    },
                ),
                cx,
            ));
        div()
            .flex()
            .flex_col()
            .child(header)
            .when(self.open(&id), |d| d.child(self.group(rows)))
            .into_any_element()
    }

    /// All Accounts, or an alias shown as an account of its own.
    fn mobile_view_section(&self, id: &str, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some((title, subtitle, icon)) = self.view_title(id) else {
            return div().into_any_element();
        };
        let mut rows: Vec<AnyElement> = Self::view_folders(id)
            .iter()
            .map(|&folder| {
                self.mobile_folder_cell(
                    id,
                    folder.into(),
                    folder.label().into(),
                    folder_icon(folder),
                    0.,
                    cx,
                )
            })
            .collect();
        // Every account's Summary (after the Inbox) and subscriptions, as
        // the sidebar lists under All Accounts (aliases' views have none of
        // their own).
        if id == ALL_MAIL {
            let inbox = Self::view_folders(id)
                .iter()
                .position(|f| *f == Folder::Inbox)
                .map_or(0, |i| i + 1);
            rows.insert(inbox.min(rows.len()), self.mobile_summary_cell(id, cx));
            rows.push(self.mobile_subscriptions_cell(id, cx));
            rows.push(self.mobile_reading_cell(id, cx));
            rows.extend(self.mobile_waiting_cell(id, cx));
        }
        let menu_id = id.to_owned();
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .pt_6()
                    .pb_2()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .size(px(32.))
                            .rounded_full()
                            .bg(rgb(c.soft))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon_el(icon, 18., c.accent)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(17.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_size(px(13.))
                                    .text_color(rgb(c.muted))
                                    .child(subtitle),
                            ),
                    )
                    .child(self.fold_button(id, cx))
                    .child(self.touch_icon(
                        SharedString::from(format!("mobile-view-menu-{id}")),
                        "ellipsis",
                        t!("mobile-mailboxes-actions"),
                        Rc::new(
                            move |this: &mut MailApp, w: &mut Window, cx: &mut Context<MailApp>| {
                                let entries = without_folding(this.view_entries(&menu_id));
                                this.open_menu_here(entries, w, cx)
                            },
                        ),
                        cx,
                    )),
            )
            .when(self.open(id), |d| d.child(self.group(rows)))
            .into_any_element()
    }

    /// One line on what mail is doing: checking, downloading, or how much
    /// is unread.
    pub(super) fn mobile_status_line(&self) -> AnyElement {
        let c = self.colors();
        let (busy, text) = self.mobile_status();
        div()
            .id("mobile-status")
            .debug_selector(|| "mobile-status".into())
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .justify_center()
            .gap_2()
            .text_size(px(13.))
            .text_color(rgb(c.muted))
            .when(busy, |d| d.child(spinner(13., c.muted)))
            .child(div().truncate().child(text))
            .into_any_element()
    }

    /// What mail is doing, in a few words, and whether it is busy.
    pub(super) fn mobile_status(&self) -> (bool, String) {
        let d = &self.download;
        if self.checking_server() || self.mailbox_loading() {
            (true, t!("mobile-mailboxes-checking-for-mail").to_owned())
        } else if d.total > 0 && d.missing > 0 {
            (
                true,
                t!(
                    "mobile-mailboxes-downloading-of",
                    done = fmt_count(d.total - d.missing),
                    total = fmt_count(d.total)
                ),
            )
        } else if !self.unreachable_accounts().is_empty() {
            (false, t!("mobile-mailboxes-offline").to_owned())
        } else {
            let unread = self.mailbox_unread();
            (
                false,
                if unread > 0 {
                    t!(
                        "mobile-mailboxes-unread",
                        shown = fmt_count(unread),
                        count = unread
                    )
                } else {
                    t!("mobile-mailboxes-up-to-date").to_owned()
                },
            )
        }
    }
}

impl MailApp {
    /// Opens or closes an account's (or view's) folders.
    fn fold_button(&self, id: &str, cx: &Context<Self>) -> AnyElement {
        let open = self.open(id);
        self.touch_icon(
            SharedString::from(format!("mobile-fold-{id}")),
            if open {
                "chevron-down"
            } else {
                "chevron-right"
            },
            if open {
                t!("mobile-mailboxes-hide-folders")
            } else {
                t!("mobile-mailboxes-show-folders")
            },
            act(Action::ToggleAccount(id.to_owned())),
            cx,
        )
        .into_any_element()
    }
}

/// An account's menu without Collapse and Expand: its header has a button
/// for that.
pub(super) fn without_folding(entries: Vec<Entry>) -> Vec<Entry> {
    entries
        .into_iter()
        .filter(|e| {
            !matches!(
                e,
                Entry::Item {
                    action: Action::ToggleAccount(_),
                    ..
                }
            )
        })
        .collect()
}
