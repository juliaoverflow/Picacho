//! The daily digest in the window (see `manage::summarize::digest`), in
//! each inbox's Summary (All Accounts' for every inbox's digest): a Daily
//! digest widget beside Packages and Receipts with the latest digest, and
//! its page (View More, or a digest's notification) with when the inbox's
//! digests are written (its schedules: times and periods), the digests of
//! the last days to choose from, and building one now (Write One Now) or
//! again (Write It Again: one whose model lines were left templates for
//! lack of time, as iOS's background refresh may leave it, or one kept in
//! memory only by a process gone since). Digests due are built while the
//! window is open too (`digest_tick`).
//!
//! What a digest shows is display text, a line at a time: nothing in it
//! is a link or a control but the line itself, which opens the thread it
//! tells of (`DigestAction::Open`, through `open_notified`, as a
//! notification's tap would). Builds run off the window's thread, one at
//! a time, and can be stopped.
use super::summarize::SummaryAction;
use super::*;
use crate::manage::summarize::digest::{
    self, Digest, DigestId, Item, Kept, Length, Link, Options, Schedule,
};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum DigestAction {
    /// Shows this digest, of those kept.
    Show(DigestId),
    /// Opens the thread a line tells of.
    Open(Link),
    /// Builds today's digest so far now, of the inbox the shown digest is
    /// of (every inbox's otherwise).
    BuildNow,
    /// Builds this digest again.
    Rebuild(DigestId),
    /// Stops the build running.
    Stop,
    /// Opens the menu of the digests kept, to show one.
    DaysMenu,
    /// Shows the Customize panel (when it's written, what it holds), or
    /// hides it.
    Customize(bool),
    /// Keeps how the open Summary's digests are put together and announced.
    SetOptions(Options),
    /// Opens the open Summary's inbox (where the conversations a digest
    /// leaves out are).
    OpenInbox,
}

/// The digests as the window has them.
#[derive(Default)]
pub(super) struct Digests {
    /// Those kept, newest first (`digest::kept`).
    pub(super) list: Vec<Kept>,
    /// The one shown (the newest, unless chosen).
    pub(super) shown: Option<DigestId>,
    /// Read since the page last opened.
    pub(super) loaded: bool,
    loading: bool,
    /// A build the person asked for (or the page's own, of a digest left
    /// partial), and its flag.
    pub(super) building: Option<(DigestId, Arc<AtomicBool>)>,
    /// The window building digests due, and its flag.
    due: Option<Arc<AtomicBool>>,
    /// Digests written again on opening already (once each).
    finished: HashSet<DigestId>,
    pub(super) error: Option<String>,
    /// Each inbox's options (`digest::all_options`), read with the list.
    pub(super) options: BTreeMap<String, Options>,
    /// The Customize panel is open on the page.
    pub(super) customize: bool,
}

impl Digests {
    /// Stops what's being built (the window retires, summaries go off).
    pub(super) fn stop(&mut self) {
        if let Some((_, cancel)) = self.building.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        if let Some(cancel) = self.due.take() {
            cancel.store(true, Ordering::Relaxed);
        }
    }

    /// The digest shown of those of `scopes`: the one chosen, else the
    /// newest.
    pub(super) fn current(&self, scopes: &[String]) -> Option<&Kept> {
        let of = |k: &&Kept| scopes.contains(&k.id.scope);
        self.shown
            .as_ref()
            .and_then(|id| self.list.iter().filter(of).find(|k| &k.id == id))
            .or_else(|| self.list.iter().find(of))
    }
}

impl Digests {
    /// The newest digest kept of `scopes` (the widget's, whichever the
    /// page shows).
    pub(super) fn latest(&self, scopes: &[String]) -> Option<&Kept> {
        self.list.iter().find(|k| scopes.contains(&k.id.scope))
    }
}

/// Lines of the latest digest the Summary's widget shows at most.
const WIDGET_LINES: usize = 4;

/// When a digest of `id` built again ends: now for today's, else when it
/// was built (yesterday's whole day is the day's anyway).
fn rebuild_until(id: &DigestId, built: Option<i64>) -> i64 {
    let now = chrono::Utc::now().timestamp();
    if id.day == chrono::Local::now().date_naive() {
        now
    } else {
        built.unwrap_or(now)
    }
}

impl MailApp {
    pub(super) fn digest_action(
        &mut self,
        action: DigestAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            DigestAction::Show(id) => self.digests.shown = Some(id),
            DigestAction::Open(link) => {
                // The Summary gives way to the thread, in its inbox.
                self.open_notified(
                    crate::display::notify::Target {
                        account: link.account,
                        mailbox: Folder::Inbox.into(),
                        message: Some(link.id),
                        messages: Vec::new(),
                        action: None,
                        join: None,
                        link: None,
                        reminder: None,
                    },
                    w,
                    cx,
                );
            }
            DigestAction::BuildNow => {
                let Some((scope, _)) = self.digest_scopes() else {
                    return;
                };
                let id = DigestId {
                    scope,
                    day: chrono::Local::now().date_naive(),
                    period: digest::Period::Today,
                };
                self.rebuild_digest(id, chrono::Utc::now().timestamp(), cx);
            }
            DigestAction::Rebuild(id) => {
                let built = self
                    .digests
                    .list
                    .iter()
                    .find(|k| k.id == id)
                    .map(|k| k.built);
                let until = rebuild_until(&id, built);
                self.rebuild_digest(id, until, cx);
            }
            DigestAction::Stop => {
                if let Some((_, cancel)) = self.digests.building.take() {
                    cancel.store(true, Ordering::Relaxed);
                }
            }
            DigestAction::DaysMenu => self.digest_days_menu(w, cx),
            DigestAction::Customize(open) => self.digests.customize = open,
            DigestAction::SetOptions(options) => {
                let Some((_, scopes)) = self.digest_scopes() else {
                    return;
                };
                for scope in &scopes {
                    self.digests.options.insert(scope.clone(), options);
                }
                if let Err(e) = digest::set_options(&self.backend.store, &scopes, options) {
                    self.notice(format!("{e:#}"), true, cx);
                }
            }
            DigestAction::OpenInbox => {
                if let Some(id) = self.account.clone().filter(|_| self.summary_open) {
                    self.open_mailbox(Some(id), Folder::Inbox.into(), w, cx);
                }
            }
        }
        cx.notify();
    }

    /// The digests the open Summary shows, while one is open: the scope
    /// its new schedules and Write One Now are for (an account's id, or ""
    /// for All Accounts'), and every scope it shows. An account's shows
    /// every inbox's digests too where there's no All Accounts to show
    /// them (one account, or All Accounts hidden): they are its own.
    pub(super) fn digest_scopes(&self) -> Option<(String, Vec<String>)> {
        let id = self.account.as_deref().filter(|_| self.summary_open)?;
        if id == fwd::ALL_MAIL {
            return Some((String::new(), vec![String::new()]));
        }
        if !self.accounts.iter().any(|a| a.id == id) {
            return None;
        }
        let mut scopes = vec![id.to_owned()];
        if !self.shows_all_mail() {
            scopes.push(String::new());
        }
        Some((id.to_owned(), scopes))
    }

    /// Opens the Summary's Daily digest page of `scope` (an account's id,
    /// or "" for every inbox: All Accounts', or the first account's where
    /// it isn't shown), showing `id` (a notification's) or the newest.
    pub(super) fn open_digest(
        &mut self,
        scope: &str,
        id: Option<DigestId>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let summary = if scope.is_empty() && self.shows_all_mail() {
            Some(fwd::ALL_MAIL.to_owned())
        } else {
            digest::target_account(scope, &self.accounts)
        };
        let Some(summary) = summary else {
            return;
        };
        self.app_view = None;
        self.open_summary(summary, w, cx);
        if id.is_some() {
            self.digests.shown = id;
        }
        self.handle(Action::SummaryDigest(true), w, cx);
        if self.mobile.on {
            self.mobile.mailboxes = false;
            self.mobile_pushed(cx);
        }
    }

    /// Reads the digests kept, off the window's thread; then writes again
    /// the one shown where it was left partial (once).
    pub(super) fn load_digests(&mut self, cx: &mut Context<Self>) {
        if self.digests.loading {
            return;
        }
        self.digests.loading = true;
        self.task(
            cx,
            |b| Ok((digest::kept(&b.store), digest::all_options(&b.store))),
            |this, result, cx| {
                this.digests.loading = false;
                this.digests.loaded = true;
                match result {
                    Ok((list, options)) => {
                        this.digests.list = list;
                        this.digests.options = options;
                    }
                    Err(e) => this.digests.error = Some(format!("{e:#}")),
                }
                if this
                    .digests
                    .shown
                    .as_ref()
                    .is_some_and(|id| !this.digests.list.iter().any(|k| &k.id == id))
                {
                    this.digests.shown = None;
                }
                this.finish_shown_digest(cx);
            },
        );
    }

    /// Writes the shown digest again where its model lines were left
    /// templates, or it was kept in memory by a process gone since: once
    /// per digest, while summaries are on and nothing else is built.
    fn finish_shown_digest(&mut self, cx: &mut Context<Self>) {
        if !self.summarizing.on || !self.summary_digest || self.digests.building.is_some() {
            return;
        }
        let Some((_, scopes)) = self.digest_scopes() else {
            return;
        };
        let Some(kept) = self.digests.current(&scopes) else {
            return;
        };
        let partial = kept.digest.as_ref().is_none_or(|d| !d.complete);
        if !partial || self.digests.finished.contains(&kept.id) {
            return;
        }
        let id = kept.id.clone();
        let until = rebuild_until(&id, Some(kept.built));
        self.digests.finished.insert(id.clone());
        self.rebuild_digest(id, until, cx);
    }

    /// Builds digest `id` (of mail before `until`) again, off the window's
    /// thread, stopping any other the person asked for; shows it once built.
    fn rebuild_digest(&mut self, id: DigestId, until: i64, cx: &mut Context<Self>) {
        if !self.summarizing.on {
            return;
        }
        if let Some((_, cancel)) = self.digests.building.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.digests.building = Some((id.clone(), cancel.clone()));
        self.digests.error = None;
        let flag = cancel.clone();
        let target = id.clone();
        cx.notify();
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        digest::rebuild(&backend, target, until, &flag)
                            .map(|d| (d, digest::kept(&backend.store)))
                    }))
                    .unwrap_or_else(|_| {
                        Err(anyhow::anyhow!(t!(
                            "ui-something-went-wrong-while-doing-this"
                        )))
                    })
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let current = this
                    .digests
                    .building
                    .as_ref()
                    .is_some_and(|(_, c)| Arc::ptr_eq(c, &cancel));
                if current {
                    this.digests.building = None;
                }
                match result {
                    Ok((built, list)) => {
                        this.digests.list = list;
                        this.digests.shown = Some(built.id());
                    }
                    Err(e) if crate::manage::summarize::stopped(&e) => {}
                    Err(e) => {
                        this.digests.error =
                            Some(t!("summarize-digest-couldnt", error = format!("{e:#}")))
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Builds the digests due while the window is open (the background
    /// builds them otherwise), off the window's thread, and announces each
    /// as the background would. From the window's regular timer.
    pub(super) fn digest_tick(&mut self, cx: &mut Context<Self>) {
        if self.retired
            || !self.summarizing.on
            || !self.summarizing.digest
            || self.digests.due.is_some()
        {
            return;
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.digests.due = Some(cancel.clone());
        let flag = cancel.clone();
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let built = cx
                .background_executor()
                .spawn(async move {
                    // Asked first, so most ticks build nothing and touch
                    // no model.
                    if digest::due(&backend.store, chrono::Local::now()).is_empty() {
                        return 0;
                    }
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        digest::run_due(&backend, digest::Budget::STEADY, &flag, &|d| {
                            digest::announce_with(
                                &backend.store,
                                d,
                                &crate::display::notify::announce,
                            )
                        })
                    }))
                    .unwrap_or(0)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if this
                    .digests
                    .due
                    .as_ref()
                    .is_some_and(|c| Arc::ptr_eq(c, &cancel))
                {
                    this.digests.due = None;
                }
                if built > 0 && this.summary_open {
                    this.load_digests(cx);
                } else if built > 0 {
                    this.digests.loaded = false;
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The open Summary's options: how its digests are put together.
    fn digest_options(&self, scope: &str) -> Options {
        self.digests.options.get(scope).copied().unwrap_or_default()
    }

    /// The menu of the digests kept of the open Summary, newest first.
    fn digest_days_menu(&mut self, w: &Window, cx: &mut Context<Self>) {
        let Some((scope, scopes)) = self.digest_scopes() else {
            return;
        };
        let shown = self.digests.current(&scopes).map(|k| k.id.clone());
        let entries = self
            .digests
            .list
            .iter()
            .filter(|k| scopes.contains(&k.id.scope))
            .map(|k| {
                let mut label = format!("{} · {}", day_title(&k.id), digest::day_label(&k.id));
                if k.id.scope != scope {
                    label = format!("{label} ({})", t!("summarize-digest-all-inboxes"));
                }
                Entry::Item {
                    label: label.into(),
                    icon: "",
                    action: Action::Digest(DigestAction::Show(k.id.clone())),
                    checked: shown.as_ref() == Some(&k.id),
                    danger: false,
                    swatch: None,
                }
            })
            .collect();
        self.open_menu_here(entries, w, cx);
    }

    /// One line of a digest: its text (the VIP's mark, else a dot, before
    /// it), opening its thread; `clamp` lines at most where given (the
    /// widget's).
    fn digest_line(
        &self,
        id: String,
        item: &Item,
        clamp: Option<usize>,
        tinted: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let hover = if tinted { c.surface } else { c.soft };
        let action = Action::Digest(DigestAction::Open(item.link.clone()));
        let selector = id.clone();
        let group = SharedString::from(format!("{id}-row"));
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .group(group.clone())
            .role(Role::Link)
            .aria_label(item.text.clone())
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .px_3()
            .py(px(if clamp.is_some() { 6. } else { 9. }))
            .when(c.touch, |d| d.min_h(px(mobile::TOUCH)))
            .flex()
            .items_start()
            .gap(px(10.))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(hover)))
            .text_size(c.ts(13.))
            .line_height(relative(1.45))
            .child(
                div()
                    .w(px(14.))
                    .h(px(19.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .map(|d| {
                        if item.vip {
                            d.id("digest-vip")
                                .role(Role::Image)
                                .aria_label(t!("summarize-digest-vip"))
                                .child(icon_el("vip", 13., c.accent))
                        } else {
                            d.id("digest-dot").child(
                                div()
                                    .size(px(5.))
                                    .rounded_full()
                                    .bg(rgb(c.muted))
                                    .opacity(0.6),
                            )
                        }
                    }),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .when_some(clamp, |d, lines| d.line_clamp(lines))
                    .child(item.text.clone()),
            )
            .child(
                div()
                    .h(px(19.))
                    .flex()
                    .items_center()
                    .opacity(0.)
                    .group_hover(group, |s| s.opacity(1.))
                    .child(icon_el("chevron-right", 14., c.muted)),
            )
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
            .into_any_element()
    }

    /// A card of the digest page: its icon, title and count over its rows,
    /// a line between one and the next; tinted (Needs you) to stand out.
    fn digest_card(
        &self,
        key: &'static str,
        icon: &'static str,
        title: &str,
        count: usize,
        tint: bool,
        rows: Vec<AnyElement>,
    ) -> AnyElement {
        let c = self.colors();
        div()
            .id(SharedString::from(format!("digest-{key}")))
            .debug_selector(move || format!("digest-{key}"))
            .w_full()
            .flex()
            .flex_col()
            .rounded(px(radius_lg()))
            .border_1()
            .border_color(rgb(if tint { c.soft } else { c.border }))
            .bg(rgb(if tint { c.soft } else { c.surface }))
            .overflow_hidden()
            .child(
                div()
                    .px_3()
                    .pt(px(10.))
                    .pb(px(6.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el(icon, 14., if tint { c.accent } else { c.muted }))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(if tint { c.accent } else { c.muted }))
                            .child(title.to_owned()),
                    )
                    .child(
                        div()
                            .text_size(c.ts(11.))
                            .text_color(rgb(c.muted))
                            .child(fmt_count(count)),
                    ),
            )
            .children(rows.into_iter().enumerate().map(|(i, row)| {
                div()
                    .when(i > 0, |d| d.border_t_1().border_color(rgb(c.border)))
                    .child(row)
            }))
            .into_any_element()
    }

    /// A section of a digest as a card: its lines, each opening its thread.
    fn digest_section(
        &self,
        key: &'static str,
        icon: &'static str,
        title: &str,
        items: &[Item],
        tint: bool,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if items.is_empty() {
            return None;
        }
        let rows = items
            .iter()
            .enumerate()
            .map(|(i, item)| self.digest_line(format!("digest-{key}-{i}"), item, None, tint, cx))
            .collect();
        Some(self.digest_card(key, icon, title, items.len(), tint, rows))
    }

    /// A small rounded count: "2 need you", "8 in Primary".
    fn digest_chip(&self, id: &'static str, text: String, accent: bool) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id(id)
            .debug_selector(move || id.into())
            .h(px(22.))
            .px(px(9.))
            .flex()
            .items_center()
            .rounded_full()
            .text_size(c.ts(11.5))
            .font_weight(FontWeight::MEDIUM)
            .when(accent, |d| d.bg(rgb(c.soft)).text_color(rgb(c.accent)))
            .when(!accent, |d| {
                d.bg(rgb(c.bg))
                    .border_1()
                    .border_color(rgb(c.border))
                    .text_color(rgb(c.muted))
            })
            .child(text)
    }

    /// A digest, as `options` show it: the overview with its counts, Needs
    /// you, Primary, the template groups, the other mail's counts, and who
    /// wrote it.
    fn digest_body(&self, d: &Digest, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let others: usize = d.counts.iter().map(|(_, n)| n).sum();
        let primary = d.primary.len() + d.more_primary;
        // The overview, and how much the day held.
        let mut chips = div().flex().flex_wrap().gap(px(6.));
        if !d.needs_you.is_empty() {
            chips = chips.child(self.digest_chip(
                "digest-stat-needs-you",
                t!("summarize-digest-stat-needs-you", count = d.needs_you.len()),
                true,
            ));
        }
        if primary > 0 {
            chips = chips.child(self.digest_chip(
                "digest-stat-primary",
                t!("summarize-digest-stat-primary", count = primary),
                false,
            ));
        }
        if others > 0 {
            chips = chips.child(self.digest_chip(
                "digest-stat-other",
                t!("summarize-digest-stat-other", count = others),
                false,
            ));
        }
        let hero = div()
            .id("digest-hero")
            .debug_selector(|| "digest-hero".into())
            .px_4()
            .py_4()
            .flex()
            .flex_col()
            .gap_3()
            .rounded(px(radius_lg()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.surface))
            .child(
                div()
                    .id("digest-overview")
                    .debug_selector(|| "digest-overview".into())
                    .text_size(c.ts(16.))
                    .line_height(relative(1.5))
                    .child(d.overview.clone()),
            )
            .child(chips)
            .when(d.memory_only, |h| {
                h.child(
                    div()
                        .id("digest-encrypted")
                        .debug_selector(|| "digest-encrypted".into())
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(icon_el("lock", 12., c.muted))
                        .child(t!("summarize-digest-encrypted")),
                )
            });
        let mut body = div().flex().flex_col().gap_3().child(hero);
        body = body.children(self.digest_section(
            "needs-you",
            "circle-alert",
            t!("summarize-digest-needs-you"),
            &d.needs_you,
            true,
            cx,
        ));
        if !d.primary.is_empty() {
            let mut rows: Vec<AnyElement> = d
                .primary
                .iter()
                .enumerate()
                .map(|(i, item)| {
                    self.digest_line(format!("digest-primary-{i}"), item, None, false, cx)
                })
                .collect();
            if d.more_primary > 0 {
                rows.push(
                    div()
                        .id("digest-more")
                        .debug_selector(|| "digest-more".into())
                        .px_3()
                        .py(px(9.))
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(
                            div()
                                .flex_1()
                                .child(t!("summarize-digest-more", count = d.more_primary)),
                        )
                        .child(self.link(
                            "digest-open-inbox",
                            t!("summarize-digest-open-inbox"),
                            Action::Digest(DigestAction::OpenInbox),
                            cx,
                        ))
                        .into_any_element(),
                );
            }
            body = body.child(self.digest_card(
                "primary",
                "inbox",
                t!("summarize-digest-primary"),
                primary,
                false,
                rows,
            ));
        }
        // The template groups, side by side where there's room.
        let groups: Vec<AnyElement> = [
            self.digest_section(
                "transactions",
                "package",
                t!("summarize-digest-transactions"),
                &d.transactions,
                false,
                cx,
            ),
            self.digest_section(
                "finance",
                "landmark",
                t!("summarize-digest-finance"),
                &d.finance,
                false,
                cx,
            ),
            self.digest_section(
                "travel",
                "plane",
                t!("summarize-digest-travel"),
                &d.travel,
                false,
                cx,
            ),
        ]
        .into_iter()
        .flatten()
        .collect();
        if !groups.is_empty() {
            body = body.child(
                div()
                    .id("digest-groups")
                    .flex()
                    .flex_wrap()
                    .gap_3()
                    .children(
                        groups
                            .into_iter()
                            .map(|g| div().flex_grow(1.).flex_basis(px(260.)).min_w_0().child(g)),
                    ),
            );
        }
        if !d.counts.is_empty() {
            body = body.child(
                div()
                    .id("digest-counts")
                    .debug_selector(|| "digest-counts".into())
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .child(
                        div()
                            .mr_1()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.muted))
                            .child(t!("summarize-digest-other")),
                    )
                    .children(d.counts.iter().map(|(category, n)| {
                        div()
                            .h(px(22.))
                            .px(px(9.))
                            .flex()
                            .items_center()
                            .gap_1()
                            .rounded_full()
                            .bg(rgb(c.bg))
                            .border_1()
                            .border_color(rgb(c.border))
                            .text_size(c.ts(11.5))
                            .child(
                                div()
                                    .text_color(rgb(c.muted))
                                    .child(category.label().to_owned()),
                            )
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(fmt_count(*n)))
                    })),
            );
        }
        let footer = match d.service() {
            Some(service) => t!("summarize-digest-written-by", service = service.label()),
            None => t!("summarize-digest-templates").to_owned(),
        };
        body.child(
            div()
                .id("digest-written-by")
                .debug_selector(|| "digest-written-by".into())
                .pt_1()
                .flex()
                .items_start()
                .gap_2()
                .text_size(c.ts(11.5))
                .line_height(relative(1.45))
                .text_color(rgb(c.muted))
                .child(div().pt(px(2.)).child(icon_el("sparkles", 12., c.muted)))
                .child(div().flex_1().min_w_0().child(footer)),
        )
    }

    /// The open Summary's schedules, each with its place among every
    /// inbox's (what `SummaryAction`s name).
    fn digest_schedules(&self, scopes: &[String]) -> Vec<(usize, &Schedule)> {
        self.summarizing
            .schedules
            .iter()
            .enumerate()
            .filter(|(_, s)| scopes.contains(&s.scope))
            .collect()
    }

    /// When the inbox's next digest is written: "Today, 6:00 PM",
    /// "Tomorrow, 7:00 AM", "Sat, 7:00 AM".
    fn digest_next(&self, scopes: &[String]) -> Option<String> {
        let list: Vec<Schedule> = self
            .digest_schedules(scopes)
            .into_iter()
            .map(|(_, s)| s.clone())
            .collect();
        let now = chrono::Local::now();
        let next = digest::next_at(&list, now)?;
        let time = super::summarize::time_label(next.time());
        let days = (next.date_naive() - now.date_naive()).num_days();
        Some(match days {
            0 => t!("summarize-digest-next-today", time = time),
            1 => t!("summarize-digest-next-tomorrow", time = time),
            _ => {
                use crate::i18n::dates::Local as _;
                t!(
                    "summarize-digest-next-on",
                    day = next.date_naive().local(t!("dates-weekday-month-day")),
                    time = time
                )
            }
        })
    }

    /// The Summary's Daily digest widget: the inbox's latest digest (its
    /// day, overview and first lines), or what sets one up; when the next
    /// is written, and a link to its page.
    pub(super) fn digest_widget(&self, single: bool, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some((scope, scopes)) = self.digest_scopes() else {
            return div().into_any_element();
        };
        let scheduled = !self.digest_schedules(&scopes).is_empty();
        let options = self.digest_options(&scope);
        let kept = self.digests.latest(&scopes);
        let building = self.digests.building.is_some();
        let header = div()
            .px_3()
            .py_2()
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(rgb(c.border))
            .child(icon_el("sparkles", 15., Hue::Violet.ink(c)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("summarize-digest")),
            )
            .children(kept.map(|k| {
                div()
                    .id("summary-digest-day")
                    .debug_selector(|| "summary-digest-day".into())
                    .min_w_0()
                    .truncate()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(day_title(&k.id))
            }));
        let mut body = div().py_2().flex().flex_col();
        if building {
            body = body.child(
                div()
                    .px_3()
                    .pb_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(spinner(12., c.muted))
                    .child(t!("summarize-digest-writing")),
            );
        }
        match kept {
            Some(Kept {
                digest: Some(d), ..
            }) => {
                let d = d.shown(&options);
                body = body.child(
                    div()
                        .id("summary-digest-overview")
                        .debug_selector(|| "summary-digest-overview".into())
                        .px_3()
                        .pb_2()
                        .text_size(c.ts(13.))
                        .line_height(relative(1.45))
                        .child(d.overview.clone()),
                );
                // What needs the reader first, then Primary's.
                let (title, items) = if d.needs_you.is_empty() {
                    (t!("summarize-digest-primary"), &d.primary)
                } else {
                    (t!("summarize-digest-needs-you"), &d.needs_you)
                };
                if !items.is_empty() {
                    body = body
                        .child(
                            div()
                                .px_3()
                                .pt_1()
                                .text_size(c.ts(11.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(if d.needs_you.is_empty() {
                                    c.muted
                                } else {
                                    c.accent
                                }))
                                .child(title),
                        )
                        .children(
                            items
                                .iter()
                                .take(WIDGET_LINES)
                                .enumerate()
                                .map(|(i, item)| {
                                    self.digest_line(
                                        format!("summary-digest-line-{i}"),
                                        item,
                                        Some(2),
                                        false,
                                        cx,
                                    )
                                }),
                        );
                }
            }
            Some(Kept { digest: None, .. }) => {
                body = body.child(
                    div()
                        .px_3()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("summarize-digest-memory-only")),
                );
            }
            None if !scheduled => {
                body = body.child(
                    div()
                        .id("summary-digest-empty")
                        .debug_selector(|| "summary-digest-empty".into())
                        .px_3()
                        .py_2()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap_3()
                        .child(
                            div()
                                .text_size(c.ts(12.))
                                .line_height(relative(1.45))
                                .text_color(rgb(c.muted))
                                .child(t!("summarize-digest-not-set-up")),
                        )
                        .child(self.button(
                            "summary-digest-set-up",
                            t!("summarize-digest-set-up"),
                            "plus",
                            Action::Summary(SummaryAction::AddDigestTime(scope.clone())),
                            true,
                            cx,
                        )),
                );
            }
            None if !building => {
                body = body.child(
                    div()
                        .id("summary-digest-none")
                        .debug_selector(|| "summary-digest-none".into())
                        .px_3()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("summarize-digest-first")),
                );
            }
            None => {}
        }
        let footer = div()
            .px_3()
            .py_2()
            .border_t_1()
            .border_color(rgb(c.border))
            .flex()
            .items_center()
            .gap_2()
            .children(self.digest_next(&scopes).map(|next| {
                div()
                    .id("summary-digest-next")
                    .debug_selector(|| "summary-digest-next".into())
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .child(icon_el("clock", 12., c.muted))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .child(t!("summarize-digest-next", when = next)),
                    )
            }))
            .when(!scheduled, |d| d.child(div().flex_1()))
            .child(self.summary_link(
                "summary-digest-more",
                t!("summarize-digest-view-more"),
                Action::SummaryDigest(true),
                cx,
            ));
        div()
            .id("summary-digest-widget")
            .debug_selector(|| "summary-digest-widget".into())
            .when(single, |d| d.w_full())
            .when(!single, |d| d.w(px(super::summary::WIDGET_WIDTH)))
            .max_w_full()
            .flex()
            .flex_col()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.surface))
            .child(header)
            .child(body)
            .child(footer)
            .into_any_element()
    }

    /// The page's heading: the day shown, with the days before and after
    /// it a click away and every day kept in a menu; Write One Now and
    /// Customize.
    fn digest_heading(&self, scopes: &[String], unscheduled: bool, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let act = |a: DigestAction| Action::Digest(a);
        let kept: Vec<&Kept> = self
            .digests
            .list
            .iter()
            .filter(|k| scopes.contains(&k.id.scope))
            .collect();
        let shown = self.digests.current(scopes);
        let at = shown.and_then(|s| kept.iter().position(|k| k.id == s.id));
        // The list is newest first: older is the next one.
        let older = at.and_then(|i| kept.get(i + 1)).map(|k| k.id.clone());
        let newer = at
            .and_then(|i| i.checked_sub(1))
            .and_then(|i| kept.get(i))
            .map(|k| k.id.clone());
        let arrow =
            |id: &'static str, icon: &'static str, tip: &'static str, to: Option<DigestId>| {
                let enabled = to.is_some();
                div()
                    .id(id)
                    .debug_selector(move || id.into())
                    .role(Role::Button)
                    .aria_label(tip)
                    .size(px(if c.touch { mobile::TOUCH } else { 28. }))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius_sm()))
                    .when(enabled, |d| {
                        d.cursor_pointer()
                            .hover(move |s| s.bg(rgb(c.soft)))
                            .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
                    })
                    .when(!enabled, |d| d.opacity(0.35))
                    .child(icon_el(icon, 16., c.muted))
                    .when_some(to, |d, to| {
                        d.on_click(cx.listener(move |this, _, w, cx| {
                            this.handle(Action::Digest(DigestAction::Show(to.clone())), w, cx)
                        }))
                    })
            };
        let day = shown.map(|k| {
            (
                day_title(&k.id),
                day_detail(&k.id, k.digest.as_ref().map(|d| d.until)),
            )
        });
        let mut heading = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            // Nothing kept yet: no day to show or move between.
            .when(day.is_none(), |d| d.child(div().flex_1()))
            .when_some(day, |heading, (title, detail)| {
                heading.child(
                    div()
                        .flex_1()
                        .min_w(px(220.))
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(arrow(
                            "digest-older",
                            "chevron-left",
                            t!("summarize-digest-older"),
                            older,
                        ))
                        .child(
                            div()
                                .id("digest-days")
                                .debug_selector(|| "digest-days".into())
                                .role(Role::Button)
                                .min_w_0()
                                .px_2()
                                .py_1()
                                .rounded(px(radius_sm()))
                                .flex()
                                .flex_col()
                                .when(kept.len() > 1, |d| {
                                    d.cursor_pointer()
                                        .hover(move |s| s.bg(rgb(c.soft)))
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.handle(
                                                Action::Digest(DigestAction::DaysMenu),
                                                w,
                                                cx,
                                            )
                                        }))
                                })
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_1()
                                        .child(
                                            div()
                                                .id("digest-day-title")
                                                .debug_selector(|| "digest-day-title".into())
                                                .truncate()
                                                .text_size(c.ts(15.))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(title),
                                        )
                                        .when(kept.len() > 1, |d| {
                                            d.child(icon_el("chevron-down", 13., c.muted))
                                        }),
                                )
                                .when(!detail.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .truncate()
                                            .text_size(c.ts(11.5))
                                            .text_color(rgb(c.muted))
                                            .child(detail),
                                    )
                                }),
                        )
                        .child(arrow(
                            "digest-newer",
                            "chevron-right",
                            t!("summarize-digest-newer"),
                            newer,
                        )),
                )
            });
        let mut actions = div().flex().items_center().gap_2();
        if self.digests.building.is_some() {
            actions = actions
                .child(spinner(14., c.muted))
                .child(
                    div()
                        .id("digest-writing")
                        .debug_selector(|| "digest-writing".into())
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("summarize-digest-writing")),
                )
                .child(self.link(
                    "digest-stop",
                    t!("summarize-stop"),
                    act(DigestAction::Stop),
                    cx,
                ));
        } else {
            actions = actions.child(self.small_button(
                "digest-build-now".into(),
                t!("summarize-digest-build-now"),
                "sparkles",
                act(DigestAction::BuildNow),
                cx,
            ));
        }
        // A digest shown can be read aloud (`read_aloud.rs`).
        if shown.is_some_and(|k| k.digest.is_some()) {
            let reading = shown.is_some_and(|k| {
                self.read_aloud
                    .reading(&super::read_aloud::Source::Digest(k.id.clone()))
            });
            let (label, icon) = if !reading {
                (t!("read-aloud-read-digest"), "volume-2")
            } else if self.read_aloud.playing() {
                (t!("read-aloud-pause"), "pause")
            } else {
                (t!("read-aloud-play"), "play")
            };
            actions = actions.child(self.small_button(
                "digest-read-aloud".into(),
                label,
                icon,
                Action::ReadAloud(super::read_aloud::ReadAloudAction::Digest),
                cx,
            ));
        }
        // Nothing set up: the panel stays open, as it's where that's done.
        let open = self.digests.customize;
        if !unscheduled {
            actions = actions.child(
                self.small_button(
                    "digest-customize".into(),
                    t!("summarize-digest-customize"),
                    "sliders-horizontal",
                    act(DigestAction::Customize(!open)),
                    cx,
                )
                .when(open, |d| d.bg(rgb(c.soft)).border_color(rgb(c.accent))),
            );
        }
        heading = heading.child(actions);
        heading
    }

    /// The digest the Daily digest page shows, as read aloud: its day, the
    /// overview, Needs you, Primary (and how many more), the template
    /// groups and the other mail's counts, as the page's options show them;
    /// Picacho's words in the interface's language, each line in its own.
    pub(super) fn digest_script(&self) -> Option<(DigestId, crate::manage::speech::Script)> {
        use crate::manage::speech::Script;
        use crate::manage::translate::detect;
        let (scope, scopes) = self.digest_scopes()?;
        let kept = self.digests.current(&scopes)?;
        let digest = kept.digest.as_ref()?.shown(&self.digest_options(&scope));
        let interface = Some(crate::i18n::language());
        let title = t!("read-aloud-digest-title", day = day_title(&kept.id));
        let mut script = Script::new(&title);
        script.line(&title, interface);
        if !digest.overview.trim().is_empty() {
            script.prose(&digest.overview, interface);
        }
        let lines = |script: &mut Script, heading: &str, items: &[Item]| {
            if items.is_empty() {
                return;
            }
            script.line(heading, interface);
            for item in items {
                script.line(&item.text, detect::language(&item.text).or(interface));
            }
        };
        lines(
            &mut script,
            t!("summarize-digest-needs-you"),
            &digest.needs_you,
        );
        lines(&mut script, t!("summarize-digest-primary"), &digest.primary);
        if digest.more_primary > 0 {
            script.line(
                &t!("summarize-digest-more", count = digest.more_primary),
                interface,
            );
        }
        lines(
            &mut script,
            t!("summarize-digest-transactions"),
            &digest.transactions,
        );
        lines(&mut script, t!("summarize-digest-finance"), &digest.finance);
        lines(&mut script, t!("summarize-digest-travel"), &digest.travel);
        if !digest.counts.is_empty() {
            script.line(t!("summarize-digest-other"), interface);
            for (category, count) in &digest.counts {
                script.line(
                    &t!(
                        "read-aloud-digest-count",
                        category = category.label(),
                        count = *count
                    ),
                    interface,
                );
            }
        }
        script.finish(interface);
        Some((kept.id.clone(), script))
    }

    /// A slim notice on the digest page: an icon, what it says, and what
    /// can be done about it.
    fn digest_notice(
        &self,
        id: &'static str,
        icon: &'static str,
        text: &str,
        color: u32,
        action: Option<AnyElement>,
    ) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id(id)
            .debug_selector(move || id.into())
            .px_3()
            .py_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(radius_md()))
            .bg(rgb(c.bg))
            .border_1()
            .border_color(rgb(c.border))
            .text_size(c.ts(12.))
            .child(icon_el(icon, 14., color))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_color(rgb(if color == c.danger { c.danger } else { c.text }))
                    .child(text.to_owned()),
            )
            .children(action)
    }

    /// The Customize panel: when the inbox's digests are written (each
    /// time, its period and days; Add a Time), and how they're put
    /// together (the sections, Primary's length) and announced.
    fn digest_customize(
        &self,
        scope: &str,
        scopes: &[String],
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let act = |a: SummaryAction| Action::Summary(a);
        let options = self.digest_options(scope);
        let schedules = self.digest_schedules(scopes);
        let label = |text: &str| {
            div()
                .text_size(c.ts(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        // When it's written.
        let mut times = div()
            .id("digest-schedule")
            .debug_selector(|| "digest-schedule".into())
            .flex_grow(1.)
            .flex_basis(px(300.))
            .min_w_0()
            .flex()
            .flex_col()
            .gap_3()
            .child(label(t!("summarize-digest-schedule")));
        if schedules.is_empty() {
            times = times.child(
                div()
                    .id("digest-no-schedule")
                    .debug_selector(|| "digest-no-schedule".into())
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("summarize-digest-no-schedule")),
            );
        }
        let days = [
            t!("datetime-mo"),
            t!("datetime-tu"),
            t!("datetime-we"),
            t!("datetime-th"),
            t!("datetime-fr"),
            t!("datetime-sa"),
            t!("datetime-su"),
        ];
        for (at, schedule) in &schedules {
            let at = *at;
            let id = format!("summarize-digest-schedule-{at}");
            let selector = id.clone();
            let day_chips =
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(4.))
                    .children(days.iter().enumerate().map(|(i, name)| {
                        let bit = 1u8 << i;
                        let on = schedule.days & bit != 0;
                        let id = format!("summarize-digest-day-{at}-{i}");
                        let selector = id.clone();
                        let action = act(SummaryAction::ToggleDigestDay(at, bit));
                        div()
                            .id(SharedString::from(id))
                            .debug_selector(move || selector)
                            .role(Role::CheckBox)
                            .aria_label(*name)
                            .aria_toggled(if on { Toggled::True } else { Toggled::False })
                            .size(px(if c.touch { 34. } else { 26. }))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .cursor_pointer()
                            .text_size(c.ts(10.5))
                            .font_weight(FontWeight::MEDIUM)
                            .border_1()
                            .when(on, |d| {
                                d.bg(rgb(c.soft))
                                    .border_color(rgb(c.soft))
                                    .text_color(rgb(c.accent))
                            })
                            .when(!on, |d| {
                                d.border_color(rgb(c.border))
                                    .text_color(rgb(c.muted))
                                    .hover(move |s| s.border_color(rgb(c.accent)))
                            })
                            .child(*name)
                            .on_click(
                                cx.listener(move |this, _, w, cx| {
                                    this.handle(action.clone(), w, cx)
                                }),
                            )
                    }));
            times = times.child(
                div()
                    .id(SharedString::from(id))
                    .debug_selector(move || selector)
                    .px_3()
                    .py_2()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .rounded(px(radius_md()))
                    .bg(rgb(c.surface))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                self.small_button(
                                    format!("summarize-digest-time-{at}"),
                                    &super::summarize::time_label(schedule.time()),
                                    "chevron-down",
                                    act(SummaryAction::DigestTimeMenu(at)),
                                    cx,
                                )
                                .flex_row_reverse(),
                            )
                            .child(
                                self.small_button(
                                    format!("summarize-digest-period-{at}"),
                                    schedule.period.label(),
                                    "chevron-down",
                                    act(SummaryAction::DigestPeriodMenu(at)),
                                    cx,
                                )
                                .flex_row_reverse(),
                            )
                            // Every inbox's, shown in an account's Summary
                            // where there's no All Accounts.
                            .when(schedule.scope != scope, |d| {
                                d.child(
                                    div()
                                        .text_size(c.ts(11.5))
                                        .text_color(rgb(c.muted))
                                        .child(t!("summarize-digest-every-inbox")),
                                )
                            })
                            .child(div().flex_1())
                            .child(self.digest_icon_button(
                                format!("summarize-digest-remove-{at}"),
                                "close",
                                t!("summarize-digest-remove"),
                                act(SummaryAction::RemoveDigestTime(at)),
                                cx,
                            )),
                    )
                    .child(day_chips),
            );
        }
        let its = schedules.iter().filter(|(_, s)| s.scope == scope).count();
        if its < digest::MAX_SCHEDULES
            && self.summarizing.schedules.len() < digest::MAX_ALL_SCHEDULES
        {
            times = times.child(div().flex().child(self.small_button(
                "summarize-digest-add".into(),
                t!("summarize-digest-add"),
                "plus",
                act(SummaryAction::AddDigestTime(scope.to_owned())),
                cx,
            )));
        }
        // What it holds, and whether it's announced.
        let set = |change: fn(&mut Options)| {
            let mut o = options;
            change(&mut o);
            Action::Digest(DigestAction::SetOptions(o))
        };
        let check = |id: &'static str, title: &'static str, on: bool, action: Action| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .role(Role::CheckBox)
                .aria_label(title)
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .min_h(px(if c.touch { mobile::TOUCH } else { 26. }))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .text_size(c.ts(13.))
                .child(
                    div()
                        .size(px(16.))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .when(on, |d| d.bg(rgb(c.accent)))
                        .when(!on, |d| d.border_1().border_color(rgb(c.muted)))
                        .when(on, |d| d.child(icon_el("check", 11., c.on_accent))),
                )
                .child(div().flex_1().min_w_0().child(title))
                .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
        };
        let length = self.segmented(
            "digest-length",
            Length::ALL
                .into_iter()
                .map(|l| {
                    (
                        format!("{} · {}", l.label(), l.conversations()),
                        Action::Digest(DigestAction::SetOptions(Options {
                            length: l,
                            ..options
                        })),
                        options.length == l,
                    )
                })
                .collect(),
            cx,
        );
        let holds = div()
            .id("digest-options")
            .debug_selector(|| "digest-options".into())
            .flex_grow(1.)
            .flex_basis(px(240.))
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .child(label(t!("summarize-digest-includes")))
            .child(check(
                "digest-include-transactions",
                t!("summarize-digest-transactions"),
                options.transactions,
                set(|o| o.transactions = !o.transactions),
            ))
            .child(check(
                "digest-include-finance",
                t!("summarize-digest-finance"),
                options.finance,
                set(|o| o.finance = !o.finance),
            ))
            .child(check(
                "digest-include-travel",
                t!("summarize-digest-travel"),
                options.travel,
                set(|o| o.travel = !o.travel),
            ))
            .child(check(
                "digest-include-counts",
                t!("summarize-digest-include-counts"),
                options.counts,
                set(|o| o.counts = !o.counts),
            ))
            .child(div().pt_2().child(label(t!("summarize-digest-length"))))
            .child(length)
            .child(
                div()
                    .pt_2()
                    .child(label(t!("summarize-digest-notify-title"))),
            )
            .child(check(
                "digest-notify",
                t!("summarize-digest-notify"),
                options.notify,
                set(|o| o.notify = !o.notify),
            ));
        div()
            .id("digest-customize-panel")
            .debug_selector(|| "digest-customize-panel".into())
            .p_4()
            .flex()
            .flex_wrap()
            .gap_6()
            .rounded(px(radius_lg()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .child(times)
            .child(holds)
    }

    /// A small square button with an icon and a tooltip.
    fn digest_icon_button(
        &self,
        id: String,
        icon: &'static str,
        tip: &'static str,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let selector = id.clone();
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .role(Role::Button)
            .aria_label(tip)
            .size(px(if c.touch { mobile::TOUCH } else { 26. }))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius_sm()))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.soft)))
            .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
            .child(icon_el(icon, 14., c.muted))
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
    }

    /// The Summary's Daily digest page: the day shown (the days kept a
    /// click away), Write One Now and Customize (when it's written, what it
    /// holds), then the digest itself.
    pub(super) fn digest_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let ds = &self.digests;
        let act = |a: DigestAction| Action::Digest(a);
        let mut page = div()
            .id("digest-page")
            .debug_selector(|| "digest-page".into())
            .w_full()
            .max_w(px(760.))
            .flex()
            .flex_col()
            .gap_4();
        let Some((scope, scopes)) = self.digest_scopes() else {
            return page.into_any_element();
        };
        if !self.summarizing.on {
            return page
                .child(self.digest_notice(
                    "digest-off",
                    "info",
                    t!("summarize-digest-off"),
                    c.muted,
                    None,
                ))
                .into_any_element();
        }
        let unscheduled = self.digest_schedules(&scopes).is_empty();
        page = page.child(self.digest_heading(&scopes, unscheduled, cx));
        if ds.customize || unscheduled {
            page = page.child(self.digest_customize(&scope, &scopes, cx));
        }
        if let Some(error) = &ds.error {
            page = page.child(self.digest_notice(
                "digest-error",
                "circle-alert",
                error,
                c.danger,
                None,
            ));
        }
        let shown = ds.current(&scopes);
        match shown {
            None if ds.loaded => {
                page = page.child(
                    div()
                        .id("digest-none")
                        .debug_selector(|| "digest-none".into())
                        .py_6()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .text_size(c.ts(13.))
                        .text_color(rgb(c.muted))
                        .child(icon_el("sparkles", 28., c.border))
                        .child(if unscheduled {
                            t!("summarize-digest-none-unscheduled")
                        } else {
                            t!("summarize-digest-none")
                        }),
                );
            }
            None => {}
            Some(Kept {
                digest: None, id, ..
            }) => {
                page = page.child(self.digest_notice(
                    "digest-memory-only",
                    "lock",
                    t!("summarize-digest-memory-only"),
                    c.muted,
                    (ds.building.is_none()).then(|| {
                        self.small_button(
                            "digest-rebuild".into(),
                            t!("summarize-digest-rebuild"),
                            "refresh",
                            act(DigestAction::Rebuild(id.clone())),
                            cx,
                        )
                        .into_any_element()
                    }),
                ));
            }
            Some(Kept {
                digest: Some(d),
                id,
                ..
            }) => {
                if !d.complete && ds.building.is_none() {
                    page = page.child(
                        self.digest_notice(
                            "digest-partial",
                            "info",
                            t!("summarize-digest-partial"),
                            c.muted,
                            Some(
                                self.small_button(
                                    "digest-rebuild".into(),
                                    t!("summarize-digest-rebuild"),
                                    "refresh",
                                    act(DigestAction::Rebuild(id.clone())),
                                    cx,
                                )
                                .into_any_element(),
                            ),
                        ),
                    );
                }
                let options = self.digest_options(&scope);
                page = page.child(self.digest_body(&d.shown(&options), cx));
            }
        }
        page.into_any_element()
    }
}

/// A digest's day as its page heads it: Today, Yesterday, or the weekday.
fn day_title(id: &DigestId) -> String {
    use crate::i18n::dates::Local as _;
    let today = chrono::Local::now().date_naive();
    if id.day == today {
        t!("summarize-digest-named-today").to_owned()
    } else if today.pred_opt() == Some(id.day) {
        t!("summarize-digest-named-yesterday").to_owned()
    } else {
        id.day.local("%A")
    }
}

/// What the page says under the day: its date, and how much of it the
/// digest tells of ("Nov 30 · Whole day", "Dec 1 · Up to 6:00 PM").
fn day_detail(id: &DigestId, until: Option<i64>) -> String {
    use crate::i18n::dates::Local as _;
    let date = id.day.local(t!("dates-month-day"));
    let span = match (id.period, until) {
        (digest::Period::Today, Some(until)) => chrono::DateTime::from_timestamp(until, 0)
            .map(|t| {
                t!(
                    "summarize-digest-up-to",
                    time = super::summarize::time_label(t.with_timezone(&chrono::Local).time())
                )
            })
            .unwrap_or_else(|| t!("summarize-digest-so-far").to_owned()),
        (digest::Period::Today, None) => t!("summarize-digest-so-far").to_owned(),
        (digest::Period::Yesterday, _) => t!("summarize-digest-whole-day").to_owned(),
    };
    format!("{date} · {span}")
}
