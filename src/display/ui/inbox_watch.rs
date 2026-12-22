use super::*;

impl MailApp {
    /// Each account and mailbox has its own in-flight request. UI work and
    /// another account's slow server never suppress a due inbox check.
    pub(super) fn check_due(&mut self, cx: &mut Context<Self>) {
        let now = std::time::Instant::now();
        for a in self.accounts.clone() {
            let every = Duration::from_secs(u64::from(a.sync.refresh_minutes) * 60);
            if a.sync.refresh_minutes == 0
                || self.account_blocked(&a.id)
                // The server is limiting this account; wait it out.
                || self.backend.throttled_until(&a.id).is_some()
                || self
                    .last_check
                    .get(&a.id)
                    .is_some_and(|t| now.duration_since(*t) < every)
            {
                continue;
            }
            if self.account.as_ref() == Some(&a.id) && self.folder != Folder::Drafts {
                self.refresh(cx);
                if self.folder == Folder::Inbox {
                    continue;
                }
            }
            self.check_inbox(a, cx);
        }
    }
    /// Keeps an IDLE watch on each IMAP account's inbox, so new mail shows
    /// at once rather than at the next check; ends watches of accounts that
    /// are gone or can't sign in. Polling carries on regardless.
    pub(super) fn watch_inboxes(&mut self) {
        if self.retired {
            return;
        }
        let watching = self.backend.watching();
        for id in &watching {
            let keep = self.accounts.iter().any(|a| &a.id == id) && !self.account_blocked(id);
            if !keep {
                self.backend.stop_watching(id);
            }
        }
        for a in &self.accounts {
            if a.provider == Provider::Pop3
                || a.incoming_host.is_empty()
                || watching.contains(&a.id)
                || self.account_blocked(&a.id)
            {
                continue;
            }
            let (pushed, id) = (self.pushed.clone(), a.id.clone());
            self.backend.watch_inbox(a, move |mailbox| {
                drop(pushed.unbounded_send((id.clone(), mailbox)))
            });
        }
        self.watch_open_folder();
        self.watch_directories();
    }
    /// Hears of changes to the LDAP directories whose people are kept, as
    /// they're made (`Backend::watch_directories`).
    pub(in crate::display) fn watch_directories(&self) {
        if self.retired {
            return;
        }
        let changed = self.directories_changed.clone();
        self.backend
            .watch_directories(move || drop(changed.unbounded_send(())));
    }
    /// A directory's people changed: the address book shown and the
    /// suggestions are read again.
    pub(super) fn on_directory_change(&mut self, cx: &mut Context<Self>) {
        if self.retired {
            return;
        }
        self.contacts_cache.borrow_mut().take();
        cx.notify();
    }
    /// Pushes the mailbox open in the window too (IDLE on a connection of
    /// its own), unless its account's inbox watcher already hears about
    /// every mailbox (NOTIFY). Other accounts' folder watches end.
    pub(super) fn watch_open_folder(&mut self) {
        if self.retired {
            return;
        }
        let open = self
            .account
            .clone()
            .filter(|id| !fwd::is_view(id))
            .filter(|_| !self.folder.is_virtual() && self.folder != Folder::Drafts);
        for a in self.accounts.iter().filter(|a| !a.incoming_host.is_empty()) {
            let mailbox = (open.as_ref() == Some(&a.id) && !self.account_blocked(&a.id))
                .then(|| self.mailbox());
            let (pushed, id) = (self.pushed.clone(), a.id.clone());
            self.backend.watch_folder(a, mailbox, move |mailbox| {
                drop(pushed.unbounded_send((id.clone(), mailbox)))
            });
        }
    }
    /// The server reported a change in one of an account's mailboxes (IDLE,
    /// NOTIFY): check it now, as the regular check would.
    pub(super) fn on_push(&mut self, id: String, mailbox: Mailbox, cx: &mut Context<Self>) {
        if self.retired {
            return;
        }
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if self.account_blocked(&id) {
            return;
        }
        let open = self.shows(&id) && self.mailbox() == mailbox;
        if open && self.account.as_ref() == Some(&id) {
            self.refresh(cx);
        } else if mailbox == Mailbox::Standard(Folder::Inbox) {
            self.check_inbox(a, cx);
        } else if mailbox.folder() != Folder::Drafts {
            // Other mailboxes keep their counts current.
            self.sync_mailbox(a, mailbox, 100, cx);
        }
    }
    pub(super) fn check_inbox(&mut self, a: Account, cx: &mut Context<Self>) {
        self.sync_mailbox(a, Folder::Inbox.into(), 100, cx);
    }
    /// Remembers unread inbox mail and announces any that is new since the
    /// last check. The first check after launch only records what is there.
    /// Returns the new mail, for the junk filter, blocked senders, muted
    /// conversations and rules to apply to (`apply_arrival_rules`), and
    /// what would be announced but waits for the junk filter's verdicts
    /// (announced by `apply_arrival_rules` once they are known).
    pub(super) fn note_inbox(&mut self, id: &str, messages: &[Mail]) -> (Vec<Mail>, Vec<Mail>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id) else {
            return (Vec::new(), Vec::new());
        };
        let first = !self.known.contains_key(id);
        let known = self.known.entry(id.to_owned()).or_default();
        let recent = chrono::Utc::now().timestamp() - 2 * 86400;
        let fresh: Vec<&Mail> = messages
            .iter()
            .filter(|m| m.unread && m.date > recent && !known.contains(&m.id))
            .collect();
        let present: HashSet<&String> = messages.iter().map(|m| &m.id).collect();
        known.retain(|m| present.contains(m));
        known.extend(messages.iter().filter(|m| m.unread).map(|m| m.id.clone()));
        let arrived: Vec<Mail> = fresh.iter().map(|m| (*m).clone()).collect();
        // Proton's pushes announce mail for accounts that take them.
        if first || !a.sync.notify || a.pushes_new_mail() || self.active || self.retired {
            return (arrived, Vec::new());
        }
        // Blocked, muted and filed away by a rule: not announced; nor,
        // where only Primary is, mail sorted into another tab. Only asked
        // when it would be announced: deciding the tab looks at the whole
        // message (with the category model, where it's on), which for the
        // first check's unread mail held up the window at launch.
        let fresh: Vec<&Mail> = fresh.into_iter().filter(|m| self.announces(m)).collect();
        if fresh.is_empty() {
            return (arrived, Vec::new());
        }
        // The junk filter reads what it learned from the cache: judged off
        // this thread first, and what it leaves announced then.
        if self.junk.settings.applies(id) {
            let held = fresh.into_iter().cloned().collect();
            return (arrived, held);
        }
        self.announce_new_mail(a, &fresh);
        (arrived, Vec::new())
    }
    /// Announces new mail of account `a`: the newest, and how many.
    pub(in crate::display) fn announce_new_mail(&self, a: &Account, fresh: &[&Mail]) {
        if let Some(latest) = fresh.iter().max_by_key(|m| m.date) {
            let subject = self.announced_subject(latest);
            let ids: Vec<&str> = fresh.iter().map(|m| m.id.as_str()).collect();
            let picture = self
                .known_sender_mark(latest)
                .map(|mark| mark.path().clone());
            crate::display::notify::new_mail_pictured(
                &a.email,
                &a.id,
                &latest.id,
                &ids,
                (&latest.sender, &subject),
                fresh.len(),
                picture,
            );
        }
    }
    /// One worker per account avoids starving healthy accounts behind a slow
    /// server. Batches release the account lock between network operations.
    pub(super) fn download(&mut self, cx: &mut Context<Self>) {
        for a in self.accounts.clone() {
            self.download_account(a, cx);
        }
    }
    pub(super) fn download_account(&mut self, a: Account, cx: &mut Context<Self>) {
        if self.account_blocked(&a.id)
            || self.backend.throttled_until(&a.id).is_some()
            || !self.downloading.insert(a.id.clone())
        {
            return;
        }
        self.download.active = true;
        self.download.paused = false;
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            loop {
                let (b, account) = (backend.clone(), a.clone());
                let result = cx
                    .background_executor()
                    .spawn(async move { b.download_batch(&account, 25) })
                    .await;
                let more = this
                    .update(cx, |this, cx| {
                        this.account_result(&a.id, IssueSource::Download, &result, cx);
                        let more = matches!(result, Ok(n) if n > 0)
                            && this.accounts.iter().any(|account| account.id == a.id)
                            && !this.account_blocked(&a.id);
                        if !more {
                            this.downloading.remove(&a.id);
                            this.download.active = !this.downloading.is_empty();
                            // What downloaded has attachments to index.
                            this.index_texts(cx);
                        }
                        // Proton's subscriptions are found as its mail
                        // downloads (its list doesn't say): show them as
                        // they are, when its subscriptions are open.
                        if a.provider == Provider::Proton
                            && matches!(result, Ok(n) if n > 0)
                            && this.subs_open
                            && this.subs_sender.is_none()
                            && this
                                .account
                                .as_ref()
                                .is_some_and(|id| id == &a.id || id == ALL_MAIL)
                        {
                            this.load_subscriptions(cx);
                        }
                        this.refresh_counts(cx);
                        cx.notify();
                        more
                    })
                    .unwrap_or(false);
                if !more {
                    break;
                }
                // Yield to interactive operations between batches.
                cx.background_executor()
                    .timer(Duration::from_millis(25))
                    .await;
            }
        })
        .detach();
        cx.notify();
    }
    /// Opens what a tapped notification tells of: its mailbox, and the
    /// message in it once listed. Menus and Settings over the mail close.
    pub(in crate::display) fn open_notified(
        &mut self,
        target: crate::display::notify::Target,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A calendar reminder's: no account, its event or task instead.
        let reminded = target.reminded();
        // A reminder's Join Meeting, pressed where the system opens
        // Picacho for it (iOS): its meeting.
        let meeting = target
            .meeting()
            .filter(|_| target.action.as_deref() == Some(crate::display::notify::JOIN));
        let touch = target.keeps_in_touch();
        if self.onboarding
            || self.retired
            || (reminded.is_none()
                && meeting.is_none()
                && !touch
                && target.reminder_ref().is_none()
                && !self.accounts.iter().any(|a| a.id == target.account))
        {
            return;
        }
        if self.lock.locked {
            if self.lock.deferred.len() < 256 {
                self.lock.deferred.push(applock::Deferred::Open(target));
            }
            return;
        }
        if let Some(url) = meeting {
            self.join_meeting(&url, cx);
            return;
        }
        // A notice with a web page of its own (Proton's): the page.
        if let Some(page) = target.page() {
            cx.open_url(&page);
            return;
        }
        // A reminder's Dismiss or Snooze pressed where the system opens
        // Picacho for it (iOS, or with the app lock on).
        if let Some(action) = target
            .action
            .clone()
            .filter(|a| crate::display::notify::is_reminder_action(a))
        {
            self.quick_action(target, &action, w, cx);
            return;
        }
        if let Some(reminded) = reminded {
            w.activate_window();
            // Seen: dismissed here and on the account's other devices
            // (RFC 9074 §6).
            if target.reminder_ref().is_some() {
                let tapped = target.clone();
                self.task(
                    cx,
                    move |b| {
                        crate::display::notify::act_on_reminder(
                            &b,
                            &tapped,
                            crate::display::notify::DISMISS,
                        )
                    },
                    |_, _: anyhow::Result<()>, _| {},
                );
            }
            self.open_reminded(reminded, w, cx);
            return;
        }
        if touch {
            self.open_keep_in_touch(w, cx);
            return;
        }
        // A digest's notification: its inbox's Summary's Daily digest.
        if let Some(id) = target
            .action
            .as_deref()
            .and_then(crate::manage::summarize::digest::DigestId::from_action)
        {
            w.activate_window();
            self.menu = None;
            if self.modal == Some(Modal::Settings) {
                self.modal = None;
            }
            let scope = id.scope.clone();
            self.open_digest(&scope, Some(id), w, cx);
            return;
        }
        // A button whose press opened Picacho (Reply, from Android's
        // notification or the background process's).
        if let Some(action) = target.action.clone() {
            let target = crate::display::notify::Target {
                action: None,
                ..target
            };
            w.activate_window();
            self.quick_action(target, &action, w, cx);
            return;
        }
        self.menu = None;
        self.presets_for = None;
        if self.modal == Some(Modal::Settings) {
            self.modal = None;
        }
        let open = self.account.as_deref() == Some(target.account.as_str())
            && self.mailbox() == target.mailbox
            && !self.subs_open
            && !self.summary_open
            && !self.waiting_open;
        if !open {
            self.open_mailbox(Some(target.account.clone()), target.mailbox, w, cx);
        }
        self.open_listed = None;
        if let Some(message) = target.message {
            let listed = (open || !self.cache_loading) && self.open_listed_message(&message, cx);
            if !listed {
                // Not listed yet: it may have only just arrived (a push
                // announces it before it is synced). Whatever was open
                // before gives way, and it opens once the list has it.
                if self.selected.is_some() {
                    self.html_view.update(cx, |view, cx| view.clear(cx));
                    self.selected = None;
                    self.read_generation += 1;
                }
                let until = std::time::Instant::now() + NOTIFIED_WAIT;
                self.open_listed = Some((self.load_generation, message.clone(), until));
                if open {
                    self.refresh(cx);
                }
                self.fetch_notified(&target.account, message, w, cx);
            }
        }
        if self.mobile.on {
            self.mobile.mailboxes = false;
            self.mobile_pushed(cx);
        }
        cx.notify();
    }
    /// Mail a push announced is in the cache (`notify::arrived`): the list
    /// shows it, if it shows the account's mail, and a tapped notification
    /// waiting for it opens it.
    pub(super) fn on_arrival(&mut self, account: &str, cx: &mut Context<Self>) {
        if self.retired || !self.accounts.iter().any(|a| a.id == account) {
            return;
        }
        if self.shows(account) {
            self.reload_if_changed(cx);
        }
        self.refresh_counts(cx);
    }
    /// A tapped notification's message isn't listed yet: it's looked for
    /// in the cache, or fetched (`Backend::fetch_notified`), and opened as
    /// soon as it's there, rather than only when a check lists it (which
    /// left the person in the inbox).
    pub(super) fn fetch_notified(
        &mut self,
        account: &str,
        message: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        let backend = self.backend.clone();
        let wanted = message.clone();
        cx.spawn_in(w, async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move { backend.fetch_notified(&a, &wanted) })
                .await;
            let Ok(Some(found)) = found else {
                return;
            };
            let _ = this.update_in(cx, |this, w, cx| this.show_notified(&message, found, w, cx));
        })
        .detach();
    }
    /// Opens `found`, the message a tapped notification told of (`asked`,
    /// as the notification named it), if it's still waited for: in the
    /// list when it belongs there, else in its own mailbox.
    pub(super) fn show_notified(
        &mut self,
        asked: &str,
        found: Mail,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let waited = self
            .open_listed
            .as_ref()
            .is_some_and(|(generation, message, until)| {
                *generation == self.load_generation
                    && message == asked
                    && std::time::Instant::now() <= *until
            });
        if !waited || self.selected.is_some() {
            return;
        }
        let listed = self
            .messages
            .entry_of(&found.id)
            .is_some_and(|m| !m.pending());
        let belongs = self.shows(&found.account)
            && (self.folder == Folder::All || found.mailbox() == self.mailbox());
        if !listed && !belongs {
            // Filed elsewhere (a filter, a rule): its own mailbox opens,
            // and it opens once listed there.
            let until = std::time::Instant::now() + NOTIFIED_WAIT;
            self.open_mailbox(Some(found.account.to_string()), found.mailbox(), w, cx);
            self.open_listed = Some((self.load_generation, found.id, until));
            return;
        }
        if !listed {
            self.messages.retain(|m| *m.id != *found.id);
            self.messages.push(found.clone().into());
            self.messages.sort_newest();
            self.filter(cx);
        }
        if self.open_listed_message(&found.id, cx) {
            self.open_listed = None;
            if self.mobile.on {
                self.mobile_pushed(cx);
            }
        }
        cx.notify();
    }
}
