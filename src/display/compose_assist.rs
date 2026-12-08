//! Writing help in the app: Settings → Local AI → Writing help, and open
//! composers kept in step with it (`composer/assist.rs` is the composer's
//! side: its menu, slash commands and panel).
//!
//! Off by default and under Local AI's own switch. On, Settings says who
//! helps write in the reader's language (`compose_assist::settings_plan`,
//! asked off the window's thread), offers Picacho's own model where the
//! system has none (Qwen3, shared with summaries: downloaded, and deleted,
//! as summaries' is), and a second switch, off by default, suggests
//! replies as a reply opens. Off forgets nothing (nothing is kept) and
//! deletes Picacho's own model unless summaries still use it.
use super::*;
use crate::manage::compose_assist as ca;
use crate::manage::local_ai;
use crate::manage::summarize::{Plan, Service};
use crate::manage::translate::detect;

/// What Settings → Local AI → Writing help does.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum WritingAction {
    /// Turns writing help on, or off (deleting Picacho's own model unless
    /// summaries use it).
    SetOn(bool),
    /// Suggests replies as a reply opens (or stops).
    SetRepliesOnOpen(bool),
    /// Downloads Picacho's own model.
    Download,
    /// Deletes Picacho's own model.
    Delete,
}

/// Writing help's state in the app.
#[derive(Default)]
pub(super) struct WritingHelp {
    /// Settings' switch (and Local AI's).
    pub(super) on: bool,
    /// Replies are suggested as a reply opens.
    pub(super) replies_on_open: bool,
    /// Who helps, and in which language, as last asked (off the window's
    /// thread).
    pub(super) planned: Option<(Plan, String)>,
    /// Who helps is being asked.
    planning: bool,
}

impl WritingHelp {
    pub(super) fn new(store: &Store) -> Self {
        Self {
            on: ca::enabled(store),
            replies_on_open: ca::replies_on_open(store),
            ..Default::default()
        }
    }
}

impl MailApp {
    pub(super) fn writing_action(&mut self, action: WritingAction, cx: &mut Context<Self>) {
        match action {
            WritingAction::SetOn(on) => self.set_writing_help(on, cx),
            WritingAction::SetRepliesOnOpen(on) => {
                let on = on && self.writing.on;
                self.writing.replies_on_open = on;
                self.backend
                    .store
                    .set_preference_soon(ca::REPLIES_PREFERENCE, if on { "true" } else { "false" });
                self.sync_composers_assist(cx);
            }
            WritingAction::Download => {
                if self.writing.on {
                    self.download_summary_model(None, cx);
                }
            }
            WritingAction::Delete => self.delete_summary_model(cx),
        }
        cx.notify();
    }

    /// Turns writing help on (with Local AI), or off: open composers stop
    /// offering it (dropping what they were doing), and Picacho's own model
    /// is deleted off the window's thread unless summaries use it.
    pub(super) fn set_writing_help(&mut self, on: bool, cx: &mut Context<Self>) {
        let on = on && self.local_ai;
        let was = self.writing.on;
        self.writing.on = on;
        self.writing.planned = None;
        self.backend
            .store
            .set_preference_soon(ca::ENABLED_PREFERENCE, if on { "true" } else { "false" });
        if on {
            self.writing.replies_on_open = ca::replies_on_open(&self.backend.store);
            self.plan_writing(cx);
        } else {
            self.writing.replies_on_open = false;
            self.backend
                .store
                .set_preference_soon(ca::REPLIES_PREFERENCE, "false");
            // A download under way is let go of as it finishes
            // (`download_summary_model`).
            if was && !self.summarizing.downloading {
                self.task(
                    cx,
                    |b| {
                        // Turned on again meanwhile: nothing to delete.
                        if ca::enabled(&b.store) {
                            return Ok(());
                        }
                        ca::turn_off(&b.store)
                    },
                    |this, result, cx| {
                        if let Err(e) = result {
                            this.notice(format!("{e:#}"), true, cx);
                        }
                        this.replan_summaries(cx);
                    },
                );
            }
        }
        self.sync_composers_assist(cx);
        cx.notify();
    }

    /// Open composers offer writing help as Settings says.
    pub(super) fn sync_composers_assist(&mut self, cx: &mut Context<Self>) {
        let (on, replies) = (self.writing.on, self.writing.replies_on_open);
        for composer in self.composers.clone() {
            composer.update(cx, |c, cx| c.set_assist(on, replies, cx));
        }
    }

    /// Asks again who helps write (a model came or went).
    pub(super) fn replan_writing(&mut self, cx: &mut Context<Self>) {
        self.writing.planned = None;
        self.plan_writing(cx);
    }

    /// Asks who helps write, for Settings, off the window's thread (the
    /// system may take a moment the first time).
    pub(super) fn plan_writing(&mut self, cx: &mut Context<Self>) {
        if !self.writing.on || self.writing.planning {
            return;
        }
        self.writing.planning = true;
        super::summarize::off_thread(
            self,
            cx,
            |b| {
                let store = &b.store;
                let language =
                    crate::manage::translate::base(&crate::manage::summarize::language(store));
                Ok((ca::settings_plan(store), language))
            },
            |this, result, _| {
                this.writing.planning = false;
                if this.writing.on {
                    this.writing.planned = result.ok();
                }
            },
        );
    }

    /// Settings → Local AI → Writing help: on or off, who helps, Picacho's
    /// own model (download, delete), and replies as a reply opens.
    pub(super) fn writing_group(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let w = &self.writing;
        let rows = Rows::new().row(div().when(!self.local_ai, |d| d.opacity(0.5)).child(
            self.switch_setting(
                t!("local-ai-writing-help-me-write"),
                t!("local-ai-writing-help-me-write-caption"),
                "writing-help".into(),
                w.on,
                // Needs Local AI on first.
                Action::Writing(WritingAction::SetOn(self.local_ai && !w.on)),
                cx,
            ),
        ));
        self.shown_with(
            rows,
            w.on,
            t!("local-ai-writing-help-me-write"),
            |mut rows| {
                let who = match &w.planned {
                    None => t!("local-ai-writing-checking").to_owned(),
                    Some((plan, language)) => {
                        let language = detect::name(language);
                        match plan {
                            Plan::Ready(service) => t!(
                                "local-ai-writing-ready",
                                service = service.label(),
                                language = language
                            ),
                            Plan::Download(_) => t!(
                                "local-ai-writing-plan-download",
                                model = Service::Local.label(),
                                language = language
                            ),
                            Plan::Unavailable => {
                                t!("local-ai-writing-unavailable", language = language)
                            }
                        }
                    }
                };
                rows = rows.row(
                    div()
                        .id("writing-help-who")
                        .debug_selector(|| "writing-help-who".into())
                        .child(self.setting_label(t!("local-ai-writing-who"), &who)),
                );
                if cfg!(feature = "qwen3") {
                    let store = &self.backend.store;
                    let disk = local_ai::on_disk(store);
                    let model = &local_ai::SUMMARIES;
                    let installed = disk.has(model);
                    let downloading = self.summarizing.downloading;
                    let size = super::ai::mb(model.size);
                    let status = if downloading {
                        t!(
                            "summarize-local-downloading",
                            percent = format!("{:.0}", self.model_fraction(model) * 100.),
                            size = size
                        )
                    } else if installed {
                        t!(
                            "summarize-local-downloaded",
                            size = super::ai::mb(disk.size(model))
                        )
                    } else {
                        t!("summarize-local-not-downloaded", size = size)
                    };
                    let control: AnyElement = if downloading {
                        div()
                            .id("writing-help-local-progress")
                            .debug_selector(|| "writing-help-local-progress".into())
                            .relative()
                            .size(px(22.))
                            .child(
                                ring(self.model_fraction(model), c.border, c.accent)
                                    .absolute()
                                    .inset_0(),
                            )
                            .into_any_element()
                    } else if installed {
                        self.button(
                            "writing-help-local-delete",
                            t!("summarize-delete"),
                            "trash",
                            Action::Writing(WritingAction::Delete),
                            false,
                            cx,
                        )
                        .into_any_element()
                    } else {
                        self.button(
                            "writing-help-local-download",
                            t!("summarize-download"),
                            "download",
                            Action::Writing(WritingAction::Download),
                            false,
                            cx,
                        )
                        .into_any_element()
                    };
                    let credit = Service::Local.credit().unwrap_or_default();
                    rows = rows.row(
                        div()
                            .id("writing-help-local")
                            .debug_selector(|| "writing-help-local".into())
                            .child(self.setting_row(
                                Service::Local.label(),
                                &format!("{status} · {credit}"),
                                control,
                            )),
                    );
                }
                rows.row(self.switch_setting(
                    t!("local-ai-writing-replies-on-open"),
                    t!("local-ai-writing-replies-on-open-caption"),
                    "writing-help-replies".into(),
                    w.replies_on_open,
                    Action::Writing(WritingAction::SetRepliesOnOpen(!w.replies_on_open)),
                    cx,
                ))
            },
        )
    }
}
