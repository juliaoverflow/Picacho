use super::*;

impl MailApp {
    /// `draw`, drawn again once the text fields not made yet that it
    /// drew are made (`LazyInput`): for drawing the app's pages in a window
    /// of their own (Settings, an editor).
    pub(super) fn drawn_with_fields<T>(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
        mut draw: impl FnMut(&mut Self, &mut Window, &mut Context<Self>) -> T,
    ) -> T {
        LazyInput::any_wanted();
        let drawn = draw(self, w, cx);
        if !LazyInput::any_wanted() {
            return drawn;
        }
        drop(drawn);
        LazyInput::realize_all(
            self.lazy_inputs()
                .into_iter()
                .chain(self.meetings.inputs())
                .chain(self.public_links.inputs())
                .chain(self.proton_ui.inputs())
                .chain(self.security_ui.inputs())
                .chain(self.drive_ui.inputs())
                .chain(self.pass_ui.inputs())
                .chain(self.tuta_calendars.inputs())
                .chain(self.dav_calendars.inputs())
                .chain(self.tuta_ui.inputs())
                .chain(self.tuta_security.inputs())
                .chain(self.ldap_password.inputs())
                .chain(self.tuta_templates.inputs())
                .chain(self.contact_extras.lazy())
                .chain(self.event_extras.lazy()),
            w,
            cx,
        );
        let drawn = draw(self, w, cx);
        LazyInput::any_wanted();
        drawn
    }
    /// The text fields made when first needed (`LazyInput`).
    pub(super) fn lazy_inputs(&self) -> [&LazyInput; 43] {
        [
            &self.dav_ui.app_name,
            &self.dav_ui.port,
            &self.autocrypt_reset,
            &self.calendar_url,
            &self.calendar_user,
            &self.calendar_client_id,
            &self.client_cert_password,
            &self.collection_name,
            &self.contact_anniversary,
            &self.contact_birthday,
            &self.contact_birth_place,
            &self.contact_death_date,
            &self.contact_death_place,
            &self.contact_gender,
            &self.contact_language,
            &self.contact_name,
            &self.contact_note,
            &self.contact_org,
            &self.contacts_url,
            &self.contacts_user,
            &self.contacts_client_id,
            &self.contact_title,
            &self.event_end,
            &self.event_location,
            &self.event_start,
            &self.event_title,
            &self.fwd_server,
            &self.hw_module,
            &self.hw_pin,
            &self.junk_filter_input,
            &self.key_check_input,
            &self.key_lookup,
            &self.key_passphrase,
            &self.relay_domains_input,
            &self.remote_sender_input,
            &self.storage_limit_input,
            &self.share_search,
            &self.task_due,
            &self.task_title,
            &self.tracker_input,
            &self.working_from,
            &self.working_until,
            &self.za_password_input,
        ]
    }
    pub(super) fn mailbox(&self) -> Mailbox {
        if self.folder == Folder::Other {
            Mailbox::Remote(self.remote.clone())
        } else {
            Mailbox::Standard(self.folder)
        }
    }
    pub(super) fn mailbox_label(&self) -> String {
        if let Some(results) = &self.local_results {
            return match &results.saved {
                Some(saved) => saved.name.clone(),
                None => t!("ui-results-on-this-computer").into(),
            };
        }
        if self.waiting_open {
            return t!("ui-waiting-for").into();
        }
        if self.folder != Folder::Other {
            return self.folder.label().into();
        }
        self.account
            .as_ref()
            .and_then(|id| self.folders.get(id))
            .and_then(|fs| fs.iter().find(|f| f.name == self.remote))
            .map(|f| f.label.clone())
            .unwrap_or_else(|| self.remote.clone())
    }
    /// Recomputes the visible list, keeping the scroll on the same message.
    /// Works out which of the open mailbox's accounts' mail has a code or
    /// tells of a package, in the background, when the search asks for
    /// either and mail changed since; the list is filtered again with it.
    /// Until then, a message's subject and preview decide.
    pub(super) fn load_mail_kinds(&mut self, cx: &mut Context<Self>) {
        let query = Self::value(&self.search, cx);
        if self.mail_kinds_loading || !crate::manage::search::Search::parse(&query).wants_kinds() {
            return;
        }
        let Some(open) = self.account.clone() else {
            return;
        };
        let accounts = if fwd::is_view(&open) {
            self.scope.accounts.clone()
        } else {
            vec![open]
        };
        let read = MailKindsRead {
            revisions: accounts
                .iter()
                .map(|a| self.backend.store.list_revision(a))
                .collect(),
            accounts,
            // As the Summary reads, so what it found is used.
            parcel_model: self.find_parcels && self.parcel_model.is_some(),
            code_model: self.hide_codes,
        };
        if self.mail_kinds_read.as_ref() == Some(&read) {
            return;
        }
        // What was worked out the same way is kept: only new mail is read.
        let previous = self.mail_kinds.clone().filter(|_| {
            self.mail_kinds_read
                .as_ref()
                .is_some_and(|r| r.same_way(&read))
        });
        self.mail_kinds_loading = true;
        let (accounts, use_model, use_detector) =
            (read.accounts.clone(), read.parcel_model, read.code_model);
        self.task(
            cx,
            move |b| {
                let model = use_model
                    .then(|| crate::manage::local_ai::parcel_confirmer(&b.store).ok())
                    .flatten();
                let detector = use_detector
                    .then(|| crate::manage::local_ai::otp_detector(&b.store).ok())
                    .flatten();
                b.store.mail_kinds(
                    &accounts,
                    model.as_ref(),
                    detector.as_ref(),
                    previous.as_deref(),
                )
            },
            move |this, result, cx| {
                this.mail_kinds_loading = false;
                match result {
                    Ok(kinds) => {
                        this.mail_kinds = Some(Arc::new(kinds));
                        this.mail_kinds_read = Some(read);
                        this.filter(cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }
    pub(super) fn filter(&mut self, cx: &App) {
        let anchor = self.scroll_anchor();
        self.apply_filter(cx);
        if let Some(anchor) = anchor {
            self.restore_scroll(anchor);
        }
    }
    /// Scrolls the message list to its first row now.
    pub(super) fn scroll_list_to_top(&self) {
        self.list_scroll
            .0
            .borrow()
            .base_handle
            .set_offset(point(px(0.), px(0.)));
        self.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
    }
    pub(super) fn apply_filter(&mut self, cx: &App) {
        let query = Self::value(&self.search, cx).trim().to_owned();
        // Sorted into the inbox's tabs, or searched by category.
        // Not lowercased first: `OR` is an operator, `or` a word.
        let wants_categories = crate::manage::search::Search::parse(&query).wants_categories();
        let sorter = self.sort_listed(wants_categories);
        let now = chrono::Local::now();
        let holding_any = self.control.holding(&now);
        let inputs = self.pass_inputs(&query, sorter.is_some(), holding_any.as_ref());
        self.judge_rows(inputs);
        if sorter.is_some() && self.shows_categories() {
            self.count_tabs(holding_any.as_ref());
        }
        // The Quick Filter bar's toggles and text.
        let quick = &self.quick.criteria;
        let quick_on = quick.active();
        let (contacts, quick_body) = self.quick.lookup();
        let look = quick_filter::Lookup {
            open: self.selected.as_deref(),
            contacts,
            body: quick_body,
        };
        let subs_open = self.subs_open;
        let hides_reading = self.hides_reading(&query);
        let extras = &self.thread_extras;
        let listed = &self.messages;
        let entries = listed.entries();
        let keep = |i: usize| {
            let (e, v) = (&entries[i], listed.verdict(i));
            if extras.contains(&*e.id) || !v.within() || !v.waited() {
                return false;
            }
            // Placeholders have nothing to match yet; they show only in the
            // whole, unsearched list, where they hold their messages' places.
            (!e.pending() || (!quick_on && query.is_empty()))
                && (!quick_on || (quick.keeps_entry(e, &look) && v.quick_text()))
                && v.matched()
                // Views leave out mail of aliases shown on their own, or list
                // only an alias's mail.
                // A subscription's mail is listed whole, as its counts are.
                && (e.pending() || subs_open || v.admitted())
                // A team folder's notes message, which Picacho keeps there.
                && !crate::manage::backend::team::is_notes_message(e.labels())
                && !(hides_reading && self.in_reading(e))
        };
        self.visible = (0..entries.len()).filter(|&i| keep(i)).collect();
        self.find_tag_choices();
        // A search looks in every tab, as Gmail's does.
        if sorter.is_some() && query.is_empty() && self.shows_categories() {
            self.keep_tab();
        }
        // VIPs' mail, or the Screener's; the inbox without the Screener's.
        self.keep_lens(!query.is_empty());
        let entries = self.messages.entries();
        // Mail a search found on a server is added at the list's end.
        if !query.is_empty() {
            self.visible.sort_by(|&a, &b| {
                let (a, b) = (&entries[a], &entries[b]);
                b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id))
            });
        }
        // Newest first so far; the order chosen, stably over that. By a
        // name, in one folder, the server's order where it gave one; by
        // subject or size where it places rows not listed yet.
        self.server_order_pending = self
            .list_sort
            .server_sort()
            .is_some_and(|by| !by.needs_display())
            && self.visible.iter().any(|&i| entries[i].pending());
        let order_key = self.server_order_key();
        if self
            .server_order
            .as_ref()
            .is_some_and(|o| Some(&o.key) != order_key.as_ref())
        {
            self.server_order = None;
        }
        let ranks = self.server_order.as_ref().and_then(|o| o.ranks.as_ref());
        let listed = &self.messages;
        self.list_sort.apply_with(
            listed.entries(),
            &|i| listed.verdict(i).rank,
            &mut self.visible,
            self.selected.as_deref(),
            ranks,
        );
        self.server_order_check = order_key.is_some();
        self.organize_rows();
        if !self.selection.is_empty() {
            let messages = &self.messages;
            self.selection.retain(|id| messages.contains(id));
        }
        // Mail waiting for its delivery isn't in the inbox yet.
        let holding = holding_any
            .filter(|_| self.folder == Folder::Inbox || self.hides_held(!query.is_empty()));
        let listed = &self.messages;
        self.loaded_unread = listed
            .entries()
            .iter()
            .enumerate()
            .filter(|&(i, e)| {
                let v = listed.verdict(i);
                e.unread()
                    && v.admitted()
                    && !holding.as_ref().is_some_and(|h| held(h, e, v))
                    && !(hides_reading && self.in_reading(e))
            })
            .count();
        self.list_revision += 1;
        self.sync_selecting();
    }
    /// What the row pass works out verdicts from now (`verdicts.rs`):
    /// `query` typed, the inbox tabs' sorter used (`sorter_used`), and mail
    /// held for its delivery (`holding`).
    pub(super) fn pass_inputs(
        &self,
        query: &str,
        sorter_used: bool,
        holding: Option<&crate::manage::delivery::Holding>,
    ) -> verdicts::PassInputs {
        let server = self
            .current_server_search(query)
            .filter(|s| !s.running && s.error.is_none())
            .map(|s| s.ids.clone());
        // Messages whose downloaded text matched, from the local index.
        let body = self
            .body_matches
            .as_ref()
            .filter(|(q, _)| *q == query)
            .and_then(|(_, ids)| ids.clone());
        // Waiting For lists only the sent mail still waited on.
        let waited = self.waiting_open.then(|| self.waited_on());
        let screening = self.control.screener.enabled && self.sorting.known_ready();
        let vips =
            self.lens == inbox_control::Lens::Vips || holding.is_some_and(|h| h.vips_immediate);
        verdicts::PassInputs {
            query: query.to_owned(),
            kinds: self.mail_kinds.clone(),
            accounts: self
                .accounts
                .iter()
                .map(|a| {
                    [
                        a.id.clone(),
                        a.email.clone(),
                        a.name.clone(),
                        a.nickname.clone(),
                    ]
                })
                .collect(),
            server,
            body,
            quick: self
                .quick
                .criteria
                .active()
                .then(|| (self.quick.criteria.clone(), self.quick.body_hits())),
            // A virtual folder lists only the mail of the folders it looks in.
            within: self
                .local_results
                .as_ref()
                .and_then(|r| r.saved.clone())
                .filter(|s| !s.folders.is_empty()),
            waited,
            scope: self.scope.clone(),
            sorter: (sorter_used || screening).then(|| self.sorting.generation()),
            tabs: sorter_used,
            control: (screening || vips).then(|| self.control.clone()),
            screening,
            vips,
            ranked: self
                .list_sort
                .field
                .by_text()
                .then_some(self.list_sort.field),
        }
    }
    /// Whether a search part of verdicts depends on rows: a search typed,
    /// or the Quick Filter bar's text.
    pub(in crate::display) fn searched(&self) -> bool {
        self.passes
            .inputs
            .as_ref()
            .is_some_and(|i| !i.query.trim().is_empty() || i.quick.is_some())
    }
    /// Takes in the row pass's inputs now: where they changed, the
    /// verdicts they decide are stale (`Passes::epoch`, or only the search
    /// part's, `Passes::query_epoch`).
    pub(super) fn take_pass_inputs(&mut self, inputs: verdicts::PassInputs) {
        let next = |e: u32| e.wrapping_add(1).max(1);
        match &self.passes.inputs {
            Some(old) if old.same_rest(&inputs) => {
                if old.same_query(&inputs) {
                    return;
                }
                self.passes.query_epoch = next(self.passes.query_epoch);
            }
            _ => {
                self.passes.epoch = next(self.passes.epoch);
                self.passes.query_epoch = next(self.passes.query_epoch);
            }
        }
        self.passes.inputs = Some(inputs);
    }
    /// The rows whose verdicts are stale: those to judge whole, and those
    /// whose search part alone is (`Passes`). An order by text places
    /// every row among the others: then all are judged whole.
    pub(super) fn stale_rows(&self) -> (Vec<usize>, Vec<usize>) {
        let (epoch, query_epoch) = (self.passes.epoch, self.passes.query_epoch);
        let (mut whole, mut query) = (Vec::new(), Vec::new());
        for i in 0..self.messages.len() {
            let v = self.messages.verdict(i);
            if v.epoch != epoch {
                whole.push(i);
            } else if v.query_epoch != query_epoch {
                query.push(i);
            }
        }
        let ranked = self
            .passes
            .inputs
            .as_ref()
            .is_some_and(|i| i.ranked.is_some());
        if ranked && !whole.is_empty() {
            whole = (0..self.messages.len()).collect();
            query.clear();
        }
        (whole, query)
    }
    /// Runs `then` once the rows of the listed messages `ids` are held:
    /// where many aren't (a large selection far down a long list), after
    /// reading them off the window's thread, so the window doesn't wait on
    /// the store; true then, and the caller does nothing more now. A few
    /// are read as they're asked for (`Listed::picked_rows`).
    pub(super) fn wait_for_rows(
        &mut self,
        ids: &[String],
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) -> bool {
        // Called again by `then`: what's read is held now.
        if std::mem::take(&mut self.rows_read) {
            return false;
        }
        let missing: Vec<Arc<str>> = ids
            .iter()
            .filter_map(|id| self.messages.position(id))
            .filter(|&i| self.messages.row(i).is_none())
            .map(|i| self.messages.entries()[i].id.clone())
            .collect();
        if missing.len() <= READ_AT_ONCE {
            return false;
        }
        let Some(loader) = self.messages.loader() else {
            return false;
        };
        let job = cx.background_executor().spawn(async move {
            let ids: Vec<&str> = missing.iter().map(|id| &**id).collect();
            loader.read(&ids)
        });
        cx.spawn(async move |this, cx| {
            let rows = job.await;
            let _ = this.update(cx, |this, cx| {
                for row in rows {
                    if let Some(i) = this.messages.position(&row.id) {
                        this.messages.hold(i, row);
                    }
                }
                this.rows_read = true;
                then(this, cx);
                this.rows_read = false;
                cx.notify();
            });
        })
        .detach();
        true
    }
    /// Works out the verdicts the list lacks for `inputs` (`verdicts.rs`):
    /// at once for rows held, the rest off the window's thread
    /// (`judge_in_background`).
    pub(super) fn judge_rows(&mut self, inputs: verdicts::PassInputs) {
        self.take_pass_inputs(inputs);
        let (epoch, query_epoch) = (self.passes.epoch, self.passes.query_epoch);
        let (whole, query) = self.stale_rows();
        if whole.is_empty() && query.is_empty() {
            return;
        }
        let held = |rows: &[usize]| -> Vec<usize> {
            rows.iter()
                .copied()
                .filter(|&i| self.messages.row(i).is_some())
                .collect()
        };
        let (whole_held, query_held) = (held(&whole), held(&query));
        let Some(inputs) = self.passes.inputs.as_ref() else {
            return;
        };
        let ranked = inputs.ranked.is_some();
        let sorter = self.sorting.sorter.clone();
        let search = inputs.search(Some(sorter.clone()));
        // The search part of rows not held, where what the list keeps of
        // them decides it (`is:unread`, `folder:`…): none read for it.
        let mut unread_rows = 0;
        if query_held.len() < query.len() {
            for &i in &query {
                if self.messages.row(i).is_some() {
                    continue;
                }
                let probe = self.messages.entries()[i].probe();
                match inputs.query_of_listed(&search, &probe) {
                    Some(bits) => {
                        let v = self.messages.verdict(i).with_query(bits, query_epoch);
                        self.messages.set_verdict(i, v);
                    }
                    None => unread_rows += 1,
                }
            }
        }
        self.passes.wanted = whole_held.len() < whole.len() || unread_rows > 0;
        // Ranks are of every row together: worked out off the window's
        // thread where some aren't held.
        let judged = if ranked && whole_held.len() < whole.len() {
            Vec::new()
        } else {
            let rows: Vec<&Mail> = whole_held
                .iter()
                .filter_map(|&i| self.messages.row(i))
                .map(|m| &**m)
                .collect();
            inputs.judge(&search, Some(&sorter), &rows, epoch, query_epoch)
        };
        let rows: Vec<&Mail> = query_held
            .iter()
            .filter_map(|&i| self.messages.row(i))
            .map(|m| &**m)
            .collect();
        let queried = inputs.judge_query(&search, &rows);
        drop(rows);
        for (&i, v) in whole_held.iter().zip(judged) {
            self.messages.set_verdict(i, v);
        }
        for (&i, bits) in query_held.iter().zip(queried) {
            let v = self.messages.verdict(i).with_query(bits, query_epoch);
            self.messages.set_verdict(i, v);
        }
    }
    /// Works out, off the window's thread, the verdicts of rows not held
    /// (`judge_rows` left them), reading their rows from the store: whole,
    /// or for the search alone only those whose stored JSON may match
    /// (`PassInputs::may_match`). The list is filtered again with them.
    /// One pass at a time.
    pub(in crate::display) fn judge_in_background(&mut self, cx: &mut Context<Self>) {
        if !self.passes.wanted || self.passes.running {
            return;
        }
        self.passes.wanted = false;
        let Some(inputs) = self.passes.inputs.clone() else {
            return;
        };
        let (epoch, query_epoch) = (self.passes.epoch, self.passes.query_epoch);
        let (whole, query) = self.stale_rows();
        if whole.is_empty() && query.is_empty() {
            return;
        }
        let ids = |rows: &[usize]| -> Vec<Arc<str>> {
            rows.iter()
                .map(|&i| self.messages.entries()[i].id.clone())
                .collect()
        };
        let held = |rows: &[usize]| -> Vec<Option<MailRow>> {
            rows.iter()
                .map(|&i| self.messages.row(i).cloned())
                .collect()
        };
        let (whole_ids, whole_held) = (ids(&whole), held(&whole));
        let (query_ids, query_held) = (ids(&query), held(&query));
        let loader = self.messages.loader();
        let sorter = self.sorting.sorter.clone();
        self.passes.running = true;
        let job = cx.background_executor().spawn(async move {
            let search = inputs.search(Some(sorter.clone()));
            // Rows read whole, or only where they may match the search.
            let read = |ids: &[Arc<str>], held: Vec<Option<MailRow>>, test: Option<&RowTest>| {
                let missing: Vec<&str> = ids
                    .iter()
                    .zip(&held)
                    .filter(|(_, r)| r.is_none())
                    .map(|(id, _)| &**id)
                    .collect();
                let found = match (&loader, test) {
                    (None, _) => Vec::new(),
                    (Some(l), None) => l.read(&missing),
                    (Some(l), Some(test)) => l.read_where(&missing, test),
                };
                let mut found: HashMap<String, MailRow> =
                    found.into_iter().map(|r| (r.id.clone(), r)).collect();
                ids.iter()
                    .zip(held)
                    .map(|(id, row)| row.or_else(|| found.remove(&**id)))
                    .collect::<Vec<Option<MailRow>>>()
            };
            let rows = read(&whole_ids, whole_held, None);
            let found: Vec<&Mail> = rows.iter().flatten().map(|m| &**m).collect();
            let mut judged = inputs
                .judge(&search, Some(&sorter), &found, epoch, query_epoch)
                .into_iter();
            // A row gone from the store meanwhile is judged as nothing, so
            // it isn't asked for again; the next list leaves it out.
            let whole: Vec<verdicts::Verdict> = rows
                .iter()
                .map(|r| match r {
                    Some(_) => judged.next().unwrap_or_default(),
                    None => verdicts::Verdict::nothing(epoch, query_epoch),
                })
                .collect();
            let words = inputs.words();
            let test = |id: &str, data: &str| inputs.may_match(&search, &words, id, data);
            let rows = read(&query_ids, query_held, Some(&test));
            let found: Vec<&Mail> = rows.iter().flatten().map(|m| &**m).collect();
            let mut judged = inputs.judge_query(&search, &found).into_iter();
            // Passed over (or gone): matching nothing.
            let query: Vec<u8> = rows
                .iter()
                .map(|r| match r {
                    Some(_) => judged.next().unwrap_or_default(),
                    None => 0,
                })
                .collect();
            (whole_ids, whole, query_ids, query)
        });
        cx.spawn(async move |this, cx| {
            let (whole_ids, whole, query_ids, query) = job.await;
            let _ = this.update(cx, |this, cx| {
                this.passes.running = false;
                if this.passes.epoch == epoch {
                    for (id, v) in whole_ids.iter().zip(whole) {
                        if let Some(i) = this.messages.position(id) {
                            this.messages.set_verdict(i, v);
                        }
                    }
                    if this.passes.query_epoch == query_epoch {
                        for (id, bits) in query_ids.iter().zip(query) {
                            if let Some(i) = this.messages.position(id)
                                && this.messages.verdict(i).epoch == epoch
                            {
                                let v = this.messages.verdict(i).with_query(bits, query_epoch);
                                this.messages.set_verdict(i, v);
                            }
                        }
                    }
                }
                this.filter(cx);
                cx.notify();
            });
        })
        .detach();
    }
    /// Reloads sidebar unread counts and download progress from the cache.
    /// Requests made while one runs are coalesced into a single follow-up,
    /// spaced out so a running download does not query on every batch.
    pub(super) fn refresh_counts(&mut self, cx: &mut Context<Self>) {
        // Mail changed: who is written to may have too.
        self.load_known(cx);
        // And the address book, for the Quick Filter's Contacts.
        self.load_quick_contacts(cx);
        if self.counts_running {
            self.counts_again = true;
            return;
        }
        self.counts_running = true;
        let store = self.backend.store.clone();
        // All Accounts counts only the workspace's.
        let accounts = self.workspace_accounts();
        let forwarding = self.forwarding.clone();
        let all_mail = self.shows_all_mail();
        let now = chrono::Utc::now().timestamp();
        // Each account's range, and its folders' own (`offline_policy`).
        let offline_accounts: Vec<Account> = self
            .accounts
            .iter()
            .filter(|a| a.provider != Provider::Pop3)
            .cloned()
            .collect();
        // Virtual folders of unread mail show how much is in them.
        let scopes = self.virtual_scopes();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    use crate::manage::offline_policy::{OfflinePolicies, Plan};
                    let policies = OfflinePolicies::load(&store);
                    let offline: Vec<(String, Plan)> = offline_accounts
                        .iter()
                        .map(|a| (a.id.clone(), Plan::for_account(a, &policies, now)))
                        .filter(|(_, plan)| plan.downloads_any())
                        .collect();
                    let virtual_unread = virtual_folders::count_unread(&store, scopes);
                    let mut raw = store.unread_counts()?;
                    // Mail waiting for its delivery isn't counted yet.
                    crate::manage::delivery::without_held(&store, &mut raw, &chrono::Local::now());
                    // Recipients are only read when an alias has a view of its own.
                    let rows = if fwd::separate_views(&forwarding).is_empty() {
                        Vec::new()
                    } else {
                        store.unread_recipients()?
                    };
                    // Unread counts changed, so may the widgets: published
                    // after (and apart from) the counts, which don't wait.
                    crate::manage::widgets::publish_soon(store.clone());
                    Ok::<_, anyhow::Error>((
                        fwd::view_counts(raw, &rows, &accounts, &forwarding, all_mail),
                        store.download_counts_planned(
                            crate::sync::transport::MAX_MESSAGE,
                            &offline,
                        )?,
                        virtual_unread,
                    ))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Ok((unread, (total, missing), virtual_unread)) = result {
                    if this.virtual_unread != virtual_unread {
                        this.virtual_unread = virtual_unread;
                        cx.notify();
                    }
                    let paused = missing > 0 && !this.download.active;
                    if this.unread != unread
                        || this.download.total != total
                        || this.download.missing != missing
                        || this.download.paused != paused
                    {
                        this.unread = unread;
                        this.download.total = total;
                        this.download.missing = missing;
                        this.download.paused = paused;
                        this.announce_download(cx);
                        cx.notify();
                    }
                }
            });
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.counts_running = false;
                if std::mem::take(&mut this.counts_again) {
                    this.refresh_counts(cx);
                }
            });
        })
        .detach();
    }
    pub(super) fn close_search(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // Search All Mail on This Computer's results go with their search.
        if self.local_results.is_some() {
            self.org_action(organize::OrgAction::CloseLocalResults, w, cx);
            self.focus.focus(w, cx);
            return;
        }
        self.search_open = false;
        // A search kept on the server, shown in the search bar, goes with it.
        if self
            .server_search
            .as_ref()
            .is_some_and(|s| s.filter.is_some())
        {
            self.server_search = None;
            self.filter(cx);
        }
        if !Self::value(&self.search, cx).is_empty() {
            Self::set(&self.search, "", w, cx);
            self.filter(cx);
        }
        self.focus.focus(w, cx);
    }
}
