//! The message list's catalog: every message in a mailbox, listed in the
//! background in batches, with no "Load more" step.
//!
//! Once the mailbox's layout is known (one search), the list has a row for
//! every message from the start: listed ones, and placeholders for the rest.
//! Placeholders on screen are listed first; the background catalog fills in
//! the remainder, newest first, at a pace the server tolerates.
use super::*;
use crate::manage::backend::Catalog;

/// Headers listed per background catalog request. Small enough that rows
/// scrolled into view are not kept waiting behind a batch for long.
const BATCH: usize = 200;

/// What a new list keeps of the one it replaces; see `list_place`.
pub(super) struct ListPlace {
    open: Option<Mail>,
    anchor: Option<(String, Pixels)>,
}

/// How much of a mailbox has been listed on this computer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Progress {
    pub(super) cataloged: usize,
    pub(super) total: usize,
}
impl Progress {
    pub(super) fn complete(&self) -> bool {
        self.cataloged >= self.total
    }
}

impl MailApp {
    /// Lists the rest of a mailbox, a batch at a time, until it is complete.
    /// One catalog runs per mailbox; account work stays serialized.
    pub(super) fn catalog_mailbox(&mut self, a: Account, mailbox: Mailbox, cx: &mut Context<Self>) {
        let key = (a.id.clone(), mailbox.key());
        if self.account_blocked(&a.id)
            || self.backend.throttled_until(&a.id).is_some()
            || !self.cataloging.insert(key.clone())
        {
            return;
        }
        let backend = self.backend.clone();
        let (account, target) = (a.clone(), mailbox.clone());
        let job = cx
            .background_executor()
            .spawn(async move { backend.catalog(&account, target, BATCH) });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                this.cataloging.remove(&key);
                if !this.accounts.iter().any(|x| x.id == a.id) {
                    return;
                }
                this.account_result(&a.id, IssueSource::Sync(key.1.clone()), &result, cx);
                if result.is_err() {
                    // Said as the account's problem; its progress no more.
                    announce::forget(cx, &announce::Work::Catalog(key.0.clone(), key.1.clone()));
                }
                if let Ok(catalog) = result {
                    let progress = Progress {
                        cataloged: catalog.cataloged,
                        total: catalog.total,
                    };
                    this.catalogs.insert(key.clone(), progress);
                    let shown = this.shows_only(&a.id) && this.mailbox().key() == key.1;
                    this.announce_catalog(&key, progress, shown, cx);
                    if shown {
                        this.show_catalog(catalog, cx);
                    }
                    if !progress.complete() {
                        this.catalog_mailbox(a, mailbox, cx);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }
    /// Puts newly listed messages in their rows. A new layout (the first,
    /// or one changed by new or removed mail) reloads the whole list.
    fn show_catalog(&mut self, catalog: Catalog, cx: &mut Context<Self>) {
        let same = match (&self.layout, &catalog.layout) {
            (Some(open), Some(next)) => {
                open.validity == next.validity && Arc::ptr_eq(&open.uids, &next.uids)
            }
            (_, None) => true,
            (None, Some(_)) => false,
        };
        if !same {
            self.unfillable.clear();
        }
        if !same || !self.place(catalog.added, cx) {
            self.reload_cached(cx);
        }
    }
    /// Replaces placeholders with listed messages. False if any has no row.
    pub(super) fn place(&mut self, listed: Vec<Mail>, cx: &App) -> bool {
        if listed.is_empty() {
            return true;
        }
        let places: Vec<Option<usize>> = listed
            .iter()
            .map(|m| self.messages.position(&m.id))
            .collect();
        let all = places.iter().all(Option::is_some);
        for (mail, place) in listed.into_iter().zip(places) {
            if let Some(i) = place {
                let mut mail = mail;
                // Lists do not carry bodies; keep the one an open message has.
                mail.body = crate::manage::model::OptText::NONE;
                mail.html = crate::manage::model::OptText::NONE;
                self.messages.set(i, mail.into());
            }
        }
        // Rows only change from placeholder to message; a filter or search
        // may now match them.
        self.apply_filter(cx);
        all
    }
    /// Asks for the placeholders around the visible rows to be listed now.
    /// Called while the list draws; only the latest request is kept.
    pub(super) fn want_rows(&mut self, range: std::ops::Range<usize>, cx: &mut Context<Self>) {
        self.want_plugin_badges(range.clone(), cx);
        let reach = range.len().max(1);
        let from = range.start.saturating_sub(reach);
        let to = (range.end + reach).min(self.visible.len());
        self.hold_around(from..to, cx);
        let wanted: Vec<u32> = self.visible[from..to]
            .iter()
            .filter_map(|i| self.messages.entry(*i))
            .filter(|m| m.pending() && !self.unfillable.contains(&m.uid))
            .map(|m| m.uid)
            .collect();
        if wanted.is_empty() {
            return;
        }
        self.wanted_rows = wanted;
        if !self.filling {
            self.fill_rows(cx);
        }
    }
    fn fill_rows(&mut self, cx: &mut Context<Self>) {
        let wanted = std::mem::take(&mut self.wanted_rows);
        let (Some(a), Some(layout)) = (self.current_account(), self.layout.clone()) else {
            return;
        };
        let still: HashSet<&u32> = wanted.iter().collect();
        let uids: Vec<u32> = self
            .messages
            .entries()
            .iter()
            .filter(|m| m.pending() && still.contains(&m.uid))
            .map(|m| m.uid)
            .collect();
        if uids.is_empty() || self.account_blocked(&a.id) {
            return;
        }
        self.filling = true;
        let mailbox = self.mailbox();
        let key = mailbox.key();
        let generation = self.load_generation;
        let backend = self.backend.clone();
        let account = a.clone();
        let asked = uids.clone();
        let job = cx
            .background_executor()
            .spawn(async move { backend.fill(&account, &mailbox, &layout, &uids) });
        cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| {
                this.filling = false;
                this.account_result(&a.id, IssueSource::Sync(key), &result, cx);
                if generation != this.load_generation {
                    this.wanted_rows.clear();
                    return;
                }
                match result {
                    Ok(listed) => {
                        // Rows the server did not list (deleted meanwhile)
                        // are not asked for again on every frame; the next
                        // catalog or sync settles them.
                        let got: HashSet<u32> = listed.iter().map(|m| m.uid).collect();
                        this.unfillable
                            .extend(asked.iter().filter(|u| !got.contains(u)));
                        if !this.place(listed, cx) {
                            this.reload_cached(cx);
                        }
                        if !this.wanted_rows.is_empty() {
                            this.fill_rows(cx);
                        }
                    }
                    // Do not retry on every frame; scrolling asks again.
                    Err(_) => this.wanted_rows.clear(),
                }
                cx.notify();
            });
        })
        .detach();
    }
    /// Holds the rows around what the list shows (`window`, places in
    /// `visible`), reading those not held from the store off the window's
    /// thread (they draw as placeholders until then), and lets go of rows
    /// far from it once many more than `row_capacity` are held.
    fn hold_around(&mut self, window: std::ops::Range<usize>, cx: &mut Context<Self>) {
        let entries = self.messages.entries();
        let wanted: Vec<Arc<str>> = self.visible[window.clone()]
            .iter()
            .filter(|&&i| self.messages.row(i).is_none() && !entries[i].pending())
            .map(|&i| entries[i].id.clone())
            .collect();
        if !wanted.is_empty() {
            self.wanted_held = wanted;
            self.read_held(cx);
        }
        let held = self.messages.held();
        if held > self.row_capacity + self.row_capacity / 4 && held > self.held_after_letting_go {
            self.let_go_around(window);
            self.held_after_letting_go = self.messages.held();
        }
    }
    /// Reads the rows `hold_around` asked for, one read at a time (only the
    /// latest request is kept).
    fn read_held(&mut self, cx: &mut Context<Self>) {
        if self.reading_held || self.wanted_held.is_empty() {
            return;
        }
        let Some(loader) = self.messages.loader() else {
            self.wanted_held.clear();
            return;
        };
        let wanted = std::mem::take(&mut self.wanted_held);
        self.reading_held = true;
        let job = cx.background_executor().spawn(async move {
            let ids: Vec<&str> = wanted.iter().map(|id| &**id).collect();
            loader.read(&ids)
        });
        cx.spawn(async move |this, cx| {
            let rows = job.await;
            let _ = this.update(cx, |this, cx| {
                this.reading_held = false;
                let revision = this.messages.revision();
                for row in rows {
                    if let Some(i) = this.messages.position(&row.id) {
                        this.messages.hold(i, row);
                    }
                }
                // The store had changed some of them: listed again.
                if this.messages.revision() != revision {
                    this.filter(cx);
                }
                this.read_held(cx);
                cx.notify();
            });
        })
        .detach();
    }
    /// Lets go of the rows not around `window` (places in `visible`, the
    /// list's shown part): those of other messages than the open one, its
    /// conversation and the selection, where they can be read again.
    fn let_go_around(&mut self, window: std::ops::Range<usize>) {
        let margin = self.row_capacity / 2;
        let from = window.start.saturating_sub(margin);
        let to = (window.end + margin).min(self.visible.len());
        let mut keep: HashSet<usize> = self.visible[from..to].iter().copied().collect();
        if let Some(open) = self.selected.as_deref()
            && let Some(m) = self
                .messages
                .position(open)
                .and_then(|i| self.messages.row(i))
        {
            keep.extend(self.listed_conversation(m));
        }
        keep.extend(
            self.selection
                .iter()
                .chain(&self.selected)
                .filter_map(|id| self.messages.position(id)),
        );
        for i in 0..self.messages.len() {
            if !keep.contains(&i) {
                self.messages.let_go(i);
            }
        }
    }
    /// The open mailbox's catalog while it is still being listed.
    pub(super) fn catalog_progress(&self) -> Option<Progress> {
        let key = (self.account.clone()?, self.mailbox().key());
        let progress = self.catalogs.get(&key).copied();
        (self.cataloging.contains(&key) && !progress.is_some_and(|p| p.complete()))
            .then(|| progress.unwrap_or_default())
    }
    /// Replaces the listed messages with `messages`, every row held (tests'
    /// lists): see `set_built`.
    #[cfg(test)]
    pub(super) fn set_messages(&mut self, messages: Vec<MailRow>, cx: &App) {
        self.thread_extras = Default::default();
        self.threads_completed = Default::default();
        self.list_people = None;
        let kept = self.list_place();
        let messages = self.backend.with_readable_previews(messages);
        self.install_listed(messages.into(), kept, cx);
    }
    /// Replaces the listed messages with a list made ready on the list
    /// thread (`views::Readying::build`): entries, verdicts and the rows to
    /// hold. Keeps the open message's body and the list's scroll position
    /// on the same message, wherever it moved.
    pub(super) fn set_built(&mut self, built: views::Built, cx: &App) {
        // Conversations are completed again for the new list.
        // New sets, not `clear`: a long list's would keep their size.
        self.thread_extras = Default::default();
        self.threads_completed = Default::default();
        self.list_people = Some(built.people);
        let kept = self.list_place();
        self.install_listed(Listed::from_parts(built.parts), kept, cx);
    }
    /// What a new list keeps of the current one: the open message, when its
    /// body has been read, and where the list is scrolled.
    pub(super) fn list_place(&self) -> ListPlace {
        ListPlace {
            open: self.selected.as_ref().and_then(|id| {
                self.messages
                    .find(id)
                    .filter(|m| m.body.is_some())
                    .map(|m| m.to_mail())
            }),
            anchor: self.scroll_anchor(),
        }
    }
    /// Shows `messages` (its rows' decrypted previews laid over), keeping
    /// what `kept` (taken from the list before) holds: see `set_built`.
    pub(super) fn install_listed(&mut self, mut messages: Listed, kept: ListPlace, cx: &App) {
        if let Some(open) = kept.open
            && let Some(at) = messages.position(&open.id)
            && messages.row(at).is_some_and(|m| m.body.is_none())
        {
            let e = &messages.entries()[at];
            let (unread, starred, folder) = (e.unread(), e.starred(), e.folder);
            messages.set(
                at,
                MailRow::new(Mail {
                    unread,
                    starred,
                    folder,
                    ..open
                }),
            );
        }
        let replaced = self.messages.replace(messages);
        // A long list let go of (another mailbox opened): its memory goes
        // back to the system rather than staying with the window.
        if replaced.len() > 1000 {
            drop(replaced);
            crate::manage::memory::release_unused_soon();
        }
        self.apply_filter(cx);
        if let Some(anchor) = kept.anchor {
            self.restore_scroll(anchor);
        }
        self.let_go_far();
    }
    /// Lets go of the rows far from where the list is scrolled, once more
    /// than `row_capacity` are held: a long list read again holds them all
    /// until then.
    pub(super) fn let_go_far(&mut self) {
        if self.messages.held() <= self.row_capacity {
            return;
        }
        let offset = -self.list_scroll.0.borrow().base_handle.offset().y;
        let first =
            ((offset.max(px(0.)) / px(self.row_height())).floor() as usize).min(self.visible.len());
        // A tall window's rows, and then some.
        let shown = (first + 100).min(self.visible.len());
        self.let_go_around(first..shown);
        self.held_after_letting_go = self.messages.held();
    }
    /// The first visible message and how far it is scrolled past.
    pub(super) fn scroll_anchor(&self) -> Option<(String, Pixels)> {
        let offset = -self.list_scroll.0.borrow().base_handle.offset().y;
        if offset <= px(0.) {
            return None;
        }
        let index = (offset / px(self.row_height())).floor() as usize;
        let id = self
            .messages
            .entry(*self.visible.get(index)?)?
            .id
            .to_string();
        Some((id, offset - px(self.row_height()) * index as f32))
    }
    pub(super) fn restore_scroll(&self, (id, within): (String, Pixels)) {
        if let Some(index) = self.visible.iter().position(|&i| self.messages.id(i) == id) {
            let y = px(self.row_height()) * index as f32 + within;
            self.list_scroll
                .0
                .borrow()
                .base_handle
                .set_offset(point(px(0.), -y));
        }
    }
}
