//! Voice notes in the reader (`manage::voice_note`): an Ogg Opus
//! attachment gets a player under its row, Play and its waveform. Play
//! downloads and decodes it off the window's thread, draws its waveform
//! and plays it; a click on the waveform goes there. One plays at a time,
//! and it stops when another message opens. Phones open such files with
//! the system's app instead.
use super::*;
use crate::manage::voice_note;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum VoiceAction {
    /// Plays or pauses the open message's attachment (by index).
    Toggle(usize),
    /// Goes to a fraction of it.
    Seek(usize, f32),
}

/// The voice note loaded in the reader.
pub(super) struct VoiceNote {
    /// The message's id and the attachment's index.
    key: (String, usize),
    state: State,
    /// Where to start once it's loaded.
    #[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
    from: f32,
}

enum State {
    Loading,
    Failed(String),
    Ready {
        peaks: Vec<f32>,
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        player: voice_note::Player,
    },
}

impl VoiceNote {
    /// The message it's attached to, by id.
    pub(super) fn message(&self) -> &str {
        &self.key.0
    }
}

impl MailApp {
    /// The loaded voice note's waveform (tests).
    #[cfg(test)]
    pub(super) fn voice_note_peaks(&self) -> Option<Vec<f32>> {
        match &self.voice_note.as_ref()?.state {
            State::Ready { peaks, .. } => Some(peaks.clone()),
            _ => None,
        }
    }

    pub(super) fn voice_note_action(&mut self, action: VoiceAction, cx: &mut Context<Self>) {
        let (i, at) = match action {
            VoiceAction::Toggle(i) => (i, None),
            VoiceAction::Seek(i, at) => (i, Some(at.clamp(0., 1.))),
        };
        let Some(id) = self.selected.clone() else {
            return;
        };
        let key = (id, i);
        if let Some(v) = self.voice_note.as_ref().filter(|v| v.key == key) {
            match &v.state {
                State::Loading => return,
                State::Failed(_) => {}
                #[cfg(not(any(target_os = "android", target_os = "ios")))]
                State::Ready { player, .. } => {
                    match at {
                        Some(at) => player.seek(player.duration.mul_f32(at)),
                        None if player.status().playing => player.pause(),
                        None => player.play(),
                    }
                    self.tick_voice_note(cx);
                    cx.notify();
                    return;
                }
                #[cfg(any(target_os = "android", target_os = "ios"))]
                State::Ready { .. } => return,
            }
        }
        self.load_voice_note(key, at.unwrap_or(0.), cx);
    }

    fn load_voice_note(&mut self, key: (String, usize), from: f32, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail().filter(|m| m.id == key.0) else {
            return;
        };
        let Some(a) = m.attachments().get(key.1).cloned() else {
            return;
        };
        let Some(account) = self.account_of(&m) else {
            return;
        };
        self.voice_note = Some(VoiceNote {
            key: key.clone(),
            state: State::Loading,
            from,
        });
        cx.notify();
        if a.size > voice_note::MOST_BYTES {
            self.voice_note_loaded(key, Err(anyhow::anyhow!(t!("voice-note-too-long"))), cx);
            return;
        }
        let done = key.clone();
        self.task(
            cx,
            move |b| {
                let bytes = b.attachment(&account, &m, a.part)?;
                voice_note::decode(&bytes)
            },
            move |this, result, cx| this.voice_note_loaded(done, result, cx),
        );
    }

    fn voice_note_loaded(
        &mut self,
        key: (String, usize),
        clip: anyhow::Result<voice_note::Clip>,
        cx: &mut Context<Self>,
    ) {
        let Some(v) = self.voice_note.as_mut().filter(|v| v.key == key) else {
            return;
        };
        let clip = match clip {
            Ok(clip) => clip,
            Err(e) => {
                v.state = State::Failed(format!("{e:#}"));
                cx.notify();
                return;
            }
        };
        let peaks = voice_note::peaks(&clip.samples, voice_note::BARS);
        #[cfg(not(any(target_os = "android", target_os = "ios")))]
        {
            let from = clip.duration().mul_f32(v.from);
            v.state = match voice_note::Player::start(clip, from) {
                Ok(player) => State::Ready { peaks, player },
                Err(e) => State::Failed(format!("{e:#}")),
            };
            self.tick_voice_note(cx);
        }
        #[cfg(any(target_os = "android", target_os = "ios"))]
        {
            let _ = clip;
            v.state = State::Ready { peaks };
        }
        cx.notify();
    }

    /// Draws the player again while it plays.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn tick_voice_note(&mut self, cx: &mut Context<Self>) {
        if self.voice_note_ticking {
            return;
        }
        self.voice_note_ticking = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                let going = this.update(cx, |this, cx| {
                    let playing = match this.voice_note.as_ref().map(|v| &v.state) {
                        Some(State::Ready { player, .. }) => {
                            let s = player.status();
                            if s.failed {
                                this.voice_note = None;
                                this.notice(t!("voice-note-cant-play"), true, cx);
                            }
                            s.playing && !s.failed
                        }
                        _ => false,
                    };
                    cx.notify();
                    if !playing {
                        this.voice_note_ticking = false;
                    }
                    playing
                });
                if !matches!(going, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// The player under a voice note's row in the reader.
    pub(super) fn voice_note_player(
        &self,
        i: usize,
        a: &Attachment,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if !voice_note::PLAYS || !voice_note::is_voice_note(&a.mime, &a.name) {
            return None;
        }
        let id = self.selected.clone()?;
        let c = self.colors();
        let ours = self.voice_note.as_ref().filter(|v| v.key == (id, i));
        type Shown = (
            Option<Vec<f32>>,
            bool,
            f32,
            Option<(Duration, Duration)>,
            Option<String>,
            bool,
        );
        let (peaks, playing, at, duration, failed, loading): Shown = match ours.map(|v| &v.state) {
            Some(State::Loading) => (None, false, 0., None, None, true),
            Some(State::Failed(e)) => (None, false, 0., None, Some(e.clone()), false),
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            Some(State::Ready { peaks, player }) => {
                let s = player.status();
                let total = player.duration;
                let at = if total.is_zero() {
                    0.
                } else {
                    s.position.as_secs_f32() / total.as_secs_f32()
                };
                (
                    Some(peaks.clone()),
                    s.playing,
                    at.clamp(0., 1.),
                    Some((s.position, total)),
                    None,
                    false,
                )
            }
            #[cfg(any(target_os = "android", target_os = "ios"))]
            Some(State::Ready { peaks }) => (Some(peaks.clone()), false, 0., None, None, false),
            None => (None, false, 0., None, None, false),
        };
        let label = if playing {
            t!("voice-note-pause")
        } else {
            t!("voice-note-play")
        };
        let play = div()
            .id(SharedString::from(format!("voice-note-play-{i}")))
            .debug_selector(move || format!("voice-note-play-{i}"))
            .role(Role::Button)
            .aria_label(label)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.text)))
            .size(px(32.))
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(rgb(c.accent))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.accent_hover)))
            .when(loading, |d| d.opacity(0.6))
            .child(icon_el(
                if playing { "pause" } else { "play" },
                15.,
                c.on_accent,
            ))
            .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
            .on_click(cx.listener(move |this, _, w, cx| {
                this.handle(Action::VoiceNote(VoiceAction::Toggle(i)), w, cx)
            }));
        let bars = peaks.unwrap_or_else(|| vec![0.12; voice_note::BARS]);
        let (played, unplayed) = (c.accent, c.border);
        let area = Rc::new(Cell::new(Bounds::<Pixels>::default()));
        let measure = area.clone();
        let wave = canvas(
            move |bounds, _, _| measure.set(bounds),
            move |bounds, _, w, _| {
                let n = bars.len().max(1);
                let step = bounds.size.width / n as f32;
                let gap = (step * 0.35).min(px(2.));
                let height = f32::from(bounds.size.height);
                for (k, p) in bars.iter().enumerate() {
                    let h = (height * p.max(0.08)).max(2.);
                    let x = bounds.origin.x + step * k as f32;
                    let bar = Bounds::new(
                        point(x, bounds.origin.y + px((height - h) / 2.)),
                        size(step - gap, px(h)),
                    );
                    let done = (k as f32 + 0.5) / n as f32 <= at;
                    w.paint_quad(
                        fill(bar, rgb(if done { played } else { unplayed })).corner_radii(px(1.)),
                    );
                }
            },
        )
        .size_full();
        let time = match duration {
            Some((position, total)) if !position.is_zero() => {
                format!(
                    "{} / {}",
                    voice_note::clock(position),
                    voice_note::clock(total)
                )
            }
            Some((_, total)) => voice_note::clock(total),
            None => String::new(),
        };
        let spoken = t!("voice-note-waveform", name = a.name.clone());
        let waveform = div()
            .id(SharedString::from(format!("voice-note-wave-{i}")))
            .debug_selector(move || format!("voice-note-wave-{i}"))
            .role(Role::Slider)
            .aria_label(spoken)
            .flex_1()
            .min_w_0()
            .h(px(28.))
            .cursor_pointer()
            .child(wave)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, e: &MouseDownEvent, w, cx| {
                    let b = area.get();
                    let width = f32::from(b.size.width).max(1.);
                    let at = f32::from(e.position.x - b.origin.x) / width;
                    this.handle(Action::VoiceNote(VoiceAction::Seek(i, at)), w, cx)
                }),
            );
        Some(
            div()
                .mt_1()
                .p_2()
                .rounded(px(radius_sm()))
                .bg(rgb(c.raised))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        // A recording runs left to right in every language.
                        .layout_direction(LayoutDirection::LeftToRight)
                        .child(play)
                        .child(waveform)
                        .child(
                            div()
                                .flex_shrink_0()
                                .min_w(px(36.))
                                .text_size(c.ts(11.))
                                .text_color(rgb(c.muted))
                                .child(if loading {
                                    t!("voice-note-loading").to_owned()
                                } else {
                                    time
                                }),
                        ),
                )
                .children(failed.map(|e| {
                    div()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.danger))
                        .child(e)
                }))
                .into_any_element(),
        )
    }
}
