//! What Picacho shows when its local database can't be opened as it starts:
//! why, **Try Again** (a keychain that was locked, or refused, may answer
//! now), and, when the encrypted database's key is gone or wrong, **Start
//! Over**, which moves the database aside (never deleting it) so a new one
//! is made. Quitting leaves everything as it is.
//!
//! When the database's key is kept wrapped by security keys
//! (`vault_keys`), it is where Picacho is unlocked: it looks for one of
//! those keys at once (on a computer), asks for its PIN if it has one,
//! and once a key has unwrapped the database's key, opens Picacho.
use super::*;
use crate::manage::{vault, vault_keys};
use crate::sync::fido::{NeedsPin, Prompt as KeyWait};
use crate::sync::fido_secret::{self, Session};
use std::path::PathBuf;

/// Starts Picacho once its store is open.
pub(super) type Start = Box<dyn FnOnce(&mut App)>;
/// Tries to open the store; on success, what starts Picacho with it.
pub(super) type Opener = Box<dyn FnMut() -> anyhow::Result<Start>>;

/// How a button looks.
#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Plain,
    Primary,
    Danger,
}

pub(super) struct Recovery {
    path: PathBuf,
    error: String,
    problem: Option<vault::KeyProblem>,
    /// The database's key waits for a security key to unwrap it.
    needs_key: bool,
    /// Start Over was pressed once: it asks to be sure.
    confirming: bool,
    trying: bool,
    opener: Opener,
    focus: FocusHandle,
    /// The security key's PIN, once it asked for it.
    pin: Entity<InputState>,
    pin_asked: bool,
    /// The security key being waited for, and what it waits for.
    key: Option<(Session, KeyWait)>,
    /// Counts the keys' work started, so an earlier one's answer is ignored.
    turn: u64,
    _subscriptions: Vec<Subscription>,
}

/// How often what a key waits for is looked at while it works.
const FOLLOW: Duration = Duration::from_millis(120);

/// Opens the recovery window for the store in `path`, which failed to open
/// with `error`.
pub(super) fn open(
    path: PathBuf,
    error: anyhow::Error,
    opener: Opener,
    cx: &mut App,
) -> Task<anyhow::Result<()>> {
    let phone = cfg!(any(target_os = "android", target_os = "ios"));
    let bounds = Bounds::centered(None, size(px(560.), px(440.)), cx);
    let mut options = window::detached_options("Picacho".into(), bounds);
    if phone {
        options.window_bounds = None;
    }
    let opened = cx.open_window(options, move |window, cx| {
        let pin = input(t!("applock-keys-security-key-pin"), true, window, cx);
        let needs_key = vault::security_key_needed(&error);
        let view = cx.new(|cx| {
            let subscriptions =
                vec![
                    cx.subscribe_in(&pin, window, |this: &mut Recovery, _, event, w, cx| {
                        if matches!(event, InputEvent::PressEnter { .. }) {
                            this.use_security_key(w, cx);
                        }
                    }),
                ];
            Recovery {
                path,
                problem: vault::key_problem(&error),
                needs_key,
                error: format!("{error:#}"),
                confirming: false,
                trying: false,
                opener,
                focus: cx.focus_handle(),
                pin,
                pin_asked: false,
                key: None,
                turn: 0,
                _subscriptions: subscriptions,
            }
        });
        view.read(cx).focus.clone().focus(window, cx);
        // A computer looks for the security key at once: plugging it in
        // and touching it opens Picacho.
        if needs_key && !phone {
            view.update(cx, |this, cx| this.use_security_key(window, cx));
        }
        // Closed without starting: Picacho quits, as nothing else is open.
        window.on_window_should_close(cx, |_, cx| {
            cx.quit();
            true
        });
        cx.new(|cx| Root::new(view, window, cx))
    });
    cx.spawn(async move |cx| {
        opened.await?;
        cx.update(|cx| cx.activate(true));
        Ok(())
    })
}

impl Recovery {
    fn try_open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.trying = true;
        match (self.opener)() {
            Ok(start) => {
                // Gone before Picacho starts, so its window is the one it
                // brings forward.
                window.remove_window();
                cx.defer(start);
            }
            Err(e) => {
                self.problem = vault::key_problem(&e);
                self.needs_key = vault::security_key_needed(&e);
                self.error = format!("{e:#}");
                self.trying = false;
            }
        }
        cx.notify();
    }

    /// Asks a security key set up for the database to unwrap its key, then
    /// opens Picacho with it.
    fn use_security_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.key.is_some() {
            return;
        }
        let pin = self
            .pin_asked
            .then(|| zeroize::Zeroizing::new(self.pin.read(cx).value().to_string()))
            .filter(|p| !p.is_empty())
            .map(|p| p.as_str().to_owned());
        // The PIN goes with this try: not kept in the field after it.
        self.pin.update(cx, |s, cx| s.set_text("", window, cx));
        let request = match vault_keys::unlock_request(&self.path) {
            Ok(r) => r,
            Err(e) => {
                self.problem = vault::key_problem(&e);
                self.error = format!("{e:#}");
                cx.notify();
                return;
            }
        };
        self.turn += 1;
        let turn = self.turn;
        let (session, answer) = fido_secret::start_derive(request.salt, request.candidates, pin);
        self.key = Some((session.clone(), session.prompt()));
        // What the key waits for, while it is this one.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(FOLLOW).await;
                let going = this.update(cx, |this, cx| {
                    if this.turn != turn {
                        return false;
                    }
                    let Some((session, shown)) = this.key.as_mut() else {
                        return false;
                    };
                    let now = session.prompt();
                    if now != *shown {
                        *shown = now;
                        cx.notify();
                    }
                    true
                });
                if !matches!(going, Ok(true)) {
                    break;
                }
            }
        })
        .detach();
        cx.spawn_in(window, async move |this, cx| {
            let derived = answer.await.unwrap_or_else(|_| {
                Err(anyhow::anyhow!(t!(
                    "fido-secret-the-security-key-didnt-answer"
                )))
            });
            let _ = this.update_in(cx, |this, w, cx| {
                if this.turn != turn {
                    return;
                }
                this.key = None;
                match derived.and_then(|d| vault_keys::open(&this.path, &d)) {
                    Ok(()) => {
                        this.pin_asked = false;
                        this.pin.update(cx, |s, cx| s.set_text("", w, cx));
                        this.try_open(w, cx);
                        return;
                    }
                    Err(e) if e.downcast_ref::<NeedsPin>().is_some() => {
                        this.pin_asked = true;
                        this.pin.update(cx, |s, cx| s.set_text("", w, cx));
                        this.pin.read(cx).focus_handle(cx).focus(w, cx);
                        this.error = e.to_string();
                    }
                    Err(e) => this.error = format!("{e:#}"),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Stops waiting for the security key.
    fn cancel_key(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.turn += 1;
        if let Some((session, _)) = self.key.take() {
            session.cancel();
        }
        cx.notify();
    }

    fn start_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.confirming {
            self.confirming = true;
            cx.notify();
            return;
        }
        match vault::move_aside(&self.path) {
            Ok(_) => self.try_open(window, cx),
            Err(e) => {
                self.error = format!("{e:#}");
                cx.notify();
            }
        }
    }

    fn button(
        &self,
        id: &'static str,
        label: &str,
        tone: Tone,
        c: Colors,
        cx: &Context<Self>,
        act: fn(&mut Self, &mut Window, &mut Context<Self>),
    ) -> Stateful<Div> {
        let (bg, fg) = match tone {
            Tone::Danger => (c.danger, 0xffffff),
            Tone::Primary => (c.accent, c.on_accent),
            Tone::Plain => (c.surface, c.text),
        };
        div()
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::Button)
            .aria_label(label.to_owned())
            .focusable()
            .tab_stop(true)
            .h(px(36.))
            .px_4()
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(radius_md()))
            .cursor_pointer()
            .bg(rgb(bg))
            .text_color(rgb(fg))
            .font_weight(FontWeight::MEDIUM)
            .border_1()
            .border_color(rgb(if tone == Tone::Plain { c.border } else { bg }))
            .active(|s| s.opacity(0.75))
            .child(label.to_owned())
            .on_click(cx.listener(move |this, _, w, cx| act(this, w, cx)))
    }
}

impl Render for Recovery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = Colors::new(system_dark(window), Accent::from_key(""));
        let phone = cfg!(any(target_os = "android", target_os = "ios"));
        // Every key lost: starting over is the way on then too.
        let start_over = self.problem.is_some() || self.needs_key;
        let bar = window::detached_bar("recovery-titlebar", c).child(
            div()
                .text_size(px(13.))
                .text_color(rgb(c.muted))
                .child("Picacho"),
        );
        let bar = window::detached_titlebar(bar, c, |_, _, cx| cx.quit(), window, cx);
        let explanation = if self.needs_key {
            t!("recovery-keys-plug-in-a-security-key-set-up")
        } else if start_over {
            t!("recovery-start-over-moves-the-unreadable-database")
        } else {
            t!("recovery-nothing-was-changed-if-the-system")
        };
        let mut buttons = div()
            .flex()
            .flex_wrap()
            .justify_end()
            .gap_2()
            .child(self.button(
                "recovery-quit",
                t!("recovery-quit"),
                Tone::Plain,
                c,
                cx,
                |_, _, cx| cx.quit(),
            ));
        if start_over {
            buttons = buttons.child(self.button(
                "recovery-start-over",
                if self.confirming {
                    t!("recovery-move-aside-and-start-over")
                } else {
                    t!("recovery-start-over")
                },
                if self.confirming {
                    Tone::Danger
                } else {
                    Tone::Plain
                },
                c,
                cx,
                Self::start_over,
            ));
        }
        if self.needs_key {
            if self.key.is_some() {
                buttons = buttons.child(self.button(
                    "recovery-cancel-key",
                    t!("applock-cancel"),
                    Tone::Plain,
                    c,
                    cx,
                    Self::cancel_key,
                ));
            }
            buttons = buttons.child(self.button(
                "recovery-use-key",
                if self.key.is_some() || self.trying {
                    t!("recovery-trying")
                } else {
                    t!("applock-keys-use-security-key")
                },
                Tone::Primary,
                c,
                cx,
                Self::use_security_key,
            ));
        } else {
            buttons = buttons.child(self.button(
                "recovery-try-again",
                if self.trying {
                    t!("recovery-trying")
                } else {
                    t!("recovery-try-again")
                },
                Tone::Primary,
                c,
                cx,
                Self::try_open,
            ));
        }
        div()
            .id("recovery")
            .debug_selector(|| "recovery".into())
            .key_context("Recovery")
            .track_focus(&self.focus)
            .on_action(|_: &Quit, _, cx| cx.quit())
            .map(|d| window::window_frame(d, c, window))
            .map(|d| window::detached_insets(d, window))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c.bg))
            .text_color(rgb(c.text))
            .font_family(theme::ui_font())
            .text_size(px(14.))
            .when(!phone, |d| d.child(bar))
            .child(
                div()
                    .id("recovery-body")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_6()
                    .when(phone, |d| d.pt(px(64.)))
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(icon_el("lock", 28., c.warning))
                            .child(
                                div()
                                    .text_size(px(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(if self.needs_key {
                                        t!("recovery-keys-unlock-picacho")
                                    } else {
                                        t!("recovery-picacho-couldnt-open-its-local-database")
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .id("recovery-error")
                            .debug_selector(|| "recovery-error".into())
                            .role(Role::Alert)
                            .text_size(px(13.))
                            .child(self.error.clone()),
                    )
                    .when_some(self.key.as_ref(), |d, (_, wait)| {
                        d.child(
                            div()
                                .id("recovery-key-status")
                                .debug_selector(|| "recovery-key-status".into())
                                .role(Role::Status)
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_size(px(13.))
                                .child(icon_el("shield", 16., c.accent))
                                .child(super::applock::keys::wait_text(wait)),
                        )
                    })
                    .when(self.needs_key && self.pin_asked, |d| {
                        d.child(
                            div()
                                .id("recovery-key-pin")
                                .debug_selector(|| "recovery-key-pin".into())
                                .max_w(px(320.))
                                .child(field(Input::new(&self.pin), c, false)),
                        )
                    })
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(c.muted))
                            .child(explanation),
                    )
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("recovery-folder", path = self.path.display())),
                    )
                    .child(buttons),
            )
    }
}
