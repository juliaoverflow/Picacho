//! Snoozing messages, searching the whole mailbox on the server, read
//! receipts, and forwarding a message's attachments or the message itself.
use super::*;
use crate::manage::backend::{ServerResults, Snoozed};

/// A server-side search shown in place of the list's own search.
pub(super) struct ServerSearch {
    pub(super) account: String,
    pub(super) mailbox: Mailbox,
    /// What was typed; empty for a search kept on the server.
    pub(super) query: String,
    /// The name of the search kept on the server that was run (FILTERS,
    /// RFC 5466), rather than what was typed.
    pub(super) filter: Option<String>,
    pub(super) running: bool,
    pub(super) ids: HashSet<String>,
    pub(super) total: usize,
    pub(super) error: Option<String>,
    /// What of each result (by id) matched, where the server marks it
    /// (JMAP's SearchSnippet): shown in the result's row.
    pub(super) snippets: HashMap<String, crate::sync::jmap::SearchSnippet>,
}

/// The newest matches a server search lists.
const SERVER_RESULTS: usize = 200;

impl MailApp {
    // Snoozing.

    /// Asks when to bring messages back (the selection, when `ids` is empty).
    pub(super) fn snooze_menu(&mut self, ids: Vec<String>, w: &mut Window, cx: &mut Context<Self>) {
        let ids: Vec<String> = if ids.is_empty() {
            self.selection.iter().cloned().collect()
        } else {
            ids
        };
        let snoozable = self.snoozable(ids);
        if snoozable.is_empty() {
            self.notice(t!("later-snoozing-needs-mail-kept-on-the"), true, cx);
            return;
        }
        let presets = crate::manage::composing::snooze_choices(chrono::Local::now());
        let colors = self.colors();
        let parser = self.when.clone();
        let mobile = self.mobile.on;
        let picker = cx.new(|cx| {
            DateTimePicker::new("snooze", t!("later-snooze-until"), presets, colors)
                .phone(mobile)
                .typed(parser, w, cx)
        });
        let chosen = snoozable.clone();
        self.picker_subscription = Some(cx.subscribe_in(&picker, w, move |this, _, e, w, cx| {
            match e {
                PickerEvent::Picked(at) => {
                    this.modal = None;
                    this.picker = None;
                    this.snooze(chosen.clone(), *at, cx);
                }
                PickerEvent::Cancel => this.close(w, cx),
            }
            cx.notify();
        }));
        self.picker = Some(picker);
        self.modal = Some(Modal::Snooze(snoozable));
    }
    /// Those of these messages that can be snoozed: listed, not still
    /// being sent or saved, and kept on a server (not POP3).
    pub(super) fn snoozable(&self, ids: Vec<String>) -> Vec<String> {
        let ids: HashSet<String> = ids.into_iter().collect();
        self.messages
            .entries()
            .iter()
            .filter(|m| ids.contains(&*m.id) && !m.pending())
            .filter(|m| {
                self.accounts
                    .iter()
                    .any(|a| a.id == m.account() && a.provider != Provider::Pop3)
            })
            .map(|m| m.id.to_string())
            .collect()
    }
    /// The snooze dialog: the picker.
    pub(super) fn snooze_modal(&self) -> AnyElement {
        match &self.picker {
            Some(picker) => picker.clone().into_any_element(),
            None => div().into_any_element(),
        }
    }
    pub(super) fn snooze(&mut self, ids: Vec<String>, until: i64, cx: &mut Context<Self>) {
        if self.wait_for_rows(&ids, cx, {
            let ids = ids.clone();
            move |this, cx| this.snooze(ids, until, cx)
        }) {
            return;
        }
        let ids: HashSet<String> = ids.into_iter().collect();
        let chosen: Vec<Mail> = self
            .messages
            .picked_rows(|m| ids.contains(&*m.id))
            .map(|m| m.to_mail())
            .collect();
        let mut groups: Vec<(Account, Vec<Mail>)> = vec![];
        for m in chosen {
            let Some(a) = self.account_of(&m) else {
                continue;
            };
            match groups.iter_mut().find(|(g, _)| g.id == a.id) {
                Some((_, ms)) => ms.push(m),
                None => groups.push((a, vec![m])),
            }
        }
        // They leave the list at once; a failure brings them back.
        if self.folder != Folder::All {
            self.messages.retain(|m| !ids.contains(&*m.id));
        }
        if self.selected.as_ref().is_some_and(|s| ids.contains(s)) {
            self.selected = None;
        }
        self.selection.retain(|s| !ids.contains(s));
        self.filter(cx);
        let when = crate::manage::composing::describe_later(until, chrono::Local::now());
        for (a, mails) in groups {
            let count = mails.len();
            let account_id = a.id.clone();
            let when = when.clone();
            let message_ids: Vec<String> = mails
                .iter()
                .map(|m| m.message_id.trim().to_owned())
                .collect();
            self.task(
                cx,
                move |b| {
                    b.snooze(&a, &mails, until)?;
                    // Other computers show it snoozed too.
                    let _ = b.share_snoozed(&a, true);
                    Ok(b.snoozed(&a.id))
                },
                move |this, result, cx| {
                    this.account_result(&account_id, IssueSource::Change, &result, cx);
                    match result {
                        Ok(list) => {
                            this.snoozed.insert(account_id.clone(), list);
                            this.notice_undo(
                                t!("later-snoozed-messages-until", count = count, when = when),
                                Undo::Snooze(account_id.clone(), message_ids),
                                cx,
                            );
                            if let Some(a) = this.accounts.iter().find(|a| a.id == account_id) {
                                this.folders
                                    .insert(a.id.clone(), this.backend.store.folders(&a.id));
                            }
                            this.views_changed(cx);
                        }
                        Err(e) => this.notice(
                            t!("later-couldnt-snooze", e = format!("{:#}", e)),
                            true,
                            cx,
                        ),
                    }
                    this.reload_cached(cx);
                    this.refresh_counts(cx);
                },
            );
        }
        cx.notify();
    }
    /// Loads each account's snoozed messages (kept on this computer).
    pub(super) fn load_snoozed(&mut self) {
        self.snoozed = self
            .accounts
            .iter()
            .map(|a| (a.id.clone(), self.backend.snoozed(&a.id)))
            .collect();
    }
    /// When a message comes back, if it is snoozed.
    pub(super) fn snoozed_until(&self, m: &Mail) -> Option<i64> {
        if m.message_id.is_empty() {
            return None;
        }
        self.snoozed
            .get(&*m.account)?
            .iter()
            .find(|s| s.message_id == m.message_id)
            .map(|s| s.until)
    }
    /// Reads what other computers snoozed or woke (`Backend::share_snoozed`,
    /// which decides when the server is asked), every minute at most.
    pub(super) fn share_snoozed(&mut self, cx: &mut Context<Self>) {
        if self
            .snooze_shared
            .is_some_and(|at| at.elapsed() < Duration::from_secs(60))
        {
            return;
        }
        self.snooze_shared = Some(std::time::Instant::now());
        let accounts: Vec<Account> = self
            .accounts
            .iter()
            .filter(|a| a.provider != Provider::Pop3 && !self.account_blocked(&a.id))
            .cloned()
            .collect();
        if accounts.is_empty() {
            return;
        }
        self.task(
            cx,
            move |b| {
                let mut changed = Vec::new();
                for a in accounts {
                    if b.share_snoozed(&a, false).unwrap_or(false) {
                        changed.push((a.id.clone(), b.snoozed(&a.id)));
                    }
                }
                Ok(changed)
            },
            move |this, result: anyhow::Result<Vec<(String, Vec<Snoozed>)>>, cx| {
                let Ok(changed) = result else {
                    return;
                };
                let shown = changed.iter().any(|(id, _)| this.shows(id));
                for (id, list) in changed {
                    this.snoozed.insert(id, list);
                }
                if shown {
                    this.reload_cached(cx);
                }
                cx.notify();
            },
        );
    }
    /// Brings back snoozed messages whose time has come (checked with the
    /// regular timer; accounts that may have some snoozed on another
    /// computer are asked now and then too).
    pub(super) fn wake_snoozed(&mut self, cx: &mut Context<Self>) {
        let now = chrono::Utc::now().timestamp();
        let due: Vec<Account> = self
            .accounts
            .iter()
            .filter(|a| a.provider != Provider::Pop3 && !self.account_blocked(&a.id))
            .filter(|a| !self.waking.contains(&a.id))
            .filter(|a| {
                self.snoozed
                    .get(&a.id)
                    .is_some_and(|list| list.iter().any(|s| s.until <= now))
            })
            .cloned()
            .collect();
        for a in due {
            self.wake_account(a, Vec::new(), cx);
        }
    }
    /// Wakes an account's due snoozes, and `now` (by Message-ID) at once.
    pub(super) fn wake_account(&mut self, a: Account, now: Vec<String>, cx: &mut Context<Self>) {
        if !self.waking.insert(a.id.clone()) {
            return;
        }
        let account_id = a.id.clone();
        self.task(
            cx,
            move |b| {
                let asked = !now.is_empty();
                let woken: Vec<Snoozed> = if now.is_empty() {
                    b.wake_due(&a)?
                } else {
                    b.unsnooze(&a, &now)?
                };
                // Back here: no longer snoozed on other computers either.
                if asked || !woken.is_empty() {
                    let _ = b.share_snoozed(&a, true);
                }
                Ok((woken, b.snoozed(&a.id)))
            },
            move |this, result, cx| {
                this.waking.remove(&account_id);
                match result {
                    Ok((woken, list)) => {
                        this.snoozed.insert(account_id.clone(), list);
                        if !woken.is_empty() {
                            let text = match woken.as_slice() {
                                // A toast has no Show code to click.
                                [one] => t!(
                                    "later-back-from-snooze",
                                    subject = this.hide_codes_in(&one.subject)
                                ),
                                many => {
                                    t!("later-snoozed-messages-are-back-in-the", count = many.len())
                                }
                            };
                            this.notice(text, false, cx);
                            if let Some(a) =
                                this.accounts.iter().find(|a| a.id == account_id).cloned()
                            {
                                this.check_inbox(a, cx);
                            }
                            if this.shows(&account_id) {
                                this.reload_cached(cx);
                            }
                        }
                    }
                    Err(e) => {
                        if !crate::sync::retry::later(&e) {
                            this.notice(
                                t!(
                                    "later-couldnt-bring-back-snoozed-mail",
                                    e = format!("{:#}", e)
                                ),
                                true,
                                cx,
                            );
                        }
                    }
                }
            },
        );
    }
    /// Brings a snoozed message back to the inbox now.
    pub(super) fn unsnooze(&mut self, account: String, message_id: String, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        self.selected = None;
        self.wake_account(a, vec![message_id], cx);
    }
    /// Above a snoozed message: when it comes back, and a way to bring it
    /// back now.
    pub(super) fn snooze_banner(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        let until = self.snoozed_until(m)?;
        let c = self.colors();
        let when = crate::manage::composing::describe_later(until, chrono::Local::now());
        let unsnooze = self
            .button(
                "unsnooze",
                t!("later-unsnooze"),
                "inbox",
                Action::Unsnooze(m.account.to_string(), m.message_id.clone()),
                false,
                cx,
            )
            .border_1()
            .border_color(rgb(c.border));
        let resnooze = self.button(
            "resnooze",
            t!("later-snooze-until-another-time"),
            "clock",
            Action::SnoozeMenu(vec![m.id.clone()]),
            false,
            cx,
        );
        Some(
            self.banner(
                "snooze-banner",
                "snooze",
                BannerStyle::Hued(Hue::Violet),
                t!("later-snoozed-until-it-comes-back-to", when = when),
                [unsnooze.into_any_element(), resnooze.into_any_element()],
            )
            .into_any_element(),
        )
    }

    // Server search.

    /// The account a server search of the open list would search, when it
    /// can: one IMAP account's mailbox (not Drafts).
    pub(super) fn server_searchable(&self) -> Option<Account> {
        let id = self.account.as_ref().filter(|id| !fwd::is_view(id))?;
        if self.folder == Folder::Drafts || self.subs_open {
            return None;
        }
        self.accounts
            .iter()
            .find(|a| &a.id == id && a.provider != Provider::Pop3 && !a.activesync())
            .cloned()
    }
    /// The server search for the current query and mailbox, if one was made.
    /// A search kept on the server shows while the search bar, where it
    /// says so, is open.
    pub(super) fn current_server_search(&self, query: &str) -> Option<&ServerSearch> {
        self.server_search.as_ref().filter(|s| {
            s.query == query
                && (s.filter.is_none() || self.search_open)
                && Some(&s.account) == self.account.as_ref()
                && s.mailbox == self.mailbox()
        })
    }
    /// What the server marked as matching in `m` (JMAP's SearchSnippet),
    /// while the list shows the search that found it.
    pub(super) fn server_snippet(&self, m: &Mail) -> Option<&crate::sync::jmap::SearchSnippet> {
        let s = self.server_search.as_ref()?;
        if s.snippets.is_empty()
            || s.running
            || s.filter.is_some()
            || !self.search_open
            || Some(&s.account) != self.account.as_ref()
        {
            return None;
        }
        s.snippets.get(&m.id)
    }
    /// `text` with what matched (`marks`, byte ranges in it) set apart;
    /// `None` where codes hid part of it, which moved what the marks name.
    pub(super) fn marked_text(
        &self,
        m: &Mail,
        found: &crate::sync::jmap::Marked,
    ) -> Option<StyledText> {
        if matches!(self.hide_codes(m, &found.text), std::borrow::Cow::Owned(_)) {
            return None;
        }
        let c = self.colors();
        let text = SharedString::from(found.text.clone());
        let marks: Vec<(std::ops::Range<usize>, HighlightStyle)> = found
            .marks
            .iter()
            .filter(|r| {
                r.start < r.end
                    && r.end <= text.len()
                    && text.is_char_boundary(r.start)
                    && text.is_char_boundary(r.end)
            })
            .map(|r| {
                (
                    r.clone(),
                    HighlightStyle {
                        color: Some(rgb(c.text).into()),
                        font_weight: Some(FontWeight::BOLD),
                        background_color: Some(rgba((c.accent << 8) | 0x33).into()),
                        ..Default::default()
                    },
                )
            })
            .collect();
        Some(StyledText::new(text).with_highlights(marks))
    }
    /// What the server search shown found, where it's the one asked for
    /// again: its matches stay listed meanwhile, rather than leaving and
    /// coming back.
    fn repeated_search(
        &self,
        account: &str,
        mailbox: &Mailbox,
        query: &str,
        filter: Option<&str>,
    ) -> (HashSet<String>, usize) {
        self.server_search
            .as_ref()
            .filter(|s| {
                s.account == account
                    && s.mailbox == *mailbox
                    && s.query == query
                    && s.filter.as_deref() == filter
                    && s.error.is_none()
            })
            .map(|s| (s.ids.clone(), s.total))
            .unwrap_or_default()
    }
    /// The search kept on the server the list shows now, if one.
    pub(super) fn current_kept_search(&self) -> Option<&ServerSearch> {
        self.current_server_search("")
            .filter(|s| s.filter.is_some())
    }
    /// The mailbox a search's `folder:` (or `in:`) names, where the list
    /// shows another: only it holds what is asked for. A standard folder
    /// in any account or view; a server folder of the open account, by its
    /// name or its last part. All Mail holds every folder already, and a
    /// subscription's or the Summary's list stays.
    pub(super) fn searched_mailbox(&self, query: &str) -> Option<Mailbox> {
        use crate::manage::search::{FolderName, Search};
        let open = self.mailbox();
        if open.folder() == Folder::All || self.subs_open || self.summary_open {
            return None;
        }
        let account = self.account.as_ref()?;
        let wanted = Search::parse(query).required_folder()?;
        let target = match &wanted {
            FolderName::Standard(folder) => Mailbox::from(*folder),
            FolderName::Named(_) if fwd::is_view(account) => return None,
            FolderName::Named(_) => {
                let found = self
                    .folders
                    .get(account)?
                    .iter()
                    .find(|f| wanted.names(&f.name))?;
                Mailbox::Remote(found.name.clone())
            }
        };
        (target != open).then_some(target)
    }
    /// Opens the mailbox the search names (`searched_mailbox`), the search
    /// kept; whether it did.
    pub(super) fn search_in_named_folder(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let query = Self::value(&self.search, cx).trim().to_owned();
        let Some(target) = self.searched_mailbox(&query) else {
            return false;
        };
        self.open_mailbox(self.account.clone(), target, w, cx);
        self.handle(Action::SearchFor(query), w, cx);
        true
    }
    /// Whether `m`'s conversation can be searched for on its server
    /// (Show Whole Conversation): its server keeps conversations, and
    /// says which `m` is in.
    pub(super) fn searches_conversation(&self, m: &Mail) -> bool {
        !m.pending
            && crate::manage::search::thread_query(m.thread_id()).is_some()
            && self.accounts.iter().any(|a| {
                a.id == m.account
                    && crate::manage::backend::server_thread::asks_server(a, m.thread_id())
            })
    }
    /// Shows message `id`'s whole conversation: its account's All Mail,
    /// searched for it (`thread:…`) here and on the server, which finds
    /// what isn't downloaded or listed.
    pub(super) fn search_conversation(&mut self, id: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = self.messages.find(id) else {
            return;
        };
        if !self.searches_conversation(m) {
            return;
        }
        let Some(query) = crate::manage::search::thread_query(m.thread_id()) else {
            return;
        };
        let account = m.account.clone();
        let all = Mailbox::from(Folder::All);
        if self.account.as_deref() != Some(account.as_str()) || self.mailbox() != all {
            self.open_mailbox(Some(account.to_string()), all, w, cx);
        }
        self.handle(Action::SearchFor(query), w, cx);
        self.search_server(cx);
    }
    /// Searches the whole mailbox on the server for what is typed.
    pub(super) fn search_server(&mut self, cx: &mut Context<Self>) {
        let query = Self::value(&self.search, cx).trim().to_string();
        let Some(a) = self.server_searchable() else {
            return;
        };
        if query.is_empty() {
            return;
        }
        if self
            .current_server_search(&query)
            .is_some_and(|s| s.running)
        {
            return;
        }
        let mailbox = self.mailbox();
        // Asked again (its server said its matches changed): what it
        // found stays listed until the answer comes.
        let (ids, total) = self.repeated_search(&a.id, &mailbox, &query, None);
        self.server_search = Some(ServerSearch {
            account: a.id.clone(),
            mailbox: mailbox.clone(),
            query: query.clone(),
            filter: None,
            running: true,
            ids,
            total,
            error: None,
            snippets: HashMap::new(),
        });
        let account_id = a.id.clone();
        let generation = self.load_generation;
        let asked = query.clone();
        // A conversation a row: the server finds conversations, where it can.
        let conversations = self.org.threaded;
        self.task(
            cx,
            move |b| b.search_server_in(&a, &mailbox, &asked, SERVER_RESULTS, conversations),
            move |this, result: anyhow::Result<ServerResults>, cx| {
                this.server_results(generation, &account_id, &query, None, result, cx);
            },
        );
        self.apply_filter(cx);
        cx.notify();
    }
    /// Runs the search kept on the server as `name` on the open mailbox
    /// of `account` (FILTERS, RFC 5466), or for All Mail and Starred its
    /// folders, shown as a server search is; run again once shown, it's
    /// put away.
    pub(super) fn run_kept_search(
        &mut self,
        account: String,
        name: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self
            .server_searchable()
            .is_some_and(|a| a.id == account && a.imap())
        {
            return;
        }
        // A virtual folder's or results' list holds other accounts' mail.
        if self.local_results.is_some() {
            self.notice(
                t!("later-searches-on-the-server-look-in-an-accounts-folders"),
                true,
                cx,
            );
            return;
        }
        if let Some(s) = self
            .current_kept_search()
            .filter(|s| s.filter.as_deref() == Some(name.as_str()))
        {
            if s.running {
                return;
            }
            if s.error.is_none() {
                self.server_search = None;
                self.apply_filter(cx);
                cx.notify();
                return;
            }
        }
        // Shown in the search bar, which says what is shown; a search
        // typed there replaces it.
        if !self.search_open {
            self.search_open = true;
            self.search_anim += 1;
        }
        if !Self::value(&self.search, cx).is_empty() {
            Self::set(&self.search, "", w, cx);
        }
        self.rerun_kept_search(account, name, cx);
    }
    /// Runs the search kept on the server as `name` on the open mailbox
    /// of `account` (a tab reopened, or `run_kept_search`), the search
    /// bar open already.
    pub(super) fn rerun_kept_search(
        &mut self,
        account: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self
            .server_searchable()
            .filter(|a| a.id == account && a.imap())
        else {
            return;
        };
        if self.local_results.is_some() {
            return;
        }
        let mailbox = self.mailbox();
        let (ids, total) = self.repeated_search(&a.id, &mailbox, "", Some(&name));
        self.server_search = Some(ServerSearch {
            account: a.id.clone(),
            mailbox: mailbox.clone(),
            query: String::new(),
            filter: Some(name.clone()),
            running: true,
            ids,
            total,
            error: None,
            snippets: HashMap::new(),
        });
        let generation = self.load_generation;
        let asked = name.clone();
        self.task(
            cx,
            move |b| b.run_server_search(&a, &mailbox, &asked, SERVER_RESULTS),
            move |this, result: anyhow::Result<ServerResults>, cx| {
                this.server_results(generation, &account, "", Some(&name), result, cx);
            },
        );
        self.apply_filter(cx);
        self.scroll_list_to_top();
        cx.notify();
    }
    /// Shows what a server search found (or why it couldn't), where the
    /// list still shows the mailbox it searched.
    fn server_results(
        &mut self,
        generation: u64,
        account: &str,
        query: &str,
        filter: Option<&str>,
        result: anyhow::Result<ServerResults>,
        cx: &mut Context<Self>,
    ) {
        if generation != self.load_generation {
            return;
        }
        let Some(search) = self
            .server_search
            .as_mut()
            .filter(|s| s.query == query && s.account == account && s.filter.as_deref() == filter)
        else {
            return;
        };
        search.running = false;
        match result {
            Ok(found) => {
                search.total = found.total;
                search.ids = found.mails.iter().map(|m| m.id.clone()).collect();
                search.snippets = found.snippets;
                let found = self.backend.with_readable_previews(found.mails);
                let new: Vec<Mail> = found
                    .into_iter()
                    .filter(|m| !self.messages.contains(&m.id))
                    .collect();
                self.messages.extend(new.into_iter().map(MailRow::new));
                self.list_revision += 1;
            }
            Err(e) => search.error = Some(format!("{e:#}")),
        }
        self.apply_filter(cx);
        self.scroll_list_to_top();
    }
    /// Below the search field: search the server, or what it found.
    pub(super) fn server_search_bar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let query = Self::value(&self.search, cx).trim().to_string();
        if query.is_empty() {
            return self.kept_search_bar(cx);
        }
        let a = self.server_searchable()?;
        let c = self.colors();
        let gmail = a.provider == Provider::Gmail;
        // The list can be narrow: the text wraps, and past that the link
        // goes below it, on the right, rather than past the list's edge.
        let line = div()
            .id("server-search")
            .debug_selector(|| "server-search".into())
            .pt_2()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_2()
            .gap_y_1()
            .text_size(c.ts(12.))
            .text_color(rgb(c.muted));
        let text = |t: String| div().flex_1().min_w(px(120.)).child(t);
        let action = |link: Stateful<Div>| div().ml_auto().flex_shrink_0().child(link);
        Some(match self.current_server_search(&query) {
            Some(s) if s.running => line
                .child(spinner(12., c.accent))
                .child(text(t!(
                    "later-searching-on-the-server",
                    mailbox_label = self.mailbox_label()
                )))
                .into_any_element(),
            Some(s) if s.error.is_some() => line
                .child(icon_el("warning", 13., c.danger))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(s.error.clone().unwrap_or_default()),
                )
                .child(self.link(
                    "server-search-retry",
                    t!("later-try-again"),
                    Action::SearchServer,
                    cx,
                ))
                .into_any_element(),
            Some(s) => line
                .child(icon_el("cloud", 13., c.accent))
                .child(text(if s.total > s.ids.len() {
                    t!(
                        "later-the-newest-of-matches-on-the",
                        newest = fmt_count(s.ids.len()),
                        total = fmt_count(s.total),
                        count = s.total
                    )
                } else if s.total == 0 {
                    t!("later-no-matches-on-the-server").to_owned()
                } else {
                    t!(
                        "later-matches-on-the-server",
                        shown = fmt_count(s.total),
                        count = s.total
                    )
                }))
                .child(action(self.link(
                    "server-search-clear",
                    t!("later-show-local-matches"),
                    Action::ClearServerSearch,
                    cx,
                )))
                .into_any_element(),
            None => line
                .child(icon_el("cloud", 13., c.muted))
                .child(text(t!("later-only-mail-on-this-computer-is").to_owned()))
                .child(action(self.link(
                    "server-search-start",
                    if gmail {
                        t!("later-search-gmail")
                    } else {
                        t!("later-search-the-server")
                    },
                    Action::SearchServer,
                    cx,
                )))
                .into_any_element(),
        })
    }
    /// In the search bar, while a search kept on the server is shown:
    /// which, what it found, and the way back to the whole list.
    fn kept_search_bar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let s = self.current_kept_search()?;
        let name = s.filter.clone().unwrap_or_default();
        let c = self.colors();
        let line = div()
            .id("kept-search")
            .debug_selector(|| "kept-search".into())
            .pt_2()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_2()
            .gap_y_1()
            .text_size(c.ts(12.))
            .text_color(rgb(c.muted));
        let text = |t: String| div().flex_1().min_w(px(120.)).child(t);
        let action = |link: Stateful<Div>| div().ml_auto().flex_shrink_0().child(link);
        let show_all = action(self.link(
            "kept-search-clear",
            t!("later-show-all-mail"),
            Action::ClearServerSearch,
            cx,
        ));
        Some(if s.running {
            line.child(spinner(12., c.accent))
                .child(text(t!(
                    "later-running-a-search-kept-on-the-server",
                    name = name,
                    mailbox_label = self.mailbox_label()
                )))
                .child(show_all)
                .into_any_element()
        } else if let Some(error) = &s.error {
            line.child(icon_el("warning", 13., c.danger))
                .child(div().flex_1().min_w_0().truncate().child(error.clone()))
                .child(self.link(
                    "kept-search-retry",
                    t!("later-try-again"),
                    Action::ServerExtras(server_extras::ExtraAction::RunKeptSearch(
                        s.account.clone(),
                        name,
                    )),
                    cx,
                ))
                .child(show_all)
                .into_any_element()
        } else {
            let found = if s.total == 0 {
                t!(
                    "later-a-search-kept-on-the-server-found-nothing",
                    name = name
                )
            } else if s.total > s.ids.len() {
                t!(
                    "later-the-newest-a-search-kept-on-the-server-found",
                    name = name,
                    newest = fmt_count(s.ids.len()),
                    total = fmt_count(s.total),
                    count = s.total
                )
            } else {
                t!(
                    "later-what-a-search-kept-on-the-server-found",
                    name = name,
                    shown = fmt_count(s.total),
                    count = s.total
                )
            };
            line.child(icon_el("cloud", 13., c.accent))
                .child(text(found))
                .child(show_all)
                .into_any_element()
        })
    }

    // Read receipts.

    /// Above a message whose sender asked for a read receipt: send it, or
    /// don't (either way, no mail app asks again).
    pub(super) fn receipt_banner(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        if m.receipt_to().is_empty()
            || m.mdn_sent
            || matches!(m.folder, Folder::Sent | Folder::Drafts | Folder::Junk)
        {
            return None;
        }
        let a = self.account_of(m)?;
        // Not for mail it sent itself.
        if m.from.eq_ignore_ascii_case(&a.email) {
            return None;
        }
        let c = self.colors();
        let decline = self
            .button(
                "receipt-decline",
                t!("later-dont-send"),
                "",
                Action::Receipt(m.id.clone(), false),
                false,
                cx,
            )
            .border_1()
            .border_color(rgb(c.border));
        let send = self.button(
            "receipt-send",
            t!("later-send-receipt"),
            "",
            Action::Receipt(m.id.clone(), true),
            true,
            cx,
        );
        Some(
            self.banner(
                "receipt-banner",
                "mail-open",
                BannerStyle::Outlined,
                // Who is told: the receipt goes where the message asked,
                // which may not be its sender (a tracking service).
                if m.receipt_to().eq_ignore_ascii_case(&m.from) {
                    t!("later-asks-to-be-told-when-youve", sender = m.sender)
                } else {
                    t!(
                        "later-asks-that-be-told-when-youve",
                        sender = m.sender,
                        receipt_to = m.receipt_to()
                    )
                },
                [decline.into_any_element(), send.into_any_element()],
            )
            .into_any_element(),
        )
    }
    pub(super) fn answer_receipt(&mut self, id: String, send: bool, cx: &mut Context<Self>) {
        let Some(m) = self.messages.find(&id).cloned() else {
            return;
        };
        let Some(a) = self.account_of(&m) else {
            return;
        };
        self.messages.update(&id, |x| x.mdn_sent = true);
        let account_id = a.id.clone();
        self.task(
            cx,
            move |b| {
                if send {
                    b.send_receipt(&a, &m)
                } else {
                    b.decline_receipt(&a, &m)
                }
            },
            move |this, result, cx| match result {
                Ok(()) if send => this.notice(t!("later-read-receipt-sent"), false, cx),
                Ok(()) => {}
                Err(e) => {
                    let _ = &account_id;
                    this.messages.update(&id, |x| x.mdn_sent = false);
                    this.notice(
                        t!("later-the-read-receipt-wasnt-sent", e = format!("{:#}", e)),
                        true,
                        cx,
                    );
                }
            },
        );
        cx.notify();
    }

    // Forwarding.

    /// Attaches files to a composer once they are ready: a forward's
    /// attachments (`whole`: false) or the message itself (true).
    pub(super) fn attach_forwarded(
        &mut self,
        composer: Entity<Composer>,
        m: Mail,
        whole: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.account_of(&m) else {
            return;
        };
        let draft = composer.read(cx).draft.id.clone();
        let weak = composer.downgrade();
        self.task(
            cx,
            move |b| {
                if whole {
                    Ok(vec![b.forward_as_attachment(&a, &m, &draft)?])
                } else {
                    b.forward_files(&a, &m, &draft)
                }
            },
            move |this, result, cx| match result {
                Ok(paths) if !paths.is_empty() => {
                    let _ = weak.update(cx, |c, cx| c.add_files(paths, cx));
                }
                Ok(_) => {}
                Err(e) => this.notice(
                    t!(
                        "later-the-originals-attachments-couldnt-be-added",
                        e = format!("{:#}", e)
                    ),
                    true,
                    cx,
                ),
            },
        );
    }
}
