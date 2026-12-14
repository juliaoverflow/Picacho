//! Settings → Backup & Sync → Move Mail (`Backend::start_mail_move`,
//! `run_mail_move`): every folder of one account copied or moved to
//! another, server to server, to leave a provider, and where both servers
//! keep filters, those too. A move that stopped is offered again to take
//! up where it was.
use super::*;
use crate::manage::backend::mail_move::{MailMove, MoveProgress, Pace, SourceFolder};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum MailMoveAction {
    /// Account ids.
    From(String),
    To(String),
    /// A source folder (its name on the server) left out or put back.
    Toggle(String),
    Remove(bool),
    /// Whether the server filters go too.
    Filters(bool),
    Start,
    /// The move out of this account, taken up again.
    Resume(String),
    Stop,
    Forget(String),
}

#[derive(Default)]
pub(super) struct MailMoveUi {
    from: Option<String>,
    to: Option<String>,
    /// The source's folders, once listed.
    folders: Vec<SourceFolder>,
    listing: bool,
    /// Folders left out, by name.
    excluded: HashSet<String>,
    remove: bool,
    /// The server filters stay behind (they go by default).
    keep_filters: bool,
    /// Moves kept, finished or not.
    kept: Vec<MailMove>,
    /// The move running: its source account, how far it has got, its Stop.
    running: Option<(String, Arc<MoveProgress>, Arc<AtomicBool>)>,
}

/// Accounts mail can be moved out of.
fn source(a: &Account) -> bool {
    Backend::can_move_out(a) && !fwd::is_view(&a.id)
}

/// Accounts mail can be moved into: any that keeps it on a server.
fn destination(a: &Account) -> bool {
    !fwd::is_view(&a.id) && Backend::can_manage_folders(a)
}

fn outcome(m: &MailMove) -> String {
    let mail = t!(
        "mail-move-outcome",
        copied = m.copied(),
        already = m.already(),
        skipped = m.skipped()
    );
    match m.filters.as_ref().filter(|f| f.done) {
        Some(f) => t!(
            "mail-move-outcome-with-filters",
            mail = mail,
            copied = f.copied,
            already = f.already,
            skipped = f.left_out
        ),
        None => mail,
    }
}

impl MailApp {
    pub(super) fn load_mail_moves(&mut self, cx: &mut Context<Self>) {
        summarize::off_thread(
            self,
            cx,
            |b| Ok(b.mail_moves()),
            |this, result: anyhow::Result<Vec<MailMove>>, cx| {
                if let Ok(kept) = result {
                    this.mail_move.kept = kept;
                }
                cx.notify();
            },
        );
    }

    fn list_move_folders(&mut self, cx: &mut Context<Self>) {
        let Some(from) = self
            .mail_move
            .from
            .as_ref()
            .and_then(|id| self.accounts.iter().find(|a| &a.id == id))
            .cloned()
        else {
            return;
        };
        self.mail_move.folders.clear();
        self.mail_move.excluded.clear();
        self.mail_move.listing = true;
        self.task(
            cx,
            move |b| b.mail_move_folders(&from),
            move |this, result, cx| {
                this.mail_move.listing = false;
                match result {
                    Ok(folders) => {
                        // Gmail's Trash and Spam aren't usually wanted.
                        this.mail_move.excluded = folders
                            .iter()
                            .filter(|f| matches!(f.standard, Some(Folder::Trash | Folder::Junk)))
                            .map(|f| f.remote.clone())
                            .collect();
                        this.mail_move.folders = folders;
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
            },
        );
    }

    /// Runs (or takes up) the move out of `from`.
    fn run_mail_move(&mut self, from: String, cx: &mut Context<Self>) {
        if self.mail_move.running.is_some() {
            return;
        }
        let progress = Arc::new(MoveProgress::default());
        let cancel = Arc::new(AtomicBool::new(false));
        self.mail_move.running = Some((from.clone(), progress.clone(), cancel.clone()));
        // The count shown as it goes.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(500))
                    .await;
                let going = this
                    .update(cx, |this, cx| {
                        cx.notify();
                        this.mail_move.running.is_some()
                    })
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
        })
        .detach();
        summarize::off_thread(
            self,
            cx,
            move |b| b.run_mail_move(&from, &progress, &cancel, Pace::SERVERS),
            |this, result: anyhow::Result<MailMove>, cx| {
                this.mail_move.running = None;
                match result {
                    Ok(m) if m.finished() => this.notice(outcome(&m), false, cx),
                    Ok(m) => match m.first_error() {
                        Some(e) => this.notice(t!("mail-move-stopped-short", error = e), true, cx),
                        None => {
                            this.notice(t!("mail-move-stopped", outcome = outcome(&m)), false, cx)
                        }
                    },
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                this.load_mail_moves(cx);
                this.refresh(cx);
            },
        );
    }

    pub(super) fn mail_move_action(&mut self, action: MailMoveAction, cx: &mut Context<Self>) {
        let ui = &mut self.mail_move;
        match action {
            MailMoveAction::From(id) => {
                if ui.to.as_ref() == Some(&id) {
                    ui.to = None;
                }
                ui.from = Some(id);
                self.list_move_folders(cx);
            }
            MailMoveAction::To(id) => ui.to = Some(id),
            MailMoveAction::Toggle(name) => {
                if !ui.excluded.remove(&name) {
                    ui.excluded.insert(name);
                }
            }
            MailMoveAction::Remove(on) => ui.remove = on,
            MailMoveAction::Filters(on) => ui.keep_filters = !on,
            MailMoveAction::Start => {
                let (Some(from), Some(to)) = (ui.from.clone(), ui.to.clone()) else {
                    return;
                };
                let accounts = (
                    self.accounts.iter().find(|a| a.id == from).cloned(),
                    self.accounts.iter().find(|a| a.id == to).cloned(),
                );
                let (Some(from), Some(to)) = accounts else {
                    return;
                };
                let folders: Vec<SourceFolder> = ui
                    .folders
                    .iter()
                    .filter(|f| !ui.excluded.contains(&f.remote))
                    .cloned()
                    .collect();
                if folders.is_empty() {
                    self.notice(t!("manage-mail-move-no-folders"), true, cx);
                    return;
                }
                let remove = ui.remove;
                let filters = !ui.keep_filters && Backend::can_move_filters(&from, &to);
                self.task(
                    cx,
                    move |b| b.start_mail_move(&from, &to, folders, remove, filters),
                    |this, result, cx| match result {
                        Ok(m) => {
                            let from = m.from.clone();
                            this.mail_move.kept.retain(|k| k.from != from);
                            this.mail_move.kept.push(m);
                            this.run_mail_move(from, cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            MailMoveAction::Resume(from) => self.run_mail_move(from, cx),
            MailMoveAction::Stop => {
                if let Some((_, _, cancel)) = &ui.running {
                    cancel.store(true, Ordering::Relaxed);
                }
            }
            MailMoveAction::Forget(from) => {
                self.task(
                    cx,
                    move |b| b.forget_mail_move(&from),
                    |this, result, cx| {
                        if let Err(e) = result {
                            this.notice(format!("{e:#}"), true, cx);
                        }
                        this.load_mail_moves(cx);
                    },
                );
            }
        }
        cx.notify();
    }

    fn account_email(&self, id: &str) -> String {
        self.accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.email.clone())
            .unwrap_or_else(|| t!("mail-move-removed-account").to_owned())
    }

    pub(super) fn mail_move_rows(&self, cx: &Context<Self>) -> Rows {
        let ui = &self.mail_move;
        let c = self.colors();
        let act = |a: MailMoveAction| Action::MailMove(a);
        let caption = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut rows = Rows::new().row(caption(t!("mail-move-caption").to_owned()));
        // Moves kept: the running one with its count, others to resume or
        // put away.
        for m in &ui.kept {
            let route = t!(
                "mail-move-route",
                from = self.account_email(&m.from),
                to = self.account_email(&m.to)
            );
            let running = ui.running.as_ref().filter(|(from, _, _)| *from == m.from);
            let (state, controls) = match running {
                Some((_, progress, _)) if progress.filters.load(Ordering::Relaxed) => (
                    t!("mail-move-copying-filters").to_owned(),
                    div().child(self.button(
                        "mail-move-stop",
                        t!("migration-stop"),
                        "close",
                        act(MailMoveAction::Stop),
                        false,
                        cx,
                    )),
                ),
                Some((_, progress, _)) => {
                    let folder = m
                        .folders
                        .get(progress.folder.load(Ordering::Relaxed))
                        .map(|f| f.folder.label())
                        .unwrap_or_default();
                    let total = progress.total.load(Ordering::Relaxed);
                    let handled = progress.handled.load(Ordering::Relaxed).min(total);
                    (
                        t!(
                            "mail-move-running",
                            folder = folder,
                            handled = handled,
                            total = total
                        ),
                        div().child(self.button(
                            "mail-move-stop",
                            t!("migration-stop"),
                            "close",
                            act(MailMoveAction::Stop),
                            false,
                            cx,
                        )),
                    )
                }
                None => {
                    let state = if m.finished() {
                        outcome(m)
                    } else {
                        match m.first_error() {
                            Some(e) => t!("mail-move-stopped-short", error = e),
                            None => t!("mail-move-stopped", outcome = outcome(m)),
                        }
                    };
                    let mut controls = div().flex().gap_2().child(self.button(
                        format!("mail-move-forget-{}", m.from),
                        if m.finished() {
                            t!("mail-move-dismiss")
                        } else {
                            t!("mail-move-forget")
                        },
                        "",
                        act(MailMoveAction::Forget(m.from.clone())),
                        false,
                        cx,
                    ));
                    if !m.finished() {
                        controls = controls.child(self.button(
                            format!("mail-move-resume-{}", m.from),
                            t!("mail-move-resume"),
                            "refresh",
                            act(MailMoveAction::Resume(m.from.clone())),
                            ui.running.is_none(),
                            cx,
                        ));
                    }
                    (state, controls)
                }
            };
            rows = rows.row(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(200.))
                            .flex()
                            .flex_col()
                            .child(div().text_size(c.ts(13.)).child(route))
                            .child(caption(state)),
                    )
                    .child(controls),
            );
        }
        if ui.running.is_some() {
            return rows;
        }
        let sources: Vec<(String, Action, bool)> = self
            .accounts
            .iter()
            .filter(|a| source(a))
            .map(|a| {
                (
                    a.email.clone(),
                    act(MailMoveAction::From(a.id.clone())),
                    ui.from.as_ref() == Some(&a.id),
                )
            })
            .collect();
        if sources.is_empty() {
            return rows.row(caption(t!("mail-move-none-to-move-out").to_owned()));
        }
        rows = rows.row(self.setting_row(
            t!("mail-move-from"),
            "",
            self.dropdown("mail-move-from", sources, cx),
        ));
        let Some(from) = ui.from.clone() else {
            return rows;
        };
        let targets: Vec<(String, Action, bool)> = self
            .accounts
            .iter()
            .filter(|a| a.id != from && destination(a))
            .map(|a| {
                (
                    a.email.clone(),
                    act(MailMoveAction::To(a.id.clone())),
                    ui.to.as_ref() == Some(&a.id),
                )
            })
            .collect();
        if targets.is_empty() {
            return rows.row(caption(t!("mail-move-nowhere").to_owned()));
        }
        rows = rows.row(self.setting_row(
            t!("mail-move-to"),
            "",
            self.dropdown("mail-move-to", targets, cx),
        ));
        if ui.listing {
            return rows.row(caption(t!("mail-move-listing").to_owned()));
        }
        if ui.folders.is_empty() {
            return rows;
        }
        let mut list = div().flex().flex_col().gap_1();
        for f in &ui.folders {
            let on = !ui.excluded.contains(&f.remote);
            let label = f.label();
            let id = format!("mail-move-folder-{}", f.remote);
            let remote = f.remote.clone();
            list = list.child(
                div()
                    .id(SharedString::from(id.clone()))
                    .debug_selector(move || id.clone())
                    .role(Role::CheckBox)
                    .aria_label(label.clone())
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .focusable()
                    .tab_stop(true)
                    .flex()
                    .items_center()
                    .gap_2()
                    .cursor_pointer()
                    .text_size(c.ts(12.))
                    .child(
                        div()
                            .size(px(14.))
                            .flex_shrink_0()
                            .rounded(px(3.))
                            .border_1()
                            .border_color(rgb(if on { c.accent } else { c.border }))
                            .when(on, |d| d.bg(rgb(c.accent)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(on, |d| d.child(icon_el("check", 10., c.on_accent))),
                    )
                    .child(div().flex_1().min_w_0().truncate().child(label))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(
                            Action::MailMove(MailMoveAction::Toggle(remote.clone())),
                            w,
                            cx,
                        )
                    })),
            );
        }
        rows = rows.row(
            self.setting(
                t!("mail-move-folders"),
                t!("mail-move-folders-caption"),
                self.scroll_boxes
                    .column("mail-move-folder-list".to_owned())
                    .max_h(px(220.))
                    .child(list),
            ),
        );
        rows = rows.row(self.switch_setting(
            t!("mail-move-remove"),
            t!("mail-move-remove-caption"),
            "mail-move-remove".into(),
            ui.remove,
            act(MailMoveAction::Remove(!ui.remove)),
            cx,
        ));
        let Some(to) = ui.to.as_ref() else {
            return rows;
        };
        let accounts = (
            self.accounts.iter().find(|a| a.id == from),
            self.accounts.iter().find(|a| &a.id == to),
        );
        if let (Some(a), Some(b)) = accounts
            && Backend::can_move_filters(a, b)
        {
            rows = rows.row(self.switch_setting(
                t!("mail-move-filters"),
                t!("mail-move-filters-caption"),
                "mail-move-filters".into(),
                !ui.keep_filters,
                act(MailMoveAction::Filters(ui.keep_filters)),
                cx,
            ));
        }
        let go = if ui.remove {
            self.button(
                "mail-move-go",
                t!("mail-move-move"),
                "",
                Self::ask(
                    t!("mail-move-confirm-title"),
                    t!(
                        "mail-move-confirm-body",
                        from = self.account_email(&from),
                        to = self.account_email(to)
                    ),
                    t!("mail-move-move"),
                    act(MailMoveAction::Start),
                ),
                true,
                cx,
            )
        } else {
            self.button(
                "mail-move-go",
                t!("mail-move-copy"),
                "",
                act(MailMoveAction::Start),
                true,
                cx,
            )
        };
        rows.row(div().flex().justify_end().child(go))
    }
}
