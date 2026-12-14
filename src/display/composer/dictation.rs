//! Dictating into the composer (see `manage::speech::dictation`): the
//! footer's microphone button, and Dictate in Settings → Keyboard
//! Shortcuts.
//!
//! On macOS it starts the system's Dictation into the body (which macOS
//! types itself, as into any text field). Elsewhere it starts a session:
//! while it listens, the footer says so with the words still being
//! recognized, and each phrase settled is typed at the caret (spaced from
//! what's written, as the language writes words), in the formatted editor
//! or the plain body alike, each an edit Undo takes back. The button, or
//! the shortcut, stops it; so does closing the composer, and
//! `dictation::LONGEST`.
use super::*;
use crate::manage::speech::dictation::{self, Heard, Session, Way};

/// A session listening for this composer.
pub(super) struct Dictating {
    session: Session,
    /// The words still being recognized, shown in the footer.
    pub(super) partial: String,
}

impl Dictating {
    #[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
    pub(super) fn stop(&self) {
        self.session.stop();
    }
}

impl Composer {
    /// The footer's Dictate button, where this system can dictate.
    pub(super) fn dictation_button(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        dictation::way()?;
        let on = self.dictation.is_some();
        let tip = super::super::shortcuts::tip(
            if on {
                t!("dictation-stop")
            } else {
                t!("dictation-start")
            },
            "dictate",
            cx,
        );
        Some(self.icon_button(
            "dictate",
            if on { "mic-off" } else { "mic" },
            tip,
            on,
            cx,
            |t, w, cx| t.toggle_dictation(w, cx),
        ))
    }

    /// Starts dictating into the body, or stops.
    pub(super) fn toggle_dictation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match dictation::way() {
            Some(Way::System) => {
                self.focus_for_dictation(window, cx);
                if !dictation::start_system() {
                    self.error = Some(t!("dictation-unavailable").to_owned());
                }
            }
            Some(Way::Session) if self.dictation.is_some() => {
                if let Some(d) = &self.dictation {
                    d.session.stop();
                }
            }
            Some(Way::Session) => self.start_dictation(window, cx),
            None => {}
        }
        cx.notify();
    }

    /// The body focused, where dictation types.
    fn focus_for_dictation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.preview = false;
        if self.rich_on() {
            self.rich.update(cx, |r, cx| r.focus(window, cx));
        } else {
            self.body.update(cx, |s, cx| s.focus(window, cx));
        }
    }

    fn start_dictation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (sender, mut heard) = futures::channel::mpsc::unbounded::<Heard>();
        let language = self.spell_language().map(str::to_owned);
        let session = Session::start(language.as_deref(), move |h| {
            let _ = sender.unbounded_send(h);
        });
        let session = match session {
            Ok(session) => session,
            Err(e) => {
                self.error = Some(format!("{e:#}"));
                return;
            }
        };
        self.error = None;
        self.dictation = Some(Dictating {
            session,
            partial: String::new(),
        });
        self.focus_for_dictation(window, cx);
        cx.spawn_in(window, async move |this, cx| {
            use futures::StreamExt;
            while let Some(h) = heard.next().await {
                let ended = matches!(h, Heard::Ended(_));
                if this.update_in(cx, |t, w, cx| t.dictated(h, w, cx)).is_err() || ended {
                    break;
                }
            }
        })
        .detach();
        // Stopped by itself after a while, as the systems' own are.
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(dictation::LONGEST).await;
            let _ = this.update(cx, |t, _| {
                if let Some(d) = &t.dictation {
                    d.session.stop();
                }
            });
        })
        .detach();
    }

    /// Listening as a session would, for the window's tests.
    #[cfg(test)]
    pub(in crate::display::ui) fn dictate_for_tests(&mut self) {
        self.dictation = Some(Dictating {
            session: Session::for_tests(),
            partial: String::new(),
        });
    }

    /// Whether a session is listening.
    #[cfg(test)]
    pub(in crate::display::ui) fn dictating(&self) -> bool {
        self.dictation.is_some()
    }

    /// What the session heard.
    pub(in crate::display::ui) fn dictated(
        &mut self,
        heard: Heard,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match heard {
            Heard::Partial(text) => {
                if let Some(d) = &mut self.dictation {
                    d.partial = text;
                }
            }
            Heard::Final(text) => {
                if let Some(d) = &mut self.dictation {
                    d.partial.clear();
                }
                let before = self.char_before_caret(window, cx);
                let typed = dictation::spaced(before, &text);
                if !typed.is_empty() {
                    self.type_at_caret(&typed, window, cx);
                }
            }
            Heard::Ended(failure) => {
                self.dictation = None;
                if let Some(why) = failure {
                    self.error = Some(why);
                }
            }
        }
        cx.notify();
    }

    /// The character before the caret (or the selection's start), in the
    /// body being written: none at a line's start.
    fn char_before_caret(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<char> {
        if self.rich_on() {
            let r = self.rich.read(cx);
            let at = r.sel.start();
            if at.block >= r.doc.blocks.len() {
                return None;
            }
            let text = r.doc.block(at.block).text();
            return text.get(..at.offset).and_then(|t| t.chars().last());
        }
        let (text, range) = self.selection(window, cx);
        text.get(..range.start).and_then(|t| t.chars().last())
    }

    /// The footer's words while listening: "Listening…", then what's being
    /// recognized.
    pub(super) fn dictation_status(&self) -> Option<Stateful<Div>> {
        let d = self.dictation.as_ref()?;
        let c = self.colors;
        let text = if d.partial.is_empty() {
            t!("dictation-listening").to_owned()
        } else {
            t!("dictation-hearing", words = d.partial.clone())
        };
        Some(
            div()
                .id("composer-dictation")
                .debug_selector(|| "composer-dictation".into())
                .role(Role::Status)
                .aria_label(t!("dictation-listening"))
                .min_w_0()
                .flex()
                .items_center()
                .gap_1()
                .child(icon_el("mic", 13., c.accent))
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(rgb(c.text))
                        .child(text),
                ),
        )
    }
}
