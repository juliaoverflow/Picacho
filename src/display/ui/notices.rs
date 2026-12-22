use super::*;

impl MailApp {
    pub(super) fn notice(&mut self, text: impl Into<String>, error: bool, cx: &mut Context<Self>) {
        self.notice_with(text, error, None, cx);
    }
    /// A notice whose Undo puts back what was just done.
    pub(in crate::display) fn notice_undo(
        &mut self,
        text: impl Into<String>,
        undo: Undo,
        cx: &mut Context<Self>,
    ) {
        self.notice_with(text, false, Some(undo), cx);
    }
    pub(super) fn notice_with(
        &mut self,
        text: impl Into<String>,
        error: bool,
        undo: Option<Undo>,
        cx: &mut Context<Self>,
    ) {
        self.status = text.into();
        self.error = error;
        // Spoken too: the toast is out of the way of focus, and hidden
        // under a dialog (where the dialog shows the same text).
        announce::announce(cx, &self.status, announce::Politeness::of_error(error));
        // A notice offering Undo stays long enough to reach for it.
        let shown = if undo.is_some() {
            UNDO_SHOWN.as_secs()
        } else {
            4
        };
        self.undo = undo;
        self.notice_generation += 1;
        if !error {
            let generation = self.notice_generation;
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_secs(shown))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    if this.notice_generation == generation && !this.connecting {
                        this.status.clear();
                        this.undo = None;
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }
    pub(super) fn task<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        self.busy += 1;
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            // A panic in a job is reported as its error; left alone, it would
            // end the background thread and then the app awaiting it.
            let result = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| job(backend)))
                        .unwrap_or_else(|_| {
                            Err(anyhow::anyhow!(t!(
                                "ui-something-went-wrong-while-doing-this"
                            )))
                        })
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.busy = this.busy.saturating_sub(1);
                done(this, result, cx);
                cx.notify();
            });
        })
        .detach();
    }
    /// Writes the interface makes to the cache (an account's settings, the
    /// app lock's), off the UI thread, one after another in the order asked:
    /// a later change never lands before an earlier one, and the window
    /// doesn't wait for the cache's writer, which a sync can hold a while.
    /// `done` gets the outcome. In tests, at once (their executor doesn't
    /// wait for other threads).
    pub(super) fn write_in_order<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(&Backend) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        #[cfg(test)]
        {
            let result = job(&self.backend);
            done(self, result, cx);
        }
        #[cfg(not(test))]
        {
            let rx = queue_write(self.backend.clone(), job);
            cx.spawn(async move |this, cx| {
                let result = rx.await.unwrap_or_else(|_| {
                    Err(anyhow::anyhow!(t!(
                        "ui-something-went-wrong-while-doing-this"
                    )))
                });
                let _ = this.update(cx, |this, cx| {
                    done(this, result, cx);
                    cx.notify();
                });
            })
            .detach();
        }
    }
    /// As `write_in_order`, with the window for `done`.
    pub(super) fn write_in_order_in<T: Send + 'static>(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
        job: impl FnOnce(&Backend) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Window, &mut Context<Self>) + 'static,
    ) {
        #[cfg(test)]
        {
            let result = job(&self.backend);
            done(self, result, w, cx);
        }
        #[cfg(not(test))]
        {
            let rx = queue_write(self.backend.clone(), job);
            cx.spawn_in(w, async move |this, cx| {
                let result = rx.await.unwrap_or_else(|_| {
                    Err(anyhow::anyhow!(t!(
                        "ui-something-went-wrong-while-doing-this"
                    )))
                });
                let _ = this.update_in(cx, |this, w, cx| {
                    done(this, result, w, cx);
                    cx.notify();
                });
            })
            .detach();
        }
    }
    /// Like `task`, for jobs that build a message list: they run one at a
    /// time on a thread of their own (see `views::on_list_thread`).
    pub(super) fn list_task<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        // Tests run jobs on GPUI's executor, which they wait for when parked.
        #[cfg(test)]
        return self.task(cx, job, done);
        #[cfg(not(test))]
        self.list_task_on_thread(cx, job, done);
    }
    #[cfg(not(test))]
    pub(super) fn list_task_on_thread<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, anyhow::Result<T>, &mut Context<Self>) + 'static,
    ) {
        self.busy += 1;
        let backend = self.backend.clone();
        // Every list job checks `load_generation` before using its result;
        // one a later view's list has superseded isn't built at all.
        let result = views::on_list_thread_for(self.load_generation, move || job(backend));
        cx.spawn(async move |this, cx| {
            let result = result.await.unwrap_or_else(|_| {
                Err(anyhow::anyhow!(t!(
                    "ui-something-went-wrong-while-doing-this"
                )))
            });
            let _ = this.update(cx, |this, cx| {
                this.busy = this.busy.saturating_sub(1);
                done(this, result, cx);
                cx.notify();
            });
        })
        .detach();
    }
}
