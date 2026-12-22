use super::*;

impl MailApp {
    pub(super) fn message_list(
        &self,
        single: bool,
        corners: Corners<Pixels>,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let c = self.colors();
        let entity = cx.entity();
        let count = self.visible.len();
        div()
            .flex()
            .flex_col()
            .id("message-list")
            .role(Role::List)
            .aria_label(t!("ui-messages"))
            .debug_selector(|| "message-list".into())
            .flex_1()
            .min_w(px(if single { 0. } else { LIST_MIN }))
            .when(single, |d| d.w_full())
            .min_h_0()
            .h_full()
            .bg(rgb(c.surface))
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .border_r_1()
            .border_color(rgb(c.border))
            .child(self.list_header(count, cx))
            .child(if self.shows_table() {
                self.message_table(count, cx)
            } else if count == 0 {
                self.empty_list(cx)
            } else {
                uniform_list("message-list", count, move |range, _, cx| {
                    entity.update(cx, |this, cx| {
                        this.want_rows(range.clone(), cx);
                        range
                            .map(|i| this.message_row(this.visible[i], cx))
                            .collect::<Vec<_>>()
                    })
                })
                .track_scroll(&self.list_scroll)
                .flex_1()
                .min_h_0()
                .map(|list| panes::scroll_frame(list, &self.list_scroll))
                .into_any_element()
            })
            .when_some(self.catalog_progress(), |d, progress| {
                d.child(
                    div()
                        .id("catalog-progress")
                        .debug_selector(|| "catalog-progress".into())
                        .h(px(34.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .border_t_1()
                        .border_color(rgb(c.border))
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(spinner(12., c.muted))
                        .child(if progress.total == 0 {
                            t!("ui-listing-mail").to_owned()
                        } else {
                            t!(
                                "ui-listing-mail-of",
                                listed = fmt_count(progress.cataloged),
                                total = fmt_count(progress.total)
                            )
                        }),
                )
            })
    }
    /// Accounts the open mailbox is still being fetched from: a sync, a
    /// sign-in retry or a listing in flight. A view (All Accounts, an alias)
    /// lists several accounts, each fetched on its own.
    pub(super) fn fetching_accounts(&self) -> Vec<&Account> {
        if self.account.is_none() || self.folder == Folder::Drafts {
            return vec![];
        }
        let key = self.mailbox().key();
        self.accounts
            .iter()
            .filter(|a| self.shows(&a.id))
            .filter(|a| {
                self.retrying.contains(&a.id)
                    || self.sync_requests.contains(&(a.id.clone(), key.clone()))
                    || self.cataloging.contains(&(a.id.clone(), key.clone()))
            })
            .collect()
    }
    /// Whether the open mailbox may still get mail: its cache is being read
    /// or one of its accounts is being fetched.
    pub(super) fn mailbox_loading(&self) -> bool {
        self.syncing || self.cache_loading || !self.fetching_accounts().is_empty()
    }
    /// Whether the open mailbox is being synced with a server right now.
    /// Listing a large mailbox in the background has its own progress bar
    /// and leaves Refresh available.
    pub(super) fn checking_server(&self) -> bool {
        if self.syncing || self.manual_refresh.iter().any(|(id, _)| self.shows(id)) {
            return true;
        }
        if self.account.is_none() || self.folder == Folder::Drafts {
            return false;
        }
        let key = self.mailbox().key();
        self.sync_requests
            .iter()
            .any(|(id, k)| k == &key && self.shows(id))
    }
    /// Shown accounts whose last fetch of the open mailbox failed, or that
    /// can't sign in.
    pub(super) fn unreachable_accounts(&self) -> Vec<&Account> {
        if self.account.is_none() || self.folder == Folder::Drafts {
            return vec![];
        }
        let source = IssueSource::Sync(self.mailbox().key());
        self.accounts
            .iter()
            .filter(|a| self.shows(&a.id))
            .filter(|a| {
                self.account_blocked(&a.id)
                    || self
                        .account_issues
                        .get(&a.id)
                        .is_some_and(|issues| issues.contains_key(&source))
            })
            .collect()
    }
    /// What an empty list says: an icon (or a spinner), a title, and a
    /// line explaining it.
    pub(super) fn empty_list(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let searching = !Self::value(&self.search, cx).trim().is_empty();
        let loading = self.mailbox_loading();
        let fetching = self.fetching_accounts();
        let shown = self.accounts.iter().filter(|a| self.shows(&a.id)).count();
        let names = |list: &[&Account]| match list {
            [] => String::new(),
            [one] => one.label().to_owned(),
            [first, second] => t!("ui-and", label = first.label(), label2 = second.label()),
            [first, rest @ ..] => t!("ui-and-more", label = first.label(), count = rest.len()),
        };
        let unreachable = if loading {
            vec![]
        } else {
            self.unreachable_accounts()
        };
        let (icon, title, detail): (Option<&str>, String, Option<String>) = if searching {
            if loading {
                (
                    Some("search"),
                    t!("ui-no-results-yet").into(),
                    Some(t!("ui-still-fetching-mail-more-may-match").into()),
                )
            } else {
                (Some("search"), t!("ui-no-results").into(), None)
            }
        } else if self.waiting_open
            && !self.cache_loading
            && self
                .account
                .as_deref()
                .is_some_and(|id| self.waiting_counts(id).0 == 0)
        {
            (
                Some("waiting"),
                t!("ui-nothing-waiting-for-a-reply").into(),
                Some(t!("ui-nothing-waiting-for-a-reply-detail").into()),
            )
        } else if loading {
            let detail = if self.cache_loading && fetching.is_empty() {
                t!("ui-reading-mail-saved-on-this-computer").to_owned()
            } else if let Some(p) = self.catalog_progress().filter(|p| p.total > 0) {
                t!(
                    "ui-listed-of-messages",
                    listed = fmt_count(p.cataloged),
                    total = fmt_count(p.total),
                    count = p.total
                )
            } else if shown > 1 && !fetching.is_empty() {
                t!(
                    "ui-checking-of-accounts",
                    count = fetching.len(),
                    shown = shown,
                    accounts = names(&fetching)
                )
            } else if !fetching.is_empty() {
                t!("ui-checking-for-mail", accounts = names(&fetching))
            } else {
                t!("ui-checking-the-server-for-mail").to_owned()
            };
            (None, t!("ui-fetching-mail").into(), Some(detail))
        } else if !unreachable.is_empty() && !self.quick.criteria.active() {
            (
                Some("warning"),
                t!("ui-couldnt-fetch-mail").into(),
                Some(t!(
                    "ui-couldnt-be-reached-refresh-to-try",
                    accounts = names(&unreachable)
                )),
            )
        } else if self.quick.criteria.active() {
            (Some("filter"), t!("ui-no-matching-mail").into(), None)
        } else if self.shows_categories() && !self.messages.is_empty() {
            // The inbox has mail, in other tabs.
            let (icon, title, detail) = self.empty_tab();
            (Some(icon), title, detail)
        } else if self.folder == Folder::Drafts {
            (Some("compose"), t!("ui-no-drafts").into(), None)
        } else {
            (
                Some(folder_icon(self.folder)),
                t!("ui-no-mail-here").into(),
                None,
            )
        };
        let failed = icon == Some("warning");
        // Nothing passes the Quick Filter: a way to see the mail again.
        let unfilter = icon == Some("filter") && self.quick.criteria.active();
        div()
            .id("empty-list")
            .debug_selector(|| "empty-list".into())
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .p_8()
            .text_size(c.ts(13.))
            .text_color(rgb(c.muted))
            .child(match icon {
                None => spinner(20., c.accent).into_any_element(),
                Some(icon) => icon_el(icon, 28., c.border).into_any_element(),
            })
            .child(
                div()
                    .id("empty-list-title")
                    .debug_selector(|| "empty-list-title".into())
                    .text_color(rgb(if loading { c.text } else { c.muted }))
                    .font_weight(if loading {
                        FontWeight::MEDIUM
                    } else {
                        FontWeight::NORMAL
                    })
                    .child(title),
            )
            .when_some(detail, |d, detail| {
                d.child(
                    div()
                        .id("empty-list-detail")
                        .debug_selector(|| "empty-list-detail".into())
                        .max_w(px(280.))
                        .text_center()
                        .text_size(c.ts(12.))
                        .child(detail),
                )
            })
            .when(failed, |d| {
                d.child(
                    self.button(
                        "empty-list-retry",
                        t!("ui-refresh"),
                        "refresh",
                        Action::Refresh,
                        false,
                        cx,
                    )
                    .h(px(30.))
                    .mt_1(),
                )
            })
            .when(unfilter, |d| {
                d.child(
                    self.button(
                        "empty-list-clear-filters",
                        t!("quick-filter-clear-filters"),
                        "close",
                        Action::QuickFilter(quick_filter::QuickAction::Clear),
                        false,
                        cx,
                    )
                    .h(px(30.))
                    .mt_1(),
                )
            })
            .into_any_element()
    }
    /// Unread messages in the open mailbox: exact from the loaded list when it
    /// holds the whole mailbox, otherwise from the cache's counts.
    pub(super) fn mailbox_unread(&self) -> usize {
        if self.folder == Folder::Drafts {
            return 0;
        }
        let loaded = self.loaded_unread;
        match &self.account {
            Some(id) if !self.folder.is_virtual() => {
                self.unread_for(id, &self.mailbox()).max(loaded)
            }
            _ => loaded,
        }
    }
    pub(super) fn list_header(&self, _count: usize, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let small = |el: Stateful<Div>| el.h(px(28.)).w(px(28.)).rounded(px(radius_sm()));
        let anchor = self.filter_anchor.clone();
        let filtered = self.quick.criteria.active() || !self.list_sort.is_default();
        let unread = self.mailbox_unread();
        let mut header = div()
            .px_3()
            .py(px(8.))
            .border_b_1()
            .border_color(rgb(c.border))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(32.))
                    .gap_1()
                    .pl_1()
                    // The title and its chips take what the buttons leave, shrinking
                    // (and clipped) rather than pushing them out of the list.
                    .child(
                        div()
                            .id("list-title")
                            .debug_selector(|| "list-title".into())
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(match self.local_results_title(cx) {
                                Some(title) => title,
                                None => div()
                                    .min_w(px(36.))
                                    .truncate()
                                    .text_size(c.ts(17.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.mailbox_label())
                                    .into_any_element(),
                            })
                            .when(unread > 0 && self.local_results.is_none(), |d| {
                                d.child(
                                    div()
                                        .id("unread-count")
                                        .flex_shrink_0()
                                        .ml_1()
                                        .px(px(7.))
                                        .h(px(18.))
                                        .flex()
                                        .items_center()
                                        .rounded_full()
                                        .bg(rgb(c.soft))
                                        .text_color(rgb(c.accent))
                                        .text_size(c.ts(11.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(fmt_count(unread))
                                        .tooltip(move |w, cx| {
                                            Tooltip::new(t!(
                                                "ui-unread-3",
                                                shown = fmt_count(unread),
                                                count = unread
                                            ))
                                            .build(w, cx)
                                        }),
                                )
                            })
                            .when_some(self.quick_chip_label(), |d, label| {
                                d.child(
                                    div()
                                        .id("filter-chip")
                                        .debug_selector(|| "filter-chip".into())
                                        // Narrowed down to its ×, never over the buttons.
                                        .min_w(px(30.))
                                        .ml_1()
                                        .px_2()
                                        .h(px(20.))
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .rounded_full()
                                        .border_1()
                                        .border_color(rgb(c.border))
                                        .text_color(rgb(c.muted))
                                        .text_size(c.ts(11.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .cursor_pointer()
                                        .max_w(px(160.))
                                        .child(div().min_w_0().truncate().child(label))
                                        .child(icon_el("close", 10., c.muted))
                                        .tooltip(|w, cx| {
                                            Tooltip::new(t!("ui-clear-filter")).build(w, cx)
                                        })
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.handle(Action::SetFilter(Filter::All), w, cx)
                                        })),
                                )
                            })
                            // Sorted other than newest first: says how, and a
                            // click puts it back.
                            .when(!self.list_sort.is_default(), |d| {
                                let sort = self.list_sort;
                                let label = if sort.field == list_sort::SortField::Date {
                                    sort.direction_label()
                                } else {
                                    sort.field.label()
                                };
                                // Said where the server's order is shown.
                                let tip: SharedString = if self.server_ordered() {
                                    t!(
                                        "list-sort-sorted-by-the-server",
                                        field = sort.field.label(),
                                        direction = sort.direction_label()
                                    )
                                } else {
                                    t!(
                                        "list-sort-sorted-by",
                                        field = sort.field.label(),
                                        direction = sort.direction_label()
                                    )
                                }
                                .into();
                                d.child(
                                    div()
                                        .id("sort-chip")
                                        .debug_selector(|| "sort-chip".into())
                                        .min_w(px(30.))
                                        .max_w(px(160.))
                                        .ml_1()
                                        .px_2()
                                        .h(px(20.))
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .rounded_full()
                                        .border_1()
                                        .border_color(rgb(c.border))
                                        .text_color(rgb(c.muted))
                                        .text_size(c.ts(11.))
                                        .font_weight(FontWeight::MEDIUM)
                                        .cursor_pointer()
                                        .child(div().min_w_0().truncate().child(label))
                                        .child(icon_el("close", 10., c.muted))
                                        .tooltip(move |w, cx| {
                                            Tooltip::new(tip.clone()).build(w, cx)
                                        })
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.handle(
                                                Action::SortList(list_sort::ListSort::default()),
                                                w,
                                                cx,
                                            )
                                        })),
                                )
                            }),
                    )
                    .child(
                        small(self.button(
                            "search-toggle",
                            &shortcuts::tip("@Search", "find-in-message", cx),
                            "search",
                            if self.search_open {
                                Action::CloseSearch
                            } else {
                                Action::OpenSearch
                            },
                            false,
                            cx,
                        ))
                        .when(self.search_open, |d| d.bg(rgb(c.soft))),
                    )
                    .when(self.folder != Folder::Drafts, |d| {
                        d.child(
                            small(self.button(
                                "select-toggle",
                                &if self.selecting {
                                    shortcuts::tip(t!("ui-done-selecting"), "close", cx)
                                } else {
                                    shortcuts::tip_then(
                                        t!("ui-select-messages"),
                                        "select-all",
                                        |keys| t!("ui-key-selects-all", keys = keys),
                                        cx,
                                    )
                                },
                                "select",
                                Action::ToggleSelectMode,
                                false,
                                cx,
                            ))
                            .when(self.selecting, |d| d.bg(rgb(c.soft))),
                        )
                    })
                    .child(
                        small(self.button(
                            "quick-filter-toggle",
                            // `@`: icon only, the name in its tooltip.
                            &shortcuts::tip(
                                &format!("@{}", t!("quick-filter-quick-filter")),
                                "quick-filter",
                                cx,
                            ),
                            "list-filter",
                            Action::QuickFilter(quick_filter::QuickAction::ToggleBar),
                            false,
                            cx,
                        ))
                        .when(self.quick.shown, |d| d.bg(rgb(c.soft))),
                    )
                    .child(
                        small(self.button(
                            "filter",
                            t!("ui-filter-and-sort"),
                            "filter",
                            Action::FilterMenu,
                            false,
                            cx,
                        ))
                        .relative()
                        .when(filtered, |d| d.bg(rgb(c.soft)))
                        .child(
                            canvas(move |bounds, _, _| anchor.set(bounds), |_, _, _, _| {})
                                .absolute()
                                .size_full(),
                        ),
                    )
                    .child(if self.checking_server() {
                        div()
                            .size(px(28.))
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(spinner(15., c.accent))
                            .into_any_element()
                    } else {
                        small(self.button(
                            "refresh",
                            &shortcuts::tip("@Refresh", "refresh", cx),
                            "refresh",
                            Action::Refresh,
                            false,
                            cx,
                        ))
                        .into_any_element()
                    }),
            );
        header = header.children(self.category_tabs(cx));
        header = header.children(self.lens_bar(cx));
        header = header.children(self.quick_filter_bar(cx));
        if self.search_open {
            header = header.child(
                div()
                    .overflow_hidden()
                    .child(
                        div().pt_2().child(
                            field(Input::new(&self.search), c, false)
                                .prefix(icon_el("search", 14., c.muted))
                                .suffix(
                                    div()
                                        .id("search-close")
                                        .size(px(20.))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(radius_xs()))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(c.border)))
                                        .child(icon_el("close", 12., c.muted))
                                        .tooltip(|w, cx| {
                                            Tooltip::new(t!("ui-close-search-esc")).build(w, cx)
                                        })
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.handle(Action::CloseSearch, w, cx)
                                        })),
                                )
                                .h(px(32.))
                                .text_size(c.ts(13.))
                                .bg(rgb(c.bg)),
                        ),
                    )
                    .with_animation(
                        ("search-bar", self.search_anim),
                        Animation::new(Duration::from_millis(200))
                            .with_easing(|t| 1. - (1. - t).powi(3)),
                        |d, t| d.h(px(40. * t)).opacity(t),
                    ),
            );
            // Until something is typed, the fields it can search by.
            if Self::value(&self.search, cx).trim().is_empty()
                && self.current_kept_search().is_none()
            {
                header = header.child(self.search_hints(cx));
            }
            header = header.children(self.server_search_bar(cx));
            header = header.children(self.search_extras(cx));
        }
        if self.selecting {
            header = header.child(
                div()
                    .overflow_hidden()
                    .child(div().pt_2().child(self.selection_bar(cx)))
                    .with_animation(
                        ("selection-bar", self.select_anim),
                        Animation::new(Duration::from_millis(220))
                            .with_easing(|t| 1. - (1. - t).powi(3)),
                        |d, t| d.h(px(46. * t)).opacity(t),
                    ),
            );
        }
        header
    }
    /// Chips that start a search by sender, Reply-To, state and so on.
    pub(super) fn search_hints(&self, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        div()
            .id("search-hints")
            .debug_selector(|| "search-hints".into())
            .pt_2()
            .flex()
            .flex_wrap()
            .gap_1()
            .children(crate::manage::search::OPERATORS.iter().map(|(op, what)| {
                let op = *op;
                let what = *what;
                div()
                    .id(SharedString::from(format!("search-hint-{op}")))
                    .debug_selector(move || format!("search-hint-{op}"))
                    .px_2()
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(c.border))
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.bg)).text_color(rgb(c.accent)))
                    .child(op)
                    .tooltip(move |w, cx| Tooltip::new(what).build(w, cx))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        // Operators that take a value wait for it; flags
                        // search straight away and leave room for more.
                        let query = if op.ends_with(':') {
                            op.to_owned()
                        } else {
                            format!("{op} ")
                        };
                        this.handle(Action::SearchFor(query), w, cx)
                    }))
            }))
    }
    pub(super) fn selection_bar(&self, cx: &Context<Self>) -> impl IntoElement {
        let c = self.colors();
        let n = self.selection.len();
        let all = n > 0 && n >= self.selectable_count();
        let tool = |id: &str, label: &str, icon: &str, change: Change| {
            self.button(
                id.to_owned(),
                label,
                icon,
                Action::ApplySelection(change),
                false,
                cx,
            )
            .h(px(28.))
            .w(px(28.))
            .rounded(px(radius_sm()))
            .bg(rgb(c.soft))
        };
        let any_unread = self
            .messages
            .entries()
            .iter()
            .any(|m| m.unread() && self.selection.contains(&*m.id));
        let all_starred = self
            .messages
            .entries()
            .iter()
            .filter(|m| self.selection.contains(&*m.id))
            .all(|m| m.starred());
        div()
            .min_h(px(38.))
            .py_1()
            .rounded(px(radius_md()))
            .bg(rgb(c.soft))
            .pl_3()
            .pr_1()
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(2.))
            .child(
                div()
                    .id("selection-count")
                    .debug_selector(|| "selection-count".into())
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(c.accent))
                    .child(if n == 0 {
                        t!("ui-pick-messages").to_owned()
                    } else {
                        t!("ui-selected", shown = fmt_count(n), count = n)
                    })
                    .when(n == 0, |d| {
                        d.tooltip(|w, cx| {
                            Tooltip::new(t!("ui-click-messages-to-select-them-shift")).build(w, cx)
                        })
                    }),
            )
            .child(
                div()
                    .id("select-all")
                    .debug_selector(|| "select-all".into())
                    .ml_2()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.accent))
                    .cursor_pointer()
                    .hover(|s| s.opacity(0.7))
                    .child(if all {
                        t!("ui-deselect-all")
                    } else {
                        t!("ui-select-all")
                    })
                    .on_click(cx.listener(|this, _, w, cx| this.handle(Action::SelectAll, w, cx))),
            )
            .child(div().flex_1())
            .when(n > 0, |d| {
                d.child(if any_unread {
                    tool(
                        "bulk-read",
                        t!("ui-mark-as-read-3"),
                        "mail-open",
                        Change::Read(true),
                    )
                } else {
                    tool(
                        "bulk-unread",
                        t!("ui-mark-as-unread-3"),
                        "mail",
                        Change::Read(false),
                    )
                })
                .child(tool(
                    "bulk-star",
                    if all_starred { "@Unstar" } else { "@Star" },
                    if all_starred { "star-filled" } else { "star" },
                    Change::Star(!all_starred),
                ))
                .child(
                    tool(
                        "bulk-archive",
                        "@Archive",
                        "archive",
                        Change::Move(Folder::Archive),
                    )
                    .debug_selector(|| "bulk-archive".into()),
                )
                .child(tool(
                    "bulk-spam",
                    t!("ui-move-to-spam-3"),
                    "spam",
                    Change::Move(Folder::Junk),
                ))
                .child(tool(
                    "bulk-trash",
                    t!("ui-move-to-trash-3"),
                    "trash",
                    Change::Move(Folder::Trash),
                ))
                .child(
                    self.button(
                        "bulk-snooze",
                        t!("ui-snooze-until"),
                        "snooze",
                        Action::SnoozeMenu(vec![]),
                        false,
                        cx,
                    )
                    .h(px(28.))
                    .w(px(28.))
                    .rounded(px(radius_sm()))
                    .bg(rgb(c.soft)),
                )
                // A phone prints one message at a time, from the reader.
                .when(!self.mobile.on, |d| {
                    d.child(
                        self.button(
                            "bulk-print",
                            t!("print-print-selected"),
                            "print",
                            Action::Tools(tools::ToolAction::PrintSelection),
                            false,
                            cx,
                        )
                        .h(px(28.))
                        .w(px(28.))
                        .rounded(px(radius_sm()))
                        .bg(rgb(c.soft)),
                    )
                })
            })
            .child(
                self.button(
                    "select-done",
                    t!("ui-clear-selection-esc"),
                    "close",
                    Action::StopSelecting,
                    false,
                    cx,
                )
                .h(px(28.))
                .w(px(28.))
                .rounded(px(radius_sm()))
                .bg(rgb(c.soft)),
            )
    }
    pub(super) fn message_row(&self, index: usize, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some(m) = self.messages.row(index).filter(|m| !m.pending) else {
            return placeholder_row(self.messages.id(index), c)
                .h(px(self.row_height()))
                .into_any_element();
        };
        let compact = self.org.density == crate::manage::organize::Density::Compact;
        let id = m.id.clone();
        let selected = self.selected.as_ref() == Some(&m.id);
        let checked = self.selection.contains(&m.id);
        let highlighted = selected || checked;
        let star = m.starred;
        // RFC 9979 §7.7: `$new` mail (woken from a snooze) stands out as unread mail does.
        let emphasized = m.unread
            || m.keywords()
                .contains(crate::manage::keywords::Keywords::NEW);
        let drafts = self.folder == Folder::Drafts;
        // RFC 10080 §5: expired mail is drawn quieter, never hidden.
        let expired = reader::expired_now(m);
        let row_group = SharedString::from(format!("row-group-{id}"));
        let lead_group = SharedString::from(format!("lead-group-{id}"));
        let check_fg = c.on_accent;
        let checkbox = div()
            .size(px(20.))
            .rounded_full()
            .border_2()
            .border_color(rgb(if checked { c.accent } else { c.muted }))
            .bg(rgb(if checked { c.accent } else { c.surface }))
            .flex()
            .items_center()
            .justify_center()
            .when(checked, |d| d.child(icon_el("check", 12., check_fg)));
        let check_id = m.id.clone();
        let lead = div()
            .id(SharedString::from(format!("lead-{id}")))
            .debug_selector(|| format!("lead-{id}"))
            .when(!drafts, |d| {
                d.role(Role::CheckBox)
                    .aria_label(t!("ui-select"))
                    .aria_toggled(if checked {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
            })
            .group(lead_group.clone())
            .relative()
            .size(px(36.))
            .flex_shrink_0()
            .child(
                div()
                    .child(sender_picture(
                        &m.initials(),
                        self.sender_mark(m, cx),
                        36.,
                        person_index(&m.from),
                        c,
                    ))
                    .when(self.selecting, |d| d.opacity(0.)),
            )
            .when(!drafts, |d| {
                d.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .flex()
                        .items_center()
                        .justify_center()
                        .bg(rgb(if highlighted { c.soft } else { c.surface }))
                        .when(!self.selecting, |d| {
                            d.opacity(0.)
                                .group_hover(lead_group.clone(), |s| s.opacity(1.))
                        })
                        .child(checkbox),
                )
                .cursor_pointer()
                .tooltip(move |w, cx| {
                    Tooltip::new(if checked {
                        t!("ui-deselect")
                    } else {
                        t!("ui-select")
                    })
                    .build(w, cx)
                })
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
                    cx.stop_propagation();
                    if e.modifiers().shift
                        && let Some(anchor) = this.select_anchor.clone()
                    {
                        this.select_range(&anchor, &check_id, cx);
                    } else {
                        this.handle(Action::ToggleSelected(check_id.clone()), w, cx)
                    }
                }))
            });
        let star_id = m.id.clone();
        // Sent mail names the alias it went out as, in place of the address.
        let sent_alias = self.sent_alias(m);
        // A mailbox kept to its aliases sent it as the alias.
        let mask = self.mask_for(m);
        let author = self
            .row_author(m)
            .filter(|_| sent_alias.is_none() && mask.is_none());
        let sender = match (&mask, &author) {
            (Some(k), _) if k.sent => k.sender(),
            (_, Some(author)) => author.clone(),
            _ => m.sender.to_string(),
        };
        let address =
            (sent_alias.is_none() && !m.from.is_empty() && !m.from.eq_ignore_ascii_case(&sender))
                .then(|| m.from.clone());
        let spoken_row = match &author {
            // The list's address, which the row shows beside the name.
            Some(_) => self.spoken_row(m, &format!("{sender}, {}", m.from)),
            None => self.spoken_row(m, &sender),
        };
        // Tinted with its first colored label's color.
        let (fill, fill_hover) = self.row_fill(m, highlighted);
        div()
            .id(SharedString::from(format!("row-{id}")))
            .debug_selector(|| format!("row-{id}"))
            .role(Role::ListItem)
            .aria_label(spoken_row)
            .aria_selected(selected)
            .aria_position_in_set(index + 1)
            .aria_size_of_set(self.messages.len())
            .group(row_group.clone())
            .relative()
            .h(px(self.row_height()))
            .w_full()
            .pl(px(14.))
            // Room for the list's scrollbar.
            .pr(px(18.))
            .py(px(if compact { 10. } else { 11. }))
            .border_b_1()
            .border_color(rgb(c.border))
            .flex()
            .items_start()
            .gap(px(12.))
            .bg(rgb(fill))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(fill_hover)))
            // A colored label's stripe; a watched conversation's over it.
            .children(self.label_stripe(m))
            .children(self.watch_stripe(m))
            .when(emphasized, |d| {
                d.child(
                    div()
                        .absolute()
                        .left(px(4.))
                        .top(px(26.))
                        .size(px(6.))
                        .rounded_full()
                        .bg(rgb(c.accent)),
                )
            })
            .children(self.list_tree_lead(index, cx))
            .child(lead)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .child(
                        div()
                            .h(px(18.))
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .max_w(relative(0.62))
                                    .truncate()
                                    .text_size(c.ts(13.))
                                    .font_weight(if emphasized {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .when(expired, |d| d.text_color(rgb(c.muted)))
                                    .child(sender),
                            )
                            .children(self.vip_mark(m, 12.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(c.ts(11.))
                                    .text_color(rgb(c.muted))
                                    .children(address)
                                    .when_some(sent_alias, |d, alias| {
                                        d.child(alias_tag(&format!("sent-alias-{id}"), alias, c))
                                    }),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(c.ts(11.))
                                    .text_color(rgb(if emphasized { c.accent } else { c.muted }))
                                    .font_weight(if emphasized {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .child(date_short(m.date)),
                            ),
                    )
                    .child(
                        div()
                            .h(px(18.))
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(c.ts(13.))
                                    .font_weight(if emphasized {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .when(expired, |d| d.text_color(rgb(c.muted)))
                                    .child(
                                        match self
                                            .server_snippet(m)
                                            .and_then(|f| f.subject.as_ref())
                                            .and_then(|f| self.marked_text(m, f))
                                        {
                                            Some(marked) => marked.into_any_element(),
                                            None => self
                                                .hide_codes(m, &m.subject)
                                                .into_owned()
                                                .into_any_element(),
                                        },
                                    ),
                            )
                            .children(self.row_labels(m, 10., label_colors::ROW_CHIPS))
                            .children(self.row_category(m, 10.))
                            .child(self.row_marks(index, m))
                            // Replied to, forwarded (here or in other apps)
                            // and snoozed.
                            .when(m.answered, |d| d.child(icon_el("answered", 13., c.muted)))
                            .when(m.forwarded, |d| d.child(icon_el("forwarded", 13., c.muted)))
                            .when(self.snoozed_until(m).is_some(), |d| {
                                d.child(icon_el("snooze", 13., Hue::Violet.ink(c)))
                            })
                            // Waited on for a reply: overdue ones warn.
                            .when_some(self.follow_up_of(m), |d, f| {
                                let overdue = f.overdue(chrono::Utc::now().timestamp());
                                d.child(icon_el(
                                    "waiting",
                                    13.,
                                    if overdue { c.danger } else { Hue::Blue.ink(c) },
                                ))
                            })
                            .when(self.has_message_note(m), |d| {
                                d.child(icon_el("sticky-note", 13., c.muted))
                            })
                            .when(m.has_attachments(), |d| {
                                d.child(icon_el("paperclip", 13., c.muted))
                            })
                            .when(!drafts, |d| {
                                d.child(
                                    div()
                                        .id(SharedString::from(format!("star-{}", m.id)))
                                        .role(Role::CheckBox)
                                        .aria_label(t!("ui-star-2"))
                                        .aria_toggled(if star {
                                            Toggled::True
                                        } else {
                                            Toggled::False
                                        })
                                        .size(px(20.))
                                        .flex_shrink_0()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .rounded(px(radius_xs()))
                                        .when(!star, |d| {
                                            d.opacity(0.)
                                                .group_hover(row_group.clone(), |s| s.opacity(1.))
                                        })
                                        .hover(move |s| s.bg(rgb(c.border)))
                                        .child(if star {
                                            icon_el("star-filled", 14., organize::star_color(m, c))
                                        } else {
                                            icon_el("star", 14., c.muted)
                                        })
                                        .tooltip(move |w, cx| {
                                            Tooltip::new(if star {
                                                t!("ui-unstar-2")
                                            } else {
                                                t!("ui-star-2")
                                            })
                                            .build(w, cx)
                                        })
                                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                            cx.stop_propagation()
                                        })
                                        .on_click(cx.listener(move |this, _, w, cx| {
                                            cx.stop_propagation();
                                            this.handle(Action::Star(star_id.clone()), w, cx)
                                        })),
                                )
                            }),
                    )
                    .when(!compact, |d| {
                        d.child(
                            div()
                                .h(px(16.))
                                .truncate()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(
                                    match self
                                        .server_snippet(m)
                                        .and_then(|f| f.preview.as_ref())
                                        .and_then(|f| self.marked_text(m, f))
                                    {
                                        Some(marked) => marked.into_any_element(),
                                        None => preview(&self.hide_codes(m, &m.snippet))
                                            .into_any_element(),
                                    },
                                ),
                        )
                    }),
            )
            .map(|row| self.row_interactions(row, m, cx))
            .into_any_element()
    }
    /// What a message's row does, in cards or in the table: dragged onto a
    /// sidebar folder it moves there, right-clicked it offers its menu,
    /// clicked it opens (or, with Shift or ⌘, selects).
    pub(in crate::display) fn row_interactions(
        &self,
        row: Stateful<Div>,
        m: &Mail,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let id = m.id.clone();
        let checked = self.selection.contains(&m.id);
        let drafts = self.folder == Folder::Drafts;
        row.when(!drafts, |d| {
            // Dragged onto a sidebar folder, the row (or the selection
            // it's part of) moves there.
            let ids: Vec<String> = if checked && self.selection.len() > 1 {
                self.selection.iter().cloned().collect()
            } else {
                vec![id.clone()]
            };
            let label = if ids.len() > 1 {
                t!("ui-messages-2", count = ids.len())
            } else {
                self.hide_codes(m, &m.subject).into_owned()
            };
            d.on_drag(
                organize::MailDrag { ids, label },
                move |drag: &organize::MailDrag, offset, _, cx| {
                    cx.new(|_| organize::MailDragPreview {
                        label: drag.label.clone().into(),
                        c,
                        offset,
                    })
                },
            )
        })
        .on_mouse_down(MouseButton::Right, {
            // Built on demand: rows render often, menus open rarely.
            let id = id.clone();
            cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                let entries = this.mail_entries(&id);
                this.open_menu(e.position, entries, cx)
            })
        })
        // The middle button opens it in a new tab, as in a browser.
        .on_mouse_up(MouseButton::Middle, {
            let id = id.clone();
            cx.listener(move |this, _, w, cx| {
                if this.folder != Folder::Drafts {
                    let action = tabs::TabAction::Message(id.clone());
                    this.handle(Action::Tabs(action), w, cx)
                }
            })
        })
        .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
            let modifiers = e.modifiers();
            if this.folder == Folder::Drafts {
                this.handle(Action::Select(id.clone()), w, cx)
            } else if modifiers.shift
                && let Some(anchor) = this.select_anchor.clone().or(this.selected.clone())
            {
                this.select_range(&anchor, &id, cx);
            } else if modifiers.platform || this.selecting {
                if !this.selecting
                    && let Some(open) = this.selected.clone()
                {
                    this.selection.insert(open);
                }
                this.handle(Action::ToggleSelected(id.clone()), w, cx)
            } else {
                this.handle(Action::Select(id.clone()), w, cx);
                // Double-clicking opens a collapsed reader, or else the
                // message in a window of its own.
                if e.click_count() == 2 {
                    if this.reader_collapsed {
                        this.set_reader_collapsed(false, cx);
                    } else if !this.mobile.on {
                        this.handle(Action::OpenWindow(id.clone()), w, cx);
                    }
                }
            }
        }))
    }
    /// What a screen reader says for a message's row, as a person scans
    /// it (the desktop's rows and the phone's).
    pub(super) fn spoken_row(&self, m: &Mail, sender: &str) -> String {
        let mut parts = Vec::new();
        if m.unread {
            parts.push(t!("ui-unread").to_owned());
        }
        if m.starred {
            parts.push(t!("ui-starred").to_owned());
        }
        // The star's color, said as well as shown (RFC 9979 §3.2).
        if let Some(color) = m
            .flag_color()
            .filter(|c| *c != crate::manage::keywords::FlagColor::Red)
        {
            parts.push(organize::color_name(color).to_owned());
        }
        if self.org.is_watched(m) {
            parts.push(t!("organize-watched-conversation").to_owned());
        }
        parts.push(sender.to_owned());
        // Codes hidden as the row shows them: spoken, they reached any
        // app reading the screen (accessibility) in full.
        parts.push(self.hide_codes(m, &m.subject).into_owned());
        parts.extend(self.spoken_labels(m));
        parts.push(date_short(m.date).to_string());
        if m.has_attachments {
            parts.push(t!("ui-has-attachments-2").to_owned());
        }
        if self.has_message_note(m) {
            parts.push(t!("notes-has-a-note").to_owned());
        }
        if reader::expired_now(m) {
            parts.push(t!("reader-expired").to_owned());
        }
        parts.extend(self.spoken_sender_fields(m));
        if !m.snippet.is_empty() {
            parts.push(self.hide_codes(m, &m.snippet).chars().take(140).collect());
        }
        parts.join(", ")
    }
    /// Whether every selected message is `test`; false when none is selected.
    pub(super) fn selection_all(&self, test: impl Fn(&ListEntry) -> bool) -> bool {
        let mut any = false;
        for m in self
            .messages
            .entries()
            .iter()
            .filter(|m| self.selection.contains(&*m.id))
        {
            if !test(m) {
                return false;
            }
            any = true;
        }
        any
    }
    /// Listed messages that can be selected (not placeholders).
    pub(super) fn selectable_count(&self) -> usize {
        self.visible
            .iter()
            .filter(|&&i| !self.messages.entries()[i].pending())
            .count()
    }
    pub(super) fn select_range(&mut self, from: &str, to: &str, cx: &mut Context<Self>) {
        let position = |id: &str| self.visible.iter().position(|&i| self.messages.id(i) == id);
        let (Some(a), Some(b)) = (position(from), position(to)) else {
            return;
        };
        let (a, b) = (a.min(b), a.max(b));
        let ids: Vec<String> = self.visible[a..=b]
            .iter()
            .filter(|&&i| !self.messages.entries()[i].pending())
            .map(|&i| self.messages.id(i).to_owned())
            .collect();
        self.selection.extend(ids);
        self.sync_selecting();
        cx.notify();
    }
}
