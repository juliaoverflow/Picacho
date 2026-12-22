//! Recording a voice note in the composer (`manage::voice_note`): the
//! footer's Record Voice Note starts the microphone, the footer shows the
//! time and how loud it hears, and Stop attaches the recording as an Ogg
//! Opus file among the draft's own (at `voice_note::LONGEST` it stops and
//! attaches by itself); Discard, or closing the composer, throws it away.
use super::*;
use crate::manage::voice_note;

/// A recording under way.
pub(super) struct Recording {
    recorder: voice_note::Recorder,
}

impl Composer {
    /// The footer's Record Voice Note, where this system can record.
    pub(super) fn voice_button(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        if self.voice.is_some() {
            return None;
        }
        Some(self.icon_button(
            "voice-note",
            "audio-lines",
            t!("voice-note-record"),
            false,
            cx,
            |t, w, cx| t.start_voice_note(w, cx),
        ))
    }

    fn start_voice_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.sending || self.voice.is_some() {
            return;
        }
        // Dictation shares the microphone.
        if let Some(d) = &self.dictation {
            d.stop();
        }
        let recorder = match voice_note::Recorder::start() {
            Ok(r) => r,
            Err(e) => {
                self.error = Some(format!("{e:#}"));
                cx.notify();
                return;
            }
        };
        self.error = None;
        self.voice = Some(Recording { recorder });
        cx.notify();
        // The footer's time and level, while it records.
        cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(100))
                    .await;
                let going = this.update(cx, |t, cx| {
                    let Some(r) = t.voice.as_ref() else {
                        return false;
                    };
                    if let Some(why) = r.recorder.failure() {
                        t.voice = None;
                        t.error = Some(why);
                        cx.notify();
                        return false;
                    }
                    if r.recorder.full() {
                        t.finish_voice_note(true, cx);
                        return false;
                    }
                    cx.notify();
                    true
                });
                if !matches!(going, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
    }

    /// Stops recording: attached when `keep`, else thrown away.
    fn finish_voice_note(&mut self, keep: bool, cx: &mut Context<Self>) {
        let Some(Recording { recorder }) = self.voice.take() else {
            return;
        };
        if !keep {
            cx.notify();
            return;
        }
        // Shown as saving until it's attached.
        self.voice_saving = true;
        let (backend, id) = (self.backend.clone(), self.draft.id.clone());
        cx.notify();
        cx.spawn(async move |this, cx| {
            let saved = cx
                .background_spawn(async move {
                    let recorded = recorder.finish()?;
                    let bytes = voice_note::encode(&recorded.samples, recorded.rate)?;
                    let name = voice_note::file_name(chrono::Local::now());
                    backend.save_pasted(&id, &name, &bytes)
                })
                .await;
            let _ = this.update(cx, |t, cx| {
                t.voice_saving = false;
                match saved {
                    Ok(path) => {
                        // Sent alone, it makes the message a voice message.
                        t.draft.voice_note = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default();
                        t.add_files(vec![path], cx)
                    }
                    Err(e) => t.error = Some(format!("{e:#}")),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// The footer's words while recording: the time, how loud, Stop and
    /// Discard.
    pub(super) fn voice_status(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let c = self.colors;
        if self.voice_saving {
            return Some(
                div()
                    .id("composer-voice-note")
                    .role(Role::Status)
                    .min_w_0()
                    .truncate()
                    .text_color(rgb(c.muted))
                    .child(t!("voice-note-saving")),
            );
        }
        let r = self.voice.as_ref()?;
        let time = voice_note::clock(r.recorder.elapsed());
        let level = r.recorder.level().sqrt().clamp(0., 1.);
        Some(
            div()
                .id("composer-voice-note")
                .debug_selector(|| "composer-voice-note".into())
                .role(Role::Status)
                .aria_label(t!("voice-note-recording", time = time.clone()))
                .min_w_0()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .size(px(8.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(rgb(c.danger)),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_color(rgb(c.text))
                        .child(t!("voice-note-recording", time = time)),
                )
                .child(
                    div()
                        .w(px(48.))
                        .h(px(4.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(rgb(c.border))
                        .child(
                            div()
                                .h_full()
                                .rounded_full()
                                .bg(rgb(c.accent))
                                .w(px(48. * level)),
                        ),
                )
                .child(self.icon_button(
                    "voice-note-stop",
                    "circle-stop",
                    t!("voice-note-stop"),
                    true,
                    cx,
                    |t, _, cx| t.finish_voice_note(true, cx),
                ))
                .child(self.icon_button(
                    "voice-note-discard",
                    "trash",
                    t!("voice-note-discard"),
                    false,
                    cx,
                    |t, _, cx| t.finish_voice_note(false, cx),
                )),
        )
    }

    /// A voice note being attached, for the window's tests.
    #[cfg(test)]
    pub(in crate::display::ui) fn attaching_voice_note_for_tests(&mut self) {
        self.voice_saving = true;
    }
}
