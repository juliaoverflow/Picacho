use super::*;

impl MailApp {
    /// Opens `message` (an id or a Message-ID) when the list has it (not
    /// as a placeholder). True when it did.
    pub(super) fn open_listed_message(&mut self, message: &str, cx: &mut Context<Self>) -> bool {
        let key = crate::manage::conversation::message_key(message);
        let found = self
            .messages
            .entries()
            .iter()
            .find(|m| !m.pending() && (*m.id == *message || (key != 0 && m.facts.message == key)))
            .map(|m| m.id.to_string());
        let Some(id) = found else {
            return false;
        };
        self.selection.clear();
        self.selecting = false;
        self.select_mode = false;
        self.select(id, cx);
        true
    }
    /// Opens a tapped notification's message once the open mailbox's list
    /// has it (see `open_notified`). Another mailbox opened since, or a
    /// message opened meanwhile, ends the wait.
    pub(super) fn apply_pending_listed(&mut self, cx: &mut Context<Self>) {
        let Some((generation, message, until)) = self.open_listed.take() else {
            return;
        };
        if generation != self.load_generation
            || self.selected.is_some()
            || self.subs_open
            || std::time::Instant::now() > until
        {
            return;
        }
        if self.cache_loading || !self.open_listed_message(&message, cx) {
            self.open_listed = Some((generation, message, until));
        } else if self.mobile.on {
            self.mobile_pushed(cx);
        }
    }
    pub(super) fn select(&mut self, id: String, cx: &mut Context<Self>) {
        // A placeholder has nothing to open until it is listed.
        if self.messages.entry_of(&id).is_some_and(|m| m.pending()) {
            return;
        }
        // Clicking the open message again leaves the reader as it is.
        if self.selected.as_ref() == Some(&id) {
            return;
        }
        self.html_view.update(cx, |view, cx| view.clear(cx));
        self.forget_bodies(&id);
        // Attachments previewed in the message left: their pictures go
        // (from memory, and the window's atlas, `textures`).
        let left: Vec<(String, usize)> = self
            .image_previews
            .keys()
            .filter(|(m, _)| *m != id)
            .cloned()
            .collect();
        for key in left {
            if let Some(image) = self.image_previews.remove(&key) {
                crate::display::textures::retire_image(image);
            }
        }
        // A voice note playing stops.
        if self.voice_note.as_ref().is_some_and(|v| v.message() != id) {
            self.voice_note = None;
        }
        // The previous message's source, as Show Raw read it (the source
        // whole, its headers and HTML, laid out in lines): only shown for
        // the open message, so not kept past it.
        if self.details.as_ref().is_some_and(|d| d.id != id) {
            self.details = None;
        }
        // A subscription's mail list gives way to the message; keep its place.
        if self.subs_open && self.selected.is_none() {
            self.subs_return
                .set(Some(self.list_scroll.0.borrow().base_handle.offset()));
        }
        self.selected = Some(id.clone());
        self.details_open = false;
        self.quotes_open = false;
        self.thread_open = false;
        self.patch_open = false;
        self.open_anim += 1;
        self.open_at = Some(std::time::Instant::now());
        self.reveal = None;
        self.anim += 1;
        self.read_generation += 1;
        self.reader_scroll.set_offset(point(px(0.), px(0.)));
        // Its conversation's rows, which the reader shows, are held while
        // it's open (`let_go_around` keeps them).
        if let Some(m) = self.messages.find(&id) {
            let rows = self.listed_conversation(m);
            self.messages.rows_at(&rows);
        }
        // The list holds messages without bodies; show the cached body as
        // soon as it's read (also offline), while the message is read
        // below. Read off the UI thread: a large message's row (its HTML)
        // and its decryption could hold up the click.
        if self.messages.find(&id).is_some_and(|m| m.body.is_none()) {
            let wanted = id.clone();
            self.task(
                cx,
                {
                    let wanted = wanted.clone();
                    move |b| {
                        Ok(b.store
                            .message(&wanted)
                            .ok()
                            .flatten()
                            .filter(|m| m.body.is_some())
                            .map(|full| b.with_readable(vec![full]).remove(0)))
                    }
                },
                move |this, result: anyhow::Result<Option<Mail>>, cx| {
                    let Ok(Some(full)) = result else { return };
                    if this.selected.as_ref() != Some(&wanted) {
                        return;
                    }
                    // Unless the read below came first.
                    if let Some(at) = this.messages.position(&wanted)
                        && this.messages.row(at).is_some_and(|m| m.body.is_none())
                    {
                        let e = &this.messages.entries()[at];
                        let mail = Mail {
                            unread: e.unread(),
                            starred: e.starred(),
                            folder: e.folder,
                            ..full
                        };
                        this.messages.set(at, mail.into());
                        cx.notify();
                    }
                },
            );
        }
        let Some(m) = self.selected_mail() else {
            return;
        };
        // Its reverse aliases show as their contacts once those are known.
        self.learn_contacts(&m, cx);
        self.clear_seen_keywords(&m, cx);
        // Opening marks the message read immediately; the server catches up.
        self.messages.update(&id, |m| m.unread = false);
        for m in self.demo.iter_mut().filter(|m| m.id == id) {
            m.unread = false;
        }
        if let Some(a) = self.account_of(&m) {
            let account_id = a.id.clone();
            let id2 = id.clone();
            self.reading = Some(id.clone());
            let mark = a.clone();
            // Showing the message doesn't wait for the server to mark it
            // read: that needs the account's connection, which a sync or a
            // download may be using.
            self.task(
                cx,
                move |b| b.read(&a, &m),
                move |this, result, cx| {
                    if this.reading.as_ref() == Some(&id2) {
                        this.reading = None;
                    }
                    this.account_result(&account_id, IssueSource::Read, &result, cx);
                    match result {
                        Ok(mut mail) => {
                            let unread = mail.unread;
                            // Shown read already; the server catches up below.
                            mail.unread = false;
                            if let Some(at) = this.messages.position(&id2) {
                                this.messages.set(at, mail.clone().into());
                            }
                            // Another message opened meanwhile: this one's
                            // body isn't kept in the list (see `forget_bodies`).
                            if this.selected.as_ref() != Some(&id2) {
                                this.forget_bodies(this.selected.clone().as_deref().unwrap_or(""));
                            }
                            this.filter(cx);
                            this.check_brand_on_open(mark.clone(), mail.clone(), cx);
                            this.check_security_key_needed(&mail, cx);
                            if unread {
                                this.mark_read(mark, mail, cx);
                            } else {
                                this.refresh_counts(cx);
                            }
                        }
                        Err(e) => {
                            if e.downcast_ref::<crate::manage::crypto::Locked>().is_some() {
                                // The reader asks for the password instead.
                                if let Some(m) = this.messages.find(&id2) {
                                    this.locked.insert(m.account.to_string());
                                    this.encrypted.insert(m.account.to_string());
                                }
                            } else {
                                this.reload_cached(cx);
                            }
                        }
                    }
                },
            );
        }
        cx.notify();
    }
    /// What was kept for the message no longer open (the reader's prepared
    /// text and HTML, its attachments' pictures, its source as Show Raw
    /// read it), let go when another mailbox opens: each is made again for
    /// the next message opened.
    pub(super) fn forget_open_message(&mut self) {
        for (_, image) in self.image_previews.drain() {
            crate::display::textures::retire_image(image);
        }
        self.voice_note = None;
        self.details = None;
        self.quote_cache.take();
        self.prepared_html.take();
        self.thumbnail_html.take();
        self.plain_cache.take();
        self.patch_cache.take();
    }
    /// Lets go of the bodies the list holds of messages other than `keep`
    /// (the one being opened). The list holds messages without bodies; each
    /// opened one got its text, HTML and inline images, and kept them until
    /// the list was next loaded whole, so reading through a mailbox grew the
    /// app by every message read. Opened again, a message's body is read
    /// from the cache (as the first time), not downloaded. Drafts, and
    /// messages of no account (the demo), have nowhere to read it back from.
    pub(super) fn forget_bodies(&mut self, keep: &str) {
        let accounts: HashSet<&str> = self.accounts.iter().map(|a| a.id.as_str()).collect();
        // Bodies are only in rows held: one read here.
        self.messages.update_held_where(
            |m| {
                (m.body.is_some() || m.html.is_some())
                    && m.id != keep
                    && m.folder != Folder::Drafts
                    && accounts.contains(m.account.as_str())
            },
            |m| {
                m.body = crate::manage::model::OptText::NONE;
                m.html = crate::manage::model::OptText::NONE;
                m.inline = crate::manage::model::InlineParts::none();
            },
        );
    }
    /// Marks an opened message read at the server and in the cache. It is
    /// shown read already; a refusal shows the cache as it is.
    pub(super) fn mark_read(&mut self, a: Account, mail: Mail, cx: &mut Context<Self>) {
        let account_id = a.id.clone();
        let id = mail.id.clone();
        self.task(
            cx,
            move |b| {
                b.change(
                    &a,
                    &Mail {
                        unread: true,
                        ..mail
                    },
                    Change::Read(true),
                )
            },
            move |this, result, cx| {
                this.account_result(&account_id, IssueSource::Read, &result, cx);
                match result {
                    Ok(changed) => {
                        this.messages.update(&id, |m| {
                            m.unread = changed.unread;
                            m.starred = changed.starred;
                        });
                        this.filter(cx);
                        this.refresh_counts(cx);
                    }
                    Err(_) => this.reload_cached(cx),
                }
            },
        );
    }
    pub(super) fn next(&mut self, offset: isize, cx: &mut Context<Self>) {
        let pos = self
            .visible
            .iter()
            .position(|&i| Some(self.messages.id(i)) == self.selected.as_deref())
            .map(|i| i as isize)
            .unwrap_or(-1);
        let next = (pos + offset).max(0) as usize;
        if let Some(index) = self.visible.get(next) {
            self.list_scroll
                .scroll_to_item(next, ScrollStrategy::Center);
            self.select(self.messages.id(*index).to_owned(), cx);
        }
    }
}
