//! Archiving by date and folder cleanup in the window
//! (`manage::backend::retention`): Settings → Rules & Layout's Archiving,
//! Folder Cleanup and When Picacho Closes cards, a folder's Cleanup Rule…
//! (its menu in the sidebar), the window's timer running rules that are
//! due, and Trash and Spam emptied as the window closes.
use super::*;
use crate::manage::backend::retention::{
    self, Disposal, Granularity, Policy, RetentionSettings, RunRecord,
};
use std::collections::BTreeMap;

/// How often the window's timer looks for a cleanup rule that's due.
const TICK: Duration = Duration::from_secs(60);

/// What the window keeps of archiving and cleanup.
pub(super) struct RetentionUi {
    /// As saved.
    pub(super) settings: RetentionSettings,
    /// When each rule last ran, read now and then.
    runs: BTreeMap<String, RunRecord>,
    /// The rule being edited in Settings.
    pub(super) draft: Option<Policy>,
    /// Clean Up Now, while it runs.
    busy: bool,
    /// When the timer last looked.
    ticked: Option<std::time::Instant>,
}

impl RetentionUi {
    pub(super) fn load(store: &Store) -> Self {
        Self {
            settings: RetentionSettings::load(store),
            runs: retention::runs(store),
            draft: None,
            busy: false,
            ticked: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum RetentionAction {
    SetGranularity(Granularity),
    /// Files an account's archives by date, or not (its id).
    ToggleArchiveAccount(String),
    /// Edits the cleanup rule of an account's mailbox (opening Settings).
    Edit(String, Mailbox),
    SetAge(Option<u32>),
    SetKeep(Option<u32>),
    SetDisposal(Disposal),
    ToggleSpareStarred,
    ToggleSpareUnread,
    SaveDraft,
    CancelDraft,
    Remove(String, Mailbox),
    /// Runs every rule now.
    RunNow,
    /// Empties an account's Trash or Spam on closing, or stops.
    ToggleExit(String, Folder),
}

impl MailApp {
    pub(super) fn retention_action(
        &mut self,
        action: RetentionAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old = self.retention.settings.clone();
        let s = &mut self.retention.settings;
        match action {
            RetentionAction::SetGranularity(g) => s.archive.granularity = g,
            RetentionAction::ToggleArchiveAccount(id) => s.toggle_archive_account(&id),
            RetentionAction::ToggleExit(id, folder) => s.toggle_exit_empty(&id, folder),
            RetentionAction::Remove(id, mailbox) => {
                s.remove_policy(&id, &mailbox);
                if self
                    .retention
                    .draft
                    .as_ref()
                    .is_some_and(|d| d.account == id && d.mailbox == mailbox)
                {
                    self.retention.draft = None;
                }
            }
            RetentionAction::Edit(id, mailbox) => {
                if !retention::takes_rules(&mailbox) || !self.accounts.iter().any(|a| a.id == id) {
                    return;
                }
                let draft = s
                    .policy(&id, &mailbox)
                    .cloned()
                    .unwrap_or_else(|| Policy::new(&id, mailbox));
                self.retention.draft = Some(draft);
                self.handle(Action::SettingsPage(Page::Organizing), w, cx);
                if !self.reveal_settings_window(cx) && self.modal != Some(Modal::Settings) {
                    self.modal = Some(Modal::Settings);
                    self.anim += 1;
                }
                // The rule's editor is the page's last card.
                self.settings_scroll.scroll_to_bottom();
                self.load_retention_runs(cx);
                cx.notify();
                return;
            }
            RetentionAction::SetAge(days) => {
                if let Some(d) = &mut self.retention.draft {
                    d.older_than_days = days;
                }
            }
            RetentionAction::SetKeep(count) => {
                if let Some(d) = &mut self.retention.draft {
                    d.keep_latest = count;
                }
            }
            RetentionAction::SetDisposal(disposal) => {
                if let Some(d) = &mut self.retention.draft {
                    d.disposal = disposal;
                }
            }
            RetentionAction::ToggleSpareStarred => {
                if let Some(d) = &mut self.retention.draft {
                    d.spare_starred = !d.spare_starred;
                }
            }
            RetentionAction::ToggleSpareUnread => {
                if let Some(d) = &mut self.retention.draft {
                    d.spare_unread = !d.spare_unread;
                }
            }
            RetentionAction::CancelDraft => self.retention.draft = None,
            RetentionAction::SaveDraft => {
                if let Some(draft) = self.retention.draft.take()
                    && !s.set_policy(draft.clone())
                {
                    self.retention.draft = Some(draft);
                    self.notice(
                        t!("retention-too-many-rules", count = retention::MAX_POLICIES),
                        true,
                        cx,
                    );
                }
            }
            RetentionAction::RunNow => return self.run_retention_now(cx),
        }
        if self.retention.settings != old {
            self.save_retention(old, cx);
        }
        cx.notify();
    }

    /// Saves the settings; if they can't be, puts back `old`.
    fn save_retention(&mut self, old: RetentionSettings, cx: &mut Context<Self>) {
        let ids: HashSet<&str> = self.accounts.iter().map(|a| a.id.as_str()).collect();
        self.retention.settings.retain_accounts(&ids);
        let Ok(json) = serde_json::to_string(&self.retention.settings) else {
            return;
        };
        self.save_preference(retention::PREFERENCE, &json, cx, move |this, cx| {
            this.retention.settings = old;
            cx.notify();
        });
    }

    /// The settings as the store has them now: after a folder was renamed
    /// or deleted, which takes its rule along (`Backend`).
    pub(super) fn reload_retention(&mut self) {
        self.retention.settings = RetentionSettings::load(&self.backend.store);
    }

    /// Reads when each rule last ran, for Settings.
    pub(super) fn load_retention_runs(&mut self, cx: &mut Context<Self>) {
        if self.retention.settings.policies.is_empty() {
            return;
        }
        self.task(
            cx,
            |b| Ok(retention::runs(&b.store)),
            |this, result, cx| {
                if let Ok(runs) = result {
                    this.retention.runs = runs;
                    cx.notify();
                }
            },
        );
    }

    /// On the window's timer: runs a cleanup rule that's due, if any,
    /// showing what it removed.
    pub(super) fn retention_tick(&mut self, cx: &mut Context<Self>) {
        if self.retention.settings.policies.is_empty()
            || self.retention.busy
            || self.retention.ticked.is_some_and(|at| at.elapsed() < TICK)
        {
            return;
        }
        self.retention.ticked = Some(std::time::Instant::now());
        self.task(
            cx,
            |b| {
                let ran = retention::upkeep(&b, &|| false);
                Ok((ran, retention::runs(&b.store)))
            },
            |this, result, cx| {
                let Ok((ran, runs)) = result else {
                    return;
                };
                this.retention.runs = runs;
                if let Some(ran) = ran {
                    if let Err(e) = &ran.result {
                        eprintln!("Picacho: a folder cleanup rule couldn't run: {e}");
                    }
                    this.retention_ran(&[ran], cx);
                }
                cx.notify();
            },
        );
    }

    fn run_retention_now(&mut self, cx: &mut Context<Self>) {
        if self.retention.busy {
            return;
        }
        self.retention.busy = true;
        self.task(
            cx,
            |b| {
                let ran = retention::run_all(&b);
                Ok((ran, retention::runs(&b.store)))
            },
            |this, result, cx| {
                this.retention.busy = false;
                if let Ok((ran, runs)) = result {
                    this.retention.runs = runs;
                    let removed: usize = ran
                        .iter()
                        .filter_map(|r| r.result.as_ref().ok())
                        .map(|a| a.removed)
                        .sum();
                    let failed = ran.iter().filter(|r| r.result.is_err()).count();
                    if failed > 0 {
                        this.notice(t!("retention-some-failed", count = failed), true, cx);
                    } else {
                        this.notice(
                            t!(
                                "retention-cleaned-up",
                                count = removed,
                                shown = fmt_count(removed)
                            ),
                            false,
                            cx,
                        );
                    }
                    this.retention_ran(&ran, cx);
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    /// Mail removed by rules leaves the list shown.
    fn retention_ran(&mut self, ran: &[retention::Ran], cx: &mut Context<Self>) {
        let removed = ran
            .iter()
            .any(|r| r.result.as_ref().is_ok_and(|a| a.removed > 0));
        if removed {
            self.reload_cached(cx);
            self.refresh_counts(cx);
        }
    }

    /// A mailbox's name for a rule: the sidebar's.
    fn rule_mailbox_label(&self, account: &str, mailbox: &Mailbox) -> String {
        match mailbox {
            Mailbox::Standard(f) => f.label().to_owned(),
            Mailbox::Remote(name) => self.folder_label(account, name),
        }
    }

    /// What a rule does, in words.
    fn rule_summary(policy: &Policy) -> String {
        let mut parts = Vec::new();
        if let Some(days) = policy.older_than_days {
            parts.push(t!("retention-summary-older", days = days));
        }
        if let Some(keep) = policy.keep_latest {
            parts.push(t!(
                "retention-summary-keep",
                shown = fmt_count(keep as usize)
            ));
        }
        let mut text = parts.join(" · ");
        let how = if policy.permanent() {
            t!("retention-summary-deleted")
        } else {
            t!("retention-summary-trashed")
        };
        text = format!("{text} · {how}");
        if policy.spare_starred {
            text = format!("{text} · {}", t!("retention-summary-spares-starred"));
        }
        if policy.spare_unread {
            text = format!("{text} · {}", t!("retention-summary-spares-unread"));
        }
        text
    }

    /// How a rule's last run went, in words.
    pub(super) fn rule_status(&self, policy: &Policy) -> String {
        match self.retention.runs.get(&policy.key()) {
            None => t!("retention-not-run-yet").to_owned(),
            Some(r) => match &r.error {
                Some(e) => t!(
                    "retention-last-failed",
                    when = date_short(r.at),
                    e = e.clone()
                ),
                None => t!(
                    "retention-last-run",
                    when = date_short(r.at),
                    count = r.removed,
                    shown = fmt_count(r.removed)
                ),
            },
        }
    }

    /// Settings → Rules & Layout's Archiving, Folder Cleanup and When
    /// Picacho Closes cards.
    pub(super) fn retention_settings(&self, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(self.archiving_card(cx))
            .child(self.closing_card(cx))
            .child(self.cleanup_card(cx))
    }

    fn archiving_card(&self, cx: &Context<Self>) -> Div {
        let s = &self.retention.settings;
        let act = |a: RetentionAction| Action::Retention(a);
        let levels = Granularity::ALL
            .into_iter()
            .map(|g| {
                (
                    g.label().to_owned(),
                    act(RetentionAction::SetGranularity(g)),
                    s.archive.granularity == g,
                )
            })
            .collect();
        let mut rows = Rows::new().row(
            self.setting(
                t!("retention-file-archived-mail"),
                t!("retention-file-archived-mail-caption"),
                self.segmented("retention-granularity", levels, cx)
                    .max_w(px(360.)),
            ),
        );
        let foldered: Vec<&Account> = self
            .accounts
            .iter()
            .filter(|a| Backend::can_manage_folders(a))
            .collect();
        if foldered.len() > 1 {
            let shown = s.archive.granularity != Granularity::Single;
            rows = self.shown_with(
                rows,
                shown,
                t!("retention-file-archived-mail"),
                |mut rows| {
                    for a in foldered {
                        rows = rows.row(self.switch_setting(
                            &a.email,
                            "",
                            format!("retention-archive-{}", a.id),
                            !s.archive.off_for.contains(&a.id),
                            act(RetentionAction::ToggleArchiveAccount(a.id.clone())),
                            cx,
                        ));
                    }
                    rows
                },
            );
        }
        self.settings_group(t!("retention-archiving"), rows)
    }

    fn closing_card(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let s = &self.retention.settings;
        let act = |a: RetentionAction| Action::Retention(a);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let mut rows = Rows::new();
        if self.accounts.is_empty() {
            return div();
        }
        rows = rows.row(small(t!(
            "retention-on-closing-caption",
            seconds = retention::EXIT_BUDGET.as_secs()
        )));
        for a in &self.accounts {
            let e = s.exit_empty(&a.id);
            rows = rows
                .row(self.switch_setting(
                    &t!("retention-empty-trash-of", account = a.email.clone()),
                    "",
                    format!("retention-exit-trash-{}", a.id),
                    e.trash,
                    act(RetentionAction::ToggleExit(a.id.clone(), Folder::Trash)),
                    cx,
                ))
                .row(self.switch_setting(
                    &t!("retention-empty-spam-of", account = a.email.clone()),
                    "",
                    format!("retention-exit-spam-{}", a.id),
                    e.spam,
                    act(RetentionAction::ToggleExit(a.id.clone(), Folder::Junk)),
                    cx,
                ));
        }
        self.settings_group(t!("retention-on-closing"), rows)
    }

    fn cleanup_card(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let s = &self.retention.settings;
        let act = |a: RetentionAction| Action::Retention(a);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        if self.accounts.is_empty() {
            return div();
        }
        let mut rows = Rows::new().row(small(t!("retention-cleanup-caption").into()));
        for (i, p) in s.policies.iter().enumerate() {
            let Some(a) = self.accounts.iter().find(|a| a.id == p.account) else {
                continue;
            };
            let title = t!(
                "retention-rule-title",
                mailbox = self.rule_mailbox_label(&a.id, &p.mailbox),
                account = a.email.clone()
            );
            let caption = format!("{}\n{}", Self::rule_summary(p), self.rule_status(p));
            rows = rows.row(
                div()
                    .id(SharedString::from(format!("retention-rule-{i}")))
                    .debug_selector(move || format!("retention-rule-{i}"))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        self.setting_label(&title, &caption)
                            .flex_1()
                            .min_w(px(200.)),
                    )
                    .child(self.button(
                        format!("retention-edit-{i}"),
                        t!("retention-edit"),
                        "",
                        act(RetentionAction::Edit(a.id.clone(), p.mailbox.clone())),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        format!("retention-remove-{i}"),
                        t!("retention-remove"),
                        "trash",
                        act(RetentionAction::Remove(a.id.clone(), p.mailbox.clone())),
                        false,
                        cx,
                    )),
            );
        }
        // A rule for one of the standard mailboxes; other folders' from
        // their menu in the sidebar.
        for a in &self.accounts {
            let mut buttons = div().flex().flex_wrap().items_center().gap_2();
            let mut any = false;
            for folder in [
                Folder::Inbox,
                Folder::Sent,
                Folder::Archive,
                Folder::Junk,
                Folder::Trash,
            ] {
                let mailbox = Mailbox::Standard(folder);
                if s.policy(&a.id, &mailbox).is_some() {
                    continue;
                }
                any = true;
                buttons = buttons.child(self.button(
                    format!("retention-add-{}-{}", a.id, folder.key()),
                    folder.label(),
                    "plus",
                    act(RetentionAction::Edit(a.id.clone(), mailbox)),
                    false,
                    cx,
                ));
            }
            if any {
                rows = rows.row(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(self.setting_label(
                            &t!("retention-add-rule-for", account = a.email.clone()),
                            "",
                        ))
                        .child(buttons),
                );
            }
        }
        if !s.policies.is_empty() {
            let busy = self.retention.busy;
            rows = rows.row(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(self.button(
                        "retention-run-now",
                        t!("retention-clean-up-now"),
                        "refresh",
                        act(RetentionAction::RunNow),
                        false,
                        cx,
                    ))
                    .when(busy, |d| {
                        d.child(spinner(11., c.muted))
                            .child(small(t!("retention-cleaning-up").into()))
                    }),
            );
        }
        if let Some(draft) = &self.retention.draft {
            rows = rows.row(self.rule_editor(draft, cx));
        }
        self.settings_group(t!("retention-cleanup"), rows)
    }

    /// The rule being edited: how old, how many kept, where removed mail
    /// goes and what's spared.
    fn rule_editor(&self, draft: &Policy, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let act = |a: RetentionAction| Action::Retention(a);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let email = self
            .accounts
            .iter()
            .find(|a| a.id == draft.account)
            .map(|a| a.email.clone())
            .unwrap_or_default();
        let title = t!(
            "retention-editing",
            mailbox = self.rule_mailbox_label(&draft.account, &draft.mailbox),
            account = email
        );
        let ages = Policy::AGES
            .into_iter()
            .map(|days| {
                let label = match days {
                    None => t!("retention-never").to_owned(),
                    Some(d) if d % 365 == 0 => t!("retention-years", count = d / 365),
                    Some(d) => t!("retention-days", count = d),
                };
                (
                    label,
                    act(RetentionAction::SetAge(days)),
                    draft.older_than_days == days,
                )
            })
            .collect();
        let counts = Policy::COUNTS
            .into_iter()
            .map(|count| {
                let label = match count {
                    None => t!("retention-keep-all").to_owned(),
                    Some(n) => fmt_count(n as usize),
                };
                (
                    label,
                    act(RetentionAction::SetKeep(count)),
                    draft.keep_latest == count,
                )
            })
            .collect();
        let mut editor = div()
            .id("retention-editor")
            .debug_selector(|| "retention-editor".into())
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.accent))
            .child(self.setting_label(&title, ""))
            .child(self.setting(
                t!("retention-older-than"),
                "",
                self.segmented("retention-age", ages, cx),
            ))
            .child(self.setting(
                t!("retention-keep-newest"),
                "",
                self.segmented("retention-keep", counts, cx),
            ));
        let in_trash = matches!(
            draft.mailbox,
            Mailbox::Standard(Folder::Trash | Folder::Junk)
        );
        if in_trash {
            editor = editor.child(small(t!("retention-deleted-for-good-here").into()));
        } else {
            let disposals = Disposal::ALL
                .into_iter()
                .map(|d| {
                    (
                        d.label().to_owned(),
                        act(RetentionAction::SetDisposal(d)),
                        draft.disposal == d,
                    )
                })
                .collect();
            editor = editor.child(
                self.setting(
                    t!("retention-removed-mail"),
                    if draft.disposal == Disposal::Delete {
                        t!("retention-delete-caption")
                    } else {
                        ""
                    },
                    self.segmented("retention-disposal", disposals, cx)
                        .max_w(px(360.)),
                ),
            );
        }
        editor = editor
            .child(self.switch_setting(
                t!("retention-spare-starred"),
                "",
                "retention-spare-starred".into(),
                draft.spare_starred,
                act(RetentionAction::ToggleSpareStarred),
                cx,
            ))
            .child(self.switch_setting(
                t!("retention-spare-unread"),
                "",
                "retention-spare-unread".into(),
                draft.spare_unread,
                act(RetentionAction::ToggleSpareUnread),
                cx,
            ));
        if !draft.active() {
            editor = editor.child(small(t!("retention-removes-nothing").into()));
        }
        editor.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(self.button(
                    "retention-save",
                    t!("retention-save"),
                    "",
                    act(RetentionAction::SaveDraft),
                    true,
                    cx,
                ))
                .child(self.button(
                    "retention-cancel",
                    t!("retention-cancel"),
                    "",
                    act(RetentionAction::CancelDraft),
                    false,
                    cx,
                )),
        )
    }
}
