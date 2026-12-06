//! Favorite folders, pinned in a section atop the sidebar, and virtual
//! folders: saved searches that look only in some folders ("Unread in
//! these 3 folders"), beside those that search every account's mail
//! (`manage::organize::{FolderRef, SavedSearch}`).
//!
//! A virtual folder lists as Search All Mail on This Device does (the
//! accounts' All Mail, each message once), narrowed to its folders
//! (`organize::SavedOpen::admits`) and then to its search, if it has one.
//! Its unread count is the cache's (`Store::unread_in`), read with the
//! sidebar's other counts, for those that find their folders' unread mail
//! or all of it.
use super::organize::{LocalResults, OrgAction, SavedOpen, VirtualDraft};
use super::*;
use crate::manage::organize::{
    FolderRef, MAX_FAVORITES, MAX_SAVED_SEARCHES, MAX_SCOPE, SavedSearch,
};

/// Each virtual folder's unread mail, by the folders it looks in: those of
/// `scopes` the cache could count. Runs in the background, with the
/// sidebar's other counts.
pub(super) fn count_unread(
    store: &Store,
    scopes: Vec<Vec<FolderRef>>,
) -> HashMap<Vec<FolderRef>, usize> {
    let mut out = HashMap::with_capacity(scopes.len());
    // Inbox mail waiting for its delivery (`manage::delivery`) isn't
    // counted where the scope takes in the inbox (or All Mail), as it
    // isn't listed there.
    let control = crate::manage::inbox_control::InboxControl::load(store);
    let now = chrono::Local::now();
    let holding = control.delivery.active();
    'scopes: for scope in scopes {
        let mut total = 0usize;
        let mut accounts: Vec<&str> = Vec::new();
        for f in &scope {
            if !accounts.contains(&f.account.as_str()) {
                accounts.push(&f.account);
            }
        }
        for account in accounts {
            let mailboxes: Vec<Mailbox> = scope
                .iter()
                .filter(|f| f.account == account)
                .map(|f| f.mailbox.clone())
                .collect();
            let inbox = holding
                && mailboxes
                    .iter()
                    .any(|m| matches!(m, Mailbox::Standard(Folder::Inbox | Folder::All)));
            match store.unread_in(account, &mailboxes) {
                Ok(n) => {
                    let held = if inbox && n > 0 {
                        crate::manage::delivery::held_unread(store, &control, account, &now)
                    } else {
                        0
                    };
                    total = total.saturating_add(n.saturating_sub(held));
                }
                // Shown without a count rather than a wrong one.
                Err(_) => continue 'scopes,
            }
        }
        out.insert(scope, total);
    }
    out
}

impl MailApp {
    /// The folders of the virtual folders the sidebar counts unread mail
    /// in, each set once (`count_unread`).
    pub(super) fn virtual_scopes(&self) -> Vec<Vec<FolderRef>> {
        let mut out: Vec<Vec<FolderRef>> = Vec::new();
        for s in &self.org.saved_searches {
            if s.counts_unread() && !out.contains(&s.folders) {
                out.push(s.folders.clone());
            }
        }
        out
    }

    /// Those of `folders` still here: of an account still set up, and a
    /// server folder it still has. At most `MAX_SCOPE`.
    pub(super) fn present_folders(&self, folders: &[FolderRef]) -> Vec<FolderRef> {
        folders
            .iter()
            .filter(|f| {
                f.searchable()
                    && self.accounts.iter().any(|a| a.id == f.account)
                    && match &f.mailbox {
                        Mailbox::Remote(name) => self
                            .folders
                            .get(&f.account)
                            .is_some_and(|fs| fs.iter().any(|x| &x.name == name)),
                        Mailbox::Standard(_) => true,
                    }
            })
            .take(MAX_SCOPE)
            .cloned()
            .collect()
    }

    /// The folders of the virtual folder whose results are listed (none
    /// when it searches every account's mail, or none is).
    pub(super) fn open_saved_folders(&self) -> Vec<FolderRef> {
        self.local_results
            .as_ref()
            .and_then(|r| r.saved.as_ref())
            .map(|s| s.folders.to_vec())
            .unwrap_or_default()
    }

    /// Lists results on this device: every account's mail, as Search All
    /// Mail on This Device does; for a virtual folder, only its folders'
    /// (read from the cache folder by folder), under its one account or
    /// All Accounts. False when there is no account.
    pub(super) fn show_local_results(
        &mut self,
        back: Option<(String, Mailbox)>,
        saved: Option<SavedOpen>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let mut accounts: Vec<&str> = Vec::new();
        for f in saved.iter().flat_map(|s| s.folders.iter()) {
            if !accounts.contains(&f.account.as_str()) {
                accounts.push(&f.account);
            }
        }
        let account = match accounts.as_slice() {
            [one] => Some((*one).to_owned()),
            _ if self.accounts.len() > 1 => Some(ALL_MAIL.to_owned()),
            _ => self.accounts.first().map(|a| a.id.clone()),
        };
        let Some(account) = account else {
            return false;
        };
        // A virtual folder's list is built from its folders alone.
        let within = saved
            .as_ref()
            .map(|s| s.folders.clone())
            .filter(|f| !f.is_empty());
        self.open_mailbox_within(Some(account), Folder::All.into(), within, w, cx);
        self.local_results = Some(LocalResults { back, saved });
        true
    }

    /// Opens a saved search: its results in every account's mail, or in
    /// the folders it looks in, by its name.
    pub(super) fn open_saved_search(
        &mut self,
        saved: SavedSearch,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let folders = self.present_folders(&saved.folders);
        if saved.scoped() && folders.is_empty() {
            self.notice(t!("organize-virtual-folder-folders-gone"), true, cx);
            return;
        }
        let back = match self.local_results.take() {
            Some(r) => r.back,
            None => self.account.clone().map(|a| (a, self.mailbox())),
        };
        let open = SavedOpen {
            name: saved.name.clone(),
            folders: folders.into(),
        };
        if !self.show_local_results(back, Some(open), w, cx) {
            return;
        }
        if saved.query.is_empty() {
            // Everything in its folders: no search to show.
            Self::set(&self.search, "", w, cx);
            self.filter(cx);
            self.scroll_list_to_top();
        } else {
            if !self.search_open {
                self.search_open = true;
                self.search_anim += 1;
            }
            self.handle(Action::SearchFor(saved.query), w, cx);
        }
    }

    /// Favorites and virtual folders' actions.
    pub(super) fn folders_action(
        &mut self,
        action: OrgAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            OrgAction::MoveSavedSearch(i, by) => {
                let len = self.org.saved_searches.len();
                if i >= len {
                    return;
                }
                let to = i.saturating_add_signed(by).min(len - 1);
                if to == i {
                    return;
                }
                let s = self.org.saved_searches.remove(i);
                self.org.saved_searches.insert(to, s);
                // The editor keeps changing the one it was opened for.
                if let Some(draft) = &mut self.org_ui.vf
                    && let Some(e) = draft.editing
                {
                    draft.editing = Some(if e == i {
                        to
                    } else if i < e && e <= to {
                        e - 1
                    } else if to <= e && e < i {
                        e + 1
                    } else {
                        e
                    });
                }
                self.save_org(cx);
            }
            OrgAction::NewVirtualFolder(seed) => {
                let folders = seed
                    .map(|(account, mailbox)| FolderRef::new(account, mailbox))
                    .filter(|f| !self.present_folders(std::slice::from_ref(f)).is_empty())
                    .into_iter()
                    .collect();
                self.org_ui.vf = Some(VirtualDraft {
                    editing: None,
                    folders,
                });
                Self::set(&self.org_ui.vf_name, "", w, cx);
                Self::set(&self.org_ui.vf_query, "", w, cx);
                self.show_virtual_editor(w, cx);
            }
            OrgAction::EditSavedSearch(i) => {
                let Some(s) = self.org.saved_searches.get(i).cloned() else {
                    return;
                };
                self.org_ui.vf = Some(VirtualDraft {
                    editing: Some(i),
                    folders: s.folders,
                });
                Self::set(&self.org_ui.vf_name, &s.name, w, cx);
                Self::set(&self.org_ui.vf_query, &s.query, w, cx);
                self.show_virtual_editor(w, cx);
            }
            OrgAction::VirtualFolderToggle(f) => {
                let Some(draft) = &mut self.org_ui.vf else {
                    return;
                };
                if let Some(at) = draft.folders.iter().position(|x| *x == f) {
                    draft.folders.remove(at);
                } else if draft.folders.len() >= MAX_SCOPE {
                    self.notice(
                        t!("organize-virtual-folder-too-many-folders", n = MAX_SCOPE),
                        true,
                        cx,
                    );
                } else if f.searchable() {
                    draft.folders.push(f);
                }
                cx.notify();
            }
            OrgAction::SaveVirtualFolder => self.save_virtual_folder(cx),
            OrgAction::CancelVirtualFolder => {
                self.org_ui.vf = None;
                cx.notify();
            }
            OrgAction::ToggleFavorite(account, mailbox) => {
                if !self.org.is_favorite(&account, &mailbox)
                    && self.org.favorites.len() >= MAX_FAVORITES
                {
                    self.notice(
                        t!("organize-too-many-favorites", n = MAX_FAVORITES),
                        true,
                        cx,
                    );
                    return;
                }
                self.org.toggle_favorite(&account, &mailbox);
                self.save_org(cx);
            }
            OrgAction::MoveFavorite(i, by) => {
                if self.org.move_favorite(i, by) {
                    self.save_org(cx);
                }
            }
            OrgAction::RemoveFavorite(i) if i < self.org.favorites.len() => {
                self.org.favorites.remove(i);
                self.save_org(cx);
            }
            _ => {}
        }
    }

    /// Keeps the virtual folder in the editor: a new saved search, or the
    /// one it was opened for.
    fn save_virtual_folder(&mut self, cx: &mut Context<Self>) {
        let Some(draft) = self.org_ui.vf.clone() else {
            return;
        };
        let query = Self::value(&self.org_ui.vf_query, cx).trim().to_owned();
        let mut name = Self::value(&self.org_ui.vf_name, cx).trim().to_owned();
        if draft.folders.is_empty() {
            self.notice(t!("organize-virtual-folder-choose-folders"), true, cx);
            return;
        }
        if name.is_empty() && query.is_empty() {
            name = self.describe_folders(&draft.folders);
        }
        let Some(saved) = (SavedSearch {
            name,
            query,
            folders: draft.folders,
        })
        .cleaned() else {
            self.notice(t!("organize-virtual-folder-choose-folders"), true, cx);
            return;
        };
        match draft.editing {
            Some(i) if i < self.org.saved_searches.len() => self.org.saved_searches[i] = saved,
            _ => {
                if self.org.saved_searches.len() >= MAX_SAVED_SEARCHES {
                    self.notice(t!("organize-too-many-saved-searches"), true, cx);
                    return;
                }
                self.org.saved_searches.push(saved);
            }
        }
        self.org_ui.vf = None;
        self.save_org(cx);
        self.refresh_counts(cx);
        self.notice(t!("organize-saved-its-in-the-sidebar-under"), false, cx);
    }

    /// Settings → Rules & Layout, its virtual folder editor (first) in view.
    fn show_virtual_editor(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.handle(Action::SettingsPage(Page::Organizing), w, cx);
        if !self.reveal_settings_window(cx) && self.modal != Some(Modal::Settings) {
            self.modal = Some(Modal::Settings);
            self.anim += 1;
        }
        self.settings_scroll.set_offset(point(px(0.), px(0.)));
        cx.notify();
    }

    /// A mailbox's name as the sidebar shows it, and its icon.
    pub(super) fn mailbox_title(&self, account: &str, mailbox: &Mailbox) -> (String, &'static str) {
        match mailbox {
            Mailbox::Standard(f) => (f.label().to_owned(), folder_icon(*f)),
            Mailbox::Remote(name) => (self.folder_label(account, name), "folder"),
        }
    }

    /// Whose a mailbox is: an account's name, or a view's (All Accounts,
    /// an alias's).
    pub(super) fn owner_title(&self, account: &str) -> String {
        if let Some(name) = self.account_name(account) {
            return name;
        }
        self.view_title(account)
            .map(|(name, ..)| name)
            .unwrap_or_else(|| account.to_owned())
    }

    /// A short name for some folders: theirs, joined, up to three, then
    /// how many more.
    fn describe_folders(&self, folders: &[FolderRef]) -> String {
        let names: Vec<String> = folders
            .iter()
            .take(3)
            .map(|f| self.mailbox_title(&f.account, &f.mailbox).0)
            .collect();
        let shown = names.join(", ");
        match folders.len().saturating_sub(3) {
            0 => shown,
            more => t!("organize-virtual-folder-and-more", names = shown, n = more),
        }
    }

    /// A folder menu's favorite and virtual folder entries.
    pub(super) fn favorite_entries(&self, account: &str, mailbox: &Mailbox) -> Vec<Entry> {
        let mut out = Vec::new();
        if account.is_empty() {
            return out;
        }
        let favorite = self.org.is_favorite(account, mailbox);
        out.push(entry(
            if favorite {
                t!("organize-remove-from-favorites")
            } else {
                t!("organize-add-to-favorites")
            },
            if favorite { "star-off" } else { "star" },
            Action::Organize(OrgAction::ToggleFavorite(
                account.to_owned(),
                mailbox.clone(),
            )),
        ));
        let here = FolderRef::new(account, mailbox.clone());
        if here.searchable() && self.accounts.iter().any(|a| a.id == account) {
            out.push(entry(
                t!("organize-new-virtual-folder-with-this"),
                "folder-search",
                Action::Organize(OrgAction::NewVirtualFolder(Some((
                    account.to_owned(),
                    mailbox.clone(),
                )))),
            ));
        }
        out
    }

    /// The sidebar's heading for a section of its own.
    fn sidebar_heading(&self, text: &str) -> Div {
        let c = self.colors();
        div()
            .px_2()
            .pb_1()
            .text_size(c.ts(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(c.muted))
            .child(text.to_owned())
    }

    /// The sidebar's Favorites: the favorite folders still here, in their
    /// order, above the accounts.
    pub(super) fn favorites_sidebar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.sidebar_collapsed {
            return None;
        }
        let shown: Vec<(usize, &FolderRef)> = self
            .org
            .favorites
            .iter()
            .enumerate()
            .filter(|(_, f)| self.place_exists(&f.account, &f.mailbox))
            .collect();
        if shown.is_empty() {
            return None;
        }
        let mut list = div()
            .id("sidebar-favorites")
            .debug_selector(|| "sidebar-favorites".into())
            .role(Role::Group)
            .aria_label(t!("organize-favorites-label"))
            .flex()
            .flex_col()
            .gap(px(1.))
            .pt_1()
            .pb_2()
            .child(self.sidebar_heading(t!("organize-favorites")));
        let last = self.org.favorites.len().saturating_sub(1);
        for (i, f) in shown {
            list = list.child(self.favorite_row(i, f, i == 0, i == last, cx));
        }
        Some(list.into_any_element())
    }

    /// The collapsed sidebar's favorites: each a button with its folder's
    /// icon, a dot for unread mail, and its name, whose it is and how much
    /// is unread as its tooltip; then a rule before the accounts.
    pub(super) fn favorites_rail(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let c = self.colors();
        let mut out: Vec<AnyElement> = Vec::new();
        for (i, f) in self.org.favorites.iter().enumerate() {
            if !self.place_exists(&f.account, &f.mailbox) {
                continue;
            }
            let (account, mailbox) = (f.account.clone(), f.mailbox.clone());
            let active = self.account.as_deref() == Some(account.as_str())
                && self.mailbox() == mailbox
                && self.local_results.is_none()
                && !self.subs_open
                && !self.summary_open
                && !self.waiting_open;
            let count = self.unread_for(&account, &mailbox);
            let (label, icon) = self.mailbox_title(&account, &mailbox);
            let named = if self.accounts.len() > 1 || fwd::is_view(&account) {
                format!("{label} · {}", self.owner_title(&account))
            } else {
                label
            };
            let tip = match count {
                0 => named,
                n => t!("ui-unread-2", label_text = named, n = n),
            };
            let entries = self.mailbox_entries(&account, mailbox.clone());
            let selector = format!("rail-favorite-{i}");
            let button = self
                .rail_button(
                    selector.clone(),
                    tip.clone(),
                    div()
                        .relative()
                        .child(icon_el(icon, 18., if active { c.accent } else { c.muted }))
                        .when(count > 0, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .top(px(-2.))
                                    .right(px(-3.))
                                    .size(px(8.))
                                    .rounded_full()
                                    .border_1()
                                    .border_color(rgb(c.bg))
                                    .bg(rgb(c.accent)),
                            )
                        })
                        .into_any_element(),
                    active,
                    Action::OpenMailbox(account.clone(), mailbox.clone()),
                    cx,
                )
                .debug_selector(move || selector)
                .role(Role::TreeItem)
                .aria_label(tip)
                .aria_selected(active)
                .drag_over::<organize::MailDrag>(move |s, _, _, _| s.bg(rgb(c.soft)))
                .on_drop({
                    let (account, mailbox) = (account.clone(), mailbox.clone());
                    cx.listener(move |this, d: &organize::MailDrag, _, cx| {
                        this.drop_mail(&account, &mailbox, d, cx)
                    })
                })
                .on_mouse_down(
                    MouseButton::Right,
                    cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                        this.open_menu(e.position, entries.clone(), cx)
                    }),
                );
            out.push(button.into_any_element());
        }
        if !out.is_empty() {
            out.push(
                div()
                    .debug_selector(|| "rail-favorites-end".into())
                    .h(px(1.))
                    .w(px(28.))
                    .my_1()
                    .bg(rgb(c.border))
                    .into_any_element(),
            );
        }
        out
    }

    fn favorite_row(
        &self,
        i: usize,
        f: &FolderRef,
        first: bool,
        last: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let (account, mailbox) = (f.account.clone(), f.mailbox.clone());
        let active = self.account.as_deref() == Some(account.as_str())
            && self.mailbox() == mailbox
            && self.local_results.is_none()
            && !self.subs_open
            && !self.summary_open
            && !self.waiting_open;
        let count = self.unread_for(&account, &mailbox);
        let (label, icon) = self.mailbox_title(&account, &mailbox);
        // Whose it is, where that could be unclear.
        let owner =
            (self.accounts.len() > 1 || fwd::is_view(&account)).then(|| self.owner_title(&account));
        let spoken = match (&owner, count) {
            (Some(o), 0) => format!("{label}, {o}"),
            (None, 0) => label.clone(),
            (Some(o), n) => format!("{}, {o}", t!("ui-unread-2", label_text = label, n = n)),
            (None, n) => t!("ui-unread-2", label_text = label, n = n),
        };
        let mut entries = self.mailbox_entries(&account, mailbox.clone());
        entries.push(Entry::Separator);
        if !first {
            entries.push(entry(
                t!("organize-sidebar-move-up"),
                "chevron-up",
                Action::Organize(OrgAction::MoveFavorite(i, -1)),
            ));
        }
        if !last {
            entries.push(entry(
                t!("organize-sidebar-move-down"),
                "chevron-down",
                Action::Organize(OrgAction::MoveFavorite(i, 1)),
            ));
        }
        let open = Action::OpenMailbox(account.clone(), mailbox.clone());
        let tab_target = (account.clone(), mailbox.clone());
        let middle_target = tab_target.clone();
        let selector = format!("favorite-{i}");
        div()
            .id(SharedString::from(selector.clone()))
            .debug_selector(move || selector)
            .role(Role::TreeItem)
            .aria_label(spoken)
            .aria_selected(active)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .h(px(30.))
            .pl(px(10.))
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
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_baseline()
                    .gap_1p5()
                    .child(
                        div()
                            .flex_shrink_0()
                            .max_w_full()
                            .truncate()
                            .text_size(c.ts(13.))
                            .font_weight(if active {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .child(label),
                    )
                    .children(owner.map(|o| {
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(11.))
                            .text_color(rgb(c.muted))
                            .child(o)
                    })),
            )
            .when(count > 0, |d| {
                d.child(
                    div()
                        .text_size(c.ts(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(if active { c.accent } else { c.muted }))
                        .child(fmt_count(count)),
                )
            })
            // Messages dragged from the list move here, as onto the
            // folder itself.
            .drag_over::<organize::MailDrag>(move |s, _, _, _| {
                s.bg(rgb(c.soft)).text_color(rgb(c.accent))
            })
            .on_drop({
                let (account, mailbox) = (account.clone(), mailbox.clone());
                cx.listener(move |this, d: &organize::MailDrag, _, cx| {
                    this.drop_mail(&account, &mailbox, d, cx)
                })
            })
            .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
                // ⌘/Ctrl-click opens it in a new tab, as in a browser.
                if e.modifiers().secondary(cx) && !this.mobile.on {
                    let target = Some(tab_target.clone());
                    this.handle(Action::Tabs(tabs::TabAction::New(target)), w, cx)
                } else {
                    this.handle(open.clone(), w, cx)
                }
            }))
            .on_mouse_up(
                MouseButton::Middle,
                cx.listener(move |this, _, w, cx| {
                    if !this.mobile.on {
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

    /// A saved search's unread count, for a virtual folder of unread mail.
    pub(super) fn saved_search_count(&self, s: &SavedSearch) -> usize {
        if !s.counts_unread() {
            return 0;
        }
        self.virtual_unread.get(&s.folders).copied().unwrap_or(0)
    }

    /// Whether saved search `i`'s results are the ones listed.
    pub(super) fn saved_search_open(&self, s: &SavedSearch) -> bool {
        self.local_results
            .as_ref()
            .and_then(|r| r.saved.as_ref())
            .is_some_and(|open| {
                open.name == s.name && open.folders.as_ref() == s.folders.as_slice()
            })
    }

    /// A saved search's menu: open, change, move and remove it.
    pub(super) fn saved_search_entries(&self, i: usize) -> Vec<Entry> {
        let mut entries = vec![
            entry(
                t!("organize-open"),
                "search",
                Action::Organize(OrgAction::OpenSavedSearch(i)),
            ),
            entry(
                t!("organize-edit-saved-search"),
                "pencil",
                Action::Organize(OrgAction::EditSavedSearch(i)),
            ),
        ];
        if i > 0 {
            entries.push(entry(
                t!("organize-sidebar-move-up"),
                "chevron-up",
                Action::Organize(OrgAction::MoveSavedSearch(i, -1)),
            ));
        }
        if i + 1 < self.org.saved_searches.len() {
            entries.push(entry(
                t!("organize-sidebar-move-down"),
                "chevron-down",
                Action::Organize(OrgAction::MoveSavedSearch(i, 1)),
            ));
        }
        entries.push(Entry::Separator);
        entries.push(danger(
            t!("organize-remove-saved-search"),
            "trash",
            Action::Organize(OrgAction::RemoveSavedSearch(i)),
        ));
        entries
    }

    /// Saved searches under the sidebar's mailboxes: those of every
    /// account's mail, and virtual folders of some folders, with their
    /// unread mail where they find unread mail.
    pub(super) fn saved_searches_sidebar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.org.saved_searches.is_empty() {
            return None;
        }
        let c = self.colors();
        let mut list = div()
            .flex()
            .flex_col()
            .gap(px(1.))
            .mt_3()
            .child(self.sidebar_heading(t!("organize-saved-searches")));
        for (i, s) in self.org.saved_searches.iter().enumerate() {
            let name = s.name.clone();
            let count = self.saved_search_count(s);
            let active = self.saved_search_open(s);
            let scoped = s.scoped();
            let tip: SharedString = if scoped {
                let folders = self.describe_folders(&s.folders);
                if s.query.is_empty() {
                    t!("organize-virtual-folder-tip-all", folders = folders).into()
                } else {
                    t!(
                        "organize-virtual-folder-tip",
                        query = s.query.clone(),
                        folders = folders
                    )
                    .into()
                }
            } else {
                s.query.clone().into()
            };
            list = list.child(
                div()
                    .id(SharedString::from(format!("saved-search-{i}")))
                    .debug_selector(move || format!("saved-search-{i}"))
                    .role(Role::TreeItem)
                    .aria_label(if count > 0 {
                        t!("ui-unread-2", label_text = name.clone(), n = count)
                    } else {
                        name.clone()
                    })
                    .aria_selected(active)
                    .h(px(30.))
                    .px_2()
                    .rounded(px(radius_sm()))
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .text_size(c.ts(13.))
                    .when(active, |d| d.bg(rgb(c.soft)))
                    .hover(move |s| s.bg(rgb(if active { c.soft } else { c.surface })))
                    .child(div().size(px(12.)))
                    .child(icon_el(
                        if scoped { "folder-search" } else { "search" },
                        14.,
                        if active { c.accent } else { c.muted },
                    ))
                    .child(div().flex_1().min_w_0().truncate().child(name))
                    .when(count > 0, |d| {
                        d.child(
                            div()
                                .text_size(c.ts(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(if active { c.accent } else { c.muted }))
                                .child(fmt_count(count)),
                        )
                    })
                    .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(Action::Organize(OrgAction::OpenSavedSearch(i)), w, cx)
                    }))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                            let entries = this.saved_search_entries(i);
                            this.open_menu(e.position, entries, cx)
                        }),
                    ),
            );
        }
        Some(list.into_any_element())
    }

    /// Settings' rows of saved searches: each with what it finds and
    /// where, to change or remove; then New Virtual Folder.
    pub(super) fn saved_search_rows(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let act = |a: OrgAction| Action::Organize(a);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let mut rows = Rows::new().when(self.org.saved_searches.is_empty(), |rows| {
            rows.row(small(
                t!("organize-search-then-choose-save-search-beside").into(),
            ))
        });
        for (i, s) in self.org.saved_searches.iter().enumerate() {
            let place = if s.scoped() {
                t!(
                    "organize-virtual-folder-in",
                    folders = self.describe_folders(&s.folders)
                )
            } else {
                t!("organize-saved-search-everywhere").to_owned()
            };
            let what = if s.query.is_empty() {
                t!("organize-virtual-folder-everything").to_owned()
            } else {
                s.query.clone()
            };
            rows = rows.row(
                div()
                    .id(SharedString::from(format!("saved-row-{i}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(200.))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .text_size(c.ts(13.))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .truncate()
                                    .child(s.name.clone()),
                            )
                            .child(div().truncate().child(what))
                            .child(small(place)),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(self.button(
                                format!("edit-saved-{i}"),
                                t!("organize-edit-saved-search"),
                                "pencil",
                                act(OrgAction::EditSavedSearch(i)),
                                false,
                                cx,
                            ))
                            .child(self.button(
                                format!("remove-saved-{i}"),
                                "@Remove",
                                "trash",
                                act(OrgAction::RemoveSavedSearch(i)),
                                false,
                                cx,
                            )),
                    ),
            );
        }
        if self.org_ui.vf.is_none() && !self.accounts.is_empty() {
            rows = rows.row(div().flex().child(self.button(
                "new-virtual-folder",
                t!("organize-new-virtual-folder"),
                "folder-search",
                act(OrgAction::NewVirtualFolder(None)),
                false,
                cx,
            )));
        }
        rows
    }

    /// Settings' rows of favorite folders: each to move or remove.
    pub(super) fn favorite_rows(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let act = |a: OrgAction| Action::Organize(a);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let mut rows = Rows::new().when(self.org.favorites.is_empty(), |rows| {
            rows.row(small(t!("organize-favorites-empty").into()))
        });
        let last = self.org.favorites.len().saturating_sub(1);
        for (i, f) in self.org.favorites.iter().enumerate() {
            let (label, icon) = self.mailbox_title(&f.account, &f.mailbox);
            let here = self.place_exists(&f.account, &f.mailbox);
            let owner = if here {
                self.owner_title(&f.account)
            } else {
                t!("organize-favorite-not-here").to_owned()
            };
            rows = rows.row(
                div()
                    .id(SharedString::from(format!("favorite-row-{i}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(icon_el(icon, 16., c.muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(160.))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .text_size(c.ts(13.))
                            .child(div().truncate().child(label))
                            .child(small(owner)),
                    )
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .when(i > 0, |d| {
                                d.child(self.button(
                                    format!("favorite-up-{i}"),
                                    t!("organize-move-up"),
                                    "chevron-up",
                                    act(OrgAction::MoveFavorite(i, -1)),
                                    false,
                                    cx,
                                ))
                            })
                            .when(i < last, |d| {
                                d.child(self.button(
                                    format!("favorite-down-{i}"),
                                    t!("organize-favorite-move-down"),
                                    "chevron-down",
                                    act(OrgAction::MoveFavorite(i, 1)),
                                    false,
                                    cx,
                                ))
                            })
                            .child(self.button(
                                format!("remove-favorite-{i}"),
                                "@Remove",
                                "trash",
                                act(OrgAction::RemoveFavorite(i)),
                                false,
                                cx,
                            )),
                    ),
            );
        }
        rows
    }

    /// The virtual folder editor: its name, its search, and the folders it
    /// looks in, each account's as chips to choose.
    pub(super) fn virtual_folder_editor(&self, cx: &Context<Self>) -> Option<Div> {
        let draft = self.org_ui.vf.as_ref()?;
        let c = self.colors();
        let act = |a: OrgAction| Action::Organize(a);
        let mut rows = Rows::new()
            .row(
                self.setting(
                    t!("organize-virtual-folder-name-label"),
                    "",
                    div()
                        .debug_selector(|| "virtual-folder-name".into())
                        .child(field(Input::new(&self.org_ui.vf_name), c, false)),
                ),
            )
            .row(
                self.setting(
                    t!("organize-virtual-folder-query-label"),
                    t!("organize-virtual-folder-query-caption"),
                    div()
                        .debug_selector(|| "virtual-folder-query".into())
                        .child(field(Input::new(&self.org_ui.vf_query), c, false)),
                ),
            );
        let mut folders = div().flex().flex_col().gap_3();
        for a in &self.accounts {
            let mut choices: Vec<(Mailbox, String)> = Folder::ALL
                .into_iter()
                .filter(|f| *f != Folder::Drafts)
                .map(|f| (Mailbox::Standard(f), f.label().to_owned()))
                .collect();
            if let Some(remote) = self.folders.get(&a.id) {
                choices.extend(remote.iter().map(|f| {
                    (
                        Mailbox::Remote(f.name.clone()),
                        crate::sync::transport::decode_name(&f.name),
                    )
                }));
            }
            let chips = choices.into_iter().map(|(mailbox, label)| {
                let f = FolderRef::new(a.id.clone(), mailbox);
                let on = draft.folders.contains(&f);
                let selector = format!("vf-chip-{}-{}", a.id, f.mailbox.key());
                div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector)
                    .role(Role::CheckBox)
                    .aria_label(label.clone())
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .max_w_full()
                    .px_2()
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .gap_1()
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(if on { c.accent } else { c.border }))
                    .bg(rgb(if on { c.soft } else { c.surface }))
                    .text_size(c.ts(12.))
                    .text_color(rgb(if on { c.accent } else { c.muted }))
                    .cursor_pointer()
                    .when(on, |d| d.child(icon_el("check", 11., c.accent)))
                    .child(div().min_w_0().truncate().child(label))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(act(OrgAction::VirtualFolderToggle(f.clone())), w, cx)
                    }))
            });
            folders = folders.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(a.label().to_owned()),
                    )
                    .child(div().flex().flex_wrap().gap_1().children(chips)),
            );
        }
        let chosen = draft.folders.len();
        rows = rows.row(self.setting(
            t!("organize-virtual-folder-folders"),
            &if chosen == 0 {
                t!("organize-virtual-folder-folders-caption").to_owned()
            } else {
                t!("organize-virtual-folder-folders-chosen", n = chosen)
            },
            folders,
        ));
        rows = rows.row(
            div()
                .flex()
                .justify_end()
                .gap_2()
                .child(self.button(
                    "virtual-folder-cancel",
                    t!("organize-cancel"),
                    "",
                    act(OrgAction::CancelVirtualFolder),
                    false,
                    cx,
                ))
                .child(self.button(
                    "virtual-folder-save",
                    t!("organize-virtual-folder-save"),
                    "",
                    act(OrgAction::SaveVirtualFolder),
                    true,
                    cx,
                )),
        );
        Some(
            div()
                .debug_selector(|| "virtual-folder-editor".into())
                .child(self.settings_group(
                    if draft.editing.is_some() {
                        t!("organize-edit-virtual-folder")
                    } else {
                        t!("organize-new-virtual-folder-title")
                    },
                    rows,
                )),
        )
    }
}
