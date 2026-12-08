//! Read Aloud in the window (see `manage::speech`): the open message, or
//! the daily digest shown, read by the system's voices, for people who
//! don't run a screen reader, with a small player over the window's
//! bottom (above a phone's bar): back a sentence, play or pause, on a
//! sentence, what's being read with the word spoken marked, the speed, and
//! closing it (which stops reading).
//!
//! It starts from the reader's toolbar (`Tool::ReadAloud`, on the toolbar
//! where Settings → Appearance → Toolbars puts it), a message's menu, the
//! digest page's Read Aloud, the command palette and its shortcut
//! (`read-aloud`, which pauses and goes on while something is read, and
//! otherwise reads the digest page shown, else the open message). A
//! message's text is put together off the window's thread (its HTML is
//! parsed); the player speaks on a thread of its own and wakes the window
//! only when its status changed, at most one wake waiting at a time.
//!
//! Reading stops when the app lock locks (nothing is read out from behind
//! it), when the window retires to the background, and when it goes.
use super::*;
use crate::manage::speech::{self, Player, Rate, Script, State, Status};
use std::sync::atomic::AtomicBool;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum ReadAloudAction {
    /// Reads this message aloud (pauses or goes on, if it's being read).
    Message(String),
    /// Reads the digest the Summary's Daily digest page shows.
    Digest,
    /// Pauses or goes on; with nothing being read, reads the digest page
    /// shown, else the open message.
    Toggle,
    /// Stops reading and closes the player.
    Stop,
    /// On (or back) by so many sentences.
    Skip(isize),
    /// The speeds, to choose one.
    SpeedMenu,
    SetSpeed(Rate),
    Faster,
    Slower,
    /// Whether a reply's quoted message and the signature are read too.
    SetQuoted(bool),
}

/// What is being read.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Source {
    Message(String),
    Digest(crate::manage::summarize::digest::DigestId),
}

/// Read Aloud as the window has it.
pub(super) struct ReadAloud {
    /// Made when first needed; dropped with the window.
    player: Option<Player>,
    /// The player's latest status.
    pub(super) status: Status,
    /// What's being read (the player is shown while there is something).
    pub(super) source: Option<Source>,
    /// Its title, for the player.
    pub(super) title: String,
    pub(super) settings: speech::Settings,
    /// A message's text is being put together: the ask it is for (a later
    /// ask, or Stop, makes it stale).
    preparing: Option<u64>,
    asks: u64,
}

impl ReadAloud {
    pub(super) fn new(store: &crate::manage::store::Store) -> Self {
        Self {
            player: None,
            status: Status::default(),
            source: None,
            title: String::new(),
            settings: speech::Settings::load(store),
            preparing: None,
            asks: 0,
        }
    }

    /// Whether something is loaded to read (playing, paused, finished or
    /// failed): the player is shown.
    pub(super) fn shown(&self) -> bool {
        self.source.is_some()
    }

    /// Whether `source` is what's being read now (or put together to be).
    pub(super) fn reading(&self, source: &Source) -> bool {
        self.source.as_ref() == Some(source)
    }

    /// Stops reading and forgets what was read (the player is hidden).
    pub(super) fn halt(&mut self) {
        if let Some(player) = &self.player {
            player.stop();
        }
        self.preparing = None;
        self.source = None;
        self.title.clear();
        self.status = Status {
            rate: self.settings.rate,
            ..Status::default()
        };
    }

    /// Whether the player is speaking now.
    pub(super) fn playing(&self) -> bool {
        self.preparing.is_some() || self.status.state == State::Playing
    }

    /// The player's own status, where there is a player.
    #[cfg(test)]
    pub(super) fn player_status(&self) -> Option<Status> {
        self.player.as_ref().map(Player::status)
    }
}

impl MailApp {
    pub(super) fn read_aloud_action(
        &mut self,
        action: ReadAloudAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            ReadAloudAction::Message(id) => self.read_message_aloud(id, cx),
            ReadAloudAction::Digest => self.read_digest_aloud(cx),
            ReadAloudAction::Toggle => {
                if self.read_aloud.shown() && self.read_aloud.preparing.is_none() {
                    if let Some(player) = &self.read_aloud.player {
                        player.toggle();
                    }
                } else if self.read_aloud.preparing.is_some() {
                    // Asked again while it's put together: as Stop.
                    self.stop_reading_aloud(cx);
                } else if self.summary_open && self.summary_digest {
                    self.read_digest_aloud(cx);
                } else if let Some(id) = self.selected.clone() {
                    self.read_message_aloud(id, cx);
                }
            }
            ReadAloudAction::Stop => self.stop_reading_aloud(cx),
            ReadAloudAction::Skip(by) => {
                if let Some(player) = &self.read_aloud.player {
                    player.skip(by);
                }
            }
            ReadAloudAction::SpeedMenu => {
                let now = self.read_aloud.settings.rate;
                let entries = Rate::STEPS
                    .into_iter()
                    .map(|rate| {
                        checked(
                            rate.label(),
                            rate == now,
                            Action::ReadAloud(ReadAloudAction::SetSpeed(rate)),
                        )
                    })
                    .collect();
                self.open_menu_here(entries, w, cx);
            }
            ReadAloudAction::SetSpeed(rate) => self.set_reading_speed(rate, cx),
            ReadAloudAction::Faster => {
                let rate = self.read_aloud.settings.rate.faster();
                self.set_reading_speed(rate, cx);
            }
            ReadAloudAction::Slower => {
                let rate = self.read_aloud.settings.rate.slower();
                self.set_reading_speed(rate, cx);
            }
            ReadAloudAction::SetQuoted(on) => {
                self.read_aloud.settings.quoted = on;
                self.read_aloud.settings.save(&self.backend.store);
            }
        }
        cx.notify();
    }

    fn set_reading_speed(&mut self, rate: Rate, cx: &mut Context<Self>) {
        self.read_aloud.settings.rate = rate;
        self.read_aloud.settings.save(&self.backend.store);
        if let Some(player) = &self.read_aloud.player {
            player.set_rate(rate);
        }
        // The player says the new speed once it has it; shown at once.
        self.read_aloud.status.rate = rate;
        cx.notify();
    }

    /// The player, made (with what wakes the window) when first needed.
    fn read_aloud_player(&mut self, cx: &mut Context<Self>) -> &Player {
        if self.read_aloud.player.is_none() {
            let (wake, mut woken) = futures::channel::mpsc::unbounded::<()>();
            // One wake waiting at most: the window reads the latest status.
            let waiting = Arc::new(AtomicBool::new(false));
            let theirs = waiting.clone();
            let ring = move || {
                if !theirs.swap(true, std::sync::atomic::Ordering::AcqRel) {
                    let _ = wake.unbounded_send(());
                }
            };
            #[cfg(test)]
            let player = Player::silent(ring);
            #[cfg(not(test))]
            let player = Player::new(ring);
            self.read_aloud.player = Some(player);
            cx.spawn(async move |this, cx| {
                use futures::StreamExt;
                while woken.next().await.is_some() {
                    waiting.store(false, std::sync::atomic::Ordering::Release);
                    if this
                        .update(cx, |this, cx| this.read_aloud_changed(cx))
                        .is_err()
                    {
                        break;
                    }
                }
            })
            .detach();
        }
        self.read_aloud.player.as_ref().expect("made just above")
    }

    /// The player's status changed: shown.
    pub(super) fn read_aloud_changed(&mut self, cx: &mut Context<Self>) {
        let Some(player) = &self.read_aloud.player else {
            return;
        };
        let status = player.status();
        if status == self.read_aloud.status {
            return;
        }
        let failed = status.state == State::Failed && self.read_aloud.status.state != State::Failed;
        self.read_aloud.status = status;
        // Said to screen readers too, as a notice is.
        if failed && let Some(error) = self.read_aloud.status.error.clone() {
            announce::announce(cx, error, announce::Politeness::Assertive);
        }
        cx.notify();
    }

    /// Reads `script` (of `source`) from its start.
    fn play_aloud(&mut self, source: Source, script: Script, cx: &mut Context<Self>) {
        let rate = self.read_aloud.settings.rate;
        self.read_aloud.title = script.title.clone();
        self.read_aloud.source = Some(source);
        self.read_aloud.preparing = None;
        self.read_aloud.status = Status {
            state: State::Playing,
            count: script.len(),
            text: script
                .utterances
                .first()
                .map(|u| u.text.clone())
                .unwrap_or_default(),
            rate,
            ..Status::default()
        };
        self.read_aloud_player(cx).play(script, 0, rate);
        cx.notify();
    }

    /// Reads the message `id` aloud: its text put together off the window's
    /// thread (the list may hold only its summary, and HTML is parsed).
    /// Asked again while it's read, pauses or goes on.
    fn read_message_aloud(&mut self, id: String, cx: &mut Context<Self>) {
        let source = Source::Message(id.clone());
        if self.read_aloud.reading(&source) && self.read_aloud.preparing.is_none() {
            if let Some(player) = &self.read_aloud.player {
                player.toggle();
            }
            return;
        }
        let listed = self.messages.find(&id).cloned();
        if listed.is_none() && self.selected.as_deref() != Some(id.as_str()) {
            return;
        }
        if let Some(player) = &self.read_aloud.player {
            player.stop();
        }
        self.read_aloud.asks += 1;
        let ask = self.read_aloud.asks;
        self.read_aloud.preparing = Some(ask);
        self.read_aloud.source = Some(source.clone());
        self.read_aloud.title = listed
            .as_ref()
            .map(|m| speech::script::one_line(&m.subject, 160))
            .unwrap_or_default();
        self.read_aloud.status = Status {
            rate: self.read_aloud.settings.rate,
            ..Status::default()
        };
        let quoted = self.read_aloud.settings.quoted;
        cx.notify();
        self.task(
            cx,
            move |b| {
                // The list may hold only its summary: the whole message
                // from the store (decrypted as the reader shows it).
                let mail = match listed {
                    Some(m) if m.body.is_some() || m.html.is_some() => m,
                    _ => b
                        .store
                        .message(&id)?
                        .ok_or_else(|| anyhow::anyhow!(t!("read-aloud-message-gone")))?
                        .into(),
                };
                Ok(speech::script::message(&mail, quoted))
            },
            move |this, result, cx| {
                if this.read_aloud.preparing != Some(ask) {
                    // Stopped, or another asked for since.
                    return;
                }
                match result {
                    Ok(script) => this.play_aloud(source, script, cx),
                    Err(e) => {
                        this.read_aloud.preparing = None;
                        this.read_aloud.source = None;
                        this.notice(format!("{e:#}"), true, cx);
                    }
                }
            },
        );
    }

    /// Reads the digest the Daily digest page shows.
    fn read_digest_aloud(&mut self, cx: &mut Context<Self>) {
        let Some((id, script)) = self.digest_script() else {
            return;
        };
        let source = Source::Digest(id);
        if self.read_aloud.reading(&source) {
            if let Some(player) = &self.read_aloud.player {
                player.toggle();
            }
            return;
        }
        self.read_aloud.asks += 1;
        self.play_aloud(source, script, cx);
    }

    /// Stops reading and closes the player.
    pub(super) fn stop_reading_aloud(&mut self, cx: &mut Context<Self>) {
        self.read_aloud.halt();
        cx.notify();
    }

    /// The reader toolbar's (and a message menu's) words for reading `id`
    /// aloud: Read Aloud, or Pause and Resume while it's read.
    pub(super) fn read_aloud_tool(&self, id: &str) -> (&'static str, &'static str) {
        let source = Source::Message(id.to_owned());
        if !self.read_aloud.reading(&source) {
            return (t!("read-aloud-read-message"), "volume-2");
        }
        if self.read_aloud.playing() {
            (t!("read-aloud-pause"), "pause")
        } else {
            (t!("read-aloud-play"), "play")
        }
    }

    /// The player: back, play or pause, on; what's read with its word
    /// marked and how far along; the speed; close. `None` with nothing
    /// to read.
    pub(super) fn read_aloud_player_bar(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        if !self.read_aloud.shown() {
            return None;
        }
        let c = self.colors();
        let ra = &self.read_aloud;
        let status = &ra.status;
        let preparing = ra.preparing.is_some();
        let size = if c.touch { mobile::TOUCH } else { 30. };
        let icon_size = if c.touch { 20. } else { 15. };
        let act = |a: ReadAloudAction| Action::ReadAloud(a);
        let control =
            |id: &'static str, icon: &'static str, label: String, action: Action, enabled: bool| {
                div()
                    .id(id)
                    .debug_selector(move || id.into())
                    .role(Role::Button)
                    .aria_label(label.clone())
                    .size(px(size))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .when(enabled, |d| {
                        d.cursor_pointer()
                            .hover(move |s| s.bg(rgb(c.soft)))
                            .active(|s| s.opacity(0.75))
                            .when(!c.touch, |d| {
                                d.tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
                            })
                            .on_click(cx.listener(move |this, _, w, cx| {
                                cx.stop_propagation();
                                this.handle(action.clone(), w, cx)
                            }))
                    })
                    .when(!enabled, |d| d.opacity(0.4))
                    .child(icon_el(icon, icon_size, c.text))
            };
        let playing = status.state == State::Playing || preparing;
        let finished = status.state == State::Finished;
        let can_skip = !preparing && status.count > 0 && status.state != State::Idle;
        let (play_icon, play_label) = if playing {
            ("pause", t!("read-aloud-pause"))
        } else if finished {
            ("refresh", t!("read-aloud-play-again"))
        } else {
            ("play", t!("read-aloud-play"))
        };
        let play_label = shortcuts::tip(play_label, "read-aloud", cx);
        let play = div()
            .id("read-aloud-play")
            .debug_selector(|| "read-aloud-play".into())
            .role(Role::Button)
            .aria_label(play_label.clone())
            .size(px(size + 4.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(rgb(c.accent))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.accent_hover)))
            .active(|s| s.opacity(0.85))
            .when(!c.touch, |d| {
                let tip = play_label.clone();
                d.tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
            })
            .on_click(cx.listener(|this, _, w, cx| {
                cx.stop_propagation();
                this.handle(Action::ReadAloud(ReadAloudAction::Toggle), w, cx)
            }))
            .child(if preparing {
                spinner(icon_size, c.on_accent).into_any_element()
            } else {
                icon_el(play_icon, icon_size, c.on_accent).into_any_element()
            });
        // What's being read: the sentence, with the word spoken marked.
        let shown: AnyElement = match (status.state, &status.error) {
            (State::Failed, Some(error)) => div()
                .id("read-aloud-error")
                .debug_selector(|| "read-aloud-error".into())
                .text_color(rgb(c.danger))
                .line_clamp(2)
                .child(error.clone())
                .into_any_element(),
            _ if preparing => div()
                .text_color(rgb(c.muted))
                .child(t!("read-aloud-preparing"))
                .into_any_element(),
            (State::Finished, _) => div()
                .text_color(rgb(c.muted))
                .child(t!("read-aloud-finished"))
                .into_any_element(),
            _ => {
                let text = status.text.clone();
                let highlights: Vec<(std::ops::Range<usize>, HighlightStyle)> = status
                    .word
                    .filter(|(s, e)| {
                        s < e
                            && *e <= text.len()
                            && text.is_char_boundary(*s)
                            && text.is_char_boundary(*e)
                    })
                    .map(|(s, e)| {
                        (
                            s..e,
                            HighlightStyle {
                                color: Some(rgb(c.accent).into()),
                                background_color: Some(rgb(c.soft).into()),
                                font_weight: Some(FontWeight::SEMIBOLD),
                                ..Default::default()
                            },
                        )
                    })
                    .into_iter()
                    .collect();
                div()
                    .id("read-aloud-text")
                    .debug_selector(|| "read-aloud-text".into())
                    .line_clamp(2)
                    .child(StyledText::new(SharedString::from(text)).with_highlights(highlights))
                    .into_any_element()
            }
        };
        let progress = (status.count > 0 && !preparing).then(|| {
            t!(
                "read-aloud-progress",
                at = (status.index + 1).min(status.count),
                count = status.count
            )
        });
        let title = if ra.title.is_empty() {
            t!("read-aloud-player").to_owned()
        } else {
            ra.title.clone()
        };
        let middle = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(1.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .child(div().flex_1().min_w_0().truncate().child(title))
                    .children(progress.map(|p| {
                        div()
                            .id("read-aloud-progress")
                            .debug_selector(|| "read-aloud-progress".into())
                            .flex_shrink_0()
                            .child(p)
                    })),
            )
            .child(
                div()
                    .id("read-aloud-now")
                    .role(Role::Status)
                    .text_size(c.ts(13.))
                    .line_height(relative(1.35))
                    .child(shown),
            );
        let speed_label = status.rate.label();
        let speed = div()
            .id("read-aloud-speed")
            .debug_selector(|| "read-aloud-speed".into())
            .role(Role::Button)
            .aria_label(t!("read-aloud-speed", speed = speed_label.clone()))
            .h(px(size))
            .min_w(px(size + 10.))
            .px_2()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .border_1()
            .border_color(rgb(c.border))
            .text_size(c.ts(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.soft)))
            .when(!c.touch, |d| {
                let tip = t!("read-aloud-speed", speed = speed_label.clone());
                d.tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
            })
            .on_click(cx.listener(|this, _, w, cx| {
                cx.stop_propagation();
                this.handle(Action::ReadAloud(ReadAloudAction::SpeedMenu), w, cx)
            }))
            .child(speed_label);
        Some(
            div()
                .id("read-aloud-bar")
                .debug_selector(|| "read-aloud-bar".into())
                .role(Role::Toolbar)
                .aria_label(t!("read-aloud-player"))
                .w_full()
                .flex()
                .items_center()
                .gap(px(if c.touch { 4. } else { 6. }))
                .pl_2()
                .pr_2()
                .py(px(if c.touch { 6. } else { 7. }))
                .rounded(px(radius_lg()))
                .bg(rgb(c.raised))
                .border_1()
                .border_color(rgb(c.border))
                .shadow_lg()
                // Clicks on it stay on it.
                .occlude()
                .child(control(
                    "read-aloud-previous",
                    "skip-back",
                    t!("read-aloud-previous").to_owned(),
                    act(ReadAloudAction::Skip(-1)),
                    can_skip,
                ))
                .child(play)
                .child(control(
                    "read-aloud-next",
                    "skip-forward",
                    t!("read-aloud-next").to_owned(),
                    act(ReadAloudAction::Skip(1)),
                    can_skip && !finished,
                ))
                .child(div().w(px(4.)).flex_shrink_0())
                .child(middle)
                .child(speed)
                .child(control(
                    "read-aloud-close",
                    "close",
                    shortcuts::tip(t!("read-aloud-stop"), "stop-reading-aloud", cx),
                    act(ReadAloudAction::Stop),
                    true,
                )),
        )
    }

    /// The player over the desktop window's bottom, centered (lifted over
    /// the notice when both would meet).
    pub(super) fn read_aloud_layer(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if self.modal.is_some() || self.onboarding {
            return None;
        }
        let bar = self.read_aloud_player_bar(cx)?;
        let width = f32::from(window::content_size(window).width);
        let pill = (width - 40.).clamp(240., 620.);
        let left = ((width - pill) / 2.).max(0.);
        // The notice sits at the lower right, up to 500 wide.
        let lifted = !self.status.is_empty() && left + pill > width - 520.;
        Some(
            div()
                .absolute()
                .bottom(px(if lifted { 84. } else { 20. }))
                .left(px(left))
                .w(px(pill))
                .child(bar)
                .into_any_element(),
        )
    }

    /// Settings → Reading → Read Aloud: its speed, whether quoted text is
    /// read, and what this computer lacks for it, if anything.
    pub(super) fn read_aloud_settings(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let settings = self.read_aloud.settings;
        let speed = self
            .segmented(
                "read-aloud-speed-choice",
                Rate::STEPS
                    .into_iter()
                    .map(|rate| {
                        (
                            rate.label(),
                            Action::ReadAloud(ReadAloudAction::SetSpeed(rate)),
                            rate == settings.rate,
                        )
                    })
                    .collect(),
                cx,
            )
            .max_w(px(520.));
        let quoted = self
            .switch(
                "read-aloud-quoted".into(),
                settings.quoted,
                Action::ReadAloud(ReadAloudAction::SetQuoted(!settings.quoted)),
                cx,
            )
            .debug_selector(|| "read-aloud-quoted".into());
        let mut rows = Rows::new()
            .row(self.setting_row(
                t!("read-aloud-settings-speed"),
                t!("read-aloud-settings-speed-explained"),
                speed,
            ))
            .row(self.toggle_row(
                t!("read-aloud-settings-quoted"),
                t!("read-aloud-settings-quoted-explained"),
                quoted,
            ));
        if let speech::Availability::Missing(why) = speech::availability() {
            rows = rows.row(
                div()
                    .id("read-aloud-missing")
                    .debug_selector(|| "read-aloud-missing".into())
                    .flex()
                    .items_start()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(div().pt(px(2.)).child(icon_el("info", 13., c.muted)))
                    .child(div().flex_1().min_w_0().child(why)),
            );
        }
        rows
    }
}
