use super::*;

impl MailApp {
    /// Applies a change to messages immediately and reverts it if the server
    /// rejects it.
    pub(super) fn apply(&mut self, ids: Vec<String>, change: Change, cx: &mut Context<Self>) {
        if self.wait_for_rows(&ids, cx, {
            let (ids, change) = (ids.clone(), change.clone());
            move |this, cx| this.apply(ids, change, cx)
        }) {
            return;
        }
        let ids: HashSet<String> = ids.into_iter().collect();
        let before: Vec<Mail> = self
            .messages
            .picked_rows(|m| ids.contains(&*m.id))
            .map(|m| m.to_mail())
            .collect();
        if before.is_empty() {
            return;
        }
        self.ask_tuta_report(&before, &change, cx);
        self.messages
            .update_where(|m| ids.contains(&*m.id), |m| change.apply(m));
        for m in self.demo.iter_mut().filter(|m| ids.contains(&m.id)) {
            change.apply(m);
        }
        // A pin kept here belongs to the folder the message leaves (and
        // comes back with Undo).
        let pinned_here: HashSet<String> = if change.moves() {
            ids.iter()
                .filter(|id| self.org.overlay.pins.has(id))
                .cloned()
                .collect()
        } else {
            HashSet::new()
        };
        if !pinned_here.is_empty() {
            let pins = Arc::make_mut(&mut self.org.overlay.pins);
            for id in &pinned_here {
                pins.forget(id);
            }
        }
        // A subscription lists its mail in every folder but Spam and Trash;
        // the Reading stream only the Inbox's.
        let leaves = match change {
            Change::Move(folder) if self.subs_open && !self.subs_stream => {
                matches!(folder, Folder::Junk | Folder::Trash)
            }
            Change::MoveTo(_) if self.subs_open && !self.subs_stream => false,
            // All Mail lists every mailbox: moved mail stays where it is.
            Change::Move(_) | Change::MoveTo(_) if self.folder == Folder::All => false,
            Change::Move(_) | Change::MoveTo(_) => true,
            _ => self.folder == Folder::Starred && change == Change::Star(false),
        };
        if leaves {
            self.messages.retain(|m| !ids.contains(&*m.id));
            if self.selected.as_ref().is_some_and(|s| ids.contains(s)) {
                self.selected = None;
            }
        }
        self.filter(cx);
        if self.selection.is_empty() {
            self.selecting = false;
            self.select_mode = false;
        }
        cx.notify();
        // A view can list several mailboxes; each one's server gets its own.
        let mut groups: Vec<(Account, Vec<Mail>)> = vec![];
        for m in before {
            let Some(a) = self.account_of(&m) else {
                continue;
            };
            match groups.iter_mut().find(|(g, _)| g.id == a.id) {
                Some((_, ms)) => ms.push(m),
                None => groups.push((a, vec![m])),
            }
        }
        // A move says so at once, with Undo, rather than once the server
        // has done it: on a phone, a swipe's toast came seconds later (or
        // not at all, another notice having taken its place). Undo pressed
        // before the server is done waits for it (`undo`).
        let destination = groups
            .first()
            .and_then(|(a, _)| self.destination_label(&a.id, &change));
        if let Some(to) = destination {
            let count: usize = groups.iter().map(|(_, ms)| ms.len()).sum();
            let moved = groups
                .iter()
                .map(|(a, ms)| {
                    let moved = ms
                        .iter()
                        .map(|before| Moved {
                            before: before.clone(),
                            change: change.clone(),
                            pinned_here: pinned_here.contains(&before.id),
                        })
                        .collect();
                    (a.id.clone(), moved)
                })
                .collect();
            self.notice_undo(
                t!("ui-moved-messages-to", count = count, to = to),
                Undo::Moves(moved),
                cx,
            );
        }
        for (a, before) in groups {
            let generation = self.load_generation;
            let sent = before.clone();
            let account_id = a.id.clone();
            let change = change.clone();
            let sending = change.clone();
            let moving = change.moves();
            if moving {
                *self.moves_in_flight.entry(account_id.clone()).or_default() += 1;
            }
            let moved_ids: HashSet<String> = before.iter().map(|m| m.id.clone()).collect();
            self.task(
                cx,
                move |b| {
                    let teaches = sent
                        .iter()
                        .any(|m| crate::manage::junk::lesson_of(m.folder, &sending).is_some());
                    let lesson = teaches.then(|| sending.clone());
                    b.change_many(&a, &sent, sending)?;
                    // Moved into or out of Spam by hand: the junk filter
                    // learns which it is.
                    if let Some(change) = lesson {
                        crate::manage::junk::learn_from_change(&b.store, &sent, &change);
                    }
                    Ok(())
                },
                move |this, result, cx| {
                    if moving {
                        let failed = if result.is_ok() {
                            None
                        } else {
                            Some(&moved_ids)
                        };
                        this.move_landed(&account_id, failed, cx);
                    }
                    this.refresh_counts(cx);
                    this.account_result(&account_id, IssueSource::Change, &result, cx);
                    match result {
                        Ok(()) => {
                            // Moved mail has new identities in its new mailbox.
                            if change.moves() && this.folder == Folder::All {
                                this.reload_cached(cx);
                            }
                        }
                        Err(_) => {
                            if generation == this.load_generation {
                                for old in before {
                                    this.messages.put(old.into());
                                }
                                this.messages.sort_newest();
                                this.filter(cx);
                            }
                            this.reload_cached(cx);
                        }
                    }
                },
            );
        }
    }
    /// The notice's Undo: puts back what it says was just done.
    pub(super) fn undo(&mut self, cx: &mut Context<Self>) {
        let Some(undo) = self.undo.take() else {
            return;
        };
        self.status.clear();
        match undo {
            Undo::Snooze(account, message_ids) => {
                if let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() {
                    self.wake_account(a, message_ids, cx);
                }
            }
            Undo::TaskAdded(uid) => self.remove_added_task(uid, cx),
            Undo::TasksAdded(uids) => self.remove_added_tasks(uids, cx),
            Undo::TaskDone(uid) => self.reopen_task_now(uid, cx),
            Undo::TaskMoved(uid, column) => self.move_task_to(uid, column, false, cx),
            Undo::TaskPriority(uid, priority) => self.restore_task_priority(uid, priority, cx),
            Undo::NoteAdded(notebook, uid) => self.remove_added_note(notebook, uid, cx),
            Undo::Redirect(token) => self.cancel_redirect(token, cx),
            Undo::PatchSeries(token) => self.cancel_patch_series(token, cx),
            Undo::FocusAdded(uids) => self.remove_focus_blocks(uids, cx),
            Undo::Draft(id) => {
                if self.discarding.remove(&id) && self.folder == Folder::Drafts {
                    self.load_drafts(cx);
                }
            }
            Undo::Moves(groups) => {
                // Back in the list at once; the server catches up.
                let mailbox = self.mailbox();
                for m in groups.iter().flat_map(|(_, moved)| moved) {
                    if (self.folder == Folder::All || m.before.mailbox() == mailbox)
                        && !self.messages.contains(&m.before.id)
                    {
                        self.messages.push(m.before.clone().into());
                    }
                }
                self.messages.sort_newest();
                self.filter(cx);
                for (account, moved) in groups {
                    // The move itself is still on its way to the server:
                    // undone once it's there (`move_landed`).
                    if self.moves_in_flight.get(&account).is_some_and(|n| *n > 0) {
                        self.undo_after_moves.push((account, moved));
                    } else {
                        self.undo_moves(&account, moved, cx);
                    }
                }
            }
        }
        cx.notify();
    }
    /// Discards draft `id` (here, and at its server at the next draft sync).
    pub(super) fn discard_draft_now(&mut self, id: &str, cx: &mut Context<Self>) {
        let account = self
            .backend
            .store
            .draft(id)
            .ok()
            .flatten()
            .map(|d| d.account);
        // After its saves, in order (`composer::queue_draft_write`).
        let backend = self.backend.clone();
        let gone = id.to_owned();
        drop(composer::queue_draft_write(move || {
            backend.discard_draft(&gone)
        }));
        if self.folder == Folder::Drafts {
            self.load_drafts(cx);
        }
        if let Some(account) = account {
            self.sync_drafts_soon(&account, cx);
        }
    }
    /// Drafts deleted whose Undo is still offered are discarded now: Picacho
    /// is quitting.
    pub(super) fn discard_pending_drafts(&mut self) {
        for id in std::mem::take(&mut self.discarding) {
            let backend = self.backend.clone();
            drop(composer::queue_draft_write(move || {
                backend.discard_draft(&id)
            }));
        }
    }
    /// Moves `moved` (of `account`) back where they were, at the server.
    pub(super) fn undo_moves(&mut self, account: &str, moved: Vec<Moved>, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        let count = moved.len();
        let account_id = a.id.clone();
        self.task(
            cx,
            move |b| {
                let undone = b.undo_move(&a, &moved)?;
                // What the moves taught the junk filter is forgotten.
                let taught: Vec<Mail> = moved
                    .iter()
                    .filter(|m| {
                        crate::manage::junk::lesson_of(m.before.folder, &m.change).is_some()
                    })
                    .map(|m| m.before.clone())
                    .collect();
                if let Err(e) = crate::manage::junk::forget(&b.store, &taught) {
                    eprintln!("Picacho: the junk filter couldn't forget mail moved back: {e:#}");
                }
                Ok(undone)
            },
            move |this, result, cx| {
                this.account_result(&account_id, IssueSource::Change, &result, cx);
                match result {
                    Ok(_) => this.notice(t!("ui-moved-messages-back", count = count), false, cx),
                    Err(e) => this.notice(t!("ui-couldnt-undo", e = format!("{:#}", e)), true, cx),
                }
                this.reload_cached(cx);
                this.refresh_counts(cx);
            },
        );
    }
    /// One of `account`'s moves reached the server, or failed (`failed`:
    /// the messages it was to move). Once none is on its way, Undo pressed
    /// meanwhile moves the mail back; mail that never moved has nothing to
    /// undo, and the notice offering it no longer does.
    pub(super) fn move_landed(
        &mut self,
        account: &str,
        failed: Option<&HashSet<String>>,
        cx: &mut Context<Self>,
    ) {
        let left = match self.moves_in_flight.get_mut(account) {
            Some(n) => {
                *n = n.saturating_sub(1);
                *n
            }
            None => 0,
        };
        if left == 0 {
            self.moves_in_flight.remove(account);
        }
        if let Some(failed) = failed {
            let unmoved = |groups: &mut Vec<(String, Vec<Moved>)>| {
                for (a, moved) in groups.iter_mut() {
                    if a == account {
                        moved.retain(|m| !failed.contains(&m.before.id));
                    }
                }
                groups.retain(|(_, moved)| !moved.is_empty());
            };
            unmoved(&mut self.undo_after_moves);
            if let Some(Undo::Moves(groups)) = &mut self.undo {
                unmoved(groups);
                if groups.is_empty() {
                    self.undo = None;
                    self.status.clear();
                }
            }
        }
        if left > 0 {
            return;
        }
        let (waiting, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.undo_after_moves)
            .into_iter()
            .partition(|(a, _)| a == account);
        self.undo_after_moves = rest;
        for (account, moved) in waiting {
            self.undo_moves(&account, moved, cx);
        }
    }
    /// Where a move puts an account's mail, as the sidebar names it.
    pub(in crate::display) fn destination_label(
        &self,
        account: &str,
        change: &Change,
    ) -> Option<String> {
        match change {
            Change::Move(folder) => Some(folder.label().into()),
            Change::MoveTo(name) => Some(self.folder_label(account, name)),
            _ => None,
        }
    }
    /// The account whose server folders `target` can move into: the one
    /// all of its mail is in, when that account keeps folders on its
    /// server and has some of its own. Also the server folder all of it is
    /// in already, if any, which isn't offered.
    pub(super) fn move_account(&self, target: &MoveTarget) -> Option<(String, Option<String>)> {
        // By their entries: menus are drawn every frame they're up.
        let entries = self.messages.entries().iter();
        let (account, mails): (String, Vec<&ListEntry>) = match target {
            MoveTarget::Subscription(sub) => (sub.account.clone(), vec![]),
            MoveTarget::Mail(ids) => {
                let ids: HashSet<&str> = ids.iter().map(String::as_str).collect();
                let mails: Vec<&ListEntry> = entries.filter(|m| ids.contains(&*m.id)).collect();
                (mails.first()?.account().to_owned(), mails)
            }
            MoveTarget::Selection => {
                let mails: Vec<&ListEntry> = entries
                    .filter(|m| self.selection.contains(&*m.id))
                    .collect();
                (mails.first()?.account().to_owned(), mails)
            }
        };
        if mails.iter().any(|m| m.account() != account)
            || !self.manages_folders(&account)
            || self.folders.get(&account).is_none_or(|fs| fs.is_empty())
        {
            return None;
        }
        let first = mails.first();
        let within = first
            .filter(|f| {
                f.folder == Folder::Other
                    && mails.iter().all(|m| {
                        m.folder == Folder::Other && m.remote_folder() == f.remote_folder()
                    })
            })
            .map(|f| f.remote_folder().to_owned());
        Some((account, within))
    }
    /// The "Move to Folder…" entry for a menu, when there are folders to offer.
    pub(super) fn move_folder_entry(
        &self,
        label: impl Into<SharedString>,
        target: MoveTarget,
    ) -> Option<Entry> {
        let (account, within) = self.move_account(&target)?;
        let others = self
            .folders
            .get(&account)?
            .iter()
            .any(|f| Some(&f.name) != within.as_ref());
        others.then(|| entry(label, "folder", Action::MoveMenu(target)))
    }
    /// The "Copy to Folder…" entry for a menu, when there are folders to
    /// copy messages into (a subscription's mail is only moved).
    pub(super) fn copy_folder_entry(
        &self,
        label: impl Into<SharedString>,
        target: MoveTarget,
    ) -> Option<Entry> {
        if matches!(target, MoveTarget::Subscription(_)) {
            return None;
        }
        self.move_folder_entry("", target.clone())?;
        Some(entry(label, "copy", Action::CopyMenu(target)))
    }
    /// The messages a menu's target names (none for a subscription).
    pub(super) fn target_ids(&self, target: &MoveTarget) -> Vec<String> {
        match target {
            MoveTarget::Mail(ids) => ids.clone(),
            MoveTarget::Selection => self.selection.iter().cloned().collect(),
            MoveTarget::Subscription(_) => vec![],
        }
    }
    /// The IMAP account whose labels `target`'s messages can have: the one
    /// they are all from.
    pub(super) fn label_account(&self, target: &MoveTarget) -> Option<&Account> {
        // A set: looked up for every listed message, as menus draw.
        let ids: HashSet<String> = self.target_ids(target).into_iter().collect();
        let mut mails = self
            .messages
            .entries()
            .iter()
            .filter(|m| ids.contains(&*m.id));
        let first = mails.next()?;
        if mails.any(|m| m.account() != first.account()) {
            return None;
        }
        self.accounts
            .iter()
            .find(|a| a.id == first.account() && a.provider != Provider::Pop3)
    }
    /// The "Labels…" entry for a message menu.
    pub(super) fn label_entry(
        &self,
        label: impl Into<SharedString>,
        target: MoveTarget,
    ) -> Option<Entry> {
        self.label_account(&target)?;
        Some(entry(label, "tag", Action::LabelMenu(target)))
    }
    /// The label picker: labels in use on the account (and Gmail's own
    /// labels, its folders), checked where every message has one; choosing
    /// one adds or removes it.
    pub(super) fn label_entries(&self, target: &MoveTarget) -> Vec<Entry> {
        let Some(a) = self.label_account(target) else {
            return vec![];
        };
        let ids = self.target_ids(target);
        let chosen: HashSet<&str> = ids.iter().map(String::as_str).collect();
        // By their entries: the menu draws every frame it's up.
        let mails: Vec<&ListEntry> = self
            .messages
            .entries()
            .iter()
            .filter(|m| chosen.contains(&*m.id))
            .collect();
        let gmail = a.provider == Provider::Gmail;
        // As found in the background (`Action::LabelMenu`).
        let mut known = self.backend.store.cached_labels(&a.id).unwrap_or_default();
        if gmail {
            known.extend(
                self.folders
                    .get(&a.id)
                    .into_iter()
                    .flatten()
                    .filter(|f| !f.name.starts_with("[Gmail]"))
                    .map(|f| f.name.clone()),
            );
        }
        known.extend(
            mails
                .iter()
                .flat_map(|m| m.labels().iter())
                .filter(|l| !crate::manage::backend::team::is_team_label(l))
                .map(|l| l.to_string()),
        );
        known.sort_by_key(|l| l.to_lowercase());
        known.dedup();
        let mut entries: Vec<Entry> = known
            .into_iter()
            .map(|label| {
                let all = mails
                    .iter()
                    .all(|m| m.labels().iter().any(|l| *l == *label));
                let shown = if gmail {
                    crate::sync::transport::decode_name(&label)
                } else {
                    label.clone()
                };
                let change = Change::Label(label, !all);
                let action = match target {
                    MoveTarget::Selection => Action::ApplySelection(change),
                    _ => Action::Apply(ids.clone(), change),
                };
                // Each with a dot of its color, where it has one.
                let color = self.labels.color_of(&shown);
                swatched(
                    checked(label_colors::label_name(&shown).into_owned(), all, action),
                    color,
                )
            })
            .collect();
        if !entries.is_empty() {
            entries.push(Entry::Separator);
        }
        entries.push(entry(
            t!("ui-new-label"),
            "plus",
            Action::NewLabel(target.clone()),
        ));
        entries.push(entry(
            t!("label-colors-label-colors"),
            "palette",
            Action::Labels(label_colors::LabelAction::OpenSettings),
        ));
        entries
    }
    /// Applies a change to a menu's target.
    pub(super) fn apply_target(
        &mut self,
        target: MoveTarget,
        ids: Vec<String>,
        change: Change,
        cx: &mut Context<Self>,
    ) {
        match target {
            MoveTarget::Subscription(sub) => self.change_subscription(*sub, change, cx),
            _ => self.apply(ids, change, cx),
        }
    }
    /// Deletes mail for good, as confirmed: it leaves the list at once and
    /// comes back if the server refuses.
    pub(super) fn erase(&mut self, erase: Erase, cx: &mut Context<Self>) {
        self.modal = None;
        match erase {
            Erase::Mail(ids)
                if self.wait_for_rows(&ids, cx, {
                    let ids = ids.clone();
                    move |this, cx| this.erase(Erase::Mail(ids), cx)
                }) => {}
            Erase::Mail(ids) => {
                // Looked up for every listed message: a set, not the list
                // (thousands chosen in a long mailbox took seconds).
                let ids: HashSet<String> = ids.into_iter().collect();
                let gone: Vec<Mail> = self
                    .messages
                    .picked_rows(|m| ids.contains(&*m.id))
                    .map(|m| m.to_mail())
                    .collect();
                self.messages.retain(|m| !ids.contains(&*m.id));
                self.selection.retain(|id| !ids.contains(id));
                if self.selected.as_ref().is_some_and(|s| ids.contains(s)) {
                    self.selected = None;
                }
                self.filter(cx);
                let mut groups: Vec<(Account, Vec<Mail>)> = vec![];
                for m in gone {
                    let Some(a) = self.account_of(&m) else {
                        continue;
                    };
                    match groups.iter_mut().find(|(g, _)| g.id == a.id) {
                        Some((_, ms)) => ms.push(m),
                        None => groups.push((a, vec![m])),
                    }
                }
                for (a, mails) in groups {
                    let count = mails.len();
                    let id = a.id.clone();
                    self.task(
                        cx,
                        move |b| b.delete_forever(&a, &mails),
                        move |this, result, cx| {
                            this.account_result(&id, IssueSource::Change, &result, cx);
                            this.refresh_counts(cx);
                            match result {
                                Ok(()) => this.notice(
                                    t!("ui-deleted-messages-permanently", count = count),
                                    false,
                                    cx,
                                ),
                                Err(e) => {
                                    this.notice(
                                        t!("ui-couldnt-delete-2", e = format!("{:#}", e)),
                                        true,
                                        cx,
                                    );
                                    this.reload_cached(cx);
                                }
                            }
                        },
                    );
                }
            }
            Erase::Mailbox(id, folder) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                if self.shows(&id) && self.folder == folder {
                    self.messages.retain(|m| m.account() != id);
                    self.selected = None;
                    self.selection.clear();
                    self.filter(cx);
                }
                self.task(
                    cx,
                    move |b| b.empty_mailbox(&a, folder),
                    move |this, result, cx| {
                        this.account_result(&id, IssueSource::Change, &result, cx);
                        this.refresh_counts(cx);
                        match result {
                            Ok(n) => this.notice(
                                t!(
                                    "ui-emptied-message",
                                    label = folder.label(),
                                    count = n,
                                    shown = fmt_count(n)
                                ),
                                false,
                                cx,
                            ),
                            Err(e) => {
                                this.notice(
                                    t!(
                                        "ui-couldnt-empty",
                                        label = folder.label(),
                                        e = format!("{:#}", e)
                                    ),
                                    true,
                                    cx,
                                );
                                this.reload_cached(cx);
                            }
                        }
                    },
                );
            }
        }
        cx.notify();
    }
    /// The dialog asking before mail is deleted for good.
    pub(super) fn erase_modal(&self, erase: &Erase) -> AnyElement {
        let c = self.colors();
        let (question, pop) = match erase {
            Erase::Mail(ids) => {
                // Drawn every frame the dialog is up: a set, not the list.
                let chosen: HashSet<&str> = ids.iter().map(String::as_str).collect();
                let pop = self
                    .messages
                    .entries()
                    .iter()
                    .filter(|m| chosen.contains(&*m.id))
                    .any(|m| {
                        self.accounts
                            .iter()
                            .any(|a| a.id == m.account() && a.provider == Provider::Pop3)
                    });
                (
                    t!(
                        "ui-delete-messages-permanently",
                        count = ids.len(),
                        shown = fmt_count(ids.len())
                    ),
                    pop,
                )
            }
            Erase::Mailbox(id, folder) => {
                let a = self.accounts.iter().find(|a| &a.id == id);
                (
                    t!(
                        "ui-empty-in",
                        label = folder.label(),
                        account = a.map(|a| a.email.as_str()).unwrap_or_default()
                    ),
                    a.is_some_and(|a| a.provider == Provider::Pop3),
                )
            }
        };
        div()
            .id("erase")
            .debug_selector(|| "erase".into())
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(question),
            )
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(if pop {
                        t!("ui-theyre-deleted-from-this-computer-the")
                    } else {
                        t!("ui-theyre-deleted-from-the-server-and")
                    }),
            )
            .into_any_element()
    }
    /// The dialog naming a new label.
    pub(super) fn new_label_modal(&self, target: &MoveTarget) -> AnyElement {
        let c = self.colors();
        let n = self.target_ids(target).len();
        div()
            .id("new-label")
            .debug_selector(|| "new-label".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!(
                        "ui-a-label-for-these-messages-kept",
                        count = n,
                        shown = fmt_count(n)
                    )),
            )
            .child(
                div()
                    .id("new-label-name")
                    .debug_selector(|| "new-label-name".into())
                    .child(
                        field(Input::new(&self.label_input), c, false)
                            .h(px(if self.mobile.on { mobile::TOUCH } else { 39. }))
                            .text_size(c.ts(13.)),
                    ),
            )
            .into_any_element()
    }
    /// The folder picker: the account's own server folders, nested as in
    /// the sidebar, each moving `target` there.
    pub(super) fn move_folder_entries(&self, target: &MoveTarget) -> Vec<Entry> {
        self.folder_picker(target, |f| {
            let change = Change::MoveTo(f.name.clone());
            match target {
                MoveTarget::Mail(ids) => Action::Apply(ids.clone(), change),
                MoveTarget::Selection => Action::ApplySelection(change),
                MoveTarget::Subscription(sub) => Action::ChangeSubscription(sub.clone(), change),
            }
        })
    }
    /// The folder picker for copies: as for moves, each folder copying
    /// `target`'s messages there. A subscription's mail isn't copied.
    pub(super) fn copy_folder_entries(&self, target: &MoveTarget) -> Vec<Entry> {
        if matches!(target, MoveTarget::Subscription(_)) {
            return vec![];
        }
        self.folder_picker(target, |f| {
            Action::CopyToFolder(target.clone(), f.name.clone())
        })
    }
    /// The account's own server folders `target` can go into, nested and
    /// ordered as in the sidebar, but not the one it's all in already.
    pub(super) fn folder_picker(
        &self,
        target: &MoveTarget,
        action: impl Fn(&RemoteFolder) -> Action,
    ) -> Vec<Entry> {
        let Some((account, within)) = self.move_account(target) else {
            return vec![];
        };
        // In the sidebar's order, and like it, without the folders not
        // subscribed to where it leaves them out.
        let hide = self.hides_unsubscribed(&account);
        self.ordered_folders(&account)
            .iter()
            .filter(|f| Some(&f.name) != within.as_ref())
            .filter(|f| !(hide && f.subscribed == Some(false)))
            .map(|f| {
                // Em spaces indent subfolders beneath their parents.
                let label = format!("{}{}", "\u{2003}".repeat(f.depth), f.label);
                entry(label, "folder", action(f))
            })
            .collect()
    }
    /// Puts a copy of messages in one of their account's server folders;
    /// they stay where they are, so the list is unchanged (but for Gmail,
    /// whose folders are labels: the label shows once the cache is read
    /// again). The messages must all be from one account that keeps the
    /// folder on its server, and aren't copied into the folder they're in.
    pub(super) fn copy_to_folder(
        &mut self,
        ids: Vec<String>,
        name: String,
        cx: &mut Context<Self>,
    ) {
        if self.wait_for_rows(&ids, cx, {
            let (ids, name) = (ids.clone(), name.clone());
            move |this, cx| this.copy_to_folder(ids, name, cx)
        }) {
            return;
        }
        let chosen: HashSet<String> = ids.into_iter().collect();
        let mails: Vec<Mail> = self
            .messages
            .picked_rows(|m| chosen.contains(&*m.id))
            .map(|m| m.to_mail())
            .collect();
        let Some(account) = mails.first().map(|m| m.account.clone()) else {
            return;
        };
        if mails.iter().any(|m| m.account != account) || !self.manages_folders(&account) {
            return;
        }
        // Only a folder the account is known to have: the name comes from
        // a menu or the palette, but the list may have changed since.
        if !self
            .folders
            .get(&*account)
            .is_some_and(|fs| fs.iter().any(|f| f.name == name))
        {
            return;
        }
        let mails: Vec<Mail> = mails
            .into_iter()
            .filter(|m| !(m.folder == Folder::Other && m.remote_folder == name))
            .collect();
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        if mails.is_empty() {
            return;
        }
        let count = mails.len();
        let to = self.folder_label(&account, &name);
        self.notice(
            t!("ui-copying-messages-to", count = count, to = to.clone()),
            false,
            cx,
        );
        self.task(
            cx,
            move |b| b.copy_to_folder(&a, &mails, &name),
            move |this, result, cx| match result {
                Ok(()) => {
                    this.notice(
                        t!("ui-copied-messages-to", count = count, to = to),
                        false,
                        cx,
                    );
                    this.reload_cached(cx);
                    this.refresh_counts(cx);
                }
                Err(e) => this.notice(
                    t!("ui-couldnt-copy-messages", e = format!("{e:#}")),
                    true,
                    cx,
                ),
            },
        );
    }
    pub(super) fn mark_all_read(&mut self, id: String, mailbox: Mailbox, cx: &mut Context<Self>) {
        if fwd::is_view(&id) {
            self.mark_view_read(id, mailbox, cx);
            return;
        }
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        // While delivery holds inbox mail (`manage::delivery`), what waits
        // hasn't been seen and stays unread: the delivered unread mail of
        // the inbox (or All Mail, or Starred, which list it too) is marked
        // by id, rather than the whole mailbox at the server.
        let holding = (matches!(
            mailbox,
            Mailbox::Standard(Folder::Inbox | Folder::All | Folder::Starred)
        ) && self.control.delivery.active())
        .then(|| self.control.clone());
        if self.account.as_ref() == Some(&id) && self.mailbox() == mailbox {
            let now = chrono::Local::now();
            let hold = holding
                .as_ref()
                .and_then(|c| c.holding(&now).map(|h| (c, h)));
            let searched = self.searched();
            self.messages.mark_read_where(
                |m, _| {
                    !hold.is_some_and(|(c, h)| {
                        crate::manage::inbox_control::InboxControl::holds_parts(
                            &h,
                            m.folder,
                            m.pending(),
                            m.date,
                            || c.is_vip(&m.from),
                        )
                    })
                },
                searched,
            );
            self.filter(cx);
        }
        self.unread.remove(&(id.clone(), mailbox.key()));
        self.task(
            cx,
            move |b| match holding {
                Some(control) => {
                    let now = chrono::Local::now();
                    let hold = control.holding(&now);
                    let delivered: Vec<Mail> = b
                        .store
                        .unread_summaries(&a.id, mailbox.clone())?
                        .into_iter()
                        .filter(|m| !hold.is_some_and(|h| control.holds_with(&h, m)))
                        .collect();
                    if delivered.is_empty() {
                        return Ok(());
                    }
                    b.change_many(&a, &delivered, Change::Read(true))
                }
                None => b.mark_all_read(&a, &mailbox),
            },
            move |this, result, cx| {
                this.refresh_counts(cx);
                this.account_result(&id, IssueSource::Change, &result, cx);
                if result.is_err() {
                    this.reload_cached(cx);
                }
            },
        );
    }
    /// Saves a mailbox to an mbox file the person chooses.
    pub(super) fn export_mailbox(&mut self, id: String, mailbox: Mailbox, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let title = match &mailbox {
            Mailbox::Standard(folder) => folder.label().to_owned(),
            Mailbox::Remote(name) => name.rsplit(['/', '.']).next().unwrap_or(name).to_owned(),
        };
        let stem: String = format!("{} {title}", a.email)
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || " -_.@".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .take(80)
            .collect();
        let name = format!("{}.mbox", stem.trim());
        let start = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(std::path::PathBuf::from)
            .filter(|home| home.is_dir())
            .unwrap_or_else(|| self.save_start());
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            this.notice(t!("ui-exporting"), false, cx);
            let stop = Arc::new(AtomicBool::new(false));
            this.task(
                cx,
                move |b| {
                    let moved = b.export_mailbox(&a, &mailbox, target.path(), &stop)?;
                    target.commit()?;
                    Ok(moved)
                },
                |this, result, cx| match result {
                    Ok(moved) => this.notice(
                        moved.notice(crate::manage::backend::archive::Done::Exported),
                        false,
                        cx,
                    ),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            );
        });
    }
    /// Adds mbox and .eml files the person chooses to a mailbox.
    pub(super) fn import_mail(&mut self, id: String, mailbox: Mailbox, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(t!("ui-import").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.notice(t!("ui-importing"), false, cx);
                let stop = Arc::new(AtomicBool::new(false));
                let shown = mailbox.clone();
                this.task(
                    cx,
                    move |b| b.import_messages(&a, &mailbox, &paths, &stop),
                    move |this, result, cx| match result {
                        Ok(moved) => {
                            this.notice(
                                moved.notice(crate::manage::backend::archive::Done::Imported),
                                false,
                                cx,
                            );
                            if this.account.as_ref() == Some(&id) && this.mailbox() == shown {
                                this.refresh(cx);
                            }
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            });
        })
        .detach();
    }
}
