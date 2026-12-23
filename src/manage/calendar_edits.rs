//! What an editor does on a CalDAV or CardDAV server besides saving: for
//! events, tasks and notes (journal entries) on CalDAV calendars, and
//! contacts in CardDAV address books alike (`EditItem`).
//!
//! While an item is edited, it is locked on servers that lock (WebDAV
//! class 2, RFC 4918 §9.10): an exclusive write lock for `LOCK_SECONDS`,
//! refreshed while the editor stays open (`refresh_item_lock`) and
//! released when it closes (`end_item_edit`), so another person or app
//! can't change it meanwhile and have the save refused. Picacho's own
//! requests to it submit the lock (`sync::dav::locks`); a lock someone
//! else holds is said in the editor (`EditLock::Taken`). Saves stay
//! conditional on the ETag (or Schedule-Tag) as without a lock.
//!
//! On servers that bind (RFC 5842), an item can also be shown in more of
//! the same server's collections (`bind_item`): the same resource in each,
//! so a change in one is the others'. Such an item is listed here once
//! per collection it's in (each with its own address), taken out of one
//! collection alone with `unbind_item`; an event is deleted from all of
//! them by `delete_event`. On any server, an item can be copied to
//! another of its collections (COPY, `copy_item`): a resource of its own
//! there, changed apart from then on.
use super::pim_sources::{self, Pim};
use super::*;
use crate::sync::caldav::{self, Stored};
use crate::sync::{carddav, dav};

/// How long an item being edited is locked for, refreshed at half that
/// while its editor is open; a lock left behind (Picacho quit) is gone
/// after it.
pub const LOCK_SECONDS: u32 = 300;
/// The most locks kept at once (an editor of each kind holds one).
const MOST_LOCKS: usize = 8;
/// The locks held, as last kept (JSON), so those left behind by a
/// Picacho that ended without releasing them are released at the next
/// launch (`release_leftover_event_locks`). This computer's alone: never
/// backed up, nor shared by settings sync.
const HELD_LOCKS: &str = "calendar_held_locks";
/// How long quitting waits for its locks to be released (computers: a
/// phone's app isn't quit, it's suspended).
#[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
const RELEASE_ON_QUIT: std::time::Duration = std::time::Duration::from_secs(3);

/// An item edited on its server, by its UID: an event or a task on a
/// CalDAV calendar, a note (journal entry) in one of its notebooks, or a
/// contact in a CardDAV address book.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum EditItem {
    Event(String),
    Task(String),
    /// A note: its notebook's id (its calendar's address) and its UID.
    Note {
        notebook: String,
        uid: String,
    },
    Card(String),
}

impl EditItem {
    /// How its lock is kept (`Backend::event_locks`).
    fn key(&self) -> String {
        match self {
            Self::Event(uid) => format!("event:{uid}"),
            Self::Task(uid) => format!("task:{uid}"),
            Self::Note { notebook, uid } => format!("note:{notebook}\n{uid}"),
            Self::Card(uid) => format!("card:{uid}"),
        }
    }
    fn uid(&self) -> &str {
        match self {
            Self::Event(uid) | Self::Task(uid) | Self::Card(uid) => uid,
            Self::Note { uid, .. } => uid,
        }
    }
    /// The kind of source it's in.
    fn pim(&self) -> Pim {
        match self {
            Self::Card(_) => Pim::Contacts,
            _ => Pim::Calendar,
        }
    }
    /// The calendar component a collection must take for it (RFC 4791
    /// §5.2.3); `None` for a contact.
    fn component(&self) -> Option<&'static str> {
        match self {
            Self::Event(_) => Some("VEVENT"),
            Self::Task(_) => Some("VTODO"),
            Self::Note { .. } => Some("VJOURNAL"),
            Self::Card(_) => None,
        }
    }
    /// The name ending a copy is given where its own is taken.
    fn extension(&self) -> &'static str {
        match self {
            Self::Card(_) => ".vcf",
            _ => ".ics",
        }
    }
    /// What's said where the collection chosen isn't there any more.
    fn gone(&self) -> &'static str {
        match self {
            Self::Card(_) => t!("manage-calendar-edits-that-address-book-is-no-longer-here"),
            _ => t!("manage-calendar-edits-that-calendar-is-no-longer-here"),
        }
    }
    /// What's said where it's in one collection alone.
    fn only_one(&self) -> &'static str {
        match self {
            Self::Event(_) => t!("manage-calendar-edits-this-is-the-only-calendar"),
            _ => t!("manage-calendar-edits-this-is-the-only-place-its-in"),
        }
    }
    /// What's said where it isn't kept here any more.
    fn missing(&self) -> &'static str {
        match self {
            Self::Card(_) => t!("manage-calendar-edits-this-contact-is-no-longer-here"),
            Self::Task(_) => t!("manage-calendar-this-task-is-no-longer-on"),
            _ => t!("manage-calendar-this-event-is-no-longer-in"),
        }
    }
    /// What's said where the server doesn't bind.
    fn cant_bind(&self) -> &'static str {
        match self {
            Self::Card(_) => t!("manage-calendar-edits-this-server-cant-show-one-contact"),
            _ => t!("sync-caldav-this-calendar-server-cant-show-one-event"),
        }
    }
}

/// What locking an item being edited came to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditLock {
    /// Locked here, for `seconds` unless refreshed.
    Held { seconds: u32 },
    /// Someone else is editing it: the server holds their lock.
    Taken,
    /// Its server doesn't lock, or it isn't on a CalDAV or CardDAV server.
    Unsupported,
}

/// What an item's editor can do on its server (`begin_item_edit`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditSession {
    pub lock: EditLock,
    /// It can be shown in more of the server's collections (`bind_item`).
    pub binds: bool,
    /// It can be copied to more of the server's collections (`copy_item`).
    pub copies: bool,
}

impl EditSession {
    const NONE: EditSession = EditSession {
        lock: EditLock::Unsupported,
        binds: false,
        copies: false,
    };
}

/// A lock held on an item being edited.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HeldLock {
    /// The source it's in: a calendar source, or (`contacts`) a contacts
    /// source.
    source: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    contacts: bool,
    href: String,
    token: String,
}

/// A collection an item can also be shown in, or copied to
/// (`item_bind_choices`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindChoice {
    pub href: String,
    pub name: String,
    /// `#RRGGBB`, or empty.
    pub color: String,
    /// The item is in it already.
    pub bound: bool,
}

/// Where an item is: its listing edited (collection, href, ETag), and its
/// UID's listings in the server's other collections.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Listing {
    collection: String,
    href: String,
    etag: String,
}

/// An item on its server, as found within its source (`Backend::place`).
struct Place {
    client: dav::Client,
    /// What other clients are told holds a lock.
    owner: String,
    listing: Listing,
    others: Vec<Listing>,
    /// The server's other collections that can take it.
    collections: Vec<BindChoice>,
}

/// What other clients are told holds a lock: the account's name on the
/// server, which it knows already.
fn lock_owner(user: &str) -> String {
    let user = user.trim();
    if user.is_empty() || user.len() > 256 {
        "Picacho".to_owned()
    } else {
        format!("Picacho ({user})")
    }
}

/// Whether a collection's components take `component` (none listed: any).
fn takes(components: &[String], component: &str) -> bool {
    components.is_empty() || components.iter().any(|k| k == component)
}

/// Whether `href` is on the same server as `other`.
fn same_origin(href: &str, other: &str) -> bool {
    match (url::Url::parse(href), url::Url::parse(other)) {
        (Ok(a), Ok(b)) => a.origin() == b.origin(),
        _ => false,
    }
}

impl Backend {
    /// Runs `work` within the source `item` is in.
    fn within_item<T>(&self, item: &EditItem, work: impl FnOnce() -> T) -> T {
        match item {
            EditItem::Event(uid) | EditItem::Task(uid) => match self.route_event(uid) {
                Some(id) => self.in_calendar_source(&id, work),
                None => work(),
            },
            EditItem::Note { notebook, .. } => match self.notebook(notebook) {
                Some(nb) if !nb.local() => self.in_calendar_source(&nb.source, work),
                _ => work(),
            },
            EditItem::Card(uid) => match self.route_card(uid) {
                Some(id) => self.in_contacts_source(&id, work),
                None => work(),
            },
        }
    }

    /// The source worked within of `item`'s kind's: its server's DAV
    /// client, and the account's name there. `None` where it isn't a
    /// CalDAV or CardDAV server.
    fn source_client(&self, contacts: bool) -> Result<Option<(dav::Client, String)>> {
        if contacts {
            let Some(server) = self.contacts_server().filter(carddav_server) else {
                return Ok(None);
            };
            let c = carddav::dav_client(
                &server,
                &self.contacts_password()?,
                self.contacts_tls(&server)?,
            )?;
            return Ok(Some((c, server.user)));
        }
        let Some(server) = self.calendar_server().filter(|s| s.dav() && !s.tasks_only) else {
            return Ok(None);
        };
        let c = caldav::dav_client(
            &server,
            &self.calendar_password()?,
            self.calendar_tls(&server)?,
        )?;
        Ok(Some((c, server.user)))
    }

    /// `item` on its server, within its source: `None` where it isn't on
    /// a CalDAV or CardDAV server, or not written there yet.
    fn place(&self, item: &EditItem) -> Result<Option<Place>> {
        if item.uid().is_empty() {
            return Ok(None);
        }
        let Some((listing, others, collections)) = self.listings(item) else {
            return Ok(None);
        };
        let Some((client, user)) = self.source_client(matches!(item, EditItem::Card(_)))? else {
            return Ok(None);
        };
        let collections = collections
            .into_iter()
            .filter(|c| c.href != listing.collection && same_origin(&c.href, &listing.href))
            .map(|c| BindChoice {
                bound: others.iter().any(|o| o.collection == c.href),
                ..c
            })
            .collect();
        Ok(Some(Place {
            client,
            owner: lock_owner(&user),
            listing,
            others,
            collections,
        }))
    }

    /// `item`'s listing edited, its UID's other listings, and the
    /// collections that could take it, as kept here.
    fn listings(&self, item: &EditItem) -> Option<(Listing, Vec<Listing>, Vec<BindChoice>)> {
        let on_server =
            |l: &Listing| !l.href.is_empty() && dav_url(&l.href) && dav_url(&l.collection);
        let split = |all: Vec<Listing>, edited: Option<Listing>| {
            let edited = edited.or_else(|| all.iter().find(|l| on_server(l)).cloned())?;
            on_server(&edited).then_some(())?;
            let others = all
                .into_iter()
                .filter(|l| l.href != edited.href && on_server(l))
                .collect();
            Some((edited, others))
        };
        let calendars = |component: &str| -> Vec<BindChoice> {
            self.calendars()
                .into_iter()
                .filter(|c| c.writable && takes(&c.components, component))
                .map(|c| BindChoice {
                    href: c.href,
                    name: c.name,
                    color: c.color,
                    bound: false,
                })
                .collect()
        };
        let of = |s: &Stored| Listing {
            collection: s.calendar.clone(),
            href: s.href.clone(),
            etag: s.etag.clone(),
        };
        match item {
            EditItem::Event(uid) => {
                let all: Vec<Listing> = self
                    .cached_events()
                    .iter()
                    .filter(|s| s.event.uid == *uid)
                    .map(of)
                    .collect();
                let edited = self.stored_event(uid).map(|s| of(&s));
                let (edited, others) = split(all, edited)?;
                Some((edited, others, calendars("VEVENT")))
            }
            EditItem::Task(uid) => {
                let all: Vec<Listing> = self
                    .calendar_tasks()
                    .iter()
                    .filter(|s| s.event.uid == *uid)
                    .map(of)
                    .collect();
                let (edited, others) = split(all, None)?;
                Some((edited, others, calendars("VTODO")))
            }
            EditItem::Note { notebook, uid } => {
                let nb = self.notebook(notebook).filter(|nb| !nb.local())?;
                let note = self.user_note(notebook, uid).filter(|n| !n.waiting)?;
                let source = nb.source.clone();
                let notebooks: Vec<crate::manage::backend::journal::Notebook> = self
                    .notebooks()
                    .into_iter()
                    .filter(|n| n.source == source && !n.local() && n.calendar.is_some())
                    .collect();
                let all: Vec<Listing> = self
                    .user_notes(None)
                    .into_iter()
                    .filter(|n| n.uid() == uid && !n.waiting)
                    .filter(|n| notebooks.iter().any(|b| b.id == n.notebook))
                    .map(|n| Listing {
                        collection: n.notebook,
                        href: n.href,
                        etag: n.etag,
                    })
                    .collect();
                let edited = Listing {
                    collection: note.notebook,
                    href: note.href,
                    etag: note.etag,
                };
                let (edited, others) = split(all, Some(edited))?;
                let choices = notebooks
                    .into_iter()
                    .filter(|n| n.writable)
                    .map(|n| BindChoice {
                        href: n.id,
                        name: n.name,
                        color: n.color,
                        bound: false,
                    })
                    .collect();
                Some((edited, others, choices))
            }
            EditItem::Card(uid) => {
                let server = self.contacts_server().filter(carddav_server)?;
                let book_of = |href: &str| {
                    server
                        .books
                        .keys()
                        .find(|b| url::Url::parse(b).is_ok_and(|u| dav::in_collection(href, &u)))
                        .cloned()
                };
                let all: Vec<Listing> = self
                    .contacts()
                    .into_iter()
                    .filter(|c| c.uid == *uid && !c.href.is_empty())
                    .filter_map(|c| {
                        Some(Listing {
                            collection: book_of(&c.href)?,
                            href: c.href,
                            etag: c.etag,
                        })
                    })
                    .collect();
                let (edited, others) = split(all, None)?;
                let choices = server
                    .books_in_order()
                    .into_iter()
                    .filter(|(_, l)| l.writable)
                    .map(|(href, l)| BindChoice {
                        href: href.clone(),
                        name: if l.name.is_empty() {
                            href.clone()
                        } else {
                            l.name.clone()
                        },
                        color: String::new(),
                        bound: false,
                    })
                    .collect();
                Some((edited, others, choices))
            }
        }
    }

    /// Opens `item` for editing on its server: locks it where the server
    /// locks, and says whether it binds and can be copied. Nothing for
    /// items elsewhere (JMAP, Google, Exchange, feeds, this computer) or
    /// not written to the server yet.
    pub fn begin_item_edit(&self, item: &EditItem) -> Result<EditSession> {
        self.within_item(item, || {
            let Some(place) = self.place(item)? else {
                return Ok(EditSession::NONE);
            };
            let support = dav::edit::edit_support(&place.client, &place.listing.collection)?;
            let copies = !place.collections.is_empty();
            let session = |lock| EditSession {
                lock,
                binds: support.binds,
                copies,
            };
            if !support.locks {
                return Ok(session(EditLock::Unsupported));
            }
            // Opened again while still held: kept on.
            match self.held_lock(item) {
                Some(held) if held.href == place.listing.href => {
                    if let Ok(lock) = self.refresh_item_lock(item) {
                        return Ok(session(lock));
                    }
                }
                Some(_) => {
                    let _ = self.end_item_edit(item);
                }
                None => {}
            }
            let lock = match dav::edit::lock(
                &place.client,
                &place.listing.href,
                &place.owner,
                LOCK_SECONDS,
            )? {
                dav::edit::Locking::Held(lock) => {
                    self.keep_lock(
                        item,
                        HeldLock {
                            source: pim_sources::current(item.pim()).unwrap_or_default(),
                            contacts: item.pim() == Pim::Contacts,
                            href: place.listing.href.clone(),
                            token: lock.token,
                        },
                    );
                    EditLock::Held {
                        seconds: lock.seconds.unwrap_or(LOCK_SECONDS).min(LOCK_SECONDS),
                    }
                }
                dav::edit::Locking::Taken => EditLock::Taken,
                dav::edit::Locking::Unsupported => EditLock::Unsupported,
            };
            Ok(session(lock))
        })
    }

    /// Runs `work` with the DAV client of the source `held` is in.
    fn with_held<T>(
        &self,
        held: &HeldLock,
        work: impl FnOnce(&dav::Client) -> Result<T>,
    ) -> Result<Option<T>> {
        let run = || match self.source_client(held.contacts)? {
            Some((c, _)) => work(&c).map(Some),
            None => Ok(None),
        };
        if held.contacts {
            self.in_contacts_source(&held.source, run)
        } else {
            self.in_calendar_source(&held.source, run)
        }
    }

    /// Keeps the lock on `item` for `LOCK_SECONDS` more, while its editor
    /// is open. A lock the server no longer has is forgotten here
    /// (`Unsupported` after that); one that couldn't be refreshed now (the
    /// server unreachable) is kept, to try again.
    pub fn refresh_item_lock(&self, item: &EditItem) -> Result<EditLock> {
        let Some(held) = self.held_lock(item) else {
            return Ok(EditLock::Unsupported);
        };
        let refreshed = self
            .with_held(&held, |c| {
                dav::edit::refresh_lock(c, &held.href, &held.token, LOCK_SECONDS)
            })
            .and_then(|r| r.with_context(|| t!("manage-calendar-no-calendar-server-is-set-up")));
        match refreshed {
            Ok(seconds) => Ok(EditLock::Held {
                seconds: seconds.unwrap_or(LOCK_SECONDS).min(LOCK_SECONDS),
            }),
            Err(e) => {
                if dav::edit::lock_lost(&e) {
                    self.take_lock(item, &held.token);
                }
                Err(e)
            }
        }
    }

    /// Closes `item`'s editor on its server: releases its lock, if one is
    /// held. Nothing to do otherwise.
    pub fn end_item_edit(&self, item: &EditItem) -> Result<()> {
        let Some(held) = self.held_lock(item) else {
            return Ok(());
        };
        // No longer submitted from here on, whatever the server says.
        self.take_lock(item, &held.token);
        self.release(&held)
    }

    /// Tells the server `held` is let go of.
    fn release(&self, held: &HeldLock) -> Result<()> {
        if let Ok(at) = url::Url::parse(&held.href) {
            dav::locks::forget(&at, &held.token);
        }
        self.with_held(held, |c| dav::edit::unlock(c, &held.href, &held.token))
            .map(drop)
    }

    /// Releases the lock on `item` before a change through another of its
    /// addresses than `keeping` (a move, another collection's binding) or
    /// its deletion (`keeping` `None`): the lock is on the address it was
    /// taken at. Not worth failing the change over.
    pub(super) fn yield_item_lock(&self, item: &EditItem, keeping: Option<&str>) {
        if self
            .held_lock(item)
            .is_some_and(|h| keeping != Some(h.href.as_str()))
        {
            let _ = self.end_item_edit(item);
        }
    }

    /// Releases every lock held (Picacho quitting), waiting at most
    /// `RELEASE_ON_QUIT`: those not released by then end with the
    /// server's timeout, and at the next launch.
    #[cfg_attr(any(target_os = "android", target_os = "ios"), allow(dead_code))]
    pub fn release_event_locks(self: &Arc<Self>) {
        let held: Vec<(String, HeldLock)> = self
            .event_locks
            .lock()
            .unwrap()
            .iter()
            .map(|(k, h)| (k.clone(), h.clone()))
            .collect();
        if held.is_empty() {
            return;
        }
        let (done, wait) = std::sync::mpsc::channel();
        let backend = self.clone();
        let spawned = crate::sys::thread::Builder::new()
            .name("picacho-unlock".into())
            .spawn(move || {
                for (key, held) in held {
                    backend.forget_lock(&key, &held.token);
                    let _ = backend.release(&held);
                }
                let _ = done.send(());
            });
        if spawned.is_ok() {
            let _ = wait.recv_timeout(RELEASE_ON_QUIT);
        }
    }

    /// Releases the locks a Picacho that ended without releasing them left
    /// on their servers (kept in `HELD_LOCKS`), those held now aside. One
    /// that can't be released now ends with the server's timeout.
    pub fn release_leftover_event_locks(&self) {
        let kept = self.kept_locks();
        if kept.is_empty() {
            return;
        }
        let held: Vec<HeldLock> = self.event_locks.lock().unwrap().values().cloned().collect();
        for left in kept.iter().filter(|k| !held.contains(k)) {
            let _ = self.release(left);
        }
        self.write_kept_locks(&held);
    }

    /// The locks kept in `HELD_LOCKS`, those that couldn't be one left out.
    fn kept_locks(&self) -> Vec<HeldLock> {
        let mut kept: Vec<HeldLock> = self
            .store
            .preference(HELD_LOCKS)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        kept.retain(|k| dav::locks::is_token(&k.token) && dav_url(&k.href));
        kept.truncate(MOST_LOCKS);
        kept
    }

    fn write_kept_locks(&self, held: &[HeldLock]) {
        let text = serde_json::to_string(held).unwrap_or_default();
        if self.store.preference(HELD_LOCKS).unwrap_or_default() != text {
            let _ = self.store.set_preference(HELD_LOCKS, &text);
        }
    }

    fn held_lock(&self, item: &EditItem) -> Option<HeldLock> {
        self.event_locks.lock().unwrap().get(&item.key()).cloned()
    }

    fn keep_lock(&self, item: &EditItem, held: HeldLock) {
        let key = item.key();
        let mut locks = self.event_locks.lock().unwrap();
        if locks.len() >= MOST_LOCKS && !locks.contains_key(&key) {
            // Editors open a few at a time: those left behind are let go
            // of here, and end with the server's timeout.
            for (_, old) in locks.drain() {
                if let Ok(at) = url::Url::parse(&old.href) {
                    dav::locks::forget(&at, &old.token);
                }
            }
        }
        locks.insert(key, held);
        let held: Vec<HeldLock> = locks.values().cloned().collect();
        drop(locks);
        self.write_kept_locks(&held);
    }

    /// Forgets the lock `token` on `item` here, and stops submitting it.
    fn take_lock(&self, item: &EditItem, token: &str) {
        self.forget_lock(&item.key(), token);
    }

    fn forget_lock(&self, key: &str, token: &str) {
        let mut locks = self.event_locks.lock().unwrap();
        if let Some(held) = locks.get(key).filter(|h| h.token == token) {
            if let Ok(at) = url::Url::parse(&held.href) {
                dav::locks::forget(&at, token);
            }
            locks.remove(key);
            let held: Vec<HeldLock> = locks.values().cloned().collect();
            drop(locks);
            self.write_kept_locks(&held);
        }
    }

    /// The collections `item` could also be shown in or copied to: its
    /// server's others that take it and can be written, each saying
    /// whether it's in it already. Empty where it isn't on a CalDAV or
    /// CardDAV server.
    pub fn item_bind_choices(&self, item: &EditItem) -> Vec<BindChoice> {
        self.within_item(item, || {
            let Some((listing, others, collections)) = self.listings(item) else {
                return Vec::new();
            };
            collections
                .into_iter()
                .filter(|c| c.href != listing.collection && same_origin(&c.href, &listing.href))
                .map(|c| BindChoice {
                    bound: others.iter().any(|o| o.collection == c.href),
                    ..c
                })
                .collect()
        })
    }

    /// The choice `collection` for `item` on its server, checked: one it
    /// can be put in.
    fn choice(item: &EditItem, place: &Place, collection: &str) -> Result<BindChoice> {
        place
            .collections
            .iter()
            .find(|c| c.href == collection)
            .cloned()
            .with_context(|| item.gone().to_owned())
    }

    /// Shows `item` in `collection` too (BIND), on the same server: the
    /// same item, in both.
    pub fn bind_item(&self, item: &EditItem, collection: &str) -> Result<()> {
        self.within_item(item, || {
            let place = self
                .place(item)?
                .with_context(|| item.cant_bind().to_owned())?;
            if place.others.iter().any(|o| o.collection == collection) {
                return Ok(());
            }
            Self::choice(item, &place, collection)?;
            self.check_fits(item, collection)?;
            let listed = dav::edit::bind(
                &place.client,
                &place.listing.href,
                collection,
                item.cant_bind(),
            )?;
            self.list_again(item, &place.listing, collection, listed, true)
        })
    }

    /// Copies `item` to `collection` (COPY), on the same server: an item of
    /// its own there, with the same UID, changed apart from then on.
    pub fn copy_item(&self, item: &EditItem, collection: &str) -> Result<()> {
        self.within_item(item, || {
            let place = self
                .place(item)?
                .with_context(|| t!("manage-calendar-edits-this-cant-be-copied-here"))?;
            ensure!(
                !place.others.iter().any(|o| o.collection == collection),
                t!("sync-dav-edit-that-collection-has-it-already")
            );
            Self::choice(item, &place, collection)?;
            self.check_fits(item, collection)?;
            let listed = dav::edit::copy(
                &place.client,
                &place.listing.href,
                collection,
                item.extension(),
            )?;
            self.list_again(item, &place.listing, collection, listed, false)
        })
    }

    /// Takes `item` out of `collection` alone (UNBIND), where it is in
    /// another of the server's collections too; its last one is left to
    /// deleting it.
    pub fn unbind_item(&self, item: &EditItem, collection: &str) -> Result<()> {
        self.within_item(item, || {
            let Some(place) = self.place(item)? else {
                return Ok(());
            };
            let all: Vec<Listing> = std::iter::once(place.listing.clone())
                .chain(place.others.iter().cloned())
                .collect();
            let Some(there) = all.iter().find(|l| l.collection == collection).cloned() else {
                return Ok(());
            };
            // Only a binding of a resource bound elsewhere too: UNBIND of a
            // separate copy (its resource's last binding) would delete it.
            let rest: Vec<(&str, &str)> = all
                .iter()
                .filter(|l| l.href != there.href)
                .map(|l| (l.href.as_str(), l.etag.as_str()))
                .collect();
            ensure!(
                dav::edit::bindings(&place.client, (&there.href, &there.etag), &rest)
                    .contains(&true),
                item.only_one().to_owned()
            );
            // The lock was taken at that address: it goes with it.
            if self.held_lock(item).is_some_and(|h| h.href == there.href) {
                let _ = self.end_item_edit(item);
            }
            dav::edit::unbind(
                &place.client,
                &there.href,
                collection,
                t!("sync-caldav-this-event-has-no-resource-name"),
            )?;
            self.unlist(item, &there)
        })
    }

    /// Checks `item` fits in calendar `collection` (RFC 4791 §5.2.4–§5.2.9):
    /// an event or task within its limits. Notes and contacts have none
    /// kept here.
    fn check_fits(&self, item: &EditItem, collection: &str) -> Result<()> {
        let stored = match item {
            EditItem::Event(uid) => self.stored_event(uid),
            EditItem::Task(uid) => self
                .calendar_tasks()
                .into_iter()
                .find(|t| t.event.uid == *uid),
            _ => return Ok(()),
        };
        let (Some(stored), Some(component)) = (stored, item.component()) else {
            return Ok(());
        };
        let target = self
            .calendars()
            .into_iter()
            .find(|c| c.href == collection)
            .with_context(|| item.gone().to_owned())?;
        ensure!(
            target.writable && takes(&target.components, component),
            if matches!(item, EditItem::Task(_)) {
                t!("manage-calendar-edits-that-calendar-cant-take-tasks")
            } else {
                t!("manage-calendar-edits-that-calendar-cant-take-events")
            }
        );
        caldav::check_limits(&target.limits, &stored)
    }

    /// Keeps `item` as listed in `collection` too, after it was bound
    /// (`same`: the same resource) or copied there.
    fn list_again(
        &self,
        item: &EditItem,
        from: &Listing,
        collection: &str,
        listed: dav::edit::Listed,
        same: bool,
    ) -> Result<()> {
        let tag = |new: String, old: &str| {
            if new.is_empty() && same {
                old.to_owned()
            } else {
                new
            }
        };
        let etag = tag(listed.etag, &from.etag);
        match item {
            EditItem::Event(uid) | EditItem::Task(uid) => {
                let task = matches!(item, EditItem::Task(_));
                let mut all = if task {
                    self.calendar_tasks()
                } else {
                    self.calendar_events()
                };
                let first = all
                    .iter()
                    .find(|s| s.event.uid == *uid && s.href == from.href)
                    .cloned()
                    .with_context(|| item.missing().to_owned())?;
                all.push(Stored {
                    calendar: collection.to_owned(),
                    href: listed.href,
                    etag,
                    schedule_tag: tag(listed.schedule_tag, &first.schedule_tag),
                    ..first
                });
                if task {
                    self.keep_tasks(all)
                } else {
                    self.save_events(all)
                }
            }
            EditItem::Note { notebook, uid } => {
                let note = self
                    .user_note(notebook, uid)
                    .with_context(|| t!("manage-calendar-edits-this-note-is-no-longer-here"))?;
                let there = crate::manage::backend::journal::UserNote {
                    notebook: collection.to_owned(),
                    href: listed.href,
                    etag,
                    waiting: false,
                    ..note
                };
                self.store.save_journal_note(
                    collection,
                    uid,
                    there.changed(),
                    crate::manage::store::JournalState::Clean,
                    &serde_json::to_string(&there)?,
                )
            }
            EditItem::Card(uid) => {
                let mut cards = self.contacts();
                let first = cards
                    .iter()
                    .find(|c| c.uid == *uid && c.href == from.href)
                    .cloned()
                    .with_context(|| item.missing().to_owned())?;
                cards.push(crate::sync::carddav::Card {
                    href: listed.href,
                    etag,
                    ..first
                });
                self.keep_contacts(&cards)
            }
        }
    }

    /// Forgets `item`'s listing `there`, taken out of its collection.
    fn unlist(&self, item: &EditItem, there: &Listing) -> Result<()> {
        match item {
            EditItem::Event(uid) => {
                let mut events = self.calendar_events();
                events.retain(|s| !(s.event.uid == *uid && s.href == there.href));
                self.save_events(events)
            }
            EditItem::Task(uid) => {
                let mut tasks = self.calendar_tasks();
                tasks.retain(|s| !(s.event.uid == *uid && s.href == there.href));
                self.keep_tasks(tasks)
            }
            EditItem::Note { uid, .. } => self.store.remove_journal_note(&there.collection, uid),
            EditItem::Card(uid) => {
                let mut cards = self.contacts();
                cards.retain(|c| !(c.uid == *uid && c.href == there.href));
                self.keep_contacts(&cards)
            }
        }
    }

    /// Opens event `uid` for editing on its server (`begin_item_edit`).
    #[cfg(test)]
    pub fn begin_event_edit(&self, uid: &str) -> Result<EditSession> {
        self.begin_item_edit(&EditItem::Event(uid.to_owned()))
    }
    /// `refresh_item_lock` for event `uid`.
    #[cfg(test)]
    pub fn refresh_event_lock(&self, uid: &str) -> Result<EditLock> {
        self.refresh_item_lock(&EditItem::Event(uid.to_owned()))
    }
    /// `end_item_edit` for event `uid`.
    pub fn end_event_edit(&self, uid: &str) -> Result<()> {
        self.end_item_edit(&EditItem::Event(uid.to_owned()))
    }
    /// `yield_item_lock` for event `uid`.
    pub(super) fn yield_event_lock(&self, uid: &str, keeping: Option<&str>) {
        self.yield_item_lock(&EditItem::Event(uid.to_owned()), keeping)
    }
    /// The calendars event `uid` could also be shown in (`item_bind_choices`).
    #[cfg(test)]
    pub fn event_bind_choices(&self, uid: &str) -> Vec<BindChoice> {
        self.item_bind_choices(&EditItem::Event(uid.to_owned()))
    }
    /// Shows event `uid` in `calendar` too (BIND), on the same CalDAV
    /// server: the same event, in both. Returns it as listed there.
    #[cfg(test)]
    pub fn bind_event(&self, uid: &str, calendar: &str) -> Result<Stored> {
        let item = EditItem::Event(uid.to_owned());
        if let Some(there) = self.within_item(&item, || {
            self.calendar_events()
                .into_iter()
                .find(|s| s.event.uid == uid && s.calendar == calendar)
        }) {
            return Ok(there);
        }
        self.bind_item(&item, calendar)?;
        self.within_item(&item, || {
            self.calendar_events()
                .into_iter()
                .find(|s| s.event.uid == uid && s.calendar == calendar)
        })
        .with_context(|| t!("manage-calendar-this-event-is-no-longer-in"))
    }
    /// Takes event `uid` out of `calendar` alone (`unbind_item`).
    #[cfg(test)]
    pub fn unbind_event(&self, uid: &str, calendar: &str) -> Result<()> {
        self.unbind_item(&EditItem::Event(uid.to_owned()), calendar)
    }
}

/// Whether `server` is a CardDAV server's own (not a mail account's API,
/// a directory or Pinal's sealed contacts).
fn carddav_server(server: &carddav::Server) -> bool {
    server.ldap.is_none()
        && [
            &server.jmap_account,
            &server.graph_account,
            &server.ews_account,
            &server.google_account,
            &server.proton_account,
            &server.tuta_account,
            &server.pinal_account,
        ]
        .iter()
        .all(|a| a.is_empty())
}

/// Whether `href` is a CalDAV or CardDAV server's address (rather than a
/// JMAP or other API's id).
fn dav_url(href: &str) -> bool {
    url::Url::parse(href).is_ok_and(|u| matches!(u.scheme(), "https" | "http"))
}

#[cfg(test)]
#[path = "calendar_edits_tests.rs"]
mod tests;
