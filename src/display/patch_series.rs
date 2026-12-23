//! Send Patches: the dialog that sends a patch series as `git send-email`
//! does (`manage::patch_series`). The patches come from the files `git
//! format-patch` wrote, or, on a computer, from running it on a range of a
//! repository; the dialog numbers them, writes the cover letter and sends
//! each as a message of its own, threaded under the first.
use super::*;
use crate::manage::patch_series::{self as series, Parsed, Series};
use std::path::PathBuf;

/// Whether Git can be run here: not on phones.
const RUNS_GIT: bool = !cfg!(any(target_os = "android", target_os = "ios"));

#[derive(Clone, Debug, PartialEq)]
pub(super) enum PatchSeriesAction {
    /// Opens the dialog.
    Open,
    /// Reads patches from files chosen.
    ChooseFiles,
    /// Chooses the repository Git writes the patches from.
    ChooseRepository,
    /// Runs Git on the range typed.
    LoadRange,
    /// Sends a cover letter first, or not.
    SetCover(bool),
    /// Answers the message open when the dialog opened, or not.
    SetAnswer(bool),
    /// Signs each message (PGP/MIME or S/MIME), or not.
    SetSign(bool),
    Send,
}

/// The message the series can answer: a previous version's cover letter,
/// or a review asking for one.
#[derive(Clone)]
struct Answer {
    id: String,
    subject: String,
    message_id: String,
    references: String,
    to: String,
    cc: String,
}

pub(super) struct PatchSeriesDialog {
    pub(super) to: Entity<InputState>,
    pub(super) cc: Entity<InputState>,
    pub(super) prefix: Entity<InputState>,
    pub(super) version: Entity<InputState>,
    pub(super) range: Entity<InputState>,
    pub(super) cover_subject: Entity<InputState>,
    pub(super) cover_body: Entity<TextareaState>,
    account: Option<Account>,
    repository: Option<PathBuf>,
    parsed: Option<Parsed>,
    cover: bool,
    answer: Option<Answer>,
    answering: bool,
    /// Each message signed, detached (multipart/signed), which `git am`
    /// reads past.
    sign: bool,
    loading: bool,
    /// The series being sent: waiting out its Undo delay, going, or
    /// stopped partway.
    outgoing: Option<Outgoing>,
    /// The next series' token, for its Undo.
    next: u64,
    error: Option<String>,
}

/// A series on its way: its messages as made when Send was asked (their
/// Message-IDs fixed, so a later try threads with what went), and how
/// many have gone.
struct Outgoing {
    account: Account,
    drafts: Vec<Draft>,
    sent: usize,
    state: Going,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Going {
    /// Waiting out the Undo delay (its token).
    Waiting(u64),
    Sending,
    /// Some went, then one didn't: Send goes on from there.
    Stopped,
}

impl PatchSeriesDialog {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let prefix = input("PATCH", false, window, cx);
        prefix.update(cx, |s, cx| s.set_value("PATCH", window, cx));
        Self {
            to: input(t!("patch-series-to-placeholder"), false, window, cx),
            cc: input(t!("patch-series-cc-placeholder"), false, window, cx),
            prefix,
            version: input("1", false, window, cx),
            range: input(t!("patch-series-range-placeholder"), false, window, cx),
            cover_subject: input(t!("patch-series-cover-subject"), false, window, cx),
            cover_body: textarea(t!("patch-series-cover-placeholder"), window, cx),
            account: None,
            repository: None,
            parsed: None,
            cover: true,
            answer: None,
            answering: false,
            sign: false,
            loading: false,
            outgoing: None,
            next: 0,
            error: None,
        }
    }

    /// The one-line fields, for the phone's keyboard.
    pub(super) fn fields(&self) -> [&Entity<InputState>; 6] {
        [
            &self.to,
            &self.cc,
            &self.prefix,
            &self.version,
            &self.range,
            &self.cover_subject,
        ]
    }

    /// Being sent, or about to be: the fields can't change it.
    fn sending(&self) -> bool {
        self.outgoing
            .as_ref()
            .is_some_and(|o| o.state != Going::Stopped)
    }

    /// The series as the dialog has it now.
    fn series(&self, cx: &App) -> Option<Series> {
        let parsed = self.parsed.as_ref()?;
        Some(Series {
            prefix: self.prefix.read(cx).value().trim().to_owned(),
            version: version_typed(self.version.read(cx).value().as_ref()).unwrap_or(1),
            cover: self.cover.then(|| {
                (
                    self.cover_subject.read(cx).value().trim().to_owned(),
                    self.cover_body.read(cx).value().to_string(),
                )
            }),
            patches: parsed.patches.clone(),
        })
    }
}

/// The version typed: empty for 1.
fn version_typed(typed: &str) -> Option<u32> {
    let typed = typed.trim().trim_start_matches(['v', 'V']);
    if typed.is_empty() {
        return Some(1);
    }
    typed.parse().ok().filter(|v| (1..=999).contains(v))
}

impl MailApp {
    pub(super) fn patch_series_action(
        &mut self,
        action: PatchSeriesAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            PatchSeriesAction::Open => self.open_patch_series(w, cx),
            PatchSeriesAction::ChooseFiles => self.patch_series_choose_files(cx),
            PatchSeriesAction::ChooseRepository => self.patch_series_choose_repository(cx),
            PatchSeriesAction::LoadRange => self.patch_series_load_range(cx),
            PatchSeriesAction::SetCover(on) => self.patch_series.cover = on,
            PatchSeriesAction::SetAnswer(on) => self.patch_series_set_answer(on, w, cx),
            PatchSeriesAction::SetSign(on) => self.patch_series.sign = on && self.can_sign(),
            PatchSeriesAction::Send => self.patch_series_send(cx),
        }
        cx.notify();
    }

    /// Opens the dialog, from the account in use; the message open, if
    /// any, is offered to answer.
    fn open_patch_series(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let open = self
            .selected_ref()
            .filter(|m| m.folder != Folder::Drafts && !m.message_id.trim().is_empty())
            .cloned();
        let account = open
            .as_ref()
            .and_then(|m| self.account_of(m))
            .or_else(|| self.workspace_from())
            .or_else(|| self.current_account());
        let Some(account) = account else {
            self.notice(t!("patch-series-no-account"), true, cx);
            return;
        };
        let d = &mut self.patch_series;
        // Changing accounts drops the answer: it was another's message.
        if d.account.as_ref().is_some_and(|a| a.id != account.id) {
            d.answering = false;
        }
        d.answer = open.map(|m| {
            let mut mine = vec![account.email.as_str()];
            mine.extend(account.identities.iter().map(|i| i.email.as_str()));
            let (to, cc) = crate::manage::composing::reply_recipients(&m, true, &mine, &mine);
            Answer {
                id: m.id.clone(),
                subject: m.subject.clone(),
                message_id: m.message_id.clone(),
                references: m.references().to_owned(),
                to,
                cc,
            }
        });
        if d.answer.is_none() {
            d.answering = false;
        }
        d.account = Some(account);
        d.error = None;
        self.menu = None;
        self.modal = Some(Modal::PatchSeries);
        self.anim += 1;
        self.patch_series.to.update(cx, |s, cx| s.focus(w, cx));
    }

    fn patch_series_choose_files(&mut self, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(t!("patch-series-choose-files").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(files))) = picker.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.patch_series_load(move || series::from_files(&files), cx);
            });
        })
        .detach();
    }

    fn patch_series_choose_repository(&mut self, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(t!("patch-series-choose-repository").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut folders))) = picker.await else {
                return;
            };
            let Some(folder) = folders.pop() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.patch_series.repository = Some(folder);
                if !Self::value(&this.patch_series.range, cx).trim().is_empty() {
                    this.patch_series_load_range(cx);
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn patch_series_load_range(&mut self, cx: &mut Context<Self>) {
        let Some(repository) = self.patch_series.repository.clone() else {
            self.patch_series.error = Some(t!("patch-series-choose-repository-first").into());
            return;
        };
        let range = Self::value(&self.patch_series.range, cx);
        if !series::valid_range(&range) {
            self.patch_series.error = Some(t!("patch-series-range-invalid").into());
            return;
        }
        self.patch_series_load(
            move || series::parse(&series::from_git(&repository, &range)?),
            cx,
        );
    }

    /// Reads a series off the window's thread with `read`, then offers it.
    fn patch_series_load(
        &mut self,
        read: impl FnOnce() -> anyhow::Result<Parsed> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.patch_series.loading || self.patch_series.sending() {
            return;
        }
        self.patch_series.loading = true;
        self.patch_series.error = None;
        self.task(
            cx,
            move |_| read(),
            |this, result, cx| {
                this.patch_series.loading = false;
                match result {
                    Ok(parsed) => this.patch_series_loaded(parsed, cx),
                    Err(e) => this.patch_series.error = Some(format!("{e:#}")),
                }
            },
        );
    }

    /// Offers `parsed`: its cover letter's text, and the addresses its
    /// patches name where none are typed yet.
    fn patch_series_loaded(&mut self, parsed: Parsed, cx: &mut Context<Self>) {
        let Some(w) = self.main_window else {
            return;
        };
        // Other patches: a series stopped partway isn't gone on with.
        self.patch_series.outgoing = None;
        let (subject, text) = parsed.cover_text();
        let (to, cc) = parsed.recipients();
        self.patch_series.cover = parsed.cover.is_some() || parsed.patches.len() > 1;
        self.patch_series.parsed = Some(parsed);
        let d = &self.patch_series;
        let (to_field, cc_field) = (d.to.clone(), d.cc.clone());
        let (subject_field, body_field) = (d.cover_subject.clone(), d.cover_body.clone());
        let _ = w.update(cx, |_, w, cx| {
            subject_field.update(cx, |s, cx| s.set_value(subject, w, cx));
            body_field.update(cx, |s, cx| s.set_value(text, w, cx));
            for (field, list) in [(to_field, to), (cc_field, cc)] {
                if field.read(cx).value().trim().is_empty() && !list.is_empty() {
                    field.update(cx, |s, cx| s.set_value(list.join(", "), w, cx));
                }
            }
        });
    }

    /// Answers the message that was open, its people in To and Cc where
    /// nothing is typed yet.
    fn patch_series_set_answer(&mut self, on: bool, w: &mut Window, cx: &mut Context<Self>) {
        let d = &mut self.patch_series;
        let Some(answer) = d.answer.clone() else {
            return;
        };
        d.answering = on;
        if !on {
            return;
        }
        for (field, list) in [(d.to.clone(), answer.to), (d.cc.clone(), answer.cc)] {
            if field.read(cx).value().trim().is_empty() && !list.trim().is_empty() {
                field.update(cx, |s, cx| s.set_value(list, w, cx));
            }
        }
    }

    /// Sends the series: checked first, with the dialog still open; then
    /// the dialog closes and it waits out the Undo delay, and each message
    /// goes in turn, stopping at the first that doesn't. A series stopped
    /// partway goes on from there, as it was made.
    fn patch_series_send(&mut self, cx: &mut Context<Self>) {
        let d = &self.patch_series;
        if d.sending() || d.loading || self.modal != Some(Modal::PatchSeries) {
            return;
        }
        if d.outgoing.is_some() {
            self.patch_series_deliver(cx);
            return;
        }
        let Some(account) = d.account.clone() else {
            return;
        };
        let problem = |text: &str| Some(text.to_owned());
        let to = Self::value(&d.to, cx);
        let cc = Self::value(&d.cc, cx);
        let error = if d.parsed.is_none() {
            problem(t!("patch-series-nothing-to-send"))
        } else if version_typed(&Self::value(&d.version, cx)).is_none() {
            problem(t!("patch-series-version-invalid"))
        } else if d.cover && Self::value(&d.cover_subject, cx).trim().is_empty() {
            problem(t!("patch-series-cover-needs-subject"))
        } else {
            match (
                crate::sync::smtp::recipients(&to),
                crate::sync::smtp::recipients(&cc),
            ) {
                (Ok(t), Ok(_)) if t.is_empty() => problem(t!("patch-series-add-recipient")),
                (Ok(_), Ok(_)) => None,
                (Err(e), _) | (_, Err(e)) => Some(format!("{e:#}")),
            }
        };
        if let Some(error) = error {
            self.patch_series.error = Some(error);
            return;
        }
        let Some(series) = d.series(cx) else {
            return;
        };
        let answer = d.answer.clone().filter(|_| d.answering);
        let sign = d.sign && self.can_sign();
        let base = Draft {
            id: uuid::Uuid::new_v4().simple().to_string(),
            account: account.id.clone(),
            to,
            cc,
            sign,
            // S/MIME only without an OpenPGP key of yours.
            smime: sign && !self.backend.keyring().has_own(),
            ..Draft::default()
        };
        let sender = if account.name.trim().is_empty() {
            account.email.clone()
        } else {
            format!("{} <{}>", account.name.trim(), account.email)
        };
        let email = account.email.clone();
        let mut drafts = series.drafts(
            &base,
            &sender,
            answer
                .as_ref()
                .map(|a| (a.message_id.as_str(), a.references.as_str())),
            || crate::sync::smtp::new_message_id(&email),
        );
        if let (Some(first), Some(a)) = (drafts.first_mut(), &answer) {
            // Marked answered once sent.
            first.original = a.id.clone();
        }
        let count = drafts.len();
        let token = self.patch_series.next;
        self.patch_series.next += 1;
        self.patch_series.error = None;
        self.patch_series.outgoing = Some(Outgoing {
            account,
            drafts,
            sent: 0,
            state: Going::Waiting(token),
        });
        self.modal = None;
        let delay = self.compose_options.undo_send_seconds;
        if delay == 0 {
            self.patch_series_deliver(cx);
            return;
        }
        self.notice_undo(
            t!("patch-series-sending-soon", count = count),
            Undo::PatchSeries(token),
            cx,
        );
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(u64::from(delay)))
                .await;
            let _ = this.update(cx, |this, cx| {
                let waiting = this
                    .patch_series
                    .outgoing
                    .as_ref()
                    .is_some_and(|o| o.state == Going::Waiting(token));
                if waiting {
                    this.patch_series_deliver(cx);
                }
            });
        })
        .detach();
    }

    /// Whether you have a key or certificate to sign with.
    fn can_sign(&self) -> bool {
        self.backend.keyring().has_own() || self.backend.certificates().has_any_own()
    }

    /// Undo: the series `token` isn't sent, if it hasn't started going.
    pub(super) fn cancel_patch_series(&mut self, token: u64, cx: &mut Context<Self>) {
        let d = &mut self.patch_series;
        if d.outgoing.as_ref().map(|o| o.state) == Some(Going::Waiting(token)) {
            d.outgoing = None;
            // Send Patches… has it as it was.
            self.notice(t!("patch-series-canceled"), false, cx);
        }
    }

    /// Sends what is left of the series, then says how it went.
    fn patch_series_deliver(&mut self, cx: &mut Context<Self>) {
        let Some(outgoing) = self.patch_series.outgoing.as_mut() else {
            return;
        };
        // The Undo offered no longer applies.
        if let Going::Waiting(token) = outgoing.state
            && matches!(self.undo, Some(Undo::PatchSeries(t)) if t == token)
        {
            self.undo = None;
            self.status.clear();
        }
        outgoing.state = Going::Sending;
        let account = outgoing.account.clone();
        let mut drafts = std::mem::take(&mut outgoing.drafts);
        let from = outgoing.sent;
        self.patch_series.error = None;
        cx.notify();
        self.task(
            cx,
            move |b| {
                let (sent, error) = series::send_from(&mut drafts, from, |d| b.send(&account, d));
                Ok((drafts, sent, error.map(|e| format!("{e:#}"))))
            },
            move |this, result, cx| {
                let Ok((drafts, sent, error)) = result else {
                    return;
                };
                let count = drafts.len();
                let d = &mut this.patch_series;
                match error {
                    None => {
                        d.outgoing = None;
                        d.parsed = None;
                        if this.modal == Some(Modal::PatchSeries) {
                            this.modal = None;
                        }
                        this.notice(t!("patch-series-sent", count = count), false, cx);
                    }
                    Some(error) => {
                        let text = t!(
                            "patch-series-stopped",
                            sent = sent,
                            count = count,
                            error = error
                        );
                        // Nothing went: the dialog's fields make it again.
                        d.outgoing = d.outgoing.take().filter(|_| sent > 0).map(|o| Outgoing {
                            drafts,
                            sent,
                            state: Going::Stopped,
                            ..o
                        });
                        d.error = Some(text.clone());
                        this.notice(text, true, cx);
                    }
                }
            },
        );
    }

    /// A series still waiting out its Undo delay goes now: Picacho is
    /// quitting. Waited on at most `QUIT_WAIT`, as redirects are.
    pub(super) fn patch_series_pending_on_quit(&mut self) {
        const QUIT_WAIT: Duration = Duration::from_secs(20);
        let waiting = self
            .patch_series
            .outgoing
            .as_ref()
            .is_some_and(|o| matches!(o.state, Going::Waiting(_)));
        if !waiting {
            return;
        }
        let Some(mut o) = self.patch_series.outgoing.take() else {
            return;
        };
        let backend = self.backend.clone();
        let (done, finished) = std::sync::mpsc::channel();
        let spawned = crate::sys::thread::Builder::new()
            .name("picacho-patches-on-quit".into())
            .spawn(move || {
                let (_, error) =
                    series::send_from(&mut o.drafts, o.sent, |d| backend.send(&o.account, d));
                if let Some(e) = error {
                    eprintln!("Picacho: a patch series couldn't be sent while quitting: {e:#}");
                }
                let _ = done.send(());
            });
        if spawned.is_err() || finished.recv_timeout(QUIT_WAIT).is_err() {
            eprintln!("Picacho: quitting before a patch series was sent");
        }
    }

    /// The dialog: where the patches come from, who they go to, how
    /// they're numbered, the cover letter, and the subjects they go with.
    pub(super) fn patch_series_modal(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let d = &self.patch_series;
        let height = px(if self.mobile.on { mobile::TOUCH } else { 34. });
        let small = |id: &'static str, text: String| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .text_size(c.ts(12.))
                .line_height(relative(1.4))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let labeled = |id: &'static str, label: &str, state: &Entity<InputState>| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .flex()
                .flex_col()
                .gap_1()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(label.to_owned()),
                )
                .child(
                    field(Input::new(state), c, d.sending())
                        .h(height)
                        .text_size(c.ts(13.)),
                )
        };
        let mut sources = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(self.button(
                "patch-series-files",
                t!("patch-series-choose-files"),
                "paperclip",
                Action::PatchSeries(PatchSeriesAction::ChooseFiles),
                false,
                cx,
            ));
        if RUNS_GIT {
            sources = sources.child(self.button(
                "patch-series-repository",
                t!("patch-series-choose-repository"),
                "folder",
                Action::PatchSeries(PatchSeriesAction::ChooseRepository),
                false,
                cx,
            ));
        }
        let mut body = div()
            .id("patch-series")
            .debug_selector(|| "patch-series".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(small(
                "patch-series-explained",
                t!("patch-series-explained").to_owned(),
            ))
            .child(sources);
        if RUNS_GIT && let Some(repository) = &d.repository {
            body = body.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(small(
                        "patch-series-repository-path",
                        repository.display().to_string(),
                    ))
                    .child(
                        div()
                            .flex()
                            .items_end()
                            .gap_2()
                            .child(labeled(
                                "patch-series-range",
                                t!("patch-series-range"),
                                &d.range,
                            ))
                            .child(self.button(
                                "patch-series-load",
                                t!("patch-series-load"),
                                "",
                                Action::PatchSeries(PatchSeriesAction::LoadRange),
                                false,
                                cx,
                            )),
                    ),
            );
        }
        if d.loading {
            body = body.child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(13.))
                    .text_color(rgb(c.muted))
                    .child(spinner(12., c.muted))
                    .child(t!("patch-series-reading")),
            );
        }
        if let Some(error) = &d.error {
            body = body.child(
                small("patch-series-error", error.clone())
                    .text_color(rgb(c.danger))
                    .role(Role::Label)
                    .aria_value(error.clone())
                    .aria_live(Live::Assertive),
            );
        }
        if let Some(o) = d.outgoing.as_ref().filter(|o| o.state == Going::Stopped) {
            body = body.child(small(
                "patch-series-partly-sent",
                t!(
                    "patch-series-partly-sent",
                    sent = o.sent,
                    count = o.drafts.len()
                ),
            ));
        }
        if let Some(a) = &d.account {
            body = body.child(small(
                "patch-series-from",
                t!("patch-series-from", address = a.email.as_str()),
            ));
        }
        body = body
            .child(labeled("patch-series-to", t!("patch-series-to"), &d.to))
            .child(labeled("patch-series-cc", t!("patch-series-cc"), &d.cc));
        if let Some(a) = &d.answer {
            body = body.child(
                self.toggle_row(
                    &t!("patch-series-answer", subject = a.subject.as_str()),
                    t!("patch-series-answer-caption"),
                    self.switch(
                        "patch-series-answer".into(),
                        d.answering,
                        Action::PatchSeries(PatchSeriesAction::SetAnswer(!d.answering)),
                        cx,
                    )
                    .debug_selector(|| "patch-series-answer".into()),
                ),
            );
        }
        if self.can_sign() {
            body = body.child(
                self.toggle_row(
                    t!("patch-series-sign"),
                    t!("patch-series-sign-caption"),
                    self.switch(
                        "patch-series-sign".into(),
                        d.sign,
                        Action::PatchSeries(PatchSeriesAction::SetSign(!d.sign)),
                        cx,
                    )
                    .debug_selector(|| "patch-series-sign".into()),
                ),
            );
        }
        body = body.child(
            div()
                .flex()
                .gap_2()
                .child(labeled(
                    "patch-series-prefix",
                    t!("patch-series-prefix"),
                    &d.prefix,
                ))
                .child(div().w(px(96.)).child(labeled(
                    "patch-series-version",
                    t!("patch-series-version"),
                    &d.version,
                ))),
        );
        let Some(parsed) = &d.parsed else {
            return body.into_any_element();
        };
        body = body.child(
            self.toggle_row(
                t!("patch-series-cover"),
                t!("patch-series-cover-caption"),
                self.switch(
                    "patch-series-cover".into(),
                    d.cover,
                    Action::PatchSeries(PatchSeriesAction::SetCover(!d.cover)),
                    cx,
                )
                .debug_selector(|| "patch-series-cover".into()),
            ),
        );
        if d.cover {
            body = body
                .child(labeled(
                    "patch-series-cover-subject",
                    t!("patch-series-cover-subject"),
                    &d.cover_subject,
                ))
                .child(
                    div()
                        .id("patch-series-cover-text")
                        .debug_selector(|| "patch-series-cover-text".into())
                        .h(px(180.))
                        .child(
                            textarea_field(Textarea::new(&d.cover_body), c, d.sending())
                                .h_full()
                                .font_family(
                                    theme::mono_font().unwrap_or_else(|| "monospace".into()),
                                )
                                .text_size(c.ts(12.)),
                        ),
                );
        }
        let subjects = d.series(cx).map(|s| s.subjects()).unwrap_or_default();
        let mut list = div()
            .id("patch-series-subjects")
            .debug_selector(|| "patch-series-subjects".into())
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("patch-series-count", count = parsed.patches.len())),
            );
        for (i, subject) in subjects.into_iter().enumerate() {
            list = list.child(
                div()
                    .id(("patch-series-subject", i))
                    .text_size(c.ts(12.))
                    .font_family(theme::mono_font().unwrap_or_else(|| "monospace".into()))
                    .truncate()
                    .child(subject),
            );
        }
        body.child(list).into_any_element()
    }

    /// The dialog's buttons: Cancel and Send.
    pub(super) fn patch_series_footer(&self, footer: Div, cx: &Context<Self>) -> Div {
        let d = &self.patch_series;
        let count = d.series(cx).map(|s| s.subjects().len()).unwrap_or(0);
        footer
            .child(div().flex_1())
            .child(self.button(
                "patch-series-cancel",
                t!("ui-cancel"),
                "",
                Action::Close,
                false,
                cx,
            ))
            .child(
                self.button(
                    "patch-series-send",
                    &match d.outgoing.as_ref() {
                        Some(o) if o.state == Going::Stopped => t!(
                            "patch-series-send-rest",
                            count = o.drafts.len().saturating_sub(o.sent)
                        ),
                        Some(_) => t!("patch-series-sending").to_owned(),
                        None => t!("patch-series-send", count = count),
                    },
                    "send",
                    Action::PatchSeries(PatchSeriesAction::Send),
                    true,
                    cx,
                )
                .when(d.sending() || count == 0, |b| b.opacity(0.6)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, open, store};
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn versions_are_numbers_from_one() {
        assert_eq!(version_typed(""), Some(1));
        assert_eq!(version_typed(" 3 "), Some(3));
        assert_eq!(version_typed("v2"), Some(2));
        assert_eq!(version_typed("0"), None);
        assert_eq!(version_typed("two"), None);
    }

    #[gpui::test]
    fn patches_read_from_files_are_numbered_and_checked_before_sending(cx: &mut TestAppContext) {
        let store = store();
        let mut a = Account::new(Provider::Imap);
        a.name = "Ana Diaz".into();
        a.email = "ana@example.com".into();
        store.save_account(&a).unwrap();
        let (view, cx) = open(store, cx);
        view.update(cx, |this, _| this.account = Some(a.id.clone()));
        act(&view, Action::PatchSeries(PatchSeriesAction::Open), cx);
        frame(cx);
        view.read_with(cx, |this, _| {
            assert!(this.modal == Some(Modal::PatchSeries));
        });
        for part in [
            "patch-series-explained",
            "patch-series-files",
            "patch-series-to",
            "patch-series-send",
        ] {
            assert!(cx.debug_bounds(part).is_some(), "{part}");
        }
        // Nothing read yet: nothing to send.
        act(&view, Action::PatchSeries(PatchSeriesAction::Send), cx);
        view.read_with(cx, |this, _| {
            assert!(this.patch_series.error.is_some());
            assert!(!this.patch_series.sending());
        });
        let hash = "0123456789abcdef0123456789abcdef01234567";
        let one = |n: usize, title: &str| {
            format!(
                "From {hash} Mon Sep 17 00:00:00 2001\nFrom: Ana Diaz <ana@example.com>\n\
                 Subject: [PATCH {n}/2] {title}\nTo: list@example.org\n\n{title}\n---\n"
            )
        };
        let parsed = series::parse(&format!("{}{}", one(1, "a: one"), one(2, "a: two"))).unwrap();
        view.update(cx, |this, cx| this.patch_series_loaded(parsed, cx));
        frame(cx);
        view.read_with(cx, |this, cx| {
            let d = &this.patch_series;
            // The addresses Git wrote in, and a cover letter for two.
            assert_eq!(MailApp::value(&d.to, cx), "list@example.org");
            assert!(d.cover);
            assert_eq!(
                d.series(cx).unwrap().subjects()[1..],
                ["[PATCH 1/2] a: one", "[PATCH 2/2] a: two"]
            );
        });
        assert!(cx.debug_bounds("patch-series-subjects").is_some());
        assert!(cx.debug_bounds("patch-series-cover-subject").is_some());
        // A cover letter needs its subject; a version is a number.
        act(&view, Action::PatchSeries(PatchSeriesAction::Send), cx);
        view.read_with(cx, |this, _| {
            assert!(!this.patch_series.sending());
            assert!(this.patch_series.error.is_some());
        });
        view.update_in(cx, |this, w, cx| {
            MailApp::set(&this.patch_series.cover_subject, "Two things", w, cx);
            MailApp::set(&this.patch_series.version, "x", w, cx);
            this.handle(Action::PatchSeries(PatchSeriesAction::Send), w, cx);
            assert!(!this.patch_series.sending());
            MailApp::set(&this.patch_series.version, "v2", w, cx);
            assert_eq!(
                this.patch_series.series(cx).unwrap().subjects()[0],
                "[PATCH v2 0/2] Two things"
            );
        });
        act(
            &view,
            Action::PatchSeries(PatchSeriesAction::SetCover(false)),
            cx,
        );
        view.read_with(cx, |this, cx| {
            assert_eq!(
                this.patch_series.series(cx).unwrap().subjects(),
                ["[PATCH v2 1/2] a: one", "[PATCH v2 2/2] a: two"]
            );
        });
        // Sent: the dialog closes and the series waits out the Undo
        // delay, where Undo keeps it from going.
        view.update_in(cx, |this, w, cx| {
            this.compose_options.undo_send_seconds = 30;
            this.handle(Action::PatchSeries(PatchSeriesAction::Send), w, cx);
            assert!(this.modal.is_none());
            assert!(this.patch_series.sending());
            assert!(matches!(this.undo, Some(Undo::PatchSeries(_))));
            this.undo(cx);
            assert!(this.patch_series.outgoing.is_none());
        });
        // Opened again, the series is there as it was.
        act(&view, Action::PatchSeries(PatchSeriesAction::Open), cx);
        view.read_with(cx, |this, cx| {
            assert!(this.modal == Some(Modal::PatchSeries));
            assert_eq!(this.patch_series.series(cx).unwrap().patches.len(), 2);
        });
        act(&view, Action::Close, cx);
        view.read_with(cx, |this, _| assert!(this.modal.is_none()));
    }
}
