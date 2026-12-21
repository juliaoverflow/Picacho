use super::*;

impl MailApp {
    pub(super) fn refresh(&mut self, cx: &mut Context<Self>) {
        // A virtual folder checks its own folders.
        if self.within.is_some() {
            for a in self.accounts.clone() {
                if !self.shows(&a.id) || self.account_blocked(&a.id) {
                    continue;
                }
                for mailbox in self.view_mailboxes(&a) {
                    self.sync_mailbox(a.clone(), mailbox, SYNC_WINDOW, cx);
                }
            }
            return;
        }
        if self.account.as_deref().is_some_and(fwd::is_view) {
            self.refresh_view(cx);
            return;
        }
        let Some(a) = self.current_account() else {
            return;
        };
        if self.folder == Folder::Drafts {
            self.load_drafts(cx);
            self.sync_drafts_soon(&a.id, cx);
            return;
        }
        if self.account_blocked(&a.id) {
            return;
        }
        self.sync_mailbox(a, self.mailbox(), SYNC_WINDOW, cx);
    }
    /// Refresh (the button, the menu, pulling the list down): fetches new
    /// mail for the open mailbox only, in each account it shows; see
    /// `refresh_mailbox`. Drafts are synced as Drafts' own. An account that
    /// can't sign in is tried again instead.
    pub(super) fn refresh_now(&mut self, cx: &mut Context<Self>) {
        let Some(open) = self.account.clone() else {
            return;
        };
        if self.folder == Folder::Drafts && !self.subs_open {
            self.refresh(cx);
            return;
        }
        let ids = if fwd::is_view(&open) {
            self.scope.accounts.clone()
        } else {
            vec![open]
        };
        for id in ids {
            let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                continue;
            };
            if self.account_blocked(&id) {
                self.retry_account(id, cx);
                continue;
            }
            for mailbox in self.view_mailboxes(&a) {
                self.manual_refresh.insert((id.clone(), mailbox.key()));
                self.sync_mailbox(a.clone(), mailbox, SYNC_WINDOW, cx);
            }
        }
        self.announce_refresh_started(cx);
        cx.notify();
    }
    /// What Refresh fetches in `a`: `refresh_mailbox`, or, for a virtual
    /// folder, each of its folders of `a` (those fetched only as the
    /// inbox, once).
    pub(in crate::display) fn view_mailboxes(&self, a: &Account) -> Vec<Mailbox> {
        let Some(within) = &self.within else {
            return vec![self.refresh_mailbox(a)];
        };
        let mut out: Vec<Mailbox> = Vec::new();
        for f in within.iter().filter(|f| f.account == a.id) {
            let folder = f.mailbox.folder();
            let fetchable = match a.provider {
                Provider::Pop3 => folder == Folder::Inbox,
                Provider::Proton | Provider::Jmap => true,
                _ => !matches!(folder, Folder::Starred | Folder::All),
            };
            let mailbox = if fetchable {
                f.mailbox.clone()
            } else {
                Folder::Inbox.into()
            };
            if !out.contains(&mailbox) {
                out.push(mailbox);
            }
        }
        out
    }
    /// Whether a check of `account`'s mailbox (by its key) changes the
    /// open list: the open mailbox, or one of a virtual folder's.
    pub(super) fn lists_mailbox(&self, account: &str, key: &str) -> bool {
        self.shows(account)
            && match &self.within {
                Some(within) => within
                    .iter()
                    .any(|f| f.account == account && f.mailbox.key() == key),
                None => self.mailbox().key() == key,
            }
    }
    /// What Refresh fetches in `a`: the open mailbox, or the inbox where
    /// the open one can't be fetched on its own: Starred and All Mail over
    /// IMAP (assembled from every folder), POP3's folders besides the
    /// inbox (kept only here), and the subscriptions list.
    pub(in crate::display) fn refresh_mailbox(&self, a: &Account) -> Mailbox {
        let mailbox = self.mailbox();
        let folder = mailbox.folder();
        let fetchable = match a.provider {
            Provider::Pop3 => folder == Folder::Inbox,
            // Proton lists Starred and All Mail as labels of their own, and
            // JMAP asks for them as queries; zero-access Pinal Mail lists
            // every mailbox.
            Provider::Proton | Provider::Jmap => true,
            _ if a.zero_access() => true,
            _ => !matches!(folder, Folder::Starred | Folder::All),
        };
        if self.subs_open || !fetchable || folder == Folder::Drafts {
            Folder::Inbox.into()
        } else {
            mailbox
        }
    }
    pub(super) fn sync_mailbox(
        &mut self,
        a: Account,
        mailbox: Mailbox,
        limit: usize,
        cx: &mut Context<Self>,
    ) {
        let id = a.id.clone();
        let key = mailbox.key();
        if !self.sync_requests.insert((id.clone(), key.clone())) {
            let again = self.sync_again.entry((id, key)).or_default();
            *again = (*again).max(limit);
            return;
        }
        let inbox = mailbox == Mailbox::Standard(Folder::Inbox);
        if inbox {
            self.last_check
                .insert(id.clone(), std::time::Instant::now());
        }
        let visible = self.lists_mailbox(&id, &key);
        if visible {
            self.syncing = true;
        }
        let catalog = mailbox.clone();
        let again_mailbox = mailbox.clone();
        self.task(
            cx,
            move |b| {
                let messages = b.sync(&a, mailbox, limit)?;
                let encrypted = a.service == Service::Pinal && b.encrypted(&a);
                let renamed = b.take_renamed_elsewhere(&a.id);
                // What the sync learned of a zero-access account's keys
                // (its mode, shown in Settings).
                let zero_access = if a.zero_access.is_some() {
                    b.store
                        .accounts()?
                        .into_iter()
                        .find(|x| x.id == a.id)
                        .and_then(|x| x.zero_access)
                } else {
                    None
                };
                // Sending addresses a Tuta check brought in line.
                let changed = if a.tuta() {
                    b.take_tuta_account_change(&a.id)
                } else {
                    None
                };
                Ok((
                    messages,
                    b.store.folders(&a.id),
                    encrypted,
                    renamed,
                    zero_access,
                    changed,
                ))
            },
            move |this, result, cx| {
                this.sync_requests.remove(&(id.clone(), key.clone()));
                let again = this.sync_again.remove(&(id.clone(), key.clone()));
                let failure = result.as_ref().err().map(|e| format!("{e:#}"));
                let mut arrived_here = 0;
                // Asked for by Refresh. A sync asked for again runs once
                // more; that one finishes the refresh.
                let manual = if again.is_some() {
                    this.manual_refresh.contains(&(id.clone(), key.clone()))
                } else {
                    this.manual_refresh.remove(&(id.clone(), key.clone()))
                };
                this.account_result(&id, IssueSource::Sync(key.clone()), &result, cx);
                if manual && result.is_err() {
                    this.note_refresh_failure(&id);
                }
                this.announce_refresh_finished(cx);
                let visible = this.lists_mailbox(&id, &key);
                if visible {
                    this.syncing = false;
                }
                if let Ok((messages, folders, encrypted, renamed, zero_access, changed)) = result {
                    if !this.accounts.iter().any(|a| a.id == id) {
                        return;
                    }
                    if let Some(changed) = changed {
                        this.take_sending_addresses(changed, cx);
                    }
                    if let Some(za) = zero_access
                        && let Some(a) = this.accounts.iter_mut().find(|a| a.id == id)
                        && a.zero_access.as_ref() != Some(&za)
                    {
                        a.zero_access = Some(za);
                        cx.notify();
                    }
                    this.folders.insert(id.clone(), folders);
                    if !renamed.is_empty() {
                        this.folders_renamed_elsewhere(&id, &renamed, cx);
                    }
                    if encrypted {
                        this.encrypted.insert(id.clone());
                    }
                    if inbox {
                        let first = !this.known.contains_key(&id);
                        let (arrived, held) = this.note_inbox(&id, &messages);
                        arrived_here = arrived.len();
                        // Their senders' pictures, ready before their rows.
                        this.look_up_arrivals(&arrived, cx);
                        // What waits for its delivery is announced then.
                        this.hold_arrivals(&arrived, cx);
                        // Their threads are summarized ahead of time,
                        // where summaries as mail arrives are on.
                        this.summarize_arrivals(&id, first, &arrived, messages, cx);
                        // And searched by meaning.
                        if !arrived.is_empty() {
                            this.index_vectors(cx);
                        }
                        this.apply_arrival_rules(&id, arrived, held, cx);
                        // Drafts written on other devices appear, and ones
                        // written here reach them, with the inbox's checks
                        // (not Refresh's, which fetches only new mail).
                        let due = !manual
                            && this
                                .draft_synced
                                .get(&id)
                                .is_none_or(|t| t.elapsed() >= Duration::from_secs(120));
                        if due {
                            this.sync_drafts_soon(&id, cx);
                        }
                    }
                    if visible {
                        this.reload_if_changed(cx);
                        if !this.subs_open
                            && let Some(a) = this.accounts.iter().find(|a| a.id == id).cloned()
                        {
                            this.catalog_mailbox(a, catalog, cx);
                        }
                    } else if manual && this.shows(&id) {
                        // The inbox, fetched for a mailbox assembled from
                        // others (Starred, All Mail) or the subscriptions.
                        this.reload_if_changed(cx);
                    }
                    // Downloading bodies waits for the next check, not
                    // Refresh's.
                    if !manual && let Some(a) = this.accounts.iter().find(|a| a.id == id).cloned() {
                        this.download_account(a, cx);
                    }
                }
                if let Some(limit) = again
                    && let Some(a) = this.accounts.iter().find(|a| a.id == id).cloned()
                    && !this.account_blocked(&id)
                {
                    this.sync_mailbox(a, again_mailbox, limit, cx);
                } else if manual {
                    // Not run again: the refresh ends here.
                    this.manual_refresh.remove(&(id.clone(), key.clone()));
                    this.announce_refresh_finished(cx);
                }
                if inbox {
                    // Run again, the check the command line waits for ends
                    // with that one.
                    let ends = !this.sync_requests.contains(&(id.clone(), key.clone()));
                    this.cli_inbox_checked(&id, failure, arrived_here, ends);
                }
                this.refresh_counts(cx);
            },
        );
    }
    /// Whether the open mailbox's list shows, rather than the Summary or
    /// Subscriptions opened over it.
    pub(super) fn showing_list(&self) -> bool {
        !self.summary_open && !self.subs_open
    }
    pub(super) fn open_mailbox(
        &mut self,
        account: Option<String>,
        mailbox: Mailbox,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_mailbox_within(account, mailbox, None, w, cx);
    }
    /// `open_mailbox`, listing only `within`'s folders when given (a
    /// virtual folder's).
    pub(super) fn open_mailbox_within(
        &mut self,
        account: Option<String>,
        mailbox: Mailbox,
        within: Option<Arc<[crate::manage::organize::FolderRef]>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.html_view.update(cx, |view, cx| view.clear(cx));
        Self::set(&self.unlock_input, "", w, cx);
        self.local_results = None;
        self.within = within.filter(|f| !f.is_empty());
        self.subs_open = false;
        self.waiting_open = false;
        self.leave_local_folders(cx);
        self.forget_contact_photos();
        self.leave_library();
        self.app_view = None;
        self.leave_summary();
        self.subs_sender = None;
        self.subs_stream = false;
        self.subs_return.set(None);
        self.account = account;
        self.folder = mailbox.folder();
        self.remote = match &mailbox {
            Mailbox::Remote(name) => name.clone(),
            Mailbox::Standard(_) => String::new(),
        };
        self.update_scope();
        self.selected = None;
        self.forget_open_message();
        self.selecting = false;
        self.select_mode = false;
        self.selection.clear();
        self.load_generation += 1;
        self.read_generation += 1;
        self.syncing = false;
        self.cache_loading = false;
        self.messages.clear();
        self.visible.clear();
        self.layout = None;
        self.wanted_rows.clear();
        self.unfillable.clear();
        self.quick_left_mailbox(w, cx);
        self.sorting.tab = self.sorting.default_tab();
        self.lens = inbox_control::Lens::Inbox;
        Self::set(&self.search, "", w, cx);
        self.search_open = false;
        self.server_search = None;
        self.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
        if self.folder == Folder::Drafts {
            self.load_drafts(cx);
            for id in self.scope.accounts.clone() {
                self.sync_drafts_soon(&id, cx);
            }
        } else if self.account.is_none() {
            let folder = self.folder;
            let next: Listed = self
                .demo
                .iter()
                .filter(|m| {
                    if folder == Folder::Starred {
                        m.starred
                    } else if folder == Folder::All {
                        m.folder != Folder::Drafts
                    } else {
                        m.folder == folder
                    }
                })
                .cloned()
                .collect();
            self.messages.replace(next);
            self.filter(cx);
        } else {
            let gen_ = self.load_generation;
            self.cache_loading = true;
            let readying = self.readying(cx);
            self.list_task(
                cx,
                self.list_job(mailbox, readying),
                move |this, result, cx| {
                    if gen_ != this.load_generation {
                        return;
                    }
                    this.cache_loading = false;
                    if let Ok((built, layout, key)) = result {
                        this.layout = layout;
                        this.set_built(built, cx);
                        this.listed = Some(key);
                    }
                    this.finish_tab_restore(cx);
                    this.apply_pending_listed(cx);
                    this.refresh(cx);
                },
            );
        }
        self.save_place();
        self.watch_open_folder();
        self.anim += 1;
        cx.notify();
    }
    /// Reload confirmed cache state after a failed or partly applied operation.
    /// A generation check prevents an old request from replacing a newer view.
    ///
    /// Requests made while one runs are coalesced into a single follow-up:
    /// in All Accounts, every account's sync finishing asks for a reload,
    /// and each one lists every account's mailbox (tens of thousands of
    /// messages, tens of megabytes). Run side by side, they held several
    /// such lists at once, and the allocator kept that memory for good.
    pub(super) fn reload_cached(&mut self, cx: &mut Context<Self>) {
        if self.subs_open {
            // Subscriptions list their own mail, not the mailbox under them.
            self.reload_subscriptions(cx);
            return;
        }
        if self.summary_open {
            // The Summary lists parcels, not the mailbox under it; only the
            // mail that arrived since is read.
            self.load_summary(cx);
            return;
        }
        if self.account.is_none() {
            return;
        }
        if self.reload_running {
            self.reload_again = true;
            return;
        }
        self.reload_running = true;
        let mailbox = self.mailbox();
        let generation = self.load_generation;
        let readying = self.readying(cx);
        self.list_task(
            cx,
            self.list_job(mailbox, readying),
            move |this, result, cx| {
                this.reload_running = false;
                if generation == this.load_generation
                    && let Ok((built, layout, key)) = result
                {
                    this.layout = layout;
                    this.set_built(built, cx);
                    this.listed = Some(key);
                }
                // Pins kept here changed meanwhile (a queued pin replayed into
                // a mailbox that can't keep it, say): read again.
                if this.org.overlay.pins.stale() {
                    this.reload_pins(cx);
                }
                this.reload_thread_marks(cx);
                this.reload_follow_up(cx);
            },
        );
    }
    /// What was asked for while a reload ran, in whichever view is open now:
    /// a whole reload, or a check for changes.
    pub(super) fn reload_follow_up(&mut self, cx: &mut Context<Self>) {
        if std::mem::take(&mut self.reload_again) {
            self.recheck_again = false;
            self.reload_cached(cx);
        } else if std::mem::take(&mut self.recheck_again) {
            self.reload_if_changed(cx);
        }
    }
    /// After a check of a mailbox the list shows: rebuilds what changed.
    /// Most checks find nothing new, and the list stays as it is. In a view
    /// of several accounts, only the accounts whose mail changed are listed
    /// again and put in place of theirs; the others' mail stays.
    pub(super) fn reload_if_changed(&mut self, cx: &mut Context<Self>) {
        // Waiting For lists itself whole.
        if self.subs_open || self.summary_open || self.waiting_open || self.account.is_none() {
            self.reload_cached(cx);
            return;
        }
        if self.reload_running {
            self.recheck_again = true;
            return;
        }
        let changed = match self.list_freshness() {
            views::Freshness::Current => return,
            views::Freshness::Stale(changed) if changed.len() < self.scope.accounts.len() => {
                changed
            }
            views::Freshness::Stale(_) | views::Freshness::Unknown => {
                self.reload_cached(cx);
                return;
            }
        };
        let accounts: Vec<String> = changed
            .into_iter()
            .map(|i| self.scope.accounts[i].clone())
            .collect();
        self.reload_running = true;
        let generation = self.load_generation;
        let readying = self.readying(cx);
        let job = Self::account_lists_job(
            accounts,
            self.mailbox(),
            self.within.clone(),
            self.messages.reusable(),
            readying,
        );
        self.list_task(cx, job, move |this, result, cx| {
            this.reload_running = false;
            match result {
                // Another view meanwhile lists itself; these parts are dropped.
                Ok(parts) => {
                    this.replace_account_lists(generation, parts, cx);
                }
                // Not built: the view it was for is gone.
                Err(e) if e.is::<views::Superseded>() => {}
                Err(_) => this.reload_again = true,
            }
            this.reload_follow_up(cx);
        });
    }
    pub(super) fn load_drafts(&mut self, cx: &mut Context<Self>) {
        let ids = match &self.account {
            Some(id) if fwd::is_view(id) => self.scope.accounts.clone(),
            Some(id) => vec![id.clone()],
            None => vec!["demo".into()],
        };
        let generation = self.load_generation;
        self.task(
            cx,
            move |b| {
                // With the drafts saved or discarded just before.
                composer::wait_for_draft_writes(None);
                let mut drafts = Vec::new();
                for id in &ids {
                    drafts.extend(b.store.drafts(id)?);
                }
                Ok(drafts)
            },
            move |this, result, cx| {
                if generation != this.load_generation || this.folder != Folder::Drafts {
                    return;
                }
                match result {
                    Ok(mut ds) => {
                        // Deleted, while Undo is offered.
                        ds.retain(|d| !this.discarding.contains(&d.id));
                        this.drafts = ds;
                        let next: Listed = this
                            .drafts
                            .iter()
                            .map(|d| {
                                let mut m = Mail {
                                    id: d.id.clone(),
                                    account: d.account.as_str().into(),
                                    folder: Folder::Drafts,
                                    remote_folder: String::new().into(),
                                    uid: 0,
                                    from: d.to.as_str().into(),
                                    sender: if d.to.is_empty() {
                                        t!("ui-new-message").into()
                                    } else {
                                        d.to.as_str().into()
                                    },
                                    to: d.to.as_str().into(),
                                    subject: if d.subject.is_empty() {
                                        t!("ui-no-subject").into()
                                    } else {
                                        d.subject.clone()
                                    },
                                    // Scheduled ones say when they go, or why
                                    // they didn't; the Outbox's that they wait.
                                    snippet: match d.send_at {
                                        Some(_) if d.outbox.is_some() => {
                                            if d.send_error.is_empty() {
                                                t!("outbox-draft-waiting", body = d.body)
                                            } else {
                                                t!(
                                                    "outbox-draft-failed",
                                                    send_error = d.send_error,
                                                    body = d.body
                                                )
                                            }
                                        }
                                        Some(at) => {
                                            let when = crate::manage::composing::describe_later(
                                                at,
                                                chrono::Local::now(),
                                            );
                                            if d.send_error.is_empty() {
                                                t!(
                                                    "ui-scheduled-to-send",
                                                    when = when,
                                                    body = d.body
                                                )
                                            } else {
                                                t!(
                                                    "ui-not-sent",
                                                    when = when,
                                                    send_error = d.send_error,
                                                    body = d.body
                                                )
                                            }
                                        }
                                        None => d.body.clone(),
                                    },
                                    date: d
                                        .send_at
                                        .unwrap_or_else(|| chrono::Utc::now().timestamp()),
                                    unread: false,
                                    starred: false,
                                    size: 0,
                                    body: Some(d.body.clone()).into(),
                                    html: crate::manage::model::OptText::NONE,
                                    message_id: String::new(),
                                    has_attachments: !d.attachments.is_empty(),
                                    gmail_id: 0,
                                    list_unsubscribe: String::new().into(),
                                    one_click: false,
                                    pending: false,
                                    reply_to: String::new().into(),
                                    inline: Default::default(),
                                    ..Mail::default()
                                };
                                m.set_cc(d.cc.clone());
                                m.set_bcc(d.bcc.clone());
                                m
                            })
                            .collect();
                        this.messages.replace(next);
                        this.filter(cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
            },
        );
    }
}
