//! The message list's messages: an entry for every message (`ListEntry`,
//! what the list needs of each to filter, sort, group, count, act on and
//! keep its place by), its verdict (`verdicts.rs`), and its row (`MailRow`)
//! where held: a long list holds only the rows around what it shows.
//!
//! Rows are reached by what they're for, never as a vector: `entry`/`entries`
//! for what every message has, `row` for a row drawn (only where held),
//! `find`/`picked_rows`/`rows_at` for rows asked for (read from the store
//! where not held). Changes go through methods that keep entries and rows
//! in step and give the list a new revision.
use super::verdicts::Verdict;
use crate::manage::conversation::{ThreadFacts, Threaded};
use crate::manage::model::{Folder, Mail, MailRow, Priority};
use crate::manage::shared_str::SharedStr;
use std::cell::{Cell, OnceCell};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

/// What the list knows of every message it lists, whether its row is held
/// or not: small, so that a mailbox of a hundred thousand messages costs
/// little more than its rows on screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ListEntry {
    pub(super) id: Arc<str>,
    /// Its account and server folder (`account`, `remote_folder`), as one
    /// shared text: a handful of them for every message (`place_of`).
    place: SharedStr,
    /// Where the server folder starts in `place`.
    folder_at: u32,
    pub(super) folder: Folder,
    pub(super) uid: u32,
    pub(super) size: u32,
    pub(super) date: i64,
    /// The sender (`Mail::from`), shared with every message from them.
    pub(super) from: SharedStr,
    /// Its labels, where it has any: one word where it hasn't, as most
    /// messages haven't (`labels`).
    labels: Option<Box<Box<[SharedStr]>>>,
    flags: u8,
    /// What its conversation is worked out from.
    pub(super) facts: ThreadFacts,
}

const UNREAD: u8 = 1;
const STARRED: u8 = 1 << 1;
const PENDING: u8 = 1 << 2;
const ATTACHMENTS: u8 = 1 << 3;
/// Pinned at its server (`Mail::pinned`).
const PINNED: u8 = 1 << 6;
/// From a subscription (`subscriptions::offers`).
const SUBSCRIPTION: u8 = 1 << 7;
/// Two bits: `Priority` as 0 (low), 1 (normal) or 2 (high).
const PRIORITY_SHIFT: u8 = 4;

fn priority(p: Priority) -> u8 {
    match p {
        Priority::Low => 0,
        Priority::Normal => 1,
        Priority::High => 2,
    }
}

impl ListEntry {
    pub(super) fn of(m: &Mail) -> Self {
        let flag = |on: bool, bit: u8| if on { bit } else { 0 };
        Self {
            id: Arc::from(m.id.as_str()),
            place: place_of(&m.account, &m.remote_folder),
            folder_at: m.account.len() as u32 + 1,
            folder: m.folder,
            uid: m.uid,
            size: m.size,
            date: m.date,
            from: m.from.clone(),
            labels: (!m.labels().is_empty()).then(|| Box::new(m.labels().into())),
            facts: ThreadFacts::of(m),
            flags: flag(m.unread, UNREAD)
                | flag(m.starred, STARRED)
                | flag(m.pending, PENDING)
                | flag(m.has_attachments(), ATTACHMENTS)
                | flag(m.pinned(), PINNED)
                | flag(crate::manage::subscriptions::offers(m), SUBSCRIPTION)
                | (priority(m.priority()) << PRIORITY_SHIFT),
        }
    }
    /// Its account's id (`Mail::account`).
    pub(super) fn account(&self) -> &str {
        &self.place[..self.folder_at as usize - 1]
    }
    /// Its server folder (`Mail::remote_folder`).
    pub(super) fn remote_folder(&self) -> &str {
        &self.place[self.folder_at as usize..]
    }
    pub(super) fn labels(&self) -> &[SharedStr] {
        self.labels.as_deref().map_or(&[], |l| l)
    }
    /// A message holding only what the entry keeps (its marks, date, size,
    /// folder, labels, account and sender), for what decides by those
    /// alone without its row (`Search::matches_listed`).
    pub(super) fn probe(&self) -> Mail {
        let mut m = Mail {
            account: self.account().into(),
            remote_folder: self.remote_folder().into(),
            folder: self.folder,
            uid: self.uid,
            size: self.size,
            date: self.date,
            from: self.from.clone(),
            unread: self.unread(),
            starred: self.starred(),
            pending: self.pending(),
            has_attachments: self.has_attachments(),
            ..Mail::default()
        };
        m.set_shared_labels(self.labels());
        m
    }
    pub(super) fn unread(&self) -> bool {
        self.flags & UNREAD != 0
    }
    pub(super) fn starred(&self) -> bool {
        self.flags & STARRED != 0
    }
    /// Has attachments (`Mail::has_attachments`).
    pub(super) fn has_attachments(&self) -> bool {
        self.flags & ATTACHMENTS != 0
    }
    /// Pinned at its server (`Mail::pinned`); `MailApp::entry_pinned`
    /// counts pins kept here too.
    pub(super) fn pinned_at_server(&self) -> bool {
        self.flags & PINNED != 0
    }
    /// From a subscription (`subscriptions::offers`).
    pub(super) fn subscription(&self) -> bool {
        self.flags & SUBSCRIPTION != 0
    }
    /// Its priority, as 0 (low), 1 (normal) or 2 (high).
    pub(super) fn priority(&self) -> u8 {
        (self.flags >> PRIORITY_SHIFT) & 3
    }
    pub(super) fn mailbox(&self) -> crate::manage::model::Mailbox {
        if self.folder == Folder::Other {
            crate::manage::model::Mailbox::Remote(self.remote_folder().to_owned())
        } else {
            crate::manage::model::Mailbox::Standard(self.folder)
        }
    }
    /// A placeholder: listed on the server, not here yet.
    pub(super) fn pending(&self) -> bool {
        self.flags & PENDING != 0
    }
}

/// An account and server folder as one shared text (`ListEntry::place`):
/// the last made is kept for the next, as a list's messages come a
/// mailbox at a time.
fn place_of(account: &SharedStr, folder: &SharedStr) -> SharedStr {
    type Last = Option<(SharedStr, SharedStr, SharedStr)>;
    thread_local! {
        static LAST: std::cell::RefCell<Last> = const { std::cell::RefCell::new(None) };
    }
    // The same texts, held here, at the same addresses: the same place.
    let same = |a: &SharedStr, b: &SharedStr| a.as_ptr() == b.as_ptr() && a.len() == b.len();
    LAST.with_borrow_mut(|last| {
        if let Some((a, f, place)) = last.as_ref()
            && same(a, account)
            && same(f, folder)
        {
            return place.clone();
        }
        let place = SharedStr::new(&format!("{account}\u{1f}{folder}"));
        *last = Some((account.clone(), folder.clone(), place.clone()));
        place
    })
}

impl Threaded for ListEntry {
    fn thread_account(&self) -> &str {
        self.account()
    }
    fn thread_row(&self) -> &str {
        &self.id
    }
    fn thread_pending(&self) -> bool {
        self.pending()
    }
    fn thread_date(&self) -> i64 {
        self.date
    }
    fn thread_facts(&self) -> &ThreadFacts {
        &self.facts
    }
}

/// Reads listed messages' rows from the store by id, as the list holds
/// them (without their text, decrypted previews laid over): for rows not
/// held (`Listed`). What isn't stored any more is left out.
#[derive(Clone)]
pub(super) struct Loader {
    read: Arc<ReadRows>,
    read_where: Arc<ReadRowsWhere>,
}

/// What a `Loader` reads with: the rows of these ids.
pub(super) type ReadRows = dyn Fn(&[&str]) -> Vec<MailRow> + Send + Sync;
/// What a `Loader` reads with: the rows of these ids that a test of their
/// id and stored JSON keeps (`Store::rows_by_ids_where`).
pub(super) type ReadRowsWhere =
    dyn Fn(&[&str], &(dyn Fn(&str, &str) -> bool + Sync)) -> Vec<MailRow> + Send + Sync;
/// A test of a row's id and stored JSON, before it's parsed.
pub(super) type RowTest<'a> = dyn Fn(&str, &str) -> bool + Sync + 'a;

impl Loader {
    /// Reads rows from `backend`'s store, decrypted previews laid over.
    pub(super) fn of(backend: &Arc<crate::manage::backend::Backend>) -> Self {
        let weak = Arc::downgrade(backend);
        let read_where = move |ids: &[&str], keep: &RowTest<'_>| {
            let Some(backend) = weak.upgrade() else {
                return Vec::new();
            };
            match backend.store.rows_by_ids_where(ids, keep) {
                Ok(rows) => backend.with_readable_previews(rows),
                Err(e) => {
                    eprintln!("Picacho: couldn't read listed messages again: {e:#}");
                    Vec::new()
                }
            }
        };
        let read_where: Arc<ReadRowsWhere> = Arc::new(read_where);
        let all = read_where.clone();
        Self {
            read: Arc::new(move |ids: &[&str]| all(ids, &|_, _| true)),
            read_where,
        }
    }
    /// The rows of `ids` (those stored).
    pub(super) fn read(&self, ids: &[&str]) -> Vec<MailRow> {
        (self.read)(ids)
    }
    /// The rows of `ids` that `keep` keeps, by their id and stored JSON.
    pub(super) fn read_where(&self, ids: &[&str], keep: &RowTest<'_>) -> Vec<MailRow> {
        (self.read_where)(ids, keep)
    }
}

impl std::fmt::Debug for Loader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Loader")
    }
}

/// One listed message as `Listed::take_parts` gives it: its entry, its row
/// where held, and its verdict.
pub(super) type Part = (ListEntry, Option<MailRow>, Verdict);

impl crate::manage::backend::Arrival for Part {
    fn arrival_id(&self) -> &str {
        &self.0.id
    }
    fn arrival_uid(&self) -> u32 {
        self.0.uid
    }
    fn arrival_date(&self) -> i64 {
        self.0.date
    }
    fn arrival_remote(&self) -> &str {
        self.0.remote_folder()
    }
}

/// The list's messages, with a revision every change gives a new one:
/// what's worked out from them (the conversation index) is kept until they
/// change.
///
/// Every message has an entry; its row (`MailRow`, shared with the list
/// read in its place when it is listed again, `RowReuse`) may not be held.
/// Only rows read from the store unchanged (`MailRow::source`) are let go
/// (`let_go`); a row asked for that isn't held is read again (`find`,
/// `picked_rows`), through the `Loader`.
#[derive(Clone, Debug)]
pub(super) struct Listed {
    entries: Vec<ListEntry>,
    /// Each entry's row, in the same places, where held: filled when read
    /// (`find`, `picked_rows`), emptied by `let_go`.
    rows: Vec<OnceCell<MailRow>>,
    /// Each entry's verdict, in the same places (`verdicts.rs`).
    verdicts: Vec<Verdict>,
    /// How many rows are held.
    held: Cell<usize>,
    /// Where each id is, made when first asked for (`Places`).
    places: OnceLock<Places>,
    revision: u64,
    loader: Option<Loader>,
}

/// Where each listed id is: each entry's place by a 32-bit keyed hash of
/// its id, sorted. Eight bytes a message (a map of ids to places was four
/// times that); ids whose hashes are the same are told apart by the
/// entries themselves.
#[derive(Clone, Debug)]
struct Places(Box<[(u32, u32)]>);

impl Places {
    fn of(entries: &[ListEntry]) -> Self {
        let mut places: Vec<(u32, u32)> = entries
            .iter()
            .enumerate()
            .map(|(i, e)| (place_hash(&e.id), i as u32))
            .collect();
        places.sort_unstable();
        Self(places.into())
    }
    /// The first place of `id` among `entries` (those it was made of).
    fn find(&self, id: &str, entries: &[ListEntry]) -> Option<usize> {
        let hash = place_hash(id);
        let from = self.0.partition_point(|&(h, _)| h < hash);
        self.0[from..]
            .iter()
            .take_while(|&&(h, _)| h == hash)
            .map(|&(_, i)| i as usize)
            .find(|&i| *entries[i].id == *id)
    }
}

/// An id's hash for `Places`: keyed afresh in each process, so a sender
/// can't arrange many ids to share one.
fn place_hash(id: &str) -> u32 {
    use std::hash::BuildHasher;
    static KEY: std::sync::LazyLock<std::hash::RandomState> =
        std::sync::LazyLock::new(std::hash::RandomState::new);
    KEY.hash_one(id) as u32
}

/// Revisions are never reused, whichever list they're of.
static REVISIONS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

fn next_revision() -> u64 {
    REVISIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

impl Default for Listed {
    fn default() -> Self {
        Vec::<MailRow>::new().into()
    }
}

impl From<Vec<MailRow>> for Listed {
    fn from(rows: Vec<MailRow>) -> Self {
        Self {
            entries: rows.iter().map(|m| ListEntry::of(m)).collect(),
            verdicts: vec![Verdict::default(); rows.len()],
            held: Cell::new(rows.len()),
            rows: rows.into_iter().map(OnceCell::from).collect(),
            places: OnceLock::new(),
            revision: next_revision(),
            loader: None,
        }
    }
}

impl From<Vec<Mail>> for Listed {
    fn from(mails: Vec<Mail>) -> Self {
        crate::manage::model::rows(mails).into()
    }
}

impl FromIterator<Mail> for Listed {
    fn from_iter<I: IntoIterator<Item = Mail>>(iter: I) -> Self {
        iter.into_iter()
            .map(MailRow::new)
            .collect::<Vec<_>>()
            .into()
    }
}

impl FromIterator<MailRow> for Listed {
    fn from_iter<I: IntoIterator<Item = MailRow>>(iter: I) -> Self {
        iter.into_iter().collect::<Vec<_>>().into()
    }
}

impl Listed {
    /// A list of `parts` (`take_parts`), in their order.
    pub(super) fn from_parts(parts: Vec<Part>) -> Self {
        let mut out = Self {
            entries: Vec::with_capacity(parts.len()),
            rows: Vec::with_capacity(parts.len()),
            verdicts: Vec::with_capacity(parts.len()),
            held: Cell::new(0),
            places: OnceLock::new(),
            revision: next_revision(),
            loader: None,
        };
        let mut held = 0;
        for (entry, row, verdict) in parts {
            held += usize::from(row.is_some());
            out.entries.push(entry);
            out.rows
                .push(row.map_or_else(OnceCell::new, OnceCell::from));
            out.verdicts.push(verdict);
        }
        out.held.set(held);
        out
    }
    /// Takes every message's entry, row (where held) and verdict, leaving
    /// the list empty.
    pub(super) fn take_parts(&mut self) -> Vec<Part> {
        let entries = std::mem::take(&mut self.entries);
        let rows = std::mem::take(&mut self.rows);
        let verdicts = std::mem::take(&mut self.verdicts);
        self.held.set(0);
        self.moved();
        entries
            .into_iter()
            .zip(rows)
            .zip(verdicts)
            .map(|((e, r), v)| (e, r.into_inner(), v))
            .collect()
    }
    /// Reads rows not held from the store from now on.
    pub(super) fn set_loader(&mut self, loader: Option<Loader>) {
        self.loader = loader;
    }
    /// Puts `next` in place of this list, keeping its `Loader`; returns
    /// the list it replaced.
    pub(super) fn replace(&mut self, next: Listed) -> Listed {
        let loader = self.loader.clone();
        let old = std::mem::replace(self, next);
        self.loader = loader;
        old
    }

    /// Changes whenever the messages may have.
    pub(super) fn revision(&self) -> u64 {
        self.revision
    }
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }
    pub(super) fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    /// Every row's entry, in the list's order.
    pub(super) fn entries(&self) -> &[ListEntry] {
        &self.entries
    }
    pub(super) fn entry(&self, i: usize) -> Option<&ListEntry> {
        self.entries.get(i)
    }
    /// The id of the message at `i`. Panics past the end.
    pub(super) fn id(&self, i: usize) -> &str {
        &self.entries[i].id
    }
    /// Where the message `id` is listed (its first place).
    pub(super) fn position(&self, id: &str) -> Option<usize> {
        self.places
            .get_or_init(|| Places::of(&self.entries))
            .find(id, &self.entries)
    }
    pub(super) fn contains(&self, id: &str) -> bool {
        self.position(id).is_some()
    }
    /// The entry of the message `id`.
    pub(super) fn entry_of(&self, id: &str) -> Option<&ListEntry> {
        self.entries.get(self.position(id)?)
    }

    /// The row at `i`, where it's held: what drawing the list reads (a row
    /// not held draws as a placeholder until it is, `MailApp::want_rows`).
    pub(super) fn row(&self, i: usize) -> Option<&MailRow> {
        self.rows.get(i)?.get()
    }
    /// How many rows are held.
    pub(super) fn held(&self) -> usize {
        self.held.get()
    }
    /// The rows held, with their places.
    pub(super) fn held_rows(&self) -> impl Iterator<Item = (usize, &MailRow)> {
        self.rows
            .iter()
            .enumerate()
            .filter_map(|(i, r)| Some((i, r.get()?)))
    }
    /// The row of the message `id`: held, or read from the store (and held
    /// from then on).
    pub(super) fn find(&self, id: &str) -> Option<&MailRow> {
        let i = self.position(id)?;
        self.hold_all([i]);
        self.rows[i].get()
    }
    /// The rows of the messages whose entries `which` picks, in the list's
    /// order: what's chosen (a selection, a conversation's ids) read whole,
    /// those not held read from the store at once (and held from then on).
    pub(super) fn picked_rows(
        &self,
        mut which: impl FnMut(&ListEntry) -> bool,
    ) -> impl Iterator<Item = &MailRow> {
        let picked: Vec<usize> = (0..self.entries.len())
            .filter(|&i| which(&self.entries[i]))
            .collect();
        self.hold_all(picked.iter().copied());
        picked.into_iter().filter_map(|i| self.rows[i].get())
    }
    /// The rows at `at` (each `None` where it couldn't be read), those not
    /// held read from the store at once (and held from then on): a
    /// conversation's messages, by `MailApp::listed_conversation`.
    pub(super) fn rows_at(&self, at: &[usize]) -> Vec<Option<&MailRow>> {
        self.hold_all(at.iter().copied().filter(|&i| i < self.rows.len()));
        at.iter()
            .map(|&i| self.rows.get(i).and_then(OnceCell::get))
            .collect()
    }
    /// The row at `i`: held, or read from the store (and held from then on).
    pub(super) fn held_or_read(&self, i: usize) -> Option<&MailRow> {
        self.rows_at(&[i]).pop().flatten()
    }
    /// The `Loader`, for reading rows off the window's thread.
    pub(super) fn loader(&self) -> Option<Loader> {
        self.loader.clone()
    }
    /// Holds the rows of `at` that aren't, reading them from the store (none
    /// without a `Loader`; what isn't stored any more stays not held).
    fn hold_all(&self, at: impl IntoIterator<Item = usize>) {
        let missing: Vec<usize> = at
            .into_iter()
            .filter(|&i| self.rows[i].get().is_none())
            .collect();
        let Some(loader) = self.loader.as_ref().filter(|_| !missing.is_empty()) else {
            return;
        };
        let ids: Vec<&str> = missing.iter().map(|&i| &*self.entries[i].id).collect();
        let mut read: HashMap<String, MailRow> = loader
            .read(&ids)
            .into_iter()
            .map(|r| (r.id.clone(), r))
            .collect();
        for i in missing {
            if let Some(row) = read.remove(&*self.entries[i].id)
                && self.rows[i].set(row).is_ok()
            {
                self.held.set(self.held.get() + 1);
            }
        }
    }
    /// Holds `row` (read for the message at `i`, `want_rows`) where that
    /// is still the message there and its row isn't held. Its entry is
    /// made from it again: the store may have changed since the entry was.
    pub(super) fn hold(&mut self, i: usize, row: MailRow) {
        if self.rows.get(i).is_none_or(|r| r.get().is_some()) || *self.entries[i].id != *row.id {
            return;
        }
        let entry = ListEntry::of(&row);
        if entry != self.entries[i] {
            self.entries[i] = entry;
            self.verdicts[i] = Verdict::default();
            self.revision = next_revision();
        }
        let _ = self.rows[i].set(row);
        self.held.set(self.held.get() + 1);
    }
    /// Lets go of the row at `i` where it can be read again as it is (read
    /// from the store, unchanged since). Whether it did.
    pub(super) fn let_go(&mut self, i: usize) -> bool {
        match self.rows[i].get() {
            Some(row) if row.source() != 0 => {
                self.rows[i].take();
                self.held.set(self.held.get() - 1);
                true
            }
            _ => false,
        }
    }

    /// Row `i`'s verdict (the default where it has none yet).
    pub(super) fn verdict(&self, i: usize) -> Verdict {
        self.verdicts.get(i).copied().unwrap_or_default()
    }
    /// Has row `i`'s verdict worked out again (what it depends on changed
    /// for it alone).
    pub(super) fn forget_verdict(&mut self, i: usize) {
        self.set_verdict(i, Verdict::default());
    }
    pub(super) fn set_verdict(&mut self, i: usize, v: Verdict) {
        if let Some(slot) = self.verdicts.get_mut(i) {
            *slot = v;
        }
    }

    /// The rows a list read in place of this one may share (`RowReuse`):
    /// each row held, shared, not copied.
    pub(super) fn reusable(&self) -> Vec<MailRow> {
        self.held_rows().map(|(_, r)| r.clone()).collect()
    }

    /// After places change: positions are worked out again.
    fn moved(&mut self) {
        self.places = OnceLock::new();
        self.revision = next_revision();
    }
    /// Takes in the changed row of `i` (its entry made again, its verdict
    /// to be worked out again); whether its id changed.
    fn changed(&mut self, i: usize) -> bool {
        let Some(row) = self.rows[i].get() else {
            return false;
        };
        let entry = ListEntry::of(row);
        let moved = entry.id != self.entries[i].id;
        self.entries[i] = entry;
        self.verdicts[i] = Verdict::default();
        moved
    }
    /// Changes the message at `i`, keeping its entry in step.
    pub(super) fn update_at<R>(&mut self, i: usize, f: impl FnOnce(&mut Mail) -> R) -> Option<R> {
        if i >= self.entries.len() {
            return None;
        }
        self.hold_all([i]);
        let r = f(self.rows[i].get_mut()?);
        if self.changed(i) {
            self.places = OnceLock::new();
        }
        self.revision = next_revision();
        Some(r)
    }
    /// Changes the message `id` (where it's first listed).
    pub(super) fn update<R>(&mut self, id: &str, f: impl FnOnce(&mut Mail) -> R) -> Option<R> {
        let i = self.position(id)?;
        self.update_at(i, f)
    }
    /// Changes every message whose entry `which` picks.
    pub(super) fn update_where(
        &mut self,
        mut which: impl FnMut(&ListEntry) -> bool,
        mut f: impl FnMut(&mut Mail),
    ) {
        let picked: Vec<usize> = (0..self.entries.len())
            .filter(|&i| which(&self.entries[i]))
            .collect();
        self.hold_all(picked.iter().copied());
        let mut ids_changed = false;
        for i in picked {
            if let Some(row) = self.rows[i].get_mut() {
                f(row);
                ids_changed |= self.changed(i);
            }
        }
        if ids_changed {
            self.places = OnceLock::new();
        }
        self.revision = next_revision();
    }
    /// Changes every held message whose row `which` picks: for what
    /// decides by more than an entry holds, of rows that can only be held
    /// (as a body read here is).
    pub(super) fn update_held_where(
        &mut self,
        mut which: impl FnMut(&Mail) -> bool,
        mut f: impl FnMut(&mut Mail),
    ) {
        let mut ids_changed = false;
        let mut any = false;
        for i in 0..self.rows.len() {
            let Some(row) = self.rows[i].get_mut() else {
                continue;
            };
            if which(row) {
                f(row);
                ids_changed |= self.changed(i);
                any = true;
            }
        }
        if ids_changed {
            self.places = OnceLock::new();
        }
        if any {
            self.revision = next_revision();
        }
    }
    /// Marks the messages `which` picks (by entry and verdict) read, reading
    /// no rows: see `mark_unread_where`.
    pub(super) fn mark_read_where(
        &mut self,
        which: impl FnMut(&ListEntry, Verdict) -> bool,
        searched: bool,
    ) {
        self.mark_unread_where(which, false, searched);
    }
    /// Marks the messages `which` picks (by entry and verdict) `unread` or
    /// read, reading no rows: their entries and the rows held change, and
    /// the rest are read as the store has them, written meanwhile. Where
    /// `searched`, the search part of their verdicts is worked out again (a
    /// search may ask for unread mail).
    pub(super) fn mark_unread_where(
        &mut self,
        mut which: impl FnMut(&ListEntry, Verdict) -> bool,
        unread: bool,
        searched: bool,
    ) {
        let mut any = false;
        for i in 0..self.entries.len() {
            if self.entries[i].unread() == unread || !which(&self.entries[i], self.verdicts[i]) {
                continue;
            }
            any = true;
            self.entries[i].flags ^= UNREAD;
            if let Some(row) = self.rows[i].get_mut() {
                row.unread = unread;
            }
            if searched {
                self.verdicts[i] = self.verdicts[i].query_stale();
            }
        }
        if any {
            self.revision = next_revision();
        }
    }
    /// Puts `row` at `i` in place of what was there.
    pub(super) fn set(&mut self, i: usize, row: MailRow) {
        if self.rows[i].get().is_none() {
            self.held.set(self.held.get() + 1);
        }
        self.rows[i] = OnceCell::from(row);
        if self.changed(i) {
            self.places = OnceLock::new();
        }
        self.revision = next_revision();
    }
    /// Keeps only the messages whose entries `keep` picks.
    pub(super) fn retain(&mut self, mut keep: impl FnMut(&ListEntry) -> bool) {
        let kept: Vec<bool> = self.entries.iter().map(&mut keep).collect();
        if kept.iter().all(|k| *k) {
            return;
        }
        let mut flags = kept.iter();
        self.entries.retain(|_| *flags.next().expect("as many"));
        let mut flags = kept.iter();
        self.rows.retain(|_| *flags.next().expect("as many"));
        let mut flags = kept.iter();
        self.verdicts.retain(|_| *flags.next().expect("as many"));
        self.held
            .set(self.rows.iter().filter(|r| r.get().is_some()).count());
        self.moved();
    }
    pub(super) fn remove(&mut self, i: usize) {
        self.entries.remove(i);
        self.verdicts.remove(i);
        if self.rows.remove(i).get().is_some() {
            self.held.set(self.held.get() - 1);
        }
        self.moved();
    }
    pub(super) fn push(&mut self, row: MailRow) {
        self.entries.push(ListEntry::of(&row));
        self.rows.push(OnceCell::from(row));
        self.verdicts.push(Verdict::default());
        self.held.set(self.held.get() + 1);
        self.moved();
    }
    pub(super) fn extend(&mut self, rows: impl IntoIterator<Item = MailRow>) {
        for row in rows {
            self.entries.push(ListEntry::of(&row));
            self.rows.push(OnceCell::from(row));
            self.verdicts.push(Verdict::default());
            self.held.set(self.held.get() + 1);
        }
        self.moved();
    }
    /// Puts `row` in place of the message with its id, or adds it.
    pub(super) fn put(&mut self, row: MailRow) {
        match self.position(&row.id) {
            Some(i) => self.set(i, row),
            None => self.push(row),
        }
    }
    /// Sorts newest first (`Mail::newest_first`), by the entries alone.
    pub(super) fn sort_newest(&mut self) {
        let mut order: Vec<usize> = (0..self.entries.len()).collect();
        let e = &self.entries;
        order.sort_by(|&a, &b| {
            e[b].date
                .cmp(&e[a].date)
                .then_with(|| e[b].id.cmp(&e[a].id))
        });
        if order.iter().enumerate().all(|(i, &o)| i == o) {
            return;
        }
        let mut parts: Vec<Option<Part>> = self.take_parts().into_iter().map(Some).collect();
        let loader = self.loader.take();
        *self = Self::from_parts(
            order
                .iter()
                .map(|&i| parts[i].take().expect("once"))
                .collect(),
        );
        self.loader = loader;
    }
    pub(super) fn clear(&mut self) {
        self.replace(Self::default());
    }
}

/// Tests read rows by place and as a whole, all of them being held there.
#[cfg(test)]
impl std::ops::Index<usize> for Listed {
    type Output = MailRow;
    fn index(&self, i: usize) -> &MailRow {
        self.rows[i].get().expect("held in tests")
    }
}

#[cfg(test)]
impl Listed {
    pub(super) fn iter(&self) -> impl Iterator<Item = &MailRow> {
        self.rows.iter().map(|r| r.get().expect("held in tests"))
    }
    /// Every row, as tests hold them all.
    pub(super) fn all(&self) -> Vec<&Mail> {
        self.iter().map(|m| &**m).collect()
    }
    pub(super) fn insert(&mut self, i: usize, row: MailRow) {
        self.entries.insert(i, ListEntry::of(&row));
        self.rows.insert(i, OnceCell::from(row));
        self.verdicts.insert(i, Verdict::default());
        self.held.set(self.held.get() + 1);
        self.moved();
    }
    /// Changes the row at `i` (tests' stand-in for a row changed in place).
    pub(super) fn edit(&mut self, i: usize) -> Edit<'_> {
        Edit { list: self, i }
    }
    /// Changes the row of the message `id`, if it's listed.
    pub(super) fn find_mut(&mut self, id: &str) -> Option<Edit<'_>> {
        let i = self.position(id)?;
        Some(self.edit(i))
    }
}

/// A row being changed by a test; its entry follows when it's let go.
#[cfg(test)]
pub(super) struct Edit<'a> {
    list: &'a mut Listed,
    i: usize,
}

#[cfg(test)]
impl std::ops::Deref for Edit<'_> {
    type Target = Mail;
    fn deref(&self) -> &Mail {
        self.list.rows[self.i].get().expect("held in tests")
    }
}

#[cfg(test)]
impl std::ops::DerefMut for Edit<'_> {
    fn deref_mut(&mut self) -> &mut Mail {
        self.list.rows[self.i].get_mut().expect("held in tests")
    }
}

#[cfg(test)]
impl Drop for Edit<'_> {
    fn drop(&mut self) {
        let i = self.i;
        self.list.update_at(i, |_| ());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    fn mail(id: &str, date: i64) -> Mail {
        Mail {
            id: id.into(),
            date,
            ..Mail::default()
        }
    }

    /// Each id is found at its first place, ids not listed nowhere, and
    /// places follow a list's changes.
    #[test]
    fn ids_are_found_at_their_first_place() {
        let mut list: Listed = (0..1000)
            .map(|n| mail(&format!("m{n}"), 0))
            .chain([mail("m10", 0)])
            .collect::<Vec<_>>()
            .into();
        for n in 0..1000 {
            assert_eq!(list.position(&format!("m{n}")), Some(n));
        }
        assert_eq!(list.position("m10"), Some(10), "the first of two");
        assert_eq!(list.position("m1000"), None);
        assert_eq!(list.position(""), None);
        list.retain(|e| &*e.id != "m5");
        assert_eq!(list.position("m5"), None);
        assert_eq!(list.position("m6"), Some(5));
    }

    /// Reading leaves the revision; any change, or a new list, moves it.
    #[test]
    fn listed_revisions_move_with_every_change() {
        let mut list: Listed = vec![Mail::default()].into();
        let first = list.revision();
        assert_eq!(list.len(), 1);
        let _ = list.entries().len();
        let _ = list.held_rows().count();
        assert_eq!(list.revision(), first, "reading changes nothing");
        list.update_at(0, |m| m.subject = "Hi".into());
        let second = list.revision();
        assert_ne!(second, first);
        list.update_where(|_| true, |m| m.unread = true);
        assert_ne!(list.revision(), second);
        let other: Listed = Vec::<MailRow>::new().into();
        assert_ne!(other.revision(), list.revision(), "never reused");
    }

    /// Entries follow their rows through every change, and positions
    /// follow the places.
    #[test]
    fn entries_keep_in_step_with_rows() {
        let mut list: Listed = vec![mail("a", 1), mail("b", 3), mail("c", 2)].into();
        assert_eq!(list.position("c"), Some(2));
        list.update("a", |m| m.unread = true);
        assert!(list.entry_of("a").unwrap().unread());
        list.sort_newest();
        let ids: Vec<&str> = list.entries().iter().map(|e| &*e.id).collect();
        assert_eq!(ids, ["b", "c", "a"]);
        assert_eq!(list.position("a"), Some(2));
        assert_eq!(list.find("a").unwrap().id, "a");
        list.retain(|e| &*e.id != "c");
        assert_eq!(list.position("a"), Some(1));
        assert_eq!(list.position("c"), None);
        list.put(mail("a", 9).into());
        assert_eq!(list.len(), 2);
        assert_eq!(list.entry_of("a").unwrap().date, 9);
        list.update_at(0, |m| m.id = "z".into());
        assert_eq!(list.position("z"), Some(0));
        assert_eq!(list.position("b"), None);
        for (e, (_, r)) in list.entries().iter().zip(list.held_rows()) {
            assert_eq!(*e, ListEntry::of(r));
        }
    }

    /// What a listed message costs, with and without its row held: heap
    /// asked for (`LimitedAllocator`'s count, as sizes requested, not
    /// mimalloc's blocks) after listing `N` messages shaped like a mailbox's
    /// (shared senders and accounts, ids as IMAP's, previews of 200
    /// characters). It sets a memory limit for the test process. Run alone:
    /// `cargo test --locked listed::tests::bytes_per_listed_message -- --ignored --nocapture --test-threads=1`.
    #[test]
    #[ignore]
    fn bytes_per_listed_message() {
        const N: usize = 50_000;
        // A limit it won't reach, so that the allocator counts.
        crate::sync::proxy::limit_process_memory(isize::MAX as usize);
        // May be below zero: what's freed of what came before counts down.
        let in_use = crate::sync::proxy::allocated_since_limit;
        let rows = || -> Vec<MailRow> {
            (0..N)
                .map(|n| {
                    let mut m = Mail {
                        id: format!("acct-{}:INBOX:{}:{}", n % 2, 1_700_000_000, 100_000 + n),
                        account: format!("acct-{}", n % 2).as_str().into(),
                        remote_folder: "INBOX".into(),
                        folder: Folder::Inbox,
                        uid: 100_000 + n as u32,
                        size: 20_000,
                        date: 1_700_000_000 - n as i64,
                        from: format!("sender{}@example.com", n % 500).as_str().into(),
                        sender: format!("Sender {}", n % 500).as_str().into(),
                        to: "me@example.com".into(),
                        subject: format!("Subject of message number {n}"),
                        snippet: "x".repeat(200),
                        message_id: format!("<{n}.{}@mail.example.com>", n * 7919),
                        unread: n % 3 == 0,
                        ..Mail::default()
                    };
                    m.set_references(format!("<{}.ref@mail.example.com>", n / 4).as_str());
                    MailRow::read(m, 1 + n as u64)
                })
                .collect()
        };
        let measure = |hold: bool| -> usize {
            let before = in_use();
            let parts: Vec<Part> = rows()
                .into_iter()
                .map(|r| (ListEntry::of(&r), hold.then_some(r), Verdict::default()))
                .collect();
            let list = Listed::from_parts(parts);
            // Places are worked out as the list is first looked up in.
            assert!(list.position("acct-0:INBOX:1700000000:100000").is_some());
            let after = in_use();
            drop(list);
            usize::try_from(after - before).unwrap_or(0) / N
        };
        // Once first: the shared strings' pool is filled alike for both.
        let _ = measure(true);
        let held = measure(true);
        let entry = measure(false);
        eprintln!(
            "MEASURE per message: {entry} B listed without its row, {held} B with it held \
             (ListEntry {} B, Verdict {} B)",
            std::mem::size_of::<ListEntry>(),
            std::mem::size_of::<Verdict>()
        );
        assert!(entry < held);
    }
}
