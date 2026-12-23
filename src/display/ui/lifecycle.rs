use super::*;

impl MailApp {
    /// Picacho came to the front (`active`) or left it: the main window's
    /// activation, or on iOS any of its scenes' (an iPad shows several of
    /// its windows, and the lock goes by whether any is in front).
    pub(super) fn activation_changed(
        &mut self,
        active: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active = active;
        self.lock_activation(active, w, cx);
        // Text copied here (from a message, a sign-in code) reaches
        // other apps as Picacho goes to the background.
        #[cfg(target_os = "android")]
        if !active {
            cx.defer(crate::android::clipboard_to_system);
        }
        if !active {
            self.release_memory_inactive(w, cx);
        }
        // The system's Reduce motion or contrast may have changed meanwhile.
        if active
            && (self.motion == motion::Motion::System || self.contrast == motion::Contrast::System)
        {
            self.refresh_system_motion(cx);
        }
    }
    /// Gives back what the window holds only to be quick while in use, as
    /// it stops being: the database connections' page caches and idle
    /// extra readers (`Store::shrink_memory`, off this thread, as a busy
    /// connection is waited for by none), then the allocator's free pages.
    /// On a phone, where inactive means out of sight, the email's painted
    /// strips go too (painted again when it's back).
    pub(super) fn release_memory_inactive(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        #[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
        self.html_view.update(cx, |view, _| view.drop_strips(w));
        #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
        let _ = (w, &cx);
        let store = self.backend.store.clone();
        let _ = crate::sys::thread::Builder::new()
            .name("picacho-shrink".into())
            .spawn(move || {
                store.shrink_memory();
                crate::manage::memory::release_unused_soon();
            });
    }
    /// Stops checking mail: the window is gone and the background monitor
    /// checks instead. The view is normally dropped with its window; should
    /// anything keep it, it must not check (and announce) alongside the
    /// monitor.
    #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
    pub(super) fn retire(&mut self) {
        self.retired = true;
        // The monitor writes summaries of arriving mail, and digests, from
        // here on.
        self.summarizing.pause_ahead();
        self.digests.stop();
        // Nothing is read aloud from a window that's gone.
        self.read_aloud.halt();
        self.voice_note = None;
        // Nor are action items read for it.
        self.stop_extracting();
    }
    /// Phones: quits once Trash and Spam are emptied where asked
    /// (`retention::empty_on_exit`, within its limit).
    #[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
    pub(super) fn quit_after_emptying(&mut self, cx: &mut Context<Self>) {
        use crate::manage::backend::retention;
        if !retention::empties_on_exit(&self.backend.store, &self.accounts) {
            cx.quit();
            return;
        }
        let accounts = self.accounts.clone();
        self.task(
            cx,
            move |b| {
                Ok(retention::empty_on_exit(
                    &b,
                    &accounts,
                    retention::EXIT_BUDGET,
                ))
            },
            |_, _, cx| cx.quit(),
        );
    }
    /// Quits Picacho (not just the window), unless a message is being sent.
    pub(super) fn quit_app(&mut self, cx: &mut Context<Self>) {
        if self.closing.is_some() {
            return;
        }
        if self.sending {
            self.notice(t!("ui-wait-for-the-current-message-to"), true, cx);
        } else {
            self.persist_draft(cx);
            #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
            self.begin_closing(Closing::Quit, None, cx);
            #[cfg(any(target_os = "android", target_os = "ios", target_family = "wasm"))]
            self.quit_after_emptying(cx);
        }
    }
    /// The main window is asked to close (its close button, Close Window).
    /// True to close it at once: other windows stay open (a message,
    /// Settings), so Picacho isn't closing. Otherwise the closing cover is
    /// shown and the window goes once it has been seen (`begin_closing`).
    #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
    pub(super) fn ask_to_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.closing.is_some() {
            return false;
        }
        if self.sending {
            self.notice(t!("ui-wait-for-the-current-message-to"), true, cx);
            return false;
        }
        self.persist_draft(cx);
        let handle = window.window_handle();
        if cx
            .windows()
            .iter()
            .any(|w| w.window_id() != handle.window_id())
        {
            return true;
        }
        let kind = if shell::hands_over(cx) {
            Closing::Background
        } else {
            Closing::Quit
        };
        window.disable_focus(cx);
        self.begin_closing(kind, Some(handle), cx);
        false
    }
    /// Covers the window, saying Picacho is closing, then (once the cover
    /// has faded in) saves what is waiting to be and tidies the cache, which
    /// used to happen after the window had gone, and finally removes
    /// `window` (the shell then quits, or hands over to the background
    /// process) or, without one, quits.
    #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
    pub(super) fn begin_closing(
        &mut self,
        kind: Closing,
        window: Option<AnyWindowHandle>,
        cx: &mut Context<Self>,
    ) {
        if self.closing.is_some() {
            return;
        }
        self.closing = Some(kind);
        // Nothing else open over the cover.
        self.menu = None;
        cx.notify();
        let store = self.backend.store.clone();
        let backend = self.backend.clone();
        let accounts = self.accounts.clone();
        cx.spawn(async move |_, cx| {
            let started = web_time::Instant::now();
            // Drawn first: tidying holds the cache, which drawing may read.
            cx.background_executor()
                .timer(CLOSING_FADE + Duration::from_millis(40))
                .await;
            cx.background_executor()
                .spawn(async move {
                    // Trash and Spam emptied where asked, within a limit.
                    use crate::manage::backend::retention;
                    if retention::empties_on_exit(&store, &accounts) {
                        retention::empty_on_exit(&backend, &accounts, retention::EXIT_BUDGET);
                    }
                    // Both again as the app quits, by then with nothing
                    // left to do.
                    store.flush();
                    let _ = store.compact_on_quit();
                })
                .await;
            if let Some(left) = CLOSING_SHOWN.checked_sub(started.elapsed()) {
                cx.background_executor().timer(left).await;
            }
            cx.update(|cx| match window {
                Some(window) => {
                    if window.update(cx, |_, w, _| w.remove_window()).is_err() {
                        cx.quit();
                    }
                }
                None => cx.quit(),
            });
        })
        .detach();
    }
    /// Draws the closing cover over `content` while Picacho closes.
    pub(super) fn with_closing_cover(
        &mut self,
        content: Stateful<Div>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let Some(kind) = self.closing else {
            return content;
        };
        // Nothing typed into the window while it goes (Quit from the tray
        // doesn't come through it).
        if window.focused(cx).is_some() {
            window.disable_focus(cx);
        }
        let cover = self.closing_cover(kind, window, cx);
        self.keep_spinning(cx);
        content.child(cover)
    }
    /// While Picacho draws its own title bar: the bar over the closing
    /// cover, unblurred, so the window can still be moved, minimized and
    /// maximized as it closes. Close does nothing more: it is closing.
    pub(super) fn closing_titlebar(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !window::is_client_decorated(window) {
            return None;
        }
        let c = self.colors();
        let corners = window::window_corners(window);
        let bar = div()
            .id("closing-titlebar")
            .debug_selector(|| "closing-titlebar".into())
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(TITLEBAR_HEIGHT))
            .flex()
            .items_center()
            .pl(px(12.))
            .pr_3()
            .gap_1()
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .bg(rgb(c.bg))
            .border_b_1()
            .border_color(rgb(c.border))
            .on_click(window::on_titlebar_double_click)
            .child(img("brand/picacho.svg").w(px(20.)).h(px(17.)))
            .child(
                div()
                    .ml_1()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("Picacho"),
            )
            .child(div().flex_1());
        let bar = window::client_titlebar(bar, c, true, |_, _, _| {}, window, cx);
        Some(bar.into_any_element())
    }
    /// The window blurred behind a frosted veil, with what is happening.
    pub(super) fn closing_cover(
        &self,
        kind: Closing,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let corners = window::window_corners(window);
        let text = match kind {
            Closing::Quit => t!("ui-closing-picacho"),
            Closing::Background => t!("ui-moving-picacho-to-the-background"),
        };
        let still = STILL.with(|s| s.get());
        // What the window showed, blurred (growing as the cover fades in),
        // then the window's own background over it, translucent. Only the
        // wgpu renderer (Linux) draws the blur; elsewhere the background is
        // denser, the content showing through only as faint shapes.
        let blur_at = move |t: f32| {
            canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    window.paint_backdrop_blur(bounds, corners, px(CLOSING_BLUR * t));
                },
            )
            .size_full()
        };
        let blur = div().absolute().inset_0();
        let blur = if still {
            blur.child(blur_at(1.)).into_any_element()
        } else {
            blur.with_animation(
                "closing-blur",
                Animation::new(CLOSING_FADE).with_easing(ease_out_quint()),
                move |d, t| d.child(blur_at(t)),
            )
            .into_any_element()
        };
        let veil_alpha = if cfg!(any(target_os = "linux", target_os = "freebsd")) {
            0x80
        } else {
            0xd6
        };
        let veil = div()
            .absolute()
            .inset_0()
            .rounded_tl(corners.top_left)
            .rounded_tr(corners.top_right)
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .bg(rgba((c.bg << 8) | veil_alpha));
        let cover = div()
            .id("closing-cover")
            .debug_selector(|| "closing-cover".into())
            .occlude()
            .on_mouse_down(MouseButton::Left, swallow_press)
            .on_mouse_down(MouseButton::Right, swallow_press)
            .absolute()
            .inset_0()
            .child(blur)
            .child(veil)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_4()
                    .child(closing_logo(c.accent, still))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(spinner(16., c.muted))
                            .child(
                                div()
                                    .text_size(c.ts(16.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(c.text))
                                    .child(text),
                            ),
                    ),
            )
            .children(self.closing_titlebar(window, cx));
        if still {
            return cover.into_any_element();
        }
        cover
            .with_animation(
                "closing-cover",
                Animation::new(CLOSING_FADE).with_easing(ease_out_quint()),
                |d, t| d.opacity(t),
            )
            .into_any_element()
    }
}
