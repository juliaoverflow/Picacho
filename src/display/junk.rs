//! The junk filter's side of the window (`manage::junk`): Settings → Rules
//! & Layout's Junk Mail cards (the learned filter, what it was taught,
//! teaching it from the mail here, checking the inboxes now, forgetting,
//! the accounts it judges, and which servers' spam headers to believe),
//! and the reader's banner saying a server's spam filter called a message
//! spam.
use super::*;
use crate::manage::junk::{self, Engine, HeaderTrust, JunkSettings, MIN_TAUGHT, Sensitivity};
use crate::manage::store::JunkStats;

/// What the window keeps of the junk filter.
pub(super) struct JunkUi {
    /// As saved; what the window's checks judge new mail by.
    pub(super) settings: JunkSettings,
    /// What it was taught, read when Settings shows it.
    pub(super) stats: Option<JunkStats>,
    stats_loading: bool,
    /// Teaching, checking or forgetting, while it runs.
    busy: Option<Busy>,
    /// Forget What It Learned was asked once: the next asks for real.
    confirm_reset: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Busy {
    Training,
    Sweeping,
    Resetting,
}

impl JunkUi {
    pub(super) fn load(store: &Store) -> Self {
        Self {
            settings: JunkSettings::load(store),
            stats: None,
            stats_loading: false,
            busy: None,
            confirm_reset: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum JunkAction {
    ToggleEnabled,
    SetSensitivity(Sensitivity),
    ToggleSpareKnown,
    ToggleMarkRead,
    /// Turns the learned filter off for an account (its id), or on.
    ToggleAccount(String),
    /// Believes an account's server's spam headers, or stops.
    ToggleTrust(String),
    /// Counts one filter's headers from an account's server, or stops.
    ToggleEngine(String, Engine),
    /// The score from which an account's server's headers make mail junk
    /// (`None`: the server's own verdict).
    SetScore(String, Option<f32>),
    /// Teaches it from each account's Spam and read inbox mail.
    Train,
    /// Moves the junk in every inbox to Spam now.
    Sweep,
    /// Forget What It Learned: asks, then forgets.
    Reset,
    CancelReset,
}

impl MailApp {
    pub(super) fn junk_action(&mut self, action: JunkAction, cx: &mut Context<Self>) {
        if !matches!(action, JunkAction::Reset) {
            self.junk.confirm_reset = false;
        }
        let s = &mut self.junk.settings;
        let old = s.clone();
        match action {
            JunkAction::ToggleEnabled => s.enabled = !s.enabled,
            JunkAction::SetSensitivity(level) => s.sensitivity = level,
            JunkAction::ToggleSpareKnown => s.spare_known = !s.spare_known,
            JunkAction::ToggleMarkRead => s.mark_read = !s.mark_read,
            JunkAction::ToggleAccount(id) => s.toggle_account(&id),
            JunkAction::ToggleTrust(id) => s.toggle_trust(&id),
            JunkAction::ToggleEngine(id, engine) => s.toggle_engine(&id, engine),
            JunkAction::SetScore(id, score) => s.set_score(&id, score),
            JunkAction::Train => return self.train_junk(cx),
            JunkAction::Sweep => return self.sweep_junk(cx),
            JunkAction::Reset => return self.reset_junk(cx),
            JunkAction::CancelReset => {
                self.junk.confirm_reset = false;
                cx.notify();
                return;
            }
        }
        if self.junk.settings != old {
            self.save_junk(old, cx);
        }
        cx.notify();
    }

    /// Saves the settings; if they can't be, puts back `old`.
    fn save_junk(&mut self, old: JunkSettings, cx: &mut Context<Self>) {
        let ids: HashSet<&str> = self.accounts.iter().map(|a| a.id.as_str()).collect();
        self.junk.settings.retain_accounts(&ids);
        let Ok(json) = serde_json::to_string(&self.junk.settings) else {
            return;
        };
        self.save_preference(junk::PREFERENCE, &json, cx, move |this, cx| {
            this.junk.settings = old;
            cx.notify();
        });
    }

    /// Reads what the filter was taught, for Settings.
    pub(super) fn load_junk_stats(&mut self, cx: &mut Context<Self>) {
        if self.junk.stats_loading {
            return;
        }
        self.junk.stats_loading = true;
        self.task(
            cx,
            |b| b.store.junk_stats(),
            |this, result, cx| {
                this.junk.stats_loading = false;
                if let Ok(stats) = result {
                    this.junk.stats = Some(stats);
                }
                cx.notify();
            },
        );
    }

    fn train_junk(&mut self, cx: &mut Context<Self>) {
        if self.junk.busy.is_some() {
            return;
        }
        self.junk.busy = Some(Busy::Training);
        let accounts = self.accounts.clone();
        self.task(
            cx,
            move |b| junk::train_from_mailboxes(&b, &accounts),
            |this, result, cx| {
                this.junk.busy = None;
                match result {
                    Ok(taught) => {
                        let total = taught.spam + taught.ham;
                        this.notice(
                            t!(
                                "junk-trained",
                                total = total,
                                spam = fmt_count(taught.spam),
                                ham = fmt_count(taught.ham)
                            ),
                            false,
                            cx,
                        );
                    }
                    Err(e) => this.notice(t!("junk-couldnt-learn", e = format!("{e:#}")), true, cx),
                }
                this.load_junk_stats(cx);
            },
        );
        cx.notify();
    }

    fn sweep_junk(&mut self, cx: &mut Context<Self>) {
        if self.junk.busy.is_some() {
            return;
        }
        self.junk.busy = Some(Busy::Sweeping);
        let accounts = self.accounts.clone();
        self.task(
            cx,
            move |b| junk::sweep_inboxes(&b, &accounts),
            |this, result, cx| {
                this.junk.busy = None;
                match result {
                    Ok(n) => {
                        this.notice(t!("junk-swept", count = n, shown = fmt_count(n)), false, cx)
                    }
                    Err(e) => this.notice(t!("junk-couldnt-check", e = format!("{e:#}")), true, cx),
                }
                this.reload_cached(cx);
                this.refresh_counts(cx);
            },
        );
        cx.notify();
    }

    fn reset_junk(&mut self, cx: &mut Context<Self>) {
        if self.junk.busy.is_some() {
            return;
        }
        if !self.junk.confirm_reset {
            self.junk.confirm_reset = true;
            cx.notify();
            return;
        }
        self.junk.confirm_reset = false;
        self.junk.busy = Some(Busy::Resetting);
        self.task(
            cx,
            |b| b.store.junk_reset(),
            |this, result, cx| {
                this.junk.busy = None;
                match result {
                    Ok(()) => this.notice(t!("junk-forgotten"), false, cx),
                    Err(e) => {
                        this.notice(t!("junk-couldnt-forget", e = format!("{e:#}")), true, cx)
                    }
                }
                this.load_junk_stats(cx);
            },
        );
        cx.notify();
    }

    /// What the filter was taught, in words.
    fn junk_status(&self) -> String {
        let Some(stats) = self.junk.stats else {
            return t!("junk-reading-what-it-learned").into();
        };
        let (spam, ham) = (stats.totals.spam, stats.totals.ham);
        let taught = t!(
            "junk-taught",
            spam = fmt_count(spam as usize),
            ham = fmt_count(ham as usize)
        );
        if spam < MIN_TAUGHT || ham < MIN_TAUGHT {
            format!(
                "{taught} {}",
                t!(
                    "junk-needs-more",
                    spam = MIN_TAUGHT.saturating_sub(spam),
                    ham = MIN_TAUGHT.saturating_sub(ham)
                )
            )
        } else {
            taught
        }
    }

    /// Settings → Rules & Layout's Junk Mail cards.
    pub(super) fn junk_settings(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let s = &self.junk.settings;
        let act = |a: JunkAction| Action::Junk(a);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let mut rows = Rows::new().row(self.switch_setting(
            t!("junk-filter-on-this-computer"),
            t!("junk-filter-on-this-computer-caption"),
            "junk-enabled".into(),
            s.enabled,
            act(JunkAction::ToggleEnabled),
            cx,
        ));
        rows = self.shown_with(
            rows,
            s.enabled,
            t!("junk-filter-on-this-computer"),
            |rows| {
                let levels = Sensitivity::ALL
                    .into_iter()
                    .map(|l| {
                        (
                            l.label().to_owned(),
                            act(JunkAction::SetSensitivity(l)),
                            s.sensitivity == l,
                        )
                    })
                    .collect();
                rows.row(
                    self.setting_row(
                        t!("junk-sensitivity"),
                        t!("junk-sensitivity-caption"),
                        self.segmented("junk-sensitivity", levels, cx)
                            .max_w(px(320.)),
                    ),
                )
            },
        );
        rows = rows
            .row(self.switch_setting(
                t!("junk-spare-known"),
                t!("junk-spare-known-caption"),
                "junk-spare-known".into(),
                s.spare_known,
                act(JunkAction::ToggleSpareKnown),
                cx,
            ))
            .row(self.switch_setting(
                t!("junk-mark-read"),
                "",
                "junk-mark-read".into(),
                s.mark_read,
                act(JunkAction::ToggleMarkRead),
                cx,
            ));
        // What it knows, and what can be done with it.
        let busy = self.junk.busy;
        let status = match busy {
            Some(Busy::Training) => t!("junk-learning").to_owned(),
            Some(Busy::Sweeping) => t!("junk-checking").to_owned(),
            Some(Busy::Resetting) => t!("junk-forgetting").to_owned(),
            None => self.junk_status(),
        };
        rows = rows.row(
            div()
                .id("junk-status")
                .debug_selector(|| "junk-status".into())
                .flex()
                .items_center()
                .gap_2()
                .when(busy.is_some(), |d| d.child(spinner(11., c.muted)))
                .child(small(status)),
        );
        let any_applies = self.accounts.iter().any(|a| s.applies(&a.id));
        let mut buttons = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(self.button(
                "junk-train",
                t!("junk-learn-from-mail-here"),
                "",
                act(JunkAction::Train),
                false,
                cx,
            ));
        if any_applies {
            buttons = buttons.child(self.button(
                "junk-sweep",
                t!("junk-check-inboxes-now"),
                "spam",
                act(JunkAction::Sweep),
                false,
                cx,
            ));
        }
        buttons = if self.junk.confirm_reset {
            buttons
                .child(self.button(
                    "junk-reset-confirm",
                    t!("junk-forget-for-good"),
                    "trash",
                    act(JunkAction::Reset),
                    true,
                    cx,
                ))
                .child(self.button(
                    "junk-reset-cancel",
                    t!("junk-keep-it"),
                    "",
                    act(JunkAction::CancelReset),
                    false,
                    cx,
                ))
        } else {
            buttons.child(self.button(
                "junk-reset",
                t!("junk-forget-what-it-learned"),
                "",
                act(JunkAction::Reset),
                false,
                cx,
            ))
        };
        rows = rows
            .row(buttons)
            .row(small(t!("junk-learn-caption").into()));

        // The accounts it judges.
        let mut accounts = Rows::new();
        if self.accounts.len() > 1 {
            accounts = self.shown_with(
                accounts,
                s.enabled,
                t!("junk-filter-on-this-computer"),
                |mut accounts| {
                    for a in &self.accounts {
                        accounts = accounts.row(self.switch_setting(
                            &a.email,
                            "",
                            format!("junk-account-{}", a.id),
                            !s.off_for.contains(&a.id),
                            act(JunkAction::ToggleAccount(a.id.clone())),
                            cx,
                        ));
                    }
                    accounts
                },
            );
        }

        // Servers' spam headers.
        let mut trust = Rows::new().row(small(t!("junk-server-headers-caption").into()));
        for a in &self.accounts {
            let rule = s.trust(&a.id);
            trust = trust.row(self.switch_setting(
                &a.email,
                t!("junk-trust-server"),
                format!("junk-trust-{}", a.id),
                rule.is_some(),
                act(JunkAction::ToggleTrust(a.id.clone())),
                cx,
            ));
            if let Some(rule) = rule {
                trust = trust.row(self.trust_rows(&a.id, rule, cx));
            }
        }

        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(self.settings_group(t!("junk-section"), rows))
            .child(self.settings_group(t!("junk-accounts"), accounts))
            .child(self.settings_group(t!("junk-server-headers"), trust))
    }

    /// One trusted server's rule: the filters whose headers count, and
    /// the score from which mail is junk.
    fn trust_rows(&self, account: &str, rule: &HeaderTrust, cx: &Context<Self>) -> Div {
        let act = |a: JunkAction| Action::Junk(a);
        let scores = HeaderTrust::SCORES
            .into_iter()
            .map(|score| {
                let label = match score {
                    None => t!("junk-score-servers-own").to_owned(),
                    Some(n) => t!("junk-score-at-least", score = format!("{n:.0}")),
                };
                (
                    label,
                    act(JunkAction::SetScore(account.to_owned(), score)),
                    rule.score_at_least == score,
                )
            })
            .collect();
        let mut engines = div().flex().flex_col().gap_2();
        for engine in Engine::ALL {
            engines = engines.child(self.switch_setting(
                engine.label(),
                "",
                format!("junk-engine-{account}-{}", engine.key()),
                rule.engines.contains(&engine),
                act(JunkAction::ToggleEngine(account.to_owned(), engine)),
                cx,
            ));
        }
        div().pl_4().flex().flex_col().gap_3().child(engines).child(
            self.setting_row(
                t!("junk-score"),
                t!("junk-score-caption"),
                self.segmented(&format!("junk-score-{account}"), scores, cx)
                    .max_w(px(360.)),
            ),
        )
    }

    /// Above a message a server's spam filter called spam: which filter,
    /// its score, and the way to Spam (or, in Spam, back to the inbox).
    pub(super) fn server_spam_banner(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        let verdict = m.spam_report().filter(|v| v.says_spam())?;
        if matches!(m.folder, Folder::Trash | Folder::Sent | Folder::Drafts) {
            return None;
        }
        let text = match verdict.describe_score() {
            Some(score) => t!(
                "junk-server-says-spam-score",
                engine = verdict.engine.label(),
                score = score
            ),
            None => t!("junk-server-says-spam", engine = verdict.engine.label()),
        };
        let action = if m.folder == Folder::Junk {
            self.button(
                "server-spam-not-spam",
                t!("toolbar-not-spam"),
                "inbox",
                Action::Apply(vec![m.id.clone()], Change::Move(Folder::Inbox)),
                false,
                cx,
            )
        } else {
            self.button(
                "server-spam-move",
                t!("reader-move-to-spam"),
                "spam",
                Action::Apply(vec![m.id.clone()], Change::Move(Folder::Junk)),
                false,
                cx,
            )
        };
        Some(
            self.banner(
                "server-spam-banner",
                "spam",
                BannerStyle::Outlined,
                text,
                [action.into_any_element()],
            )
            .into_any_element(),
        )
    }
}
