//! Ask Your Inbox in the window (`manage::ask`): the dialog where a
//! question is typed and its answer shows, each citation opening the
//! message, attachment page, event or note it names; and its group in
//! Settings → Local AI, with the model server it may use.
use super::*;
use crate::manage::ask::{self, Answer, Engine, Stage, Target, server};
use crate::sync::model_server::Reach;
use std::sync::Mutex;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum AskInboxAction {
    /// Opens the dialog.
    Open,
    /// Asks the question typed.
    Submit,
    /// Stops the question being answered.
    Stop,
    /// Opens the answer's source at this index.
    Cite(usize),
    /// Turns Ask Your Inbox on or off.
    SetOn(bool),
    /// Turns the model server on or off.
    SetServerOn(bool),
    ServerKind(server::Kind),
    ServerContext(usize),
    /// Uses the server for summaries too, or not.
    ServerSummaries(bool),
    /// Uses the server for writing help too, or not.
    ServerWriting(bool),
    /// Asks the server which models it has.
    FindModels,
    /// Takes one of the models found.
    PickModel(String),
    SaveServer,
    ForgetKey,
}

/// A question being answered.
struct Running {
    generation: u64,
    cancel: Arc<AtomicBool>,
    stage: Arc<Mutex<Option<Stage>>>,
}

pub(super) struct AskInbox {
    pub(super) on: bool,
    pub(super) input: Entity<InputState>,
    running: Option<Running>,
    /// Where the question being answered has got to, as last looked at.
    stage: Option<Stage>,
    generation: u64,
    /// The question answered, and its answer or why there's none.
    asked: String,
    answer: Option<Rc<Answer>>,
    error: Option<String>,
    /// Who wrote the answer being written (its model's name).
    writer: String,
    /// The model server's settings, as last saved, and the fields
    /// changing them.
    server: server::Settings,
    pub(super) url: Entity<InputState>,
    pub(super) model: Entity<InputState>,
    pub(super) key: Entity<InputState>,
    has_key: bool,
    models: Vec<String>,
    finding: bool,
    saving: bool,
    /// What the last save or look for models said, and whether it went.
    status: Option<(bool, String)>,
}

impl AskInbox {
    pub(super) fn new(store: &Store, window: &mut Window, cx: &mut App) -> Self {
        let settings = server::settings(store);
        let url = input(settings.kind.default_url(), false, window, cx);
        url.update(cx, |s, cx| s.set_value(settings.url.clone(), window, cx));
        let model = input("qwen3:14b", false, window, cx);
        model.update(cx, |s, cx| s.set_value(settings.model.clone(), window, cx));
        Self {
            on: ask::enabled(store),
            input: input(t!("ask-inbox-placeholder"), false, window, cx),
            running: None,
            stage: None,
            generation: 0,
            asked: String::new(),
            answer: None,
            error: None,
            writer: String::new(),
            server: settings,
            url,
            model,
            key: input(t!("ask-inbox-key-placeholder"), true, window, cx),
            has_key: false,
            models: Vec::new(),
            finding: false,
            saving: false,
            status: None,
        }
    }

    /// The fields, for the phone's keyboard.
    pub(super) fn fields(&self) -> [(&Entity<InputState>, bool); 4] {
        [
            (&self.input, false),
            (&self.url, true),
            (&self.model, false),
            (&self.key, false),
        ]
    }
}

/// How often the dialog looks at where a question has got to.
const STAGE_EVERY: Duration = Duration::from_millis(250);

impl MailApp {
    pub(super) fn ask_inbox_action(
        &mut self,
        action: AskInboxAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            AskInboxAction::Open => {
                self.menu = None;
                self.modal = Some(Modal::AskInbox);
                self.anim += 1;
                self.ask_inbox.input.update(cx, |s, cx| s.focus(w, cx));
            }
            AskInboxAction::Submit => self.ask_inbox_submit(cx),
            AskInboxAction::Stop => self.ask_inbox_stop(),
            AskInboxAction::Cite(i) => self.ask_inbox_cite(i, w, cx),
            AskInboxAction::SetOn(on) => self.set_ask_inbox(on, cx),
            AskInboxAction::SetServerOn(on) => {
                let mut settings = self.ask_inbox_typed(cx);
                settings.on = on && server::reach() != Reach::Off;
                if !settings.on || !settings.model.trim().is_empty() {
                    let key = self.ask_inbox_take_key(w, cx);
                    self.ask_inbox_save(settings, key, cx);
                } else {
                    // Kept once a model is named.
                    self.ask_inbox.server.on = true;
                }
            }
            AskInboxAction::ServerKind(kind) => {
                self.ask_inbox.server.kind = kind;
                self.ask_inbox.models.clear();
                self.ask_inbox.status = None;
                let placeholder = kind.default_url();
                self.ask_inbox.url.update(cx, |s, cx| {
                    s.set_placeholder(placeholder, w, cx);
                    s.set_value("", w, cx);
                });
            }
            AskInboxAction::ServerContext(tokens) => self.ask_inbox.server.context = tokens,
            AskInboxAction::ServerSummaries(on) => {
                let mut settings = self.ask_inbox_typed(cx);
                settings.summaries = on;
                let key = self.ask_inbox_take_key(w, cx);
                self.ask_inbox_save(settings, key, cx);
            }
            AskInboxAction::ServerWriting(on) => {
                let mut settings = self.ask_inbox_typed(cx);
                settings.writing = on;
                let key = self.ask_inbox_take_key(w, cx);
                self.ask_inbox_save(settings, key, cx);
            }
            AskInboxAction::FindModels => self.ask_inbox_find_models(cx),
            AskInboxAction::PickModel(name) => {
                self.ask_inbox
                    .model
                    .update(cx, |s, cx| s.set_value(name, w, cx));
            }
            AskInboxAction::SaveServer => {
                let settings = self.ask_inbox_typed(cx);
                let key = self.ask_inbox_take_key(w, cx);
                self.ask_inbox_save(settings, key, cx);
            }
            AskInboxAction::ForgetKey => {
                self.ask_inbox
                    .key
                    .update(cx, |s, cx| s.set_value("", w, cx));
                super::summarize::off_thread(
                    self,
                    cx,
                    |_| server::set_key(""),
                    |this, result, _| match result {
                        Ok(()) => this.ask_inbox.has_key = false,
                        Err(e) => this.ask_inbox.status = Some((false, format!("{e:#}"))),
                    },
                );
            }
        }
        cx.notify();
    }

    /// Reads what's kept for Ask Your Inbox off the window's thread: whether
    /// the model server's key is in the keychain.
    pub(super) fn load_ask_inbox(&mut self, cx: &mut Context<Self>) {
        if !self.ask_inbox.server.on {
            return;
        }
        super::summarize::off_thread(
            self,
            cx,
            |_| Ok(server::has_key()),
            |this, has, _| this.ask_inbox.has_key = has.unwrap_or(false),
        );
    }

    /// Turns Ask Your Inbox on (with Local AI) or off, stopping a question
    /// being answered.
    pub(super) fn set_ask_inbox(&mut self, on: bool, cx: &mut Context<Self>) {
        let on = on && self.local_ai;
        self.ask_inbox.on = on;
        self.backend
            .store
            .set_preference_soon(ask::ENABLED_PREFERENCE, if on { "true" } else { "false" });
        if !on {
            self.ask_inbox_stop();
            self.ask_inbox.answer = None;
            self.ask_inbox.error = None;
            if self.modal == Some(Modal::AskInbox) {
                self.modal = None;
            }
        }
        cx.notify();
    }

    /// The model server's settings as the fields say.
    fn ask_inbox_typed(&self, cx: &App) -> server::Settings {
        server::Settings {
            url: self.ask_inbox.url.read(cx).value().trim().to_owned(),
            model: self.ask_inbox.model.read(cx).value().trim().to_owned(),
            ..self.ask_inbox.server.clone()
        }
    }

    /// The key typed, the field emptied: it's kept in the keychain, not
    /// left in the field.
    fn ask_inbox_take_key(&mut self, w: &mut Window, cx: &mut Context<Self>) -> String {
        let key = self.ask_inbox.key.read(cx).value().trim().to_owned();
        self.ask_inbox
            .key
            .update(cx, |s, cx| s.set_value("", w, cx));
        key
    }

    /// Keeps `settings` (and `key`, where one was typed) off the window's
    /// thread.
    fn ask_inbox_save(&mut self, settings: server::Settings, key: String, cx: &mut Context<Self>) {
        self.ask_inbox.saving = true;
        self.ask_inbox.status = None;
        super::summarize::off_thread(
            self,
            cx,
            move |b| {
                server::save(&b.store, &settings)?;
                if !key.is_empty() {
                    server::set_key(&key)?;
                }
                Ok((server::settings(&b.store), server::has_key()))
            },
            |this, result, cx| {
                this.ask_inbox.saving = false;
                // Who summarizes and helps write may have changed.
                this.summarizing.planned = None;
                this.plan_summaries(cx);
                this.replan_writing(cx);
                match result {
                    Ok((saved, has_key)) => {
                        let on = saved.on;
                        this.ask_inbox.server = saved;
                        this.ask_inbox.has_key = has_key;
                        this.ask_inbox.status =
                            on.then(|| (true, t!("ask-inbox-server-saved").to_owned()));
                    }
                    Err(e) => this.ask_inbox.status = Some((false, format!("{e:#}"))),
                }
            },
        );
    }

    /// Asks the server at the address typed which models it has.
    fn ask_inbox_find_models(&mut self, cx: &mut Context<Self>) {
        let settings = self.ask_inbox_typed(cx);
        let key = self.ask_inbox.key.read(cx).value().trim().to_owned();
        self.ask_inbox.finding = true;
        self.ask_inbox.status = None;
        super::summarize::off_thread(
            self,
            cx,
            move |_| server::models(&settings, Some(&key)),
            |this, result, _| {
                this.ask_inbox.finding = false;
                match result {
                    Ok(models) if models.is_empty() => {
                        this.ask_inbox.models.clear();
                        this.ask_inbox.status = Some((false, t!("ask-inbox-no-models").to_owned()))
                    }
                    Ok(models) => this.ask_inbox.models = models,
                    Err(e) => this.ask_inbox.status = Some((false, format!("{e:#}"))),
                }
            },
        );
    }

    fn ask_inbox_stop(&mut self) {
        if let Some(running) = self.ask_inbox.running.take() {
            running.cancel.store(true, Ordering::Relaxed);
        }
        self.ask_inbox.stage = None;
    }

    /// Asks the question typed, off the window's thread, stopping one
    /// being answered.
    fn ask_inbox_submit(&mut self, cx: &mut Context<Self>) {
        let question = self.ask_inbox.input.read(cx).value().trim().to_owned();
        if question.is_empty() || !self.ask_inbox.on {
            return;
        }
        self.ask_inbox_stop();
        self.ask_inbox.generation += 1;
        let generation = self.ask_inbox.generation;
        let cancel = Arc::new(AtomicBool::new(false));
        let stage = Arc::new(Mutex::new(Some(Stage::Searching)));
        self.ask_inbox.running = Some(Running {
            generation,
            cancel: cancel.clone(),
            stage: stage.clone(),
        });
        self.ask_inbox.stage = Some(Stage::Searching);
        self.ask_inbox.asked = question.clone();
        self.ask_inbox.answer = None;
        self.ask_inbox.error = None;
        self.ask_inbox.writer.clear();
        // Where it has got to, looked at while it runs.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(STAGE_EVERY).await;
                let going = this
                    .update(cx, |this, cx| {
                        let Some(running) = this
                            .ask_inbox
                            .running
                            .as_ref()
                            .filter(|r| r.generation == generation)
                        else {
                            return false;
                        };
                        let now = *running.stage.lock().unwrap_or_else(|e| e.into_inner());
                        if now != this.ask_inbox.stage {
                            this.ask_inbox.stage = now;
                            if let Some(Stage::Writing(engine)) = now {
                                this.ask_inbox.writer = writer_name(engine, &this.backend.store);
                            }
                            cx.notify();
                        }
                        true
                    })
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
        })
        .detach();
        super::summarize::off_thread(
            self,
            cx,
            move |b| {
                ask::ask(&b, &question, &ask::Within::everything(), &cancel, &|s| {
                    *stage.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
                })
            },
            move |this, result, cx| {
                if this
                    .ask_inbox
                    .running
                    .as_ref()
                    .is_none_or(|r| r.generation != generation)
                {
                    return;
                }
                this.ask_inbox.running = None;
                this.ask_inbox.stage = None;
                match result {
                    Ok(answer) => {
                        announce::announce(
                            cx,
                            if answer.nothing_found {
                                t!("ask-inbox-nothing-found").to_owned()
                            } else {
                                answer.text.clone()
                            },
                            announce::Politeness::Polite,
                        );
                        this.ask_inbox.answer = Some(Rc::new(answer));
                    }
                    Err(e) if crate::manage::summarize::stopped(&e) => {}
                    Err(e) => this.ask_inbox.error = Some(format!("{e:#}")),
                }
            },
        );
    }

    /// Opens the answer's source `i`.
    fn ask_inbox_cite(&mut self, i: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(source) = self
            .ask_inbox
            .answer
            .as_ref()
            .and_then(|a| a.sources.get(i))
            .cloned()
        else {
            return;
        };
        match source.target {
            Target::Message {
                account,
                id,
                mailbox,
            } => {
                self.modal = None;
                self.open_notified(
                    crate::display::notify::Target {
                        account,
                        mailbox,
                        message: Some(id),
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
            Target::Attachment { mail, index, page } => {
                let item = crate::manage::attachments::Item { mail, index };
                self.open_attachment_preview(item, cx);
                if let (Some(page), Some(preview)) = (page, self.attachment_preview.clone()) {
                    preview.update(cx, |p, _| p.start_at_page(page));
                }
            }
            Target::Event {
                uid,
                start,
                all_day,
                occurrence,
            } => {
                self.modal = None;
                let day = if all_day {
                    chrono::DateTime::from_timestamp(start, 0).map(|d| d.date_naive())
                } else {
                    chrono::DateTime::from_timestamp(start, 0)
                        .map(|d| d.with_timezone(&chrono::Local).date_naive())
                };
                if let Some(day) = day {
                    self.open_reminded(
                        crate::display::notify::Reminded::Event {
                            uid,
                            day,
                            occurrence,
                        },
                        w,
                        cx,
                    );
                }
            }
            Target::Note { notebook, uid } => {
                use super::calendar_views::{AppView, CalAction};
                self.modal = None;
                let open = CalAction::Open(AppView::Notes);
                if self.mobile.on {
                    self.mobile_push(Action::Calendar(open), w, cx);
                } else {
                    self.cal_action(open, w, cx);
                }
                self.handle(Action::Notes(notes::NoteAction::Edit(notebook, uid)), w, cx);
            }
        }
    }

    /// The dialog: the question, then what's being done, the answer with
    /// its sources, or why there's none.
    pub(super) fn ask_inbox_modal(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let a = &self.ask_inbox;
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let running = a.running.is_some();
        let button = if running {
            self.button(
                "ask-inbox-stop",
                t!("ask-inbox-stop"),
                "close",
                Action::AskInbox(AskInboxAction::Stop),
                false,
                cx,
            )
        } else {
            self.button(
                "ask-inbox-ask",
                t!("ask-inbox-ask"),
                "sparkles",
                Action::AskInbox(AskInboxAction::Submit),
                true,
                cx,
            )
        };
        let mut body = div()
            .id("ask-inbox")
            .debug_selector(|| "ask-inbox".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("ask-inbox-question")
                            .debug_selector(|| "ask-inbox-question".into())
                            .flex_1()
                            .min_w_0()
                            .child(
                                field(Input::new(&a.input), c, false)
                                    .h(px(if self.mobile.on { mobile::TOUCH } else { 39. }))
                                    .text_size(c.ts(13.)),
                            ),
                    )
                    .child(button),
            );
        if !a.on {
            return body
                .child(small(t!("ask-turn-on-first").to_owned()))
                .into_any_element();
        }
        if running {
            let doing = match a.stage {
                Some(Stage::Writing(_)) if !a.writer.is_empty() => {
                    t!("ask-inbox-writing", model = a.writer.as_str())
                }
                Some(Stage::Writing(_)) => t!("ask-inbox-writing-plain").to_owned(),
                _ => t!("ask-inbox-searching").to_owned(),
            };
            return body
                .child(
                    div()
                        .id("ask-inbox-running")
                        .debug_selector(|| "ask-inbox-running".into())
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(c.ts(13.))
                        .text_color(rgb(c.muted))
                        .child(spinner(12., c.muted))
                        .child(doing),
                )
                .into_any_element();
        }
        if let Some(error) = &a.error {
            return body
                .child(
                    div()
                        .id("ask-inbox-error")
                        .debug_selector(|| "ask-inbox-error".into())
                        .text_size(c.ts(13.))
                        .text_color(rgb(c.danger))
                        .child(error.clone()),
                )
                .into_any_element();
        }
        let Some(answer) = a.answer.clone() else {
            return body
                .child(small(t!("ask-inbox-caption").to_owned()))
                .into_any_element();
        };
        body = body.child(
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .truncate()
                .child(a.asked.clone()),
        );
        if answer.nothing_found {
            body = body.child(
                div()
                    .id("ask-inbox-nothing")
                    .debug_selector(|| "ask-inbox-nothing".into())
                    .text_size(c.ts(14.))
                    .child(t!("ask-inbox-nothing-found")),
            );
        } else {
            body = body.child(self.ask_inbox_answer_text(&answer, cx));
            if !answer.grounded {
                body = body.child(
                    div()
                        .id("ask-inbox-uncited")
                        .debug_selector(|| "ask-inbox-uncited".into())
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.warning))
                        .child(icon_el("warning", 12., c.warning))
                        .child(t!("ask-inbox-uncited")),
                );
            }
            if !answer.sources.is_empty() {
                body = body
                    .child(self.section(t!("ask-inbox-sources")))
                    .child(self.ask_inbox_sources(&answer, cx));
            }
            body = body.child(small(t!(
                "ask-inbox-answered-by",
                model = answer.engine.as_str(),
                count = answer.read
            )));
            body = body.child(small(t!("ask-inbox-check").to_owned()));
        }
        if answer.withheld > 0 {
            body = body.child(small(t!("ask-inbox-withheld", count = answer.withheld)));
        }
        body.into_any_element()
    }

    /// The answer's text, each citation a link to its source.
    fn ask_inbox_answer_text(&self, answer: &Answer, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let highlights: Vec<(std::ops::Range<usize>, HighlightStyle)> = answer
            .citations
            .iter()
            .map(|(range, _)| {
                (
                    range.clone(),
                    HighlightStyle {
                        color: Some(rgb(c.accent).into()),
                        font_weight: Some(FontWeight::SEMIBOLD),
                        ..Default::default()
                    },
                )
            })
            .collect();
        let ranges: Vec<std::ops::Range<usize>> =
            answer.citations.iter().map(|(r, _)| r.clone()).collect();
        let targets: Vec<usize> = answer.citations.iter().map(|(_, n)| *n).collect();
        let view = cx.entity().downgrade();
        let styled =
            StyledText::new(SharedString::from(answer.text.clone())).with_highlights(highlights);
        div()
            .id("ask-inbox-answer")
            .debug_selector(|| "ask-inbox-answer".into())
            .role(Role::Paragraph)
            .aria_label(answer.text.clone())
            .text_size(c.ts(14.))
            .line_height(relative(1.55))
            .child(
                InteractiveText::new("ask-inbox-answer-text", styled).on_click(
                    ranges,
                    move |i, w, cx| {
                        if let Some(&n) = targets.get(i) {
                            let _ = view.update(cx, |this, cx| {
                                this.handle(Action::AskInbox(AskInboxAction::Cite(n)), w, cx)
                            });
                        }
                    },
                ),
            )
            .into_any_element()
    }

    /// The sources cited, numbered as the answer cites them, each opening
    /// what it is.
    fn ask_inbox_sources(&self, answer: &Answer, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let mut list = div()
            .id("ask-inbox-source-list")
            .debug_selector(|| "ask-inbox-source-list".into())
            .flex()
            .flex_col()
            .gap_1();
        for (i, s) in answer.sources.iter().enumerate() {
            let (icon, what) = match &s.target {
                Target::Message { .. } => ("mail", String::new()),
                Target::Attachment { page: Some(p), .. } => {
                    ("paperclip", t!("ask-inbox-page", page = p + 1))
                }
                Target::Attachment { .. } => ("paperclip", String::new()),
                Target::Event { .. } => ("calendar", String::new()),
                Target::Note { .. } => ("sticky-note", String::new()),
            };
            let detail = [what, s.who.clone(), date_short(s.date)]
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            let title = if s.title.trim().is_empty() {
                t!("ui-no-subject").to_owned()
            } else {
                s.title.clone()
            };
            let label = format!("{} {title}, {detail}", i + 1);
            let open = cx.listener(move |this, _, w, cx| {
                this.handle(Action::AskInbox(AskInboxAction::Cite(i)), w, cx)
            });
            list = list.child(
                div()
                    .id(SharedString::from(format!("ask-inbox-source-{i}")))
                    .debug_selector(move || format!("ask-inbox-source-{i}"))
                    .role(Role::Link)
                    .aria_label(label)
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_2()
                    .py_1()
                    .rounded(px(radius_sm()))
                    .cursor_pointer()
                    .hover(move |d| d.bg(rgb(c.soft)))
                    .on_click(open)
                    .child(
                        div()
                            .w(px(22.))
                            .flex_shrink_0()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.accent))
                            .child(format!("[{}]", i + 1)),
                    )
                    .child(icon_el(icon, 13., c.muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().text_size(c.ts(13.)).truncate().child(title))
                            .child(
                                div()
                                    .text_size(c.ts(11.))
                                    .text_color(rgb(c.muted))
                                    .truncate()
                                    .child(detail),
                            ),
                    ),
            );
        }
        list.into_any_element()
    }

    /// Settings → Local AI → Ask Your Inbox: its switch, and the model
    /// server it may use.
    pub(super) fn ask_inbox_group(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let a = &self.ask_inbox;
        let rows = Rows::new().row(div().when(!self.local_ai, |d| d.opacity(0.5)).child(
            self.switch_setting(
                t!("ask-inbox-ask-your-inbox"),
                t!("ask-inbox-switch-caption"),
                "ask-inbox".into(),
                a.on,
                // Needs Local AI on first.
                Action::AskInbox(AskInboxAction::SetOn(self.local_ai && !a.on)),
                cx,
            ),
        ));
        self.shown_with(rows, a.on, t!("ask-inbox-ask-your-inbox"), |rows| {
            let reach = server::reach();
            let rows = rows.row(self.setting_row(
                t!("ask-inbox-who"),
                t!("ask-inbox-who-caption"),
                self.button(
                    "ask-inbox-open",
                    t!("ask-inbox-open"),
                    "sparkles",
                    Action::AskInbox(AskInboxAction::Open),
                    false,
                    cx,
                ),
            ));
            let server_caption = match reach {
                Reach::Off => t!("ask-server-off"),
                Reach::Loopback => t!("ask-inbox-server-caption-here"),
                Reach::Network => t!("ask-inbox-server-caption"),
            };
            let rows = rows.row(div().when(reach == Reach::Off, |d| d.opacity(0.5)).child(
                self.switch_setting(
                    t!("ask-inbox-use-a-server"),
                    server_caption,
                    "ask-inbox-server".into(),
                    a.server.on,
                    Action::AskInbox(AskInboxAction::SetServerOn(
                        reach != Reach::Off && !a.server.on,
                    )),
                    cx,
                ),
            ));
            self.shown_with(rows, a.server.on, t!("ask-inbox-use-a-server"), |rows| {
                let kinds = server::Kind::ALL
                    .into_iter()
                    .map(|k| {
                        (
                            k.label().to_owned(),
                            Action::AskInbox(AskInboxAction::ServerKind(k)),
                            a.server.kind == k,
                        )
                    })
                    .collect();
                let contexts = server::CONTEXTS
                    .into_iter()
                    .map(|n| {
                        (
                            t!("ask-inbox-context-k", size = n / 1024),
                            Action::AskInbox(AskInboxAction::ServerContext(n)),
                            a.server.context() == n,
                        )
                    })
                    .collect();
                let text_field = |id: &'static str, state: &Entity<InputState>| {
                    div()
                        .id(id)
                        .debug_selector(move || id.into())
                        .w(px(420.))
                        .max_w_full()
                        .child(field(Input::new(state), c, a.saving))
                };
                let mut model = div().flex().flex_col().gap_2().child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(text_field("ask-inbox-model", &a.model))
                        .child(
                            self.button(
                                "ask-inbox-find-models",
                                t!("ask-inbox-find-models"),
                                "search",
                                Action::AskInbox(AskInboxAction::FindModels),
                                false,
                                cx,
                            )
                            .when(a.finding, |d| d.opacity(0.6).child(spinner(11., c.muted))),
                        ),
                );
                if !a.models.is_empty() {
                    model = model.child(div().flex().flex_wrap().gap_1().children(
                        a.models.iter().enumerate().map(|(i, m)| {
                            self.button(
                                SharedString::from(format!("ask-inbox-model-{i}")),
                                m,
                                "",
                                Action::AskInbox(AskInboxAction::PickModel(m.clone())),
                                false,
                                cx,
                            )
                        }),
                    ));
                }
                let key_caption = if a.has_key {
                    t!("ask-inbox-key-kept")
                } else {
                    t!("ask-inbox-key-caption")
                };
                let mut key = div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(text_field("ask-inbox-key", &a.key));
                if a.has_key {
                    key = key.child(self.link(
                        "ask-inbox-forget-key",
                        t!("ask-inbox-forget-key"),
                        Action::AskInbox(AskInboxAction::ForgetKey),
                        cx,
                    ));
                }
                let status = if a.saving {
                    Some((c.muted, t!("ask-inbox-saving").to_owned()))
                } else {
                    a.status
                        .as_ref()
                        .map(|(ok, said)| (if *ok { c.accent } else { c.danger }, said.clone()))
                };
                rows.row(self.setting(
                    t!("ask-inbox-server-kind"),
                    "",
                    self.segmented("ask-inbox-kind", kinds, cx),
                ))
                .row(self.setting(
                    t!("ask-inbox-address"),
                    t!("ask-inbox-address-caption"),
                    text_field("ask-inbox-url", &a.url),
                ))
                .row(self.setting(t!("ask-inbox-model"), "", model))
                .row(self.setting(t!("ask-inbox-key"), key_caption, key))
                .row(self.setting(
                    t!("ask-inbox-context"),
                    t!("ask-inbox-context-caption"),
                    self.segmented("ask-inbox-context", contexts, cx),
                ))
                .row(self.switch_setting(
                    t!("ask-inbox-server-summaries"),
                    t!("ask-inbox-server-summaries-caption"),
                    "ask-inbox-server-summaries".into(),
                    a.server.summaries,
                    Action::AskInbox(AskInboxAction::ServerSummaries(!a.server.summaries)),
                    cx,
                ))
                .row(self.switch_setting(
                    t!("ask-inbox-server-writing"),
                    t!("ask-inbox-server-writing-caption"),
                    "ask-inbox-server-writing".into(),
                    a.server.writing,
                    Action::AskInbox(AskInboxAction::ServerWriting(!a.server.writing)),
                    cx,
                ))
                .row(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("ask-inbox-server-status")
                                .debug_selector(|| "ask-inbox-server-status".into())
                                .flex_1()
                                .min_w(px(160.))
                                .text_size(c.ts(12.))
                                .children(
                                    status.map(|(color, said)| {
                                        div().text_color(rgb(color)).child(said)
                                    }),
                                ),
                        )
                        .child(self.button(
                            "ask-inbox-save",
                            t!("ask-inbox-save"),
                            "",
                            Action::AskInbox(AskInboxAction::SaveServer),
                            true,
                            cx,
                        )),
                )
            })
        })
    }
}

/// Who writes an answer, as the dialog says while it's written.
fn writer_name(engine: Engine, store: &Store) -> String {
    engine.label(store)
}

#[cfg(test)]
#[path = "ask_inbox_tests.rs"]
mod tests;
