//! Views that list more than one mailbox, or part of one: All Accounts across
//! every account, and aliases from forwarding services shown as accounts of
//! their own, and the work behind the Forwarding settings page (drawn in
//! `forwarding.rs`) that manages those aliases.
use super::tree::Dragged;
use super::*;
use crate::manage::backend::Layout;
use crate::manage::organize::FolderRef;

/// The most aliases whose contacts are remembered as fetched this session
/// (`MailApp::contacts_fetched`).
const CONTACTS_FETCHED_KEPT: usize = 1024;

/// Where the person was: the open mailbox (an account's, All Accounts' or an
/// alias's), and whether its subscriptions (and one sender's mail) were
/// shown. Saved as it changes and opened again at launch.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub(super) struct Place {
    pub account: String,
    pub mailbox: Mailbox,
    #[serde(default)]
    pub subscriptions: bool,
    #[serde(default)]
    pub sender: Option<MailSubscription>,
    /// The Reading stream, in place of a sender's mail.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reading: bool,
    /// Waiting For (over Sent).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub waiting: bool,
}
/// What a message list was built from: the view, and each of its accounts'
/// revisions read before it was (`Backend::list_revision`), in the order of
/// `accounts`.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ListKey {
    generation: u64,
    mailbox: String,
    accounts: Vec<String>,
    revisions: Vec<(u64, u64)>,
}

/// Whether the listed messages are what the cache holds for the open view.
#[derive(Debug, PartialEq)]
pub(super) enum Freshness {
    Current,
    /// These accounts' mail changed (by index into the view's accounts);
    /// the rest of the list is still current.
    Stale(Vec<usize>),
    /// Another view, or one never listed: the whole list must be built.
    Unknown,
}

/// One account's part of a list, rebuilt alone: the account, its revision
/// read before listing, and its messages, newest first.
pub(super) type AccountList = (String, (u64, u64), Built);

/// The most people a list's mail offers the composer's suggestions
/// (`Built::people`), the most recent.
const MOST_PEOPLE: usize = 5_000;

/// How a list read on the list thread is made ready to show
/// (`Readying::build`): the row pass's inputs, its epoch and the inbox
/// tabs' sorter (none before the list is first filtered: then every row
/// is held, and judged as it's installed), the ids whose rows the window
/// holds, and how many of the newest rows to hold.
#[derive(Clone)]
pub(super) struct Readying {
    pass: Option<(
        super::verdicts::PassInputs,
        (u32, u32),
        Arc<crate::manage::categories::Sorter>,
    )>,
    held: Arc<HashSet<Arc<str>>>,
    newest: usize,
}

/// A list made ready on the list thread: every message's entry and
/// verdict, the rows the window holds of it (`Readying`), and the people
/// its mail is from and to, newest first, for the composer's suggestions.
pub(super) struct Built {
    pub(super) parts: Vec<listed::Part>,
    pub(super) people: Arc<Vec<(String, String)>>,
}

impl Readying {
    /// Making ready without judging, every row held (tests' lists).
    #[cfg(test)]
    pub(super) fn holding_all() -> Self {
        Self {
            pass: None,
            held: Arc::default(),
            newest: 0,
        }
    }
    /// Making ready a row at a time (`Building`).
    pub(super) fn building(&self) -> Building<'_> {
        Building {
            search: self
                .pass
                .as_ref()
                .map(|(inputs, _, sorter)| inputs.search(Some(sorter.clone()))),
            readying: self,
            people: super::compose::People::default(),
            taken: 0,
            keys: HashMap::new(),
        }
    }
    /// `rows` (newest first, decrypted previews laid over) made ready at
    /// once (`Building`).
    pub(super) fn build(&self, rows: Vec<MailRow>) -> Built {
        let mut building = self.building();
        let parts = rows.into_iter().map(|r| building.take(r)).collect();
        building.finish(parts)
    }
}

/// A list being made ready a row at a time as it's read (`Readying`): each
/// row judged with the window's inputs, its people gathered, and let go of
/// at once unless the window is to hold it (the newest of each account,
/// those it held already, and those that can't be read again from the
/// store). Only what's kept of each row stays.
pub(super) struct Building<'a> {
    readying: &'a Readying,
    search: Option<crate::manage::search::Search>,
    people: super::compose::People,
    /// Rows taken of the account being read (`next_account`).
    taken: usize,
    /// Each row's text to sort by, where the list is sorted by text: ranked
    /// once every row is read (`finish`).
    keys: HashMap<Arc<str>, Option<String>>,
}

impl Building<'_> {
    /// Rows of another account follow: its newest are held too.
    pub(super) fn next_account(&mut self) {
        self.taken = 0;
    }
    /// What the list keeps of `row` (decrypted preview laid over).
    pub(super) fn take(&mut self, row: MailRow) -> listed::Part {
        let entry = ListEntry::of(&row);
        let verdict = match (&self.readying.pass, &self.search) {
            (Some((inputs, (epoch, query_epoch), sorter)), Some(search)) => {
                if let Some(field) = inputs.ranked {
                    self.keys
                        .insert(entry.id.clone(), super::list_sort::text_key_of(field, &row));
                }
                inputs.judge_one(search, Some(sorter), &row, *epoch, *query_epoch)
            }
            _ => super::verdicts::Verdict::default(),
        };
        self.people.add(&row, &HashSet::new());
        let keep = self.readying.pass.is_none()
            || self.taken < self.readying.newest
            || row.source() == 0
            || row.pending
            || self.readying.held.contains(&*entry.id);
        self.taken += 1;
        (entry, keep.then_some(row), verdict)
    }
    /// The list made ready of `parts` (each `take`n, in the list's order):
    /// ranked by text where sorted so.
    pub(super) fn finish(mut self, mut parts: Vec<listed::Part>) -> Built {
        if !self.keys.is_empty() {
            let keys = parts
                .iter()
                .map(|(e, ..)| self.keys.remove(&e.id).flatten())
                .collect();
            for ((.., v), rank) in parts.iter_mut().zip(super::list_sort::ranks_of(keys)) {
                v.rank = rank;
            }
        }
        let mut people = self.people.into_vec();
        people.truncate(MOST_PEOPLE);
        Built {
            parts,
            people: Arc::new(people),
        }
    }
}

/// One account's part of a virtual folder: the mail of each of its
/// folders of `id`'s, each message once (its newest copy among them, as
/// `Store::unread_in` counts it), newest first. Only those folders are
/// read, not the account's whole cache.
fn listed_within(
    b: &Backend,
    id: &str,
    within: &[FolderRef],
    reuse: &RowReuse,
    into: &mut dyn FnMut(MailRow) -> listed::Part,
) -> anyhow::Result<Vec<listed::Part>> {
    let mut out: Vec<listed::Part> = Vec::new();
    let mut read: Vec<String> = Vec::new();
    for f in within.iter().filter(|f| f.account == id) {
        let key = f.mailbox.key();
        if read.contains(&key) {
            continue;
        }
        read.push(key);
        out.extend(
            b.store
                .summary_rows_into(id, f.mailbox.clone(), reuse, &mut *into)?,
        );
    }
    sort_parts(&mut out);
    let mut seen = HashSet::with_capacity(out.len());
    out.retain(|(e, ..)| match e.facts.message {
        0 => seen.insert((0, Some(e.id.clone()))),
        key => seen.insert((key, None)),
    });
    Ok(out)
}

/// What `building` makes of each row read for a list, its decrypted preview
/// laid over first (`Backend::with_readable_previews`).
pub(super) fn taking<'a>(
    b: &'a Backend,
    building: &'a mut Building<'_>,
) -> impl FnMut(MailRow) -> listed::Part + 'a {
    move |row| {
        let row = b
            .with_readable_previews(vec![row])
            .pop()
            .expect("one in, one out");
        building.take(row)
    }
}

/// Puts a list's parts newest first (`Mail::newest_first`).
fn sort_parts(parts: &mut [listed::Part]) {
    parts.sort_by(|(a, ..), (b, ..)| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
}

/// The newest view generation a list was asked for (see `on_list_thread_for`).
#[cfg_attr(test, allow(dead_code))]
static LIST_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A list job asked for in view `generation` that a list for a later view
/// was asked for after, by the time it runs: its result would be dropped.
#[derive(Debug)]
pub(super) struct Superseded;
impl std::fmt::Display for Superseded {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(t!("views-another-list-was-asked-for-meanwhile"))
    }
}
impl std::error::Error for Superseded {}

/// `on_list_thread` for a list of view `generation` (the interface's
/// `load_generation`, which only grows): if a list of a later view is asked
/// for before this one starts, it isn't built, and `Superseded` arrives
/// instead. Moving quickly through mailboxes queued every one's list, each
/// built in turn before the one wanted.
#[cfg_attr(test, allow(dead_code))]
pub(super) fn on_list_thread_for<T: Send + 'static>(
    generation: u64,
    job: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
) -> futures::channel::oneshot::Receiver<anyhow::Result<T>> {
    use std::sync::atomic::Ordering;
    LIST_GENERATION.fetch_max(generation, Ordering::AcqRel);
    on_list_thread(move || {
        if LIST_GENERATION.load(Ordering::Acquire) > generation {
            return Err(Superseded.into());
        }
        job()
    })
}

/// The preference holding the last `Place`.
const PLACE_PREFERENCE: &str = "last_place";

/// Runs `job` on the one thread that builds message lists, after the
/// lists asked for before it. The result arrives on the returned channel;
/// it is cancelled if `job` panics.
///
/// A list of All Accounts is tens of megabytes of small allocations. Built
/// on whichever background thread was free, each list grew that thread's
/// heap arena to hold it, and glibc kept every arena at its largest: memory
/// climbed with each reload to many times one list. Built on one thread,
/// each list reuses the memory of the one before.
pub(super) fn on_list_thread<T: Send + 'static>(
    job: impl FnOnce() -> T + Send + 'static,
) -> futures::channel::oneshot::Receiver<T> {
    type Job = Box<dyn FnOnce() + Send>;
    static LISTS: std::sync::OnceLock<std::sync::Mutex<std::sync::mpsc::Sender<Job>>> =
        std::sync::OnceLock::new();
    let (tx, rx) = futures::channel::oneshot::channel();
    let job: Job = Box::new(move || {
        let _ = tx.send(job());
    });
    let lists = LISTS.get_or_init(|| {
        let (jobs, queue) = std::sync::mpsc::channel::<Job>();
        let _ = std::thread::Builder::new()
            .name("picacho-lists".into())
            .spawn(move || {
                for job in queue {
                    // A panic drops the job's sender, which reports it; the
                    // thread carries on with the next list.
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(job));
                }
            });
        std::sync::Mutex::new(jobs)
    });
    // Should the thread be gone, the job is dropped and reported as failed.
    let _ = lists.lock().unwrap_or_else(|e| e.into_inner()).send(job);
    rx
}

/// How mail of a mailbox kept to its aliases is shown: its own address
/// (and, on mail it sent, its name) in place of which the alias used is.
pub(super) struct Mask {
    pub address: String,
    pub alias: String,
    /// The name recipients see for the alias, when it has one.
    pub alias_name: Option<String>,
    /// The mailbox sent it, so its sender is the alias.
    pub sent: bool,
    /// SimpleLogin reverse aliases and the contacts they forward to.
    pub contacts: Arc<HashMap<String, String>>,
}
impl Mask {
    /// `text` with the mailbox's address replaced by the alias.
    pub fn apply<'a>(&self, text: &'a str) -> std::borrow::Cow<'a, str> {
        fwd::mask_address(text, &self.address, &self.alias)
    }
    /// A recipient list (To, Cc) as `apply` shows it, with each known
    /// reverse alias in it shown as the contact it forwards to.
    pub fn recipients(&self, list: &str) -> String {
        let list = fwd::unreverse(list, &self.contacts);
        self.apply(&list).into_owned()
    }
    /// What the alias is called as a sender: its name, else its address.
    pub fn sender(&self) -> String {
        self.alias_name
            .clone()
            .unwrap_or_else(|| self.alias.clone())
    }
}

/// An alias's view has no Sent or Drafts: nothing is written from it.
const ALIAS_FOLDERS: [Folder; 5] = [
    Folder::Inbox,
    Folder::Starred,
    Folder::Archive,
    Folder::Junk,
    Folder::Trash,
];
/// How often aliases are fetched again in the background.
pub(super) const ALIAS_REFRESH: Duration = Duration::from_secs(5 * 60);
/// Opening Forwarding settings or a composer fetches them unless they
/// were fetched this recently.
pub(super) const ALIAS_REFRESH_SOON: Duration = Duration::from_secs(30);

/// A list built in the background: its messages, their layout, and what
/// they were built from.
type Listed = (Built, Option<Layout>, ListKey);

impl MailApp {
    /// The sidebar arrangement's entries: accounts, then aliases shown as accounts.
    pub(super) fn tree_ids(accounts: &[Account], forwarding: &[ForwardingAccount]) -> Vec<String> {
        accounts
            .iter()
            .map(|a| a.id.clone())
            .chain(fwd::separate_views(forwarding))
            .collect()
    }
    /// Works out what the open view lists; call when it or its aliases change.
    pub(super) fn update_scope(&mut self) {
        // A virtual folder draws on the accounts of its folders, whichever
        // the workspace shows: they were chosen.
        if let (Some(_), Some(within)) = (&self.account, &self.within) {
            self.scope = fwd::Scope {
                accounts: self
                    .accounts
                    .iter()
                    .filter(|a| within.iter().any(|f| f.account == a.id))
                    .map(|a| a.id.clone())
                    .collect(),
                ..fwd::Scope::default()
            };
            return;
        }
        self.scope = match &self.account {
            // All Accounts (and aliases delivered anywhere) draw only on the
            // workspace's accounts.
            Some(id) => fwd::scope(
                id,
                self.folder,
                &self.workspace_accounts(),
                &self.forwarding,
            ),
            None => fwd::Scope::default(),
        };
    }
    /// Whether the open view lists mail from `account`.
    pub(super) fn shows(&self, account: &str) -> bool {
        self.account.is_some() && self.scope.accounts.iter().any(|a| a == account)
    }
    /// Whether the open view lists exactly one mailbox, `account`, so its
    /// layout and placeholders apply.
    pub(super) fn shows_only(&self, account: &str) -> bool {
        self.account.is_some() && self.scope.accounts == [account]
    }
    /// Remembers the open mailbox, to open it again at the next launch.
    pub(super) fn save_place(&self) {
        let Some(account) = self.account.clone() else {
            return;
        };
        let place = Place {
            account,
            mailbox: self.mailbox(),
            subscriptions: self.subs_open,
            sender: self.subs_open.then(|| self.subs_sender.clone()).flatten(),
            reading: self.subs_open && self.subs_stream,
            waiting: self.waiting_open,
        };
        if let Ok(json) = serde_json::to_string(&place) {
            self.backend
                .store
                .set_preference_soon(PLACE_PREFERENCE, &json);
        }
    }
    /// The place saved last, when it can still be opened: its account,
    /// view or alias is still listed, and so is its mailbox.
    pub(super) fn saved_place(&self) -> Option<Place> {
        let place: Place =
            serde_json::from_str(&self.backend.store.preference(PLACE_PREFERENCE)?).ok()?;
        let id = place.account.as_str();
        if !self.place_exists(id, &place.mailbox) {
            return None;
        }
        // Subscriptions are listed per account and for All Accounts.
        let subscriptions_listed = !place.subscriptions || id == ALL_MAIL || !fwd::is_view(id);
        // So is Waiting For.
        let waiting_listed = !place.waiting || id == ALL_MAIL || !fwd::is_view(id);
        (subscriptions_listed && waiting_listed).then_some(place)
    }
    /// Whether mailbox `mailbox` of account or view `id` is listed in the
    /// sidebar, to be opened again.
    pub(super) fn place_exists(&self, id: &str, mailbox: &Mailbox) -> bool {
        let listed = if id == ALL_MAIL {
            self.shows_all_mail()
        } else if fwd::is_view(id) {
            fwd::separate_views(&self.forwarding)
                .iter()
                .any(|v| v == id)
        } else {
            self.accounts.iter().any(|a| a.id == id)
        };
        listed
            && self.in_workspace(id)
            && match mailbox {
                Mailbox::Standard(folder) if fwd::is_view(id) => {
                    Self::view_folders(id).contains(folder)
                }
                Mailbox::Standard(folder) => *folder != Folder::Other,
                Mailbox::Remote(name) => {
                    !fwd::is_view(id)
                        && self
                            .folders
                            .get(id)
                            .is_some_and(|folders| folders.iter().any(|f| &f.name == name))
                }
            }
    }
    /// Opens the place saved last; false when there is none to open.
    pub(super) fn restore_place(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(place) = self.saved_place() else {
            return false;
        };
        if place.subscriptions {
            self.open_subscriptions(place.account, w, cx);
            if let Some(sender) = place.sender {
                self.open_subscription(sender, cx);
            } else if place.reading {
                self.open_reading_stream(cx);
            }
        } else if place.waiting {
            self.open_waiting(place.account, w, cx);
        } else {
            self.open_mailbox(Some(place.account), place.mailbox, w, cx);
        }
        true
    }
    /// Whether `account` may only send as an alias (Forwarding settings).
    pub(super) fn requires_alias(&self, account: &str) -> bool {
        fwd::requires_alias(&self.forwarding, &self.accounts, account)
    }
    /// Accounts that may only send as an alias.
    pub(super) fn alias_only_accounts(&self) -> HashSet<String> {
        self.accounts
            .iter()
            .filter(|a| self.requires_alias(&a.id))
            .map(|a| a.id.clone())
            .collect()
    }
    /// For mail of a mailbox kept to its aliases, the alias that stands for
    /// the mailbox in `m`: the one it was sent as, or the one it came to.
    pub(super) fn mask_for(&self, m: &Mail) -> Option<Mask> {
        let a = self.accounts.iter().find(|a| a.id == m.account)?;
        if !self.requires_alias(&a.id) {
            return None;
        }
        let sent = m.folder == Folder::Sent || m.from.eq_ignore_ascii_case(&a.email);
        let alias = sent
            .then(|| fwd::sent_as(&m.from, &m.to, m.cc(), &self.forwarding, &self.alias_routes))
            .flatten()
            .or_else(|| {
                super::compose::alias_addressed(m, &fwd::sendable(&self.forwarding))
                    .map(|a| a.email.clone())
            })?;
        Some(Mask {
            address: a.email.clone(),
            alias_name: fwd::alias_name(&self.forwarding, &alias),
            alias,
            sent,
            contacts: self.reverse_contacts.clone(),
        })
    }
    /// A recipient list of `m` (To, Cc) with, for mail of a mailbox kept to
    /// its aliases, each known reverse alias shown as its contact.
    pub(super) fn unreversed<'a>(&self, m: &Mail, list: &'a str) -> std::borrow::Cow<'a, str> {
        match self.mask_for(m) {
            Some(k) => fwd::unreverse(list, &k.contacts).into_owned().into(),
            None => list.into(),
        }
    }
    /// Fetches, once a session, the contacts of the aliases whose reverse
    /// aliases `m` is addressed to but whose contacts aren't known, so they
    /// show in their place. Only mail of a mailbox kept to its aliases.
    pub(super) fn learn_contacts(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if cfg!(test) || self.mask_for(m).is_none() {
            return;
        }
        let wanted: HashSet<String> = [m.to.as_str(), m.cc()]
            .into_iter()
            .flat_map(|list| crate::sync::smtp::recipients(list).unwrap_or_default())
            .map(|(_, email)| email.trim().to_lowercase())
            .filter(|email| !self.reverse_contacts.contains_key(email))
            .filter_map(|email| self.alias_routes.get(&email).cloned())
            .collect();
        for alias in wanted {
            let Some((account, a)) = self
                .forwarding
                .iter()
                .filter(|f| f.service.has_contacts())
                .find_map(|f| {
                    let a = f
                        .aliases
                        .iter()
                        .find(|a| a.email.eq_ignore_ascii_case(&alias))?;
                    Some((f.clone(), a.clone()))
                })
            else {
                continue;
            };
            // Bounded: past this many, aliases are fetched again as read.
            if self.contacts_fetched.len() >= CONTACTS_FETCHED_KEPT
                && !self.contacts_fetched.contains(&alias)
            {
                self.contacts_fetched = HashSet::new();
            }
            if !self.contacts_fetched.insert(alias) {
                continue;
            }
            self.task(
                cx,
                move |b| fwd::learn_contacts(&b, &account, &a),
                |this, result, cx| {
                    if result.is_ok() {
                        this.reverse_contacts =
                            Arc::new(fwd::reverse_contacts(&this.backend.store));
                        cx.notify();
                    }
                },
            );
        }
    }
    /// The alias a sent message went out as, for mail in Sent.
    pub(super) fn sent_alias(&self, m: &Mail) -> Option<String> {
        if m.folder != Folder::Sent && self.folder != Folder::Sent {
            return None;
        }
        fwd::sent_as(&m.from, &m.to, m.cc(), &self.forwarding, &self.alias_routes)
    }
    pub(super) fn shows_all_mail(&self) -> bool {
        self.all_mail
            && self
                .accounts
                .iter()
                .filter(|a| self.in_workspace(&a.id))
                .count()
                > 1
    }
    /// Lists the open view from the cache: one mailbox as it is, with its
    /// placeholders, or several merged newest first.
    /// What a list read on the list thread needs to be made ready
    /// (`Readying`): the row pass's inputs as they are now (its epoch moved
    /// on where they changed), and the rows the window holds.
    pub(super) fn readying(&mut self, cx: &App) -> Readying {
        let query = Self::value(&self.search, cx).trim().to_owned();
        let sorter_used = self.shows_categories()
            || crate::manage::search::Search::parse(&query).wants_categories();
        let holding = self.control.holding(&chrono::Local::now());
        let inputs = self.pass_inputs(&query, sorter_used, holding.as_ref());
        self.take_pass_inputs(inputs.clone());
        let held: HashSet<Arc<str>> = self
            .messages
            .held_rows()
            .map(|(i, _)| self.messages.entries()[i].id.clone())
            .chain(
                self.selection
                    .iter()
                    .chain(&self.selected)
                    .map(|id| Arc::from(id.as_str())),
            )
            .collect();
        Readying {
            pass: Some((
                inputs,
                (self.passes.epoch, self.passes.query_epoch),
                self.sorting.sorter.clone(),
            )),
            held: Arc::new(held),
            newest: self.row_capacity / 2,
        }
    }
    pub(super) fn list_job(
        &self,
        mailbox: Mailbox,
        readying: Readying,
    ) -> impl FnOnce(Arc<Backend>) -> anyhow::Result<Listed> + Send + 'static {
        let accounts = self.scope.accounts.clone();
        let generation = self.load_generation;
        let key = mailbox.key();
        let waiting = self.waiting_open;
        let within = self.within.clone();
        // The list it replaces, shared: rows still as stored are taken
        // from it, not read again (`RowReuse`). Opening another mailbox
        // empties the list first, and reuses nothing.
        let previous = self.messages.reusable();
        move |b| {
            let reuse = RowReuse::new(&previous);
            drop(previous);
            // Read first: a change committed while listing makes the key
            // stale, so the next check builds the list again.
            let key = ListKey {
                generation,
                mailbox: key,
                accounts: accounts.clone(),
                revisions: accounts.iter().map(|id| b.list_revision(id)).collect(),
            };
            // Each row made ready as it's read, decrypted preview laid over:
            // only what the window keeps of it stays.
            let mut building = readying.building();
            let (parts, layout) = if waiting {
                // Waiting For: only the sent mail waited on.
                let sent = super::follow_up::waiting_list(&b, &accounts)?;
                let mut take = taking(&b, &mut building);
                (rows(sent).into_iter().map(&mut take).collect(), None)
            } else if let Some(within) = &within {
                // A virtual folder: its folders' mail alone.
                let mut all = Vec::new();
                for id in &accounts {
                    building.next_account();
                    let mut take = taking(&b, &mut building);
                    all.extend(listed_within(&b, id, within, &reuse, &mut take)?);
                }
                sort_parts(&mut all);
                (all, None)
            } else if let [id] = accounts.as_slice() {
                b.listed_into(id, &mailbox, &reuse, taking(&b, &mut building))?
            } else {
                let mut all = Vec::new();
                for id in &accounts {
                    building.next_account();
                    let take = taking(&b, &mut building);
                    let (parts, _) = b.listed_into(id, &mailbox, &reuse, take)?;
                    all.extend(parts.into_iter().filter(|(e, ..)| !e.pending()));
                }
                sort_parts(&mut all);
                all.shrink_to_fit();
                (all, None)
            };
            Ok((building.finish(parts), layout, key))
        }
    }
    /// Whether the listed messages are still what the cache holds for the
    /// open view, and if not, whose mail changed since they were listed.
    pub(super) fn list_freshness(&self) -> Freshness {
        let Some(k) = self.listed.as_ref().filter(|k| {
            k.generation == self.load_generation
                && k.mailbox == self.mailbox().key()
                && k.accounts == self.scope.accounts
        }) else {
            return Freshness::Unknown;
        };
        let changed: Vec<usize> = k
            .accounts
            .iter()
            .zip(&k.revisions)
            .enumerate()
            .filter(|(_, (id, revision))| self.backend.list_revision(id) != **revision)
            .map(|(i, _)| i)
            .collect();
        if changed.is_empty() {
            Freshness::Current
        } else {
            Freshness::Stale(changed)
        }
    }
    /// Lists `accounts`' part of a view of several, each newest first, to
    /// put in place of what the list holds of their mail.
    pub(super) fn account_lists_job(
        accounts: Vec<String>,
        mailbox: Mailbox,
        within: Option<Arc<[FolderRef]>>,
        previous: Vec<MailRow>,
        readying: Readying,
    ) -> impl FnOnce(Arc<Backend>) -> anyhow::Result<Vec<AccountList>> + Send + 'static {
        move |b| {
            let reuse = RowReuse::new(&previous);
            drop(previous);
            accounts
                .into_iter()
                .map(|id| {
                    let revision = b.list_revision(&id);
                    let mut building = readying.building();
                    let mut take = taking(&b, &mut building);
                    let parts = match &within {
                        Some(within) => listed_within(&b, &id, within, &reuse, &mut take)?,
                        None => b.listed_into(&id, &mailbox, &reuse, &mut take)?.0,
                    };
                    drop(take);
                    let mut parts: Vec<listed::Part> =
                        parts.into_iter().filter(|(e, ..)| !e.pending()).collect();
                    sort_parts(&mut parts);
                    Ok((id, revision, building.finish(parts)))
                })
                .collect()
        }
    }
    /// Puts rebuilt accounts' mail in place of what the list held of theirs,
    /// keeping everyone else's as it is. False, changing nothing, when the
    /// list is no longer the one the parts were listed for.
    pub(super) fn replace_account_lists(
        &mut self,
        generation: u64,
        parts: Vec<AccountList>,
        cx: &App,
    ) -> bool {
        let fits = generation == self.load_generation
            && self.listed.as_ref().is_some_and(|k| {
                k.generation == generation
                    && k.mailbox == self.mailbox().key()
                    && k.accounts == self.scope.accounts
                    && parts.iter().all(|(id, ..)| k.accounts.contains(id))
            });
        if !fits {
            return false;
        }
        let kept = self.list_place();
        let changed: HashSet<&str> = parts.iter().map(|(id, ..)| id.as_str()).collect();
        // The other accounts' messages as they are, rows held or not.
        let mut merged: Vec<listed::Part> = self
            .messages
            .take_parts()
            .into_iter()
            .filter(|(e, ..)| !changed.contains(e.account()))
            .collect();
        drop(changed);
        let mut revisions = Vec::new();
        let mut people: Vec<(String, String)> = Vec::new();
        for (id, revision, built) in parts {
            merged.extend(built.parts);
            people.extend(built.people.iter().cloned());
            revisions.push((id, revision));
        }
        // The accounts read again first, then everyone the list had.
        let mut seen = HashSet::new();
        people.extend(self.list_people.iter().flat_map(|p| p.iter().cloned()));
        people.retain(|(_, e)| seen.insert(e.to_lowercase()));
        people.truncate(MOST_PEOPLE);
        self.list_people = Some(Arc::new(people));
        merged.sort_by(|(a, ..), (b, ..)| b.date.cmp(&a.date).then_with(|| b.id.cmp(&a.id)));
        if let Some(key) = self.listed.as_mut() {
            for (id, revision) in revisions {
                if let Some(i) = key.accounts.iter().position(|a| *a == id) {
                    key.revisions[i] = revision;
                }
            }
        }
        self.install_listed(listed::Listed::from_parts(merged), kept, cx);
        true
    }
    /// Checks every mailbox the open view lists.
    pub(super) fn refresh_view(&mut self, cx: &mut Context<Self>) {
        if self.folder == Folder::Drafts {
            self.load_drafts(cx);
            return;
        }
        let mailbox = self.mailbox();
        for id in self.scope.accounts.clone() {
            if self.account_blocked(&id) {
                continue;
            }
            if let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() {
                self.sync_mailbox(a, mailbox.clone(), SYNC_WINDOW, cx);
            }
        }
    }
    /// Marks a view's mailbox read: All Accounts in each account, an alias's
    /// view only the messages sent to it.
    pub(super) fn mark_view_read(
        &mut self,
        view: String,
        mailbox: Mailbox,
        cx: &mut Context<Self>,
    ) {
        let scope = fwd::scope(&view, mailbox.folder(), &self.accounts, &self.forwarding);
        if !scope.filters() {
            for id in scope.accounts {
                self.mark_all_read(id, mailbox.clone(), cx);
            }
            return;
        }
        if self.account.as_ref() == Some(&view) && self.mailbox() == mailbox {
            // The list's verdicts tell what the view's aliases let in, where
            // they were worked out for its scope; else each row decides.
            let judged = self
                .passes
                .inputs
                .as_ref()
                .is_some_and(|i| i.scope == scope)
                && (0..self.messages.len())
                    .all(|i| self.messages.verdict(i).epoch == self.passes.epoch);
            if judged {
                let searched = self.searched();
                self.messages.mark_read_where(|_, v| v.admitted(), searched);
            } else {
                // The rows held at once; the rest once the store has told
                // which they are (below), not every row read to find them.
                self.messages
                    .update_held_where(|m| m.unread && scope.admits(m), |m| m.unread = false);
            }
            self.filter(cx);
        }
        let generation = self.load_generation;
        let accounts: Vec<Account> = self
            .accounts
            .iter()
            .filter(|a| scope.accounts.contains(&a.id))
            .cloned()
            .collect();
        for a in accounts {
            let (scope, mailbox, id) = (scope.clone(), mailbox.clone(), a.id.clone());
            self.task(
                cx,
                move |b| {
                    // The unread alone (from the `unread` index), not the
                    // whole mailbox read to find them.
                    let unread: Vec<Mail> = b
                        .store
                        .unread_summaries(&a.id, mailbox)?
                        .into_iter()
                        .filter(|m| scope.admits(m))
                        .collect();
                    if unread.is_empty() {
                        return Ok(HashSet::new());
                    }
                    b.change_many(&a, &unread, Change::Read(true))?;
                    Ok(unread.into_iter().map(|m| m.id).collect())
                },
                move |this, result: anyhow::Result<HashSet<String>>, cx| {
                    this.account_result(&id, IssueSource::Change, &result, cx);
                    this.refresh_counts(cx);
                    match result {
                        // What the list still shows unread of them (its
                        // rows not held), read now: by entry alone.
                        Ok(read) if !read.is_empty() && generation == this.load_generation => {
                            let searched = this.searched();
                            this.messages
                                .mark_read_where(|e, _| read.contains(&*e.id), searched);
                            this.filter(cx);
                            cx.notify();
                        }
                        Ok(_) => {}
                        Err(_) => this.reload_cached(cx),
                    }
                },
            );
        }
    }

    /// A view's name, what its tooltip says, and its icon.
    pub(super) fn view_title(&self, id: &str) -> Option<(String, String, &'static str)> {
        if id == ALL_MAIL {
            return Some((
                t!("views-all-accounts").into(),
                t!("views-mail-from-every-account").into(),
                "inboxes",
            ));
        }
        let (f, alias) = fwd::find_alias(&self.forwarding, id)?;
        let into = f
            .deliver_to
            .as_ref()
            .and_then(|d| self.accounts.iter().find(|a| &a.id == d))
            .map(|a| a.email.clone());
        Some((
            alias.email.clone(),
            match into {
                Some(email) => t!(
                    "views-alias-forwards-to",
                    label = f.service.label(),
                    email = email
                ),
                None => t!("views-alias", label = f.service.label()),
            },
            "alias",
        ))
    }
    pub(super) fn view_folders(id: &str) -> &'static [Folder] {
        if id == ALL_MAIL {
            &Folder::ALL
        } else {
            &ALIAS_FOLDERS
        }
    }
    pub(super) fn view_entries(&self, id: &str) -> Vec<Entry> {
        let id = id.to_owned();
        let mut entries = vec![
            entry(
                t!("views-refresh"),
                "refresh",
                Action::RefreshAccount(id.clone()),
            ),
            entry(
                t!("views-mark-inbox-as-read"),
                "mail-open",
                Action::MarkAllRead(id.clone(), Folder::Inbox.into()),
            ),
            Entry::Separator,
            entry(
                if self.collapsed.contains(&id) {
                    t!("views-expand")
                } else {
                    t!("views-collapse")
                },
                "chevron-down",
                Action::ToggleAccount(id.clone()),
            ),
        ];
        if id == ALL_MAIL {
            entries.push(entry(
                t!("views-hide-all-accounts"),
                "eye-off",
                Action::SetAllMail(false),
            ));
        } else if let Some((f, alias)) = fwd::find_alias(&self.forwarding, &id) {
            entries.push(entry(
                t!("views-copy-address"),
                "copy",
                Action::CopyText(alias.email.clone()),
            ));
            entries.push(entry(
                t!("views-forwarding-settings"),
                "settings",
                Action::SettingsPage(Page::Forwarding),
            ));
            entries.push(Entry::Separator);
            entries.push(entry(
                t!("views-show-in-mailbox"),
                "inbox",
                Action::SetAliasDisplay(f.id.clone(), alias.id.clone(), AliasDisplay::Included),
            ));
        }
        entries
    }
    /// A view's mark: its icon on a soft circle.
    pub(super) fn view_mark(&self, icon: &'static str, size: f32, current: bool) -> Div {
        let c = self.colors();
        div()
            .size(px(size))
            .flex_shrink_0()
            .rounded_full()
            .bg(rgb(if current { c.accent } else { c.soft }))
            .flex()
            .items_center()
            .justify_center()
            .child(icon_el(
                icon,
                size * 0.62,
                if current { c.on_accent } else { c.accent },
            ))
    }
    /// All Accounts or an alias in the expanded sidebar, like an account.
    pub(super) fn view_block(
        &self,
        id: &str,
        depth: usize,
        row: &Cell<usize>,
        movable: bool,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let c = self.colors();
        let (name, tip, icon) = self.view_title(id)?;
        let open = self.open(id);
        let entries = self.view_entries(id);
        let inbox_unread = self.unread_for(id, &Folder::Inbox.into());
        let current = self.account.as_deref() == Some(id);
        let header = div()
            .id(SharedString::from(format!("account-{id}")))
            .debug_selector({
                let id = id.to_owned();
                move || format!("account-{id}")
            })
            .relative()
            .h(px(34.))
            .px_2()
            .rounded(px(radius_sm()))
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .when(current, |d| {
                d.bg(rgb(if open { c.surface } else { c.soft })).child(
                    div()
                        .absolute()
                        .left(px(-6.))
                        .top(px(9.))
                        .w(px(3.))
                        .h(px(16.))
                        .rounded_full()
                        .bg(rgb(c.accent)),
                )
            })
            .hover(move |s| s.bg(rgb(if current { c.soft } else { c.surface })))
            .child(self.chevron(id, open))
            .child(
                div()
                    .rounded_full()
                    .border_2()
                    .border_color(rgb(if current { c.accent } else { c.bg }))
                    .child(self.view_mark(icon, 20., false)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(if current { c.text } else { c.muted }))
                    .child(name),
            )
            .when(!open && inbox_unread > 0, |d| {
                d.child(
                    div()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(fmt_count(inbox_unread)),
                )
            })
            .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
            .on_click(cx.listener({
                let id = id.to_owned();
                move |this, _, w, cx| this.handle(Action::ToggleAccount(id.clone()), w, cx)
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    this.open_menu(e.position, entries.clone(), cx)
                }),
            );
        let mut block = if movable {
            let header = self.draggable(header, id, cx);
            self.block(id, 0., cx)
                .id(SharedString::from(format!("block-{id}")))
                .on_drag_move(cx.listener({
                    let id = id.to_owned();
                    move |this, e: &DragMoveEvent<Dragged>, _, cx| {
                        this.on_hover_row(&id, e, depth > 0, cx)
                    }
                }))
                .child(self.stagger(header, Self::next_row(row)))
        } else {
            div()
                .mt(px(4.))
                .flex()
                .flex_col()
                .id(SharedString::from(format!("block-{id}")))
                .child(self.stagger(header, Self::next_row(row)))
        };
        if open {
            // All Accounts' Summary comes right after its Inbox.
            let summary = id == ALL_MAIL;
            for (index, folder) in Self::view_folders(id).iter().enumerate() {
                let nav = self.nav_row(
                    id,
                    (*folder).into(),
                    folder.label().into(),
                    folder_icon(*folder),
                    0.,
                    cx,
                );
                let place = index + 1 + usize::from(summary && index > 0);
                block = block.child(self.reveal(
                    id,
                    div().child(self.stagger(nav, Self::next_row(row))),
                    place,
                ));
                if summary && *folder == Folder::Inbox {
                    let nav = self.summary_nav(id, cx);
                    block = block.child(self.reveal(
                        id,
                        div().child(self.stagger(nav, Self::next_row(row))),
                        2,
                    ));
                }
            }
            if id == ALL_MAIL {
                let nav = self.subscriptions_nav(id, cx);
                block = block.child(self.reveal(
                    id,
                    div().child(self.stagger(nav, Self::next_row(row))),
                    Self::view_folders(id).len() + 2,
                ));
                let nav = self.reading_nav(id, cx);
                block = block.child(self.reveal(
                    id,
                    div().child(self.stagger(nav, Self::next_row(row))),
                    Self::view_folders(id).len() + 3,
                ));
                if let Some(nav) = self.waiting_nav(id, cx) {
                    block = block.child(self.reveal(
                        id,
                        div().child(self.stagger(nav, Self::next_row(row))),
                        Self::view_folders(id).len() + 4,
                    ));
                }
            }
        }
        // All Accounts stands apart from the accounts below it.
        if !movable {
            block = block.child(div().mt(px(6.)).mx_2().h(px(1.)).bg(rgb(c.border)));
        }
        Some(block.into_any_element())
    }
    /// All Accounts or an alias in the collapsed sidebar.
    pub(super) fn rail_view(
        &self,
        id: &str,
        row: &Cell<usize>,
        movable: bool,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let c = self.colors();
        let (name, _, icon) = self.view_title(id)?;
        let current = self.account.as_deref() == Some(id);
        let open = self.open(id);
        let entries = self.view_entries(id);
        let unread = self.unread_for(id, &Folder::Inbox.into());
        let button = self
            .rail_button(
                format!("rail-account-{id}"),
                name,
                div()
                    .relative()
                    .rounded_full()
                    .border_2()
                    .border_color(rgb(if current { c.accent } else { c.bg }))
                    .child(self.view_mark(icon, 24., false))
                    .when(!open && unread > 0, |d| {
                        d.child(
                            div()
                                .absolute()
                                .top(px(-2.))
                                .right(px(-2.))
                                .size(px(8.))
                                .rounded_full()
                                .border_1()
                                .border_color(rgb(c.bg))
                                .bg(rgb(c.accent)),
                        )
                    })
                    .into_any_element(),
                current && !open,
                Action::ToggleAccount(id.to_owned()),
                cx,
            )
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    this.open_menu(e.position, entries.clone(), cx)
                }),
            );
        let mut block = if movable {
            let button = self.draggable(button, id, cx);
            self.block(id, -4., cx)
                .id(SharedString::from(format!("rail-block-{id}")))
                .on_drag_move(cx.listener({
                    let id = id.to_owned();
                    move |this, e: &DragMoveEvent<Dragged>, _, cx| {
                        this.on_hover_row(&id, e, false, cx)
                    }
                }))
                .items_center()
                .gap_1()
                .child(self.stagger(button, Self::next_row(row)))
        } else {
            div()
                .id(SharedString::from(format!("rail-block-{id}")))
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .child(self.stagger(button, Self::next_row(row)))
        };
        if open {
            let summary = id == ALL_MAIL;
            for (index, folder) in Self::view_folders(id).iter().enumerate() {
                let mailbox: Mailbox = (*folder).into();
                let active = current
                    && self.mailbox() == mailbox
                    && !self.subs_open
                    && !self.summary_open
                    && !self.waiting_open;
                let count = self.unread_for(id, &mailbox);
                let button = self.rail_button(
                    format!("rail-{id}-{}", folder.key()),
                    if count > 0 {
                        t!(
                            "views-unread",
                            label = folder.label(),
                            shown = fmt_count(count),
                            count = count
                        )
                    } else {
                        folder.label().into()
                    },
                    div()
                        .relative()
                        .child(icon_el(
                            folder_icon(*folder),
                            17.,
                            if active { c.accent } else { c.muted },
                        ))
                        .when(count > 0, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .top(px(-2.))
                                    .right(px(-3.))
                                    .size(px(7.))
                                    .rounded_full()
                                    .bg(rgb(c.accent)),
                            )
                        })
                        .into_any_element(),
                    active,
                    Action::OpenMailbox(id.to_owned(), mailbox),
                    cx,
                );
                block = block.child(self.reveal(
                    id,
                    div().child(self.stagger(button, Self::next_row(row))),
                    index + usize::from(summary && index > 0),
                ));
                if summary && *folder == Folder::Inbox {
                    let button = self.summary_rail(id, cx);
                    block = block.child(self.reveal(
                        id,
                        div().child(self.stagger(button, Self::next_row(row))),
                        1,
                    ));
                }
            }
            if id == ALL_MAIL {
                let button = self.subscriptions_rail(id, cx);
                block = block.child(self.reveal(
                    id,
                    div().child(self.stagger(button, Self::next_row(row))),
                    Self::view_folders(id).len() + 1,
                ));
                let button = self.reading_rail(id, cx);
                block = block.child(self.reveal(
                    id,
                    div().child(self.stagger(button, Self::next_row(row))),
                    Self::view_folders(id).len() + 2,
                ));
                if let Some(button) = self.waiting_rail(id, cx) {
                    block = block.child(self.reveal(
                        id,
                        div().child(self.stagger(button, Self::next_row(row))),
                        Self::view_folders(id).len() + 3,
                    ));
                }
            }
        }
        if !movable {
            block = block.child(div().h(px(1.)).w(px(28.)).my_1().bg(rgb(c.border)));
        }
        Some(block.into_any_element())
    }

    pub(super) fn set_all_mail(&mut self, on: bool, cx: &mut Context<Self>) {
        self.all_mail = on;
        self.backend
            .store
            .set_preference_soon(fwd::ALL_MAIL_PREFERENCE, if on { "true" } else { "false" });
        self.views_changed(cx);
    }
    /// After aliases, services or All Accounts change: saves them, updates the
    /// sidebar, and leaves a view that is no longer listed.
    pub(super) fn views_changed(&mut self, cx: &mut Context<Self>) {
        if let Err(e) = fwd::save(&self.backend.store, &self.forwarding) {
            self.notice(format!("{e:#}"), true, cx);
        }
        self.views_moved(cx);
    }
    /// After the views the sidebar lists changed (aliases, All Accounts, the
    /// workspace on): updates the sidebar, and leaves a view that is no
    /// longer listed.
    pub(super) fn views_moved(&mut self, cx: &mut Context<Self>) {
        self.sync_tree();
        let gone = match self.account.as_deref() {
            Some(ALL_MAIL) => !self.shows_all_mail(),
            Some(id) if fwd::is_view(id) => {
                !fwd::separate_views(&self.forwarding)
                    .iter()
                    .any(|v| v == id)
                    || !self.in_workspace(id)
            }
            // An account the workspace on hides.
            Some(id) => !self.in_workspace(id),
            _ => false,
        };
        if gone {
            self.html_view.update(cx, |view, cx| view.clear(cx));
            self.account = self.first_account();
            self.folder = Folder::Inbox;
            self.remote.clear();
            self.selected = None;
            self.selection.clear();
            self.messages.clear();
            self.visible.clear();
            self.layout = None;
            self.load_generation += 1;
            self.update_scope();
            self.filter(cx);
            self.reload_cached(cx);
            self.refresh(cx);
        } else {
            let before = self.scope.clone();
            self.update_scope();
            if self.scope.accounts != before.accounts {
                self.reload_cached(cx);
                self.refresh(cx);
            }
            self.filter(cx);
        }
        self.refresh_counts(cx);
        self.update_composer_aliases(cx);
        cx.notify();
    }
    /// Changes a service account here (not at the service) and saves it.
    pub(super) fn edit_forwarding(
        &mut self,
        id: &str,
        change: impl FnOnce(&mut ForwardingAccount),
        cx: &mut Context<Self>,
    ) {
        if let Some(f) = self.forwarding.iter_mut().find(|f| f.id == id) {
            change(f);
            self.views_changed(cx);
        }
    }
    /// A removed mailbox no longer receives any service's aliases.
    pub(super) fn forget_mailbox(&mut self, id: &str) {
        let mut changed = false;
        for f in &mut self.forwarding {
            if f.deliver_to.as_deref() == Some(id) {
                f.deliver_to = None;
                changed = true;
            }
        }
        if changed {
            let _ = fwd::save(&self.backend.store, &self.forwarding);
        }
    }
    pub(super) fn connect_forwarding(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // Proton's own aliases, in a build with a Pass registration: a
        // sign-in to Proton Pass first, step by step as Proton Mail's.
        if self.fwd_service == ForwardingService::Proton && crate::sync::proton::pass_sign_in() {
            self.continue_pass_sign_in(w, cx);
            return;
        }
        if !self.fwd_busy.insert("connect".into()) {
            return;
        }
        let service = self.fwd_service;
        let key = Self::value(&self.fwd_key, cx);
        let server = Self::value(&self.fwd_server, cx);
        let accounts = self.accounts.clone();
        // Proton's own aliases come with a Proton account's sign-in, and
        // Pass's extra password where the account has one.
        let proton = self.forwarding_proton_account().cloned();
        let sign_in = fwd::ProtonSignIn {
            pass: None,
            extra_password: zeroize::Zeroizing::new(Self::value(&self.fwd_pass_password, cx)),
        };
        self.fwd_error = None;
        self.task(
            cx,
            move |b| match service {
                ForwardingService::Proton => {
                    let account = proton.ok_or_else(|| {
                        anyhow::anyhow!(t!("views-sign-in-to-proton-directly-first"))
                    })?;
                    fwd::connect_proton(&b, &account, &accounts, &sign_in)
                }
                _ => fwd::connect(service, &server, &key, &accounts),
            },
            move |this, result, cx| this.forwarding_connected(result, cx),
        );
        // The key is not kept in the field once sent, nor the password.
        Self::set(&self.fwd_key, "", w, cx);
        Self::set(&self.fwd_pass_password, "", w, cx);
    }
    /// Fastmail's Masked Email through a JMAP account's own session.
    pub(super) fn connect_fastmail_account(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(account) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if !self.fwd_busy.insert("connect".into()) {
            return;
        }
        self.fwd_error = None;
        self.task(
            cx,
            move |b| fwd::connect_jmap_account(&b, &account),
            move |this, result, cx| this.forwarding_connected(result, cx),
        );
    }
    /// A service just connected, or why it couldn't be.
    fn forwarding_connected(
        &mut self,
        result: anyhow::Result<ForwardingAccount>,
        cx: &mut Context<Self>,
    ) {
        self.fwd_busy.remove("connect");
        match result {
            Ok(account) => {
                let count = account.aliases.len();
                self.notice(
                    t!(
                        "views-connected-alias",
                        label = account.service.label(),
                        count = count
                    ),
                    false,
                    cx,
                );
                self.fwd_adding = false;
                self.fwd_open.insert(account.id.clone());
                self.forwarding.push(account);
                self.views_changed(cx);
            }
            Err(e) => self.fwd_error = Some(format!("{e:#}")),
        }
    }
    /// Whether the Forwarding add form is signing in to Proton Pass, so
    /// Enter in the shared sign-in fields continues it.
    pub(super) fn pass_form_active(&self) -> bool {
        self.fwd_adding
            && self.fwd_service == ForwardingService::Proton
            && crate::sync::proton::pass_sign_in()
            && !matches!(self.modal, Some(Modal::Connect | Modal::Reconnect(_)))
    }
    /// The next step of the Proton Pass sign-in: the password (with the
    /// account picked), then whatever Proton asks for, as signing in to
    /// Proton Mail does (`proton_continue`, `start_proton`).
    fn continue_pass_sign_in(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.connecting || self.fwd_busy.contains("connect") {
            return;
        }
        self.fwd_error = None;
        if self.proton_stage.is_some() && self.fwd_pass_login.is_some() {
            self.proton_continue(None, cx);
            return;
        }
        let Some(account) = self.forwarding_proton_account().cloned() else {
            self.fwd_error = Some(t!("views-sign-in-to-proton-directly-first").into());
            return;
        };
        let password = Self::value(&self.form[PASSWORD], cx);
        if password.is_empty() {
            self.notice(t!("proton-login-enter-your-proton-password"), true, cx);
            return;
        }
        // Neither password stays in its field once sent.
        self.fwd_pending_extra = zeroize::Zeroizing::new(Self::value(&self.fwd_pass_password, cx));
        Self::set(&self.form[PASSWORD], "", w, cx);
        Self::set(&self.fwd_pass_password, "", w, cx);
        for i in [TOTP, MAILBOX_PASSWORD, KEY_PIN] {
            Self::set(&self.form[i], "", w, cx);
        }
        self.fwd_pass_login = Some(account.id.clone());
        self.start_proton(None, cx, move |b, cancel| {
            b.proton_pass_begin(&account, password, cancel)
        });
    }
    /// Lists Proton's aliases with the Proton Pass session just signed in.
    pub(super) fn connect_proton_aliases(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.fwd_pass_login.take() else {
            return;
        };
        let Some(account) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if !self.fwd_busy.insert("connect".into()) {
            return;
        }
        let accounts = self.accounts.clone();
        let extra = std::mem::take(&mut self.fwd_pending_extra);
        self.task(
            cx,
            move |b| {
                let sign_in = fwd::ProtonSignIn {
                    pass: b.take_proton_pass_session(&account.id),
                    extra_password: extra,
                };
                fwd::connect_proton(&b, &account, &accounts, &sign_in)
            },
            move |this, result, cx| this.forwarding_connected(result, cx),
        );
    }
    /// The Proton account whose own aliases the add form would list: the
    /// one picked, else the first not listed yet.
    pub(super) fn forwarding_proton_account(&self) -> Option<&Account> {
        let open = fwd::proton_accounts(&self.forwarding, &self.accounts);
        self.fwd_proton
            .as_ref()
            .and_then(|id| open.iter().find(|a| &a.id == id))
            .or(open.first())
            .copied()
    }
    /// Fetches a service's aliases again. `quiet` ones (made by Picacho on
    /// its own) don't report failures.
    pub(super) fn refresh_aliases(&mut self, id: String, quiet: bool, cx: &mut Context<Self>) {
        let Some(account) = self.forwarding.iter().find(|f| f.id == id).cloned() else {
            return;
        };
        if !self.fwd_busy.insert(id.clone()) {
            return;
        }
        self.fwd_refreshed
            .insert(id.clone(), std::time::Instant::now());
        self.task(
            cx,
            move |b| fwd::refresh(&b, &account),
            move |this, result, cx| {
                this.fwd_busy.remove(&id);
                match result {
                    Ok(fresh) => {
                        let Some(f) = this.forwarding.iter_mut().find(|f| f.id == id) else {
                            return;
                        };
                        let mut changed = false;
                        if let Some(mailboxes) = fresh.mailboxes
                            && f.mailboxes != mailboxes
                        {
                            f.mailboxes = mailboxes;
                            changed = true;
                        }
                        if f.aliases != fresh.aliases {
                            f.aliases = fresh.aliases;
                            changed = true;
                        }
                        if changed {
                            this.views_changed(cx);
                        }
                    }
                    Err(e) if quiet => this.note_pass_sign_in(&id, &e),
                    Err(e) => {
                        this.note_pass_sign_in(&id, &e);
                        this.notice(format!("{e:#}"), true, cx)
                    }
                }
            },
        );
    }
    /// Fetches every service's aliases again unless that was done within
    /// `within`: they can be made, changed or deleted outside Picacho.
    pub(super) fn refresh_aliases_due(&mut self, within: Duration, cx: &mut Context<Self>) {
        // Tests have no services or keychain to ask.
        if cfg!(test) {
            return;
        }
        let now = std::time::Instant::now();
        let due: Vec<String> = self
            .forwarding
            .iter()
            .map(|f| f.id.clone())
            .filter(|id| {
                self.fwd_refreshed
                    .get(id)
                    .is_none_or(|t| now.duration_since(*t) >= within)
            })
            .collect();
        for id in due {
            self.refresh_aliases(id, true, cx);
        }
    }
    pub(super) fn remove_forwarding(&mut self, id: String, cx: &mut Context<Self>) {
        if self.fwd_confirm.as_deref() != Some(&id) {
            self.fwd_confirm = Some(id);
            return;
        }
        self.fwd_confirm = None;
        if let Some(i) = self.forwarding.iter().position(|f| f.id == id) {
            let f = self.forwarding.remove(i);
            fwd::forget(&f);
            self.views_changed(cx);
        }
    }
    pub(super) fn create_alias(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(account) = self.forwarding.iter().find(|f| f.id == id).cloned() else {
            return;
        };
        if self.fwd_busy.contains(&id) {
            return;
        }
        let domain = self.alias_domain(&id).cloned();
        let prefix = fwd::clean_prefix(&Self::value(&self.fwd_prefix, cx));
        let typed = !Self::value(&self.fwd_prefix, cx).trim().is_empty();
        if typed && prefix.is_empty() {
            self.notice(t!("views-use-letters-numbers-dots-dashes-or"), true, cx);
            return;
        }
        let new = fwd::NewAlias {
            prefix: if domain.as_ref().is_none_or(|d| d.custom_prefix) {
                prefix
            } else {
                String::new()
            },
            domain: domain.map(|d| d.suffix),
            format: self.fwd_format,
            note: Self::value(&self.fwd_note, cx).trim().to_owned(),
            mailbox: self
                .fwd_mailbox
                .as_ref()
                .and_then(|m| self.accounts.iter().find(|a| &a.id == m))
                .map(|a| a.email.clone()),
        };
        self.fwd_busy.insert(id.clone());
        self.task(
            cx,
            move |b| fwd::create(&b, &account, &new),
            move |this, result, cx| {
                this.fwd_busy.remove(&id);
                match result {
                    Ok(alias) => {
                        cx.write_to_clipboard(ClipboardItem::new_string(alias.email.clone()));
                        this.notice(t!("views-created-copied", email = alias.email), false, cx);
                        if let Some(f) = this.forwarding.iter_mut().find(|f| f.id == id) {
                            f.aliases.insert(0, alias);
                        }
                        this.fwd_creating = None;
                        let _ = fwd::save(&this.backend.store, &this.forwarding);
                        this.update_composer_aliases(cx);
                    }
                    Err(e) => {
                        this.note_pass_sign_in(&id, &e);
                        this.notice(format!("{e:#}"), true, cx)
                    }
                }
            },
        );
    }
    /// Opens a service's new alias form, empty, for an alias forwarding to
    /// `mailbox`, and lists the domains it can use.
    pub(super) fn open_alias_form(
        &mut self,
        id: String,
        mailbox: Option<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(service) = self
            .forwarding
            .iter()
            .find(|f| f.id == id)
            .map(|f| f.service)
        else {
            return;
        };
        self.fwd_creating = Some(id.clone());
        self.fwd_domain = None;
        self.fwd_format = None;
        self.fwd_mailbox = mailbox;
        Self::set(&self.fwd_prefix, "", w, cx);
        Self::set(&self.fwd_note, "", w, cx);
        let first = if service == ForwardingService::FirefoxRelay {
            self.fwd_note.clone()
        } else {
            self.fwd_prefix.clone()
        };
        match self.settings_window {
            Some(handle) if handle.window_id() != w.window_handle().window_id() => {
                let _ = handle.update(cx, |_, w, cx| first.update(cx, |s, cx| s.focus(w, cx)));
            }
            _ => first.update(cx, |s, cx| s.focus(w, cx)),
        }
        if !matches!(self.fwd_options.get(&id), Some(Ok(_))) {
            self.load_alias_options(id, cx);
        }
    }
    pub(super) fn load_alias_options(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(account) = self.forwarding.iter().find(|f| f.id == id).cloned() else {
            return;
        };
        let busy = format!("options:{id}");
        if !self.fwd_busy.insert(busy.clone()) {
            return;
        }
        self.task(
            cx,
            move |b| fwd::options(&b, &account),
            move |this, result, cx| {
                this.fwd_busy.remove(&busy);
                this.fwd_options
                    .insert(id, result.map_err(|e| format!("{e:#}")));
                cx.notify();
            },
        );
    }
    /// From a composer's From menu: Forwarding settings, open at the
    /// service's new alias form for `mailbox`.
    pub(super) fn new_alias_for(
        &mut self,
        id: String,
        mailbox: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.settings_scroll.set_offset(point(px(0.), px(0.)));
        self.page = Page::Forwarding;
        if !self.reveal_settings_window(cx) {
            if self.modal != Some(Modal::Settings) {
                self.modal = Some(Modal::Settings);
                self.anim += 1;
            }
            w.activate_window();
        }
        self.fwd_adding = false;
        self.fwd_open.insert(id.clone());
        self.open_alias_form(id, Some(mailbox), w, cx);
    }
    /// Applies a new alias form asked for by a composer that was restored
    /// after Undo (its subscription has no window).
    pub(super) fn apply_pending_new_alias(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if let Some((id, mailbox)) = self.pending_new_alias.take() {
            self.new_alias_for(id, mailbox, w, cx);
        }
    }
    /// Gives open composers the aliases they can send as now.
    pub(super) fn update_composer_aliases(&mut self, cx: &mut Context<Self>) {
        let aliases = fwd::sendable(&self.forwarding);
        let services = Self::alias_services(&self.forwarding);
        let alias_only = self.alias_only_accounts();
        for composer in &self.composers {
            composer.update(cx, |c, cx| {
                c.set_forwarding(aliases.clone(), services.clone(), alias_only.clone());
                cx.notify();
            });
        }
    }
    /// Services that can make aliases to send as: (service, the mailbox it
    /// forwards to, if one).
    pub(super) fn alias_services(
        forwarding: &[ForwardingAccount],
    ) -> Vec<(String, fwd::ForwardingService, Option<String>)> {
        forwarding
            .iter()
            .filter(|f| f.service.can_send())
            .map(|f| (f.id.clone(), f.service, f.deliver_to.clone()))
            .collect()
    }
    /// The domain the new alias form will use: the chosen one, else the
    /// service's default.
    pub(super) fn alias_domain(&self, id: &str) -> Option<&fwd::AliasDomain> {
        let Some(Ok(options)) = self.fwd_options.get(id) else {
            return None;
        };
        self.fwd_domain
            .as_ref()
            .and_then(|s| options.domains.iter().find(|d| &d.suffix == s))
            .or(options.domains.first())
    }
    /// The domains a service offers, grouped: the person's own, then
    /// premium, then free.
    pub(super) fn domain_entries(&self, id: &str) -> Vec<Entry> {
        let Some(Ok(options)) = self.fwd_options.get(id) else {
            return vec![];
        };
        let chosen = self.alias_domain(id).map(|d| d.suffix.clone());
        let mut entries = vec![];
        for kinds in [
            &[fwd::DomainKind::Custom, fwd::DomainKind::Username][..],
            &[fwd::DomainKind::Premium],
            &[fwd::DomainKind::Shared],
        ] {
            let group: Vec<&fwd::AliasDomain> = options
                .domains
                .iter()
                .filter(|d| kinds.contains(&d.kind))
                .collect();
            if group.is_empty() {
                continue;
            }
            if !entries.is_empty() {
                entries.push(Entry::Separator);
            }
            entries.extend(group.into_iter().map(|d| {
                checked(
                    format!("{} · {}", d.suffix, d.kind.label()),
                    chosen.as_ref() == Some(&d.suffix),
                    Action::SetAliasDomain(d.suffix.clone()),
                )
            }));
        }
        entries
    }
    /// Ways to fill the prefix: the service's suggestion, or random.
    pub(super) fn prefix_entries(&self, id: &str) -> Vec<Entry> {
        let mut entries = vec![];
        if let Some(Ok(options)) = self.fwd_options.get(id)
            && !options.prefix_suggestion.is_empty()
        {
            entries.push(entry(
                t!(
                    "views-suggested",
                    prefix_suggestion = options.prefix_suggestion
                ),
                "star",
                Action::SetAliasPrefix(options.prefix_suggestion.clone()),
            ));
            entries.push(Entry::Separator);
        }
        entries.extend(
            fwd::AliasFormat::ALL
                .into_iter()
                .map(|format| entry(format.label(), "refresh", Action::RandomPrefix(format))),
        );
        entries
    }
    /// SimpleLogin takes the prefix as given, so a random one is made here
    /// and can be edited; addy.io makes its own, so the field is cleared.
    pub(super) fn random_prefix(
        &mut self,
        format: fwd::AliasFormat,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let service = self
            .fwd_creating
            .as_ref()
            .and_then(|id| self.forwarding.iter().find(|f| &f.id == id))
            .map(|f| f.service);
        if service.is_some_and(|s| s.takes_prefix()) {
            self.fwd_format = None;
            Self::set(&self.fwd_prefix, fwd::random_prefix(format), w, cx);
        } else {
            self.fwd_format = Some(format);
            Self::set(&self.fwd_prefix, "", w, cx);
        }
    }
    pub(super) fn set_alias_enabled(
        &mut self,
        id: String,
        alias_id: String,
        on: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(account) = self.forwarding.iter().find(|f| f.id == id).cloned() else {
            return;
        };
        let Some(alias) = account.aliases.iter().find(|a| a.id == alias_id).cloned() else {
            return;
        };
        let busy = format!("{id}:{alias_id}");
        if !self.fwd_busy.insert(busy.clone()) {
            return;
        }
        // Shown at once; put back if the service refuses.
        self.set_alias_flag(&id, &alias_id, on);
        self.task(
            cx,
            move |b| fwd::set_enabled(&b, &account, &alias, on),
            move |this, result, cx| {
                this.fwd_busy.remove(&busy);
                if let Err(e) = result {
                    this.set_alias_flag(&id, &alias_id, !on);
                    this.note_pass_sign_in(&id, &e);
                    this.notice(format!("{e:#}"), true, cx);
                }
                let _ = fwd::save(&this.backend.store, &this.forwarding);
            },
        );
    }
    fn set_alias_flag(&mut self, id: &str, alias: &str, on: bool) {
        if let Some(a) = self
            .forwarding
            .iter_mut()
            .find(|f| f.id == id)
            .and_then(|f| f.aliases.iter_mut().find(|a| a.id == alias))
        {
            a.enabled = on;
        }
    }
    pub(super) fn delete_alias(&mut self, id: String, alias_id: String, cx: &mut Context<Self>) {
        let busy = format!("{id}:{alias_id}");
        if self.fwd_confirm.as_deref() != Some(&busy) {
            self.fwd_confirm = Some(busy);
            return;
        }
        self.fwd_confirm = None;
        let Some(account) = self.forwarding.iter().find(|f| f.id == id).cloned() else {
            return;
        };
        let Some(alias) = account.aliases.iter().find(|a| a.id == alias_id).cloned() else {
            return;
        };
        if !self.fwd_busy.insert(busy.clone()) {
            return;
        }
        self.task(
            cx,
            move |b| fwd::delete(&b, &account, &alias),
            move |this, result, cx| {
                this.fwd_busy.remove(&busy);
                match result {
                    Ok(()) => {
                        if let Some(f) = this.forwarding.iter_mut().find(|f| f.id == id) {
                            f.aliases.retain(|a| a.id != alias_id);
                        }
                        this.views_changed(cx);
                        this.notice(t!("views-alias-deleted"), false, cx);
                    }
                    Err(e) => {
                        this.note_pass_sign_in(&id, &e);
                        this.notice(format!("{e:#}"), true, cx)
                    }
                }
            },
        );
    }

    /// A row with a title, a caption and a control at the end.
    /// A setting with its switch (`control`) beside its name: the switch is
    /// named by the setting, for screen readers, as `switch_setting`'s is.
    pub(super) fn toggle_row(&self, title: &str, caption: &str, control: Stateful<Div>) -> Div {
        div()
            .flex()
            .items_center()
            .gap_4()
            .child(self.setting_label(title, caption).flex_1().min_w_0())
            .child(
                control
                    .aria_label(title.to_owned())
                    .when(!caption.is_empty(), |s| {
                        s.aria_description(caption.to_owned())
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, open, store};
    use super::*;
    use crate::manage::forwarding::Alias;
    use std::prelude::v1::test;

    /// Lists are built one after another, in order, and one failing does
    /// not stop the next.
    #[test]
    fn list_jobs_run_in_turn_and_survive_a_panic() {
        let order = Arc::new(std::sync::Mutex::new(Vec::new()));
        let jobs: Vec<_> = (0..5)
            .map(|i| {
                let order = order.clone();
                on_list_thread(move || {
                    if i == 2 {
                        panic!("a list failed");
                    }
                    order.lock().unwrap().push(i);
                    i
                })
            })
            .collect();
        let results: Vec<_> = jobs
            .into_iter()
            .map(|rx| futures::executor::block_on(rx).ok())
            .collect();
        assert_eq!(results, [Some(0), Some(1), None, Some(3), Some(4)]);
        assert_eq!(*order.lock().unwrap(), [0, 1, 3, 4]);
    }

    /// A list queued for a view that a later view's list was asked for
    /// after isn't built; the later one is.
    #[test]
    fn superseded_list_jobs_are_not_built() {
        let (hold, wait) = std::sync::mpsc::channel::<()>();
        // Keeps the list thread busy until both are queued.
        let blocker = on_list_thread(move || {
            let _ = wait.recv();
        });
        let base = LIST_GENERATION.load(std::sync::atomic::Ordering::Acquire) + 1_000;
        let old = on_list_thread_for(base, || Ok(1));
        let new = on_list_thread_for(base + 1, || Ok(2));
        hold.send(()).unwrap();
        futures::executor::block_on(blocker).unwrap();
        let old = futures::executor::block_on(old).unwrap();
        assert!(old.unwrap_err().is::<Superseded>());
        assert_eq!(futures::executor::block_on(new).unwrap().unwrap(), 2);
    }

    /// A list's parts are put newest first, ties by id.
    #[test]
    fn parts_sort_newest_first() {
        let part = |id: &str, date: i64| {
            let m = Mail {
                id: id.into(),
                date,
                ..Mail::default()
            };
            (ListEntry::of(&m), None, super::verdicts::Verdict::default())
        };
        let mut parts = vec![
            part("q", 1),
            part("x", 9),
            part("r", 5),
            part("s", 4),
            part("p", 8),
            part("y", 4),
        ];
        sort_parts(&mut parts);
        let ids: Vec<&str> = parts.iter().map(|(e, ..)| &*e.id).collect();
        assert_eq!(ids, ["x", "p", "r", "y", "s", "q"]);
    }

    /// Two mailboxes; two of Work's messages were sent to a SimpleLogin alias
    /// shown as an account of its own.
    fn setup(cx: &mut TestAppContext) -> (Entity<MailApp>, &mut VisualTestContext, String) {
        let store = store();
        let mut work = String::new();
        for (name, email) in [("Work", "work@example.com"), ("Home", "home@example.com")] {
            let mut a = Account::new(Provider::Imap);
            a.name = name.into();
            a.email = email.into();
            store.save_account(&a).unwrap();
            let mut mails = demo_mail();
            for (i, m) in mails.iter_mut().enumerate() {
                m.account = a.id.as_str().into();
                m.id = format!("{}:{}", a.id, m.id);
                if name == "Work" && (i == 0 || i == 2) {
                    m.to = "Shop <shop@sl.io>".into();
                }
            }
            store.save_messages(&mails).unwrap();
            if name == "Work" {
                work = a.id.clone();
            }
        }
        fwd::save(
            &store,
            &[ForwardingAccount {
                id: "sl".into(),
                service: ForwardingService::SimpleLogin,
                deliver_to: Some(work.clone()),
                aliases: vec![Alias {
                    id: "1".into(),
                    email: "shop@sl.io".into(),
                    enabled: true,
                    display: AliasDisplay::Separate,
                    mailboxes: vec!["7".into()],
                    ..Alias::default()
                }],
                mailboxes: vec![
                    fwd::ServiceMailbox {
                        id: "7".into(),
                        email: "work@example.com".into(),
                    },
                    fwd::ServiceMailbox {
                        id: "8".into(),
                        email: "home@example.com".into(),
                    },
                ],
                ..ForwardingAccount::default()
            }],
        )
        .unwrap();
        let (view, cx) = open(store, cx);
        (view, cx, work)
    }

    /// After a check, All Accounts rebuilds only the accounts whose mail
    /// changed; nothing changed, nothing is rebuilt; and the others' mail
    /// stays as it is (here, a mark made only in the list, never saved).
    #[gpui::test]
    fn all_accounts_rebuilds_only_the_accounts_that_changed(cx: &mut TestAppContext) {
        let (view, cx, work) = setup(cx);
        act(
            &view,
            Action::OpenMailbox(ALL_MAIL.into(), Folder::Inbox.into()),
            cx,
        );
        let (home, total) = view.read_with(cx, |this, _| {
            assert_eq!(this.list_freshness(), Freshness::Current);
            let home = this
                .scope
                .accounts
                .iter()
                .find(|a| **a != work)
                .unwrap()
                .clone();
            (home, this.messages.len())
        });
        let mark = |this: &mut MailApp, account: &str| {
            let at = this
                .messages
                .entries()
                .iter()
                .position(|m| m.account() == account)
                .unwrap();
            let mut m = this.messages.edit(at);
            m.subject = "Marked in the list only".into();
        };
        let marked = |this: &MailApp, account: &str| {
            this.messages
                .iter()
                .any(|m| m.account == account && m.subject == "Marked in the list only")
        };
        view.update(cx, |this, _| {
            mark(this, &home);
            mark(this, &work);
        });
        // A check that finds nothing new rebuilds nothing.
        view.update(cx, |this, cx| this.reload_if_changed(cx));
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            assert!(marked(this, &home) && marked(this, &work))
        });
        // New mail in Work: only Work's part is listed again.
        let fresh = view.read_with(cx, |this, _| {
            let mut m = this.backend.store.summaries(&work, Folder::Inbox).unwrap()[0].clone();
            m.id = format!("{work}:fresh");
            m.subject = "Just arrived".into();
            // After everything listed: each account's sample mail is dated
            // from its own reading of the clock, which may be a second apart.
            m.date = this.messages.iter().map(|m| m.date).max().unwrap() + 60;
            m
        });
        view.update(cx, |this, _| {
            this.backend.store.save_messages(&[fresh]).unwrap()
        });
        view.read_with(cx, |this, _| {
            let i = this.scope.accounts.iter().position(|a| *a == work).unwrap();
            assert_eq!(this.list_freshness(), Freshness::Stale(vec![i]));
        });
        view.update(cx, |this, cx| this.reload_if_changed(cx));
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            assert_eq!(this.list_freshness(), Freshness::Current);
            assert_eq!(this.messages.len(), total + 1);
            assert_eq!(this.messages[0].subject, "Just arrived", "newest first");
            assert!(
                this.messages
                    .all()
                    .windows(2)
                    .all(|w| w[0].date >= w[1].date)
            );
            assert!(marked(this, &home), "Home's mail wasn't listed again");
            assert!(!marked(this, &work), "Work's was");
        });
    }

    #[gpui::test]
    fn aliases_and_all_mail_are_listed_as_accounts(cx: &mut TestAppContext) {
        let (view, cx, work) = setup(cx);
        let alias = fwd::alias_view("sl", "1");
        view.read_with(cx, |this, _| {
            assert_eq!(this.account.as_ref(), Some(&work));
            assert_eq!(this.visible.len(), 8, "the alias's mail left Work's inbox");
            assert_eq!(this.unread_for(&work, &Folder::Inbox.into()), 2);
            assert_eq!(this.unread_for(&alias, &Folder::Inbox.into()), 1);
            assert_eq!(this.unread_for(ALL_MAIL, &Folder::Inbox.into()), 6);
            assert!(tree::account_order(&this.tree).contains(&alias));
        });
        frame(cx);
        assert!(cx.debug_bounds("account-all-mail").is_some());
        let selector: &'static str = Box::leak(format!("account-{alias}").into_boxed_str());
        assert!(cx.debug_bounds(selector).is_some());
        // Neither offers Sent or Drafts.
        let sent: &'static str = Box::leak(format!("nav-{alias}-sent").into_boxed_str());
        assert!(cx.debug_bounds(sent).is_none());
        assert!(cx.debug_bounds("nav-all-mail-drafts").is_some());

        act(
            &view,
            Action::OpenMailbox(alias.clone(), Folder::Inbox.into()),
            cx,
        );
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            assert_eq!(this.visible.len(), 2);
            assert!(
                this.visible
                    .iter()
                    .all(|i| this.messages[*i].to.contains("shop@sl.io"))
            );
            // New messages are written from the mailbox it forwards to.
            assert_eq!(this.current_account().map(|a| a.id), Some(work.clone()));
        });

        act(
            &view,
            Action::OpenMailbox(ALL_MAIL.into(), Folder::Inbox.into()),
            cx,
        );
        cx.run_until_parked();
        view.read_with(cx, |this, _| assert_eq!(this.visible.len(), 20));

        // All Mail, under each account and under All Accounts, lists every
        // folder's mail but drafts.
        let all: &'static str = Box::leak(format!("nav-{work}-all").into_boxed_str());
        assert!(cx.debug_bounds(all).is_some());
        assert!(cx.debug_bounds("nav-all-mail-all").is_some());
        act(
            &view,
            Action::OpenMailbox(work.clone(), Folder::All.into()),
            cx,
        );
        cx.run_until_parked();
        let work_all = view.read_with(cx, |this, _| {
            assert!(this.visible.len() >= 8, "{}", this.visible.len());
            assert!(this.visible.iter().all(|i| {
                let m = &this.messages[*i];
                m.account == work && m.folder != Folder::Drafts
            }));
            this.visible.len()
        });
        act(
            &view,
            Action::OpenMailbox(ALL_MAIL.into(), Folder::All.into()),
            cx,
        );
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            assert!(this.visible.len() > work_all);
            assert!(
                this.visible
                    .iter()
                    .any(|i| this.messages[*i].account != work)
            );
            assert!(
                this.visible
                    .iter()
                    .all(|i| this.messages[*i].folder != Folder::Drafts)
            );
        });

        // Showing the alias in its mailbox again puts its mail back there.
        act(
            &view,
            Action::SetAliasDisplay("sl".into(), "1".into(), AliasDisplay::Included),
            cx,
        );
        act(
            &view,
            Action::OpenMailbox(work.clone(), Folder::Inbox.into()),
            cx,
        );
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            assert_eq!(this.visible.len(), 10);
            assert!(!tree::account_order(&this.tree).contains(&alias));
        });

        // Turning All Accounts off while it is open goes back to an account,
        // and the accounts move up into its place.
        act(
            &view,
            Action::OpenMailbox(ALL_MAIL.into(), Folder::Inbox.into()),
            cx,
        );
        let header: &'static str = Box::leak(format!("account-{work}").into_boxed_str());
        frame(cx);
        let before = cx.debug_bounds(header).unwrap().origin.y;
        act(&view, Action::SetAllMail(false), cx);
        cx.run_until_parked();
        frame(cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.account.as_ref(), Some(&work));
            assert!(!this.all_mail && !this.shows_all_mail());
        });
        let after = cx.debug_bounds(header).unwrap().origin.y;
        assert!(after < before - px(100.), "{before:?} -> {after:?}");
    }

    #[gpui::test]
    fn replies_to_alias_mail_are_sent_as_the_alias(cx: &mut TestAppContext) {
        let (view, cx, work) = setup(cx);
        let alias = fwd::alias_view("sl", "1");
        act(&view, Action::OpenMailbox(alias, Folder::Inbox.into()), cx);
        let id = view.read_with(cx, |this, _| this.messages[this.visible[0]].id.clone());
        act(&view, Action::Select(id), cx);
        act(&view, Action::Reply(false), cx);
        view.read_with(cx, |this, cx| {
            let draft = &this.composers.last().unwrap().read(cx).draft;
            assert_eq!(draft.send_as, "shop@sl.io");
            assert_eq!(draft.account, work);
            assert!(!draft.to.contains("shop@sl.io"), "never to yourself");
        });
        // A new message is written as the account.
        act(&view, Action::Compose, cx);
        view.read_with(cx, |this, cx| {
            assert!(
                this.composers
                    .last()
                    .unwrap()
                    .read(cx)
                    .draft
                    .send_as
                    .is_empty()
            );
        });
        frame(cx);
        assert!(cx.debug_bounds("compose-from").is_some());
    }

    #[gpui::test]
    fn sending_as_a_deleted_alias_explains_and_resets_from(cx: &mut TestAppContext) {
        let (view, cx, work) = setup(cx);
        // Deleted elsewhere: the service no longer lists it, though this
        // window has not fetched the aliases again yet.
        view.update(cx, |this, _| {
            let mut gone = this.forwarding.clone();
            gone[0].aliases.clear();
            fwd::save(&this.backend.store, &gone).unwrap();
        });
        view.update_in(cx, |this, w, cx| this.new_compose(0, w, cx));
        let composer = view.read_with(cx, |this, _| this.composers[0].clone());
        composer.update_in(cx, |c, w, cx| {
            c.fill("ana@example.com", "Plans", w, cx);
            c.draft.send_as = "shop@sl.io".into();
        });
        cx.run_until_parked();
        composer.update_in(cx, |c, w, cx| c.request_send(w, cx));
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_secs(6));
        cx.run_until_parked();
        view.read_with(cx, |this, cx| {
            assert!(
                matches!(&this.modal, Some(Modal::AliasGone(why, from))
                    if why.contains("shop@sl.io") && from == "work@example.com"),
                "a dialog says the alias is gone"
            );
            assert!(this.forwarding[0].aliases.is_empty(), "and it is forgotten");
            assert!(this.outbox.is_empty());
            let c = this.composers[0].read(cx);
            assert!(c.draft.send_as.is_empty(), "From is the mailbox again");
            assert_eq!(c.draft.account, work);
            assert!(c.error.is_some());
            assert!(
                this.account_issues
                    .get(&work)
                    .is_none_or(|issues| !issues.contains_key(&IssueSource::Send)),
                "a deleted alias is not a mailbox problem"
            );
        });
        frame(cx);
        assert!(cx.debug_bounds("alias-gone").is_some());
    }

    #[gpui::test]
    fn long_alias_addresses_stay_inside_the_forwarding_page(cx: &mut TestAppContext) {
        let (view, cx, _) = setup(cx);
        let long = format!("{}@{}.example.com", "a".repeat(90), "b".repeat(60));
        view.update(cx, |this, _| {
            this.forwarding[0].aliases[0].email = long.clone();
            this.forwarding[0].aliases[0].note = "n".repeat(200);
        });
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Forwarding), cx);
        act(&view, Action::ToggleForwarding("sl".into()), cx);
        frame(cx);
        let list = cx.debug_bounds("forwarding-list").unwrap();
        let service = cx.debug_bounds("forwarding-sl").unwrap();
        let deliver = cx.debug_bounds("deliver-sl").unwrap();
        assert!(
            service.right() <= list.right() + px(1.),
            "{service:?} in {list:?}"
        );
        assert!(deliver.right() <= list.right(), "{deliver:?} in {list:?}");
        // The alias menu offers what the row no longer shows inline.
        view.update_in(cx, |this, _, _| {
            let labels: Vec<String> = this
                .alias_entries("sl", "1")
                .iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label.to_string()),
                    Entry::Separator => None,
                })
                .collect();
            assert_eq!(
                labels,
                [
                    "Copy Address",
                    "Edit Description…",
                    "Set Display Name…",
                    "Pin",
                    "Mailboxes…",
                    "Show Reverse Aliases",
                    "Show in Its Mailbox",
                    "Show as Its Own Account",
                    "Delete Alias…"
                ]
            );
            // Its mailboxes, checked where it forwards.
            let mailboxes: Vec<(String, bool)> = this
                .alias_mailbox_entries("sl", "1")
                .iter()
                .filter_map(|e| match e {
                    Entry::Item { label, checked, .. } => Some((label.to_string(), *checked)),
                    Entry::Separator => None,
                })
                .collect();
            assert_eq!(
                mailboxes,
                [
                    ("work@example.com".to_string(), true),
                    ("home@example.com".to_string(), false)
                ]
            );
        });
        // Deleting asks first, in the row.
        act(&view, Action::DeleteAlias("sl".into(), "1".into()), cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.fwd_confirm.as_deref(), Some("sl:1"))
        });
        act(&view, Action::CancelForwardingConfirm, cx);
        view.read_with(cx, |this, _| assert!(this.fwd_confirm.is_none()));
    }

    #[gpui::test]
    fn an_ended_pass_session_offers_to_sign_in_again(cx: &mut TestAppContext) {
        let (view, cx, _) = setup(cx);
        view.update(cx, |this, _| {
            let account = this.accounts[0].id.clone();
            this.forwarding.push(ForwardingAccount {
                id: "pp".into(),
                service: ForwardingService::Proton,
                proton_account: account,
                ..ForwardingAccount::default()
            });
            this.fwd_pass_expired.insert("pp".into());
        });
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Forwarding), cx);
        frame(cx);
        assert!(
            cx.debug_bounds("forwarding-pass-sign-in-pp").is_some(),
            "its card offers to sign in"
        );
        act(&view, Action::PassSignIn("pp".into()), cx);
        frame(cx);
        view.update(cx, |this, _| {
            assert!(this.modal == Some(Modal::PassSignIn("pp".into())));
            assert!(this.proton_stage.is_none(), "it starts at the password");
        });
        // The password, as Proton Mail's sign-in asks for it, and the extra password.
        assert_eq!(PASSWORD, 1, "the field below is form-{{PASSWORD}}");
        assert!(cx.debug_bounds("form-1").is_some());
        assert!(cx.debug_bounds("pass-sign-in-submit").is_some());
        // An empty password isn't sent.
        act(&view, Action::SubmitPassSignIn("pp".into()), cx);
        view.update(cx, |this, _| {
            assert!(!this.connecting && this.fwd_pass_again.is_none())
        });
        // Closing it gives the sign-in up.
        act(&view, Action::Close, cx);
        view.update(cx, |this, _| {
            assert!(this.modal.is_none() && this.fwd_pass_again.is_none())
        });
    }

    #[gpui::test]
    fn reverse_aliases_open_as_a_subpage(cx: &mut TestAppContext) {
        let (view, cx, _) = setup(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Forwarding), cx);
        act(&view, Action::ToggleForwarding("sl".into()), cx);
        // As fetched from SimpleLogin: hundreds of them.
        let contacts: Vec<fwd::ReverseAlias> = (0..450)
            .map(|i| fwd::ReverseAlias {
                id: i.to_string(),
                contact: format!("person{i}@example.org"),
                address: format!("ra+secret{i}@simplelogin.co"),
                blocked: i == 3,
                last_sent: (i % 2 == 0).then_some(1_700_000_000 + i as i64),
                stats: (i % 3 == 0).then_some(fwd::ContactStats {
                    received_recent: 1,
                    received: i as u64,
                    sent_recent: 0,
                    sent: 2,
                    partial: false,
                }),
            })
            .collect();
        view.update(cx, |this, _| {
            this.fwd_reverse = Some("sl:1".into());
            this.fwd_contacts.insert(
                "sl:1".into(),
                Ok(super::super::forwarding::Contacts::new(contacts, "")),
            );
        });
        frame(cx);
        let page = cx.debug_bounds("reverse-page").unwrap();
        let panel = cx.debug_bounds("reverse-aliases").expect("the panel shows");
        assert!(
            panel.right() <= page.right() + px(1.),
            "{panel:?} in {page:?}"
        );
        assert!(cx.debug_bounds("reverse-back").is_some(), "a way back");
        // The alias is named in full, not squeezed to an ellipsis.
        let email = cx
            .debug_bounds("reverse-alias-email")
            .expect("the alias is named");
        assert!(email.size.width > px(50.), "{email:?}");
        // Contacts sit on the page, as wide as it.
        assert!(
            panel.size.width > page.size.width - px(100.),
            "{panel:?} in {page:?}"
        );
        // Only a page of contacts is laid out, not all 450 rows.
        assert!(
            panel.size.height < px(46. * 60.),
            "one page of contacts: {panel:?}"
        );
        view.read_with(cx, |this, _| {
            let Some(Ok(list)) = this.fwd_contacts.get("sl:1") else {
                panic!("listed");
            };
            // Most recently written first.
            assert_eq!(list.rows[0].contact.contact, "person448@example.org");
            assert_eq!(list.shown.len(), 450);
        });
        // The search narrows by the contact's address only.
        view.update(cx, |this, _| this.filter_contacts("person12"));
        view.read_with(cx, |this, _| {
            let Some(Ok(list)) = this.fwd_contacts.get("sl:1") else {
                panic!("listed");
            };
            assert!(list.shown.len() >= 11 && list.shown.len() < 450);
            assert!(
                list.shown
                    .iter()
                    .all(|&i| list.rows[i].contact.contact.contains("person12"))
            );
        });
        view.update(cx, |this, _| this.filter_contacts("secret12"));
        view.read_with(cx, |this, _| {
            let Some(Ok(list)) = this.fwd_contacts.get("sl:1") else {
                panic!("listed");
            };
            assert!(list.shown.is_empty(), "reverse aliases aren't searchable");
        });
        // A contact's menu offers what SimpleLogin allows.
        view.update_in(cx, |this, _, _| {
            let labels: Vec<String> = this
                .contact_entries("sl", "1", "3")
                .iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label.to_string()),
                    Entry::Separator => None,
                })
                .collect();
            assert_eq!(
                labels,
                ["Copy Reverse Alias", "Unblock Contact", "Delete Contact…"]
            );
        });
        // Deleting a contact asks first.
        act(
            &view,
            Action::DeleteContact("sl".into(), "1".into(), "3".into()),
            cx,
        );
        view.read_with(cx, |this, _| {
            assert_eq!(this.fwd_confirm.as_deref(), Some("contact:sl:1:3"))
        });
        act(&view, Action::CancelForwardingConfirm, cx);
        view.update_in(cx, |this, _, _| {
            let labels: Vec<String> = this
                .alias_entries("sl", "1")
                .iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label.to_string()),
                    Entry::Separator => None,
                })
                .collect();
            assert!(labels.contains(&"Hide Reverse Aliases".to_string()));
        });
        // Closing hides it. (gpui keeps debug bounds of elements no longer
        // drawn, so the state is checked rather than the frame.)
        act(
            &view,
            Action::ToggleReverseAliases("sl".into(), "1".into()),
            cx,
        );
        view.read_with(cx, |this, _| assert_eq!(this.fwd_reverse, None));
    }

    #[gpui::test]
    fn leaving_reverse_aliases_returns_to_the_same_place(cx: &mut TestAppContext) {
        let (view, cx, _) = setup(cx);
        act(&view, Action::Settings, cx);
        act(&view, Action::SettingsPage(Page::Forwarding), cx);
        act(&view, Action::ToggleForwarding("sl".into()), cx);
        // Enough aliases that the page scrolls.
        view.update(cx, |this, _| {
            let f = &mut this.forwarding[0];
            let first = f.aliases[0].clone();
            f.aliases = (0..60)
                .map(|i| Alias {
                    id: i.to_string(),
                    email: format!("a{i}@sl.io"),
                    ..first.clone()
                })
                .collect();
        });
        frame(cx);
        let target = view.update(cx, |this, _| {
            let max = this.settings_scroll.max_offset().y;
            assert!(max > px(100.), "the page scrolls: {max:?}");
            let y = -(max / 2.).round();
            this.settings_scroll.set_offset(point(px(0.), y));
            y
        });
        frame(cx);
        act(
            &view,
            Action::ToggleReverseAliases("sl".into(), "5".into()),
            cx,
        );
        frame(cx);
        assert!(
            cx.debug_bounds("reverse-page").is_some(),
            "the subpage shows"
        );
        // Scrolling the subpage leaves Forwarding's place alone.
        view.update(cx, |this, _| {
            this.fwd_reverse_scroll.set_offset(point(px(0.), px(-40.)))
        });
        frame(cx);
        act(
            &view,
            Action::ToggleReverseAliases("sl".into(), "5".into()),
            cx,
        );
        frame(cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.fwd_reverse, None);
            assert_eq!(this.settings_scroll.offset().y, target);
        });
    }

    #[gpui::test]
    fn subscriptions_list_per_mailbox_and_in_all(cx: &mut TestAppContext) {
        let (view, cx, work) = setup(cx);
        act(&view, Action::OpenSubscriptions(work.clone()), cx);
        frame(cx);
        view.read_with(cx, |this, _| {
            assert!(this.subs_open);
            assert_eq!(
                this.subs.len(),
                1,
                "{:?} {} {}",
                this.subs,
                this.status,
                this.subs_loading
            );
            assert_eq!(this.subs[0].address, "hello@thebrowser.com");
            assert_eq!(this.subs[0].count, 1);
            assert_eq!(this.subs[0].account, work);
        });
        assert!(cx.debug_bounds("subscription-list").is_some());
        assert!(
            cx.debug_bounds(Box::leak(
                format!("nav-{work}-subscriptions").into_boxed_str()
            ))
            .is_some()
        );
        // Every mailbox's, in All Subscriptions.
        act(&view, Action::OpenSubscriptions(ALL_MAIL.into()), cx);
        view.read_with(cx, |this, _| assert_eq!(this.subs.len(), 2));
        // Opening a mailbox shows its mail again.
        act(
            &view,
            Action::OpenMailbox(work.clone(), Folder::Inbox.into()),
            cx,
        );
        view.read_with(cx, |this, _| assert!(!this.subs_open));
        // An email from the subscription offers to unsubscribe; others don't.
        let id = format!("{work}:demo-9");
        act(&view, Action::Select(id), cx);
        frame(cx);
        assert!(cx.debug_bounds("unsubscribe-banner").is_some());
        // Once unsubscribed, it says so instead of asking again.
        view.update(cx, |this, _| {
            this.unsubscribed.insert(crate::manage::subscriptions::key(
                &work,
                "hello@thebrowser.com",
            ));
        });
        let subs = view.read_with(cx, |this, _| this.subs.clone());
        let (done, other): (Vec<_>, Vec<_>) = subs
            .into_iter()
            .partition(|s| s.account == work && s.address == "hello@thebrowser.com");
        act(&view, Action::Unsubscribe(done[0].clone()), cx);
        view.read_with(cx, |this, _| assert!(this.unsubscribing.is_empty()));
        assert!(!cx.has_pending_prompt());
        // Its header was never signed (the sample mail has no signatures),
        // so nothing is sent or opened until the person agrees.
        let other = other[0].clone();
        act(&view, Action::Unsubscribe(other.clone()), cx);
        cx.run_until_parked();
        assert!(cx.has_pending_prompt(), "asks before unsubscribing");
        cx.simulate_prompt_answer("Cancel");
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            assert!(this.unsubscribing.is_empty());
            assert!(!this.unsubscribed.contains(&other.key()));
        });
    }

    #[gpui::test]
    fn a_mailbox_kept_to_its_aliases_writes_and_shows_as_them(cx: &mut TestAppContext) {
        let (view, cx, work) = setup(cx);
        // Off: Work writes as itself, and its address shows as it is.
        view.update_in(cx, |this, w, cx| {
            assert!(!this.requires_alias(&work));
            this.new_compose(0, w, cx);
            assert!(this.composers[0].read(cx).draft.send_as.is_empty());
            this.composers.clear();
        });
        act(&view, Action::SetAliasesOnly("sl".into(), true), cx);
        let store = view.read_with(cx, |this, _| {
            assert!(this.requires_alias(&work));
            assert!(fwd::load(&this.backend.store)[0].aliases_only, "saved");
            this.backend.store.clone()
        });
        // New mail goes out as its alias; without one it can't be sent.
        view.update_in(cx, |this, w, cx| {
            this.new_compose(0, w, cx);
            let composer = this.composers[0].clone();
            assert_eq!(composer.read(cx).draft.send_as, "shop@sl.io");
            composer.update(cx, |c, cx| {
                c.draft.send_as.clear();
                c.fill("ana@example.org", "Hi", w, cx);
                c.request_send(w, cx);
                let error = c.error.clone().unwrap_or_default();
                assert!(error.contains("sends only as its aliases"), "{error}");
            });
        });
        // Nor by any other way of sending.
        let a = store
            .accounts()
            .unwrap()
            .into_iter()
            .find(|a| a.id == work)
            .unwrap();
        let backend = view.read_with(cx, |this, _| this.backend.clone());
        let refused = backend
            .send(
                &a,
                &Draft {
                    to: "ana@example.org".into(),
                    ..Draft::default()
                },
            )
            .unwrap_err()
            .to_string();
        assert!(refused.contains("sends only as its aliases"), "{refused}");
        // Mail that came to the alias shows the alias where Work's address was.
        let id = view.update(cx, |this, _| {
            let at = this
                .messages
                .iter()
                .position(|m| m.account == work && m.to.contains("shop@sl.io"))
                .unwrap();
            let mut m = this.messages.edit(at);
            m.html = crate::manage::model::OptText::NONE;
            m.body = "This email was sent to WORK@example.com.".into();
            m.id.clone()
        });
        act(&view, Action::Select(id.clone()), cx);
        view.update_in(cx, |this, w, cx| {
            let m = this.messages.find(&id).unwrap().clone();
            let body = this.plain_body(&m).0.to_string();
            assert!(body.contains("shop@sl"), "{body}");
            assert!(!body.to_lowercase().contains("work@example"), "{body}");
            // A reply goes out as the alias, quoting nothing of Work's address.
            this.compose_reply(1, Some(m.into()), Some(Placement::Floating), w, cx);
            let draft = this.composers.last().unwrap().read(cx).draft.clone();
            assert_eq!(draft.send_as, "shop@sl.io");
            assert!(
                !draft.body.to_lowercase().contains("work@example.com"),
                "{}",
                draft.body
            );
        });
        // Its sent mail is from the alias.
        let sent = Mail {
            id: format!("{work}:sent:9"),
            account: work.as_str().into(),
            folder: Folder::Sent,
            from: "work@example.com".into(),
            sender: "Work".into(),
            to: "ra+ana@simplelogin.co".into(),
            ..Mail::default()
        };
        view.update(cx, |this, _| {
            fwd::remember_routes(&store, "shop@sl.io", ["ra+ana@simplelogin.co".to_owned()])
                .unwrap();
            this.alias_routes = fwd::routes(&store);
            let mask = this.mask_for(&sent).expect("masked");
            assert!(mask.sent);
            assert_eq!(mask.sender(), "shop@sl.io");
            assert_eq!(mask.apply("Work <work@example.com>"), "Work <shop@sl.io>");
        });
        // Turned off, everything is as it was.
        act(&view, Action::SetAliasesOnly("sl".into(), false), cx);
        view.read_with(cx, |this, _| assert!(this.mask_for(&sent).is_none()));
    }

    #[gpui::test]
    fn sent_mail_shows_the_alias_it_went_out_as(cx: &mut TestAppContext) {
        let (view, cx, work) = setup(cx);
        // One message sent through a SimpleLogin reverse alias, one not.
        let (via, plain) = view.update(cx, |this, _| {
            let store = &this.backend.store;
            fwd::remember_routes(store, "shop@sl.io", ["ra+ana@simplelogin.co".to_owned()])
                .unwrap();
            this.alias_routes = fwd::routes(store);
            let sent = |id: &str, to: &str| Mail {
                id: format!("{work}:sent:{id}"),
                account: work.as_str().into(),
                folder: Folder::Sent,
                remote_folder: "Sent".into(),
                from: "work@example.com".into(),
                sender: "Work".into(),
                to: to.into(),
                subject: format!("Sent {id}"),
                date: 1_800_000_000,
                ..Mail::default()
            };
            let via = sent("1", "\"ana at example.org\" <ra+ana@simplelogin.co>");
            let plain = sent("2", "bo@example.net");
            store.save_messages(&[via.clone(), plain.clone()]).unwrap();
            (via.id, plain.id)
        });
        view.update_in(cx, |this, w, cx| {
            this.open_mailbox(Some(work.clone()), Folder::Sent.into(), w, cx)
        });
        cx.run_until_parked();
        view.read_with(cx, |this, _| {
            let find = |id: &str| this.messages.find(id).unwrap();
            assert_eq!(this.sent_alias(find(&via)).as_deref(), Some("shop@sl.io"));
            assert_eq!(this.sent_alias(find(&plain)), None);
        });
        frame(cx);
        frame(cx);
        let tag: &'static str = Box::leak(format!("sent-alias-{via}").into_boxed_str());
        assert!(cx.debug_bounds(tag).is_some(), "the row names the alias");
        let other: &'static str = Box::leak(format!("sent-alias-{plain}").into_boxed_str());
        assert!(cx.debug_bounds(other).is_none());
        // The reader says it too.
        act(&view, Action::Select(via.clone()), cx);
        frame(cx);
        frame(cx);
        assert!(cx.debug_bounds("reader-sent-alias").is_some());
    }

    /// Mail that came to a plus address of yours is answered from it, and
    /// the composer shows it, takes it off, and makes one in a click.
    #[gpui::test]
    fn replies_go_from_the_plus_address_and_tags_are_made_in_a_click(cx: &mut TestAppContext) {
        let (view, cx, work) = setup(cx);
        let id = view.update(cx, |this, _| {
            let m = Mail {
                id: format!("{work}:tagged"),
                account: work.as_str().into(),
                folder: Folder::Inbox,
                remote_folder: "INBOX".into(),
                from: "orders@shop.example".into(),
                sender: "Shop".into(),
                to: "Work <work+shop@example.com>".into(),
                subject: "Your order".into(),
                date: 1_900_000_000,
                ..Mail::default()
            };
            this.backend
                .store
                .save_messages(std::slice::from_ref(&m))
                .unwrap();
            m.id
        });
        view.update_in(cx, |this, w, cx| {
            this.open_mailbox(Some(work.clone()), Folder::Inbox.into(), w, cx)
        });
        cx.run_until_parked();
        act(&view, Action::Select(id), cx);
        act(&view, Action::Reply(true), cx);
        let composer = view.read_with(cx, |this, cx| {
            let composer = this.composers.last().unwrap().clone();
            let draft = &composer.read(cx).draft;
            assert_eq!(draft.plus_tag, "shop");
            assert!(draft.identity.is_empty() && draft.send_as.is_empty());
            assert_eq!(draft.to, "Shop <orders@shop.example>");
            assert!(draft.cc.is_empty(), "never to your plus address");
            composer
        });
        frame(cx);
        assert!(cx.debug_bounds("compose-plus-tag-field").is_some());
        composer.read_with(cx, |c, _| {
            assert_eq!(c.plus_address().as_deref(), Some("work+shop@example.com"));
        });
        // Taken off: From is the address itself.
        composer.update_in(cx, |c, w, cx| c.clear_plus_tag(w, cx));
        frame(cx);
        assert!(cx.debug_bounds("compose-plus-tag-field").is_none());
        composer.read_with(cx, |c, _| assert!(c.draft.plus_tag.is_empty()));
        // A new message: one click makes a tag for whom it is to, and
        // another click another one.
        act(&view, Action::Compose, cx);
        let composer = view.read_with(cx, |this, cx| {
            let composer = this.composers.last().unwrap().clone();
            assert!(composer.read(cx).draft.plus_tag.is_empty());
            composer
        });
        composer.update_in(cx, |c, w, cx| c.fill("news@bank.example", "Hi", w, cx));
        frame(cx);
        let at = cx
            .debug_bounds("compose-plus-tag")
            .expect("the +tag button is drawn")
            .center();
        cx.simulate_click(at, Modifiers::none());
        frame(cx);
        composer.read_with(cx, |c, _| assert_eq!(c.draft.plus_tag, "bank"));
        assert!(cx.debug_bounds("compose-plus-tag-field").is_some());
        let at = cx.debug_bounds("compose-plus-tag").unwrap().center();
        cx.simulate_click(at, Modifiers::none());
        frame(cx);
        composer.read_with(cx, |c, _| {
            let tag = &c.draft.plus_tag;
            assert!(
                tag != "bank" && crate::manage::subaddress::valid_tag(tag),
                "{tag}"
            );
        });
        // A tag that can't go is said before sending.
        composer.update_in(cx, |c, w, cx| {
            c.draft.plus_tag = "a b".into();
            c.request_send(w, cx);
        });
        composer.read_with(cx, |c, _| {
            assert!(!c.sending);
            assert!(c.error.as_deref().is_some_and(|e| e.contains("a b")));
        });
        // Sent as an alias: no tag, and nothing offering one.
        composer.update_in(cx, |c, w, cx| {
            c.draft.plus_tag = "bank".into();
            c.choose_sender(work.clone(), Some("shop@sl.io".into()), None, w, cx);
        });
        frame(cx);
        composer.read_with(cx, |c, _| {
            assert!(c.draft.plus_tag.is_empty());
            assert!(c.plus_tag_base().is_none(), "nothing offers one");
        });
    }

    /// The server refuses the plus address: the composer comes back with
    /// From the address itself and the server's answer, so sending again
    /// sends from it; replies from that address then go without a tag,
    /// and making one says its server refused them before.
    #[gpui::test]
    fn a_refused_plus_address_falls_back_to_the_address(cx: &mut TestAppContext) {
        let (view, cx, work) = setup(cx);
        let id = view.update(cx, |this, _| {
            let m = Mail {
                id: format!("{work}:tagged"),
                account: work.as_str().into(),
                folder: Folder::Inbox,
                remote_folder: "INBOX".into(),
                from: "orders@shop.example".into(),
                to: "work+shop@example.com".into(),
                subject: "Your order".into(),
                date: 1_900_000_000,
                ..Mail::default()
            };
            this.backend
                .store
                .save_messages(std::slice::from_ref(&m))
                .unwrap();
            m.id
        });
        view.update_in(cx, |this, w, cx| {
            this.open_mailbox(Some(work.clone()), Folder::Inbox.into(), w, cx)
        });
        cx.run_until_parked();
        act(&view, Action::Select(id.clone()), cx);
        act(&view, Action::Reply(false), cx);
        let composer = view.read_with(cx, |this, _| this.composers.last().unwrap().clone());
        composer.update_in(cx, |c, w, cx| {
            assert_eq!(c.draft.plus_tag, "shop");
            c.request_send(w, cx);
        });
        cx.run_until_parked();
        // The server's answer, as the backend has it (and has noted it).
        view.update(cx, |this, cx| {
            crate::manage::subaddress::note_refusal(&this.backend.store, "work@example.com", true)
                .unwrap();
            let sending = this.outbox.last().expect("it is being sent").id;
            this.plus_tag_refused(
                sending,
                crate::manage::subaddress::Refused {
                    address: "work+shop@example.com".into(),
                    mailbox: "work@example.com".into(),
                },
                "554 5.2.252 SendAsDenied".into(),
                cx,
            );
        });
        cx.run_until_parked();
        view.read_with(cx, |this, cx| {
            assert!(this.outbox.is_empty());
            assert!(
                this.composers.iter().any(|c| c == &composer),
                "it came back"
            );
            let c = composer.read(cx);
            assert!(!c.sending);
            assert!(c.draft.plus_tag.is_empty(), "From is the address itself");
            let error = c.error.clone().unwrap_or_default();
            assert!(
                error.contains("5.2.252") && error.contains("work@example.com"),
                "{error}"
            );
            assert!(c.plus_refused_before(), "making one again says so");
            assert!(
                this.account_issues
                    .get(&work)
                    .is_none_or(|issues| !issues.contains_key(&IssueSource::Send)),
                "a refused tag is not a mailbox problem"
            );
        });
        // Replies from that address now go without a tag.
        view.update(cx, |this, cx| this.close_composer(&composer, cx));
        cx.run_until_parked();
        act(&view, Action::Reply(true), cx);
        view.read_with(cx, |this, cx| {
            let draft = &this.composers.last().unwrap().read(cx).draft;
            assert!(draft.plus_tag.is_empty());
        });
    }

    #[gpui::test]
    fn subscription_opens_its_mail_and_comes_back_to_it(cx: &mut TestAppContext) {
        let (view, cx, work) = setup(cx);
        // More mail from The Browser: enough to scroll, one of it unread.
        let newest = view.update(cx, |this, _| {
            let base = this
                .backend
                .store
                .message(&format!("{work}:demo-9"))
                .unwrap()
                .unwrap();
            let extra: Vec<Mail> = (0..30)
                .map(|i| Mail {
                    id: format!("{work}:browser-{i}"),
                    uid: 100 + i,
                    message_id: format!("<browser-{i}@thebrowser.com>"),
                    unread: i == 0,
                    date: base.date - 10_000 - i as i64 * 60,
                    ..base.clone()
                })
                .collect();
            this.backend.store.save_messages(&extra).unwrap();
            base.date
        });
        act(&view, Action::OpenSubscriptions(work.clone()), cx);
        frame(cx);
        let sub = view.read_with(cx, |this, _| {
            assert_eq!(this.subs[0].count, 31);
            assert_eq!(this.subs[0].unread, 1);
            this.subs[0].clone()
        });
        // When its latest message came, as the mail list shows times.
        assert_eq!(sub.latest, newest);
        let row = cx.debug_bounds("subscription-0").unwrap();
        let address = cx.debug_bounds("subscription-0-address").unwrap();
        let latest = cx.debug_bounds("subscription-0-latest").unwrap();
        // Under the address, lined up with it, inside the row.
        assert_eq!(latest.left(), address.left());
        assert!(
            latest.top() >= address.bottom(),
            "{latest:?} under {address:?}"
        );
        assert!(latest.bottom() <= row.bottom(), "{latest:?} in {row:?}");
        assert!(cx.debug_bounds("subs-tab-unsubscribed").is_some());
        // What to do with all of its mail is in a menu, not beside it.
        assert!(cx.debug_bounds("subscription-0-menu").is_some());
        assert!(cx.debug_bounds("subscription-0-read").is_none());
        view.read_with(cx, |this, _| {
            let labels: Vec<String> = this
                .subscription_entries(&sub)
                .into_iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label.to_string()),
                    Entry::Separator => None,
                })
                .collect();
            assert_eq!(
                labels,
                [
                    "Mark All as Read",
                    "Move All to Inbox",
                    "Archive All",
                    "Move All to Spam",
                    "Move All to Trash"
                ]
            );
        });
        // Clicking it lists its mail on the right, beside the subscriptions.
        act(&view, Action::OpenSubscription(sub.clone()), cx);
        frame(cx);
        view.read_with(cx, |this, _| {
            assert_eq!(this.messages.len(), 31);
            assert_eq!(this.visible.len(), 31);
        });
        let list = cx.debug_bounds("subscription-list").unwrap();
        let mail = cx.debug_bounds("subscription-mail-pane").unwrap();
        assert!(mail.left() >= list.right(), "{list:?} {mail:?}");
        assert!(cx.debug_bounds("sender-menu").is_some());
        // A message opens in place of the list, which keeps its place.
        let offset = point(px(0.), px(-400.));
        view.update(cx, |this, _| {
            this.list_scroll.0.borrow().base_handle.set_offset(offset)
        });
        frame(cx);
        let id = view.read_with(cx, |this, _| this.messages[this.visible[10]].id.clone());
        act(&view, Action::Select(id.clone()), cx);
        frame(cx);
        view.read_with(cx, |this, _| assert_eq!(this.selected.as_ref(), Some(&id)));
        assert!(cx.debug_bounds("subscription-mail-back").is_some());
        view.read_with(cx, |this, _| {
            assert!(this.selected_ref().is_some(), "the message shows")
        });
        act(&view, Action::BackToList, cx);
        frame(cx);
        view.read_with(cx, |this, _| {
            assert!(this.selected.is_none());
            assert_eq!(this.messages.len(), 31);
            assert_eq!(this.list_scroll.0.borrow().base_handle.offset(), offset);
        });
        assert!(cx.debug_bounds("subscription-list").is_some());
        // Back to the subscriptions; unsubscribed senders have their own tab.
        act(&view, Action::CloseSubscription, cx);
        view.update(cx, |this, _| {
            this.unsubscribed.insert(sub.key());
        });
        view.read_with(cx, |this, _| {
            assert!(this.subs_sender.is_none());
            assert!(
                this.subs_shown()
                    .iter()
                    .all(|&i| this.subs[i].key() != sub.key())
            );
        });
        act(&view, Action::SubscriptionsTab(true), cx);
        view.read_with(cx, |this, _| {
            let shown = this.subs_shown();
            assert_eq!(shown.len(), 1);
            assert_eq!(this.subs[shown[0]].key(), sub.key());
        });
    }
}
