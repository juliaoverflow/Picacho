//! The inbox's category tabs (see `manage::categories`): Primary,
//! Transactions, Updates, Promotions, Social and Forums above an inbox's
//! list, each with its unread count; moving senders from one to another
//! (a message's menu, or dragging messages onto a tab); the filter menu's
//! switch and Settings → Rules & Layout's card. Which tabs' new mail is
//! announced is Settings → Inbox Control's (`inbox_control`).
//!
//! Each listed message is sorted from a quick look at once, and from a
//! whole one (receipts, packages, codes, and the inbox category model when
//! Settings → Local AI → Sort the inbox is on) in the background, kept per
//! message (`Sorter`), so filtering the list never waits for it. Moving
//! senders also teaches the model, on this computer (`learn_from_moved`).
use super::*;
use crate::manage::categories::{
    self as cats, Categorizing, Category, Known, Place, Sorter, SortingAi,
};
use crate::manage::local_ai;
use std::sync::atomic::{AtomicU64, Ordering};

/// A tab above the inbox: a category's, or All Mail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tab {
    Is(Category),
    /// The whole inbox, each row saying where it was sorted.
    All,
}

impl From<Place> for Tab {
    fn from(place: Place) -> Self {
        match place {
            Place::Is(c) => Self::Is(c),
            Place::AllMail => Self::All,
        }
    }
}

impl Tab {
    pub(super) fn place(self) -> Place {
        match self {
            Self::Is(c) => Place::Is(c),
            Self::All => Place::AllMail,
        }
    }
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Is(c) => c.key(),
            Self::All => "all",
        }
    }
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Is(c) => c.label(),
            Self::All => t!("categories-all-mail"),
        }
    }
    pub(super) fn about(self) -> &'static str {
        match self {
            Self::Is(c) => c.about(),
            Self::All => t!("categories-all-mail-about"),
        }
    }
    pub(super) fn icon(self) -> &'static str {
        match self {
            Self::Is(c) => c.icon(),
            Self::All => "all-mail",
        }
    }
    /// Its own color; Primary and All Mail go by the accent.
    pub(super) fn hue(self) -> Option<Hue> {
        match self {
            Self::Is(c) => hue_of(c),
            Self::All => None,
        }
    }
}

/// A category's color, telling its tab and its rows' tags apart from the
/// others'. Primary is the accent's.
pub(super) fn hue_of(category: Category) -> Option<Hue> {
    Some(match category {
        Category::Primary => return None,
        Category::Transactions => Hue::Amber,
        Category::Travel => Hue::Sky,
        Category::Finance => Hue::Teal,
        Category::Security => Hue::Red,
        Category::Events => Hue::Lime,
        Category::Developer => Hue::Slate,
        Category::Jobs => Hue::Brown,
        Category::Health => Hue::Green,
        Category::Support => Hue::Fuchsia,
        Category::Updates => Hue::Blue,
        Category::Newsletters => Hue::Indigo,
        Category::Promotions => Hue::Pink,
        Category::Social => Hue::Violet,
        Category::Forums => Hue::Orange,
    })
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum CatAction {
    /// Shows a tab's mail.
    Tab(Category),
    /// Shows the whole inbox (All Mail, the last tab).
    AllMail,
    /// Scrolls the tabs toward their start (`false`) or end (`true`).
    ScrollTabs(bool),
    /// Turns the inbox's categories on or off.
    ToggleEnabled,
    /// Turns a category's tab on or off.
    ToggleTab(Category),
    /// Puts a tab (All Mail's too) where another is: one dragged onto
    /// another, or moved by one.
    MoveTab(Tab, Tab),
    /// Lists the tabs to move these messages' senders to (none: the
    /// selection's).
    Menu(Vec<String>),
    /// Sorts these messages' senders (none: the selection's) into a
    /// category from now on.
    MoveSenders(Vec<String>, Category),
    /// Forgets where a sender (an address or `@domain`) was sorted.
    ForgetSender(String),
}

/// A tab dragged along the row, to put it elsewhere.
#[derive(Clone)]
pub(super) struct CategoryDrag {
    tab: Tab,
    label: String,
}

/// The inbox's sorting, as the window has it.
pub(super) struct Sorting {
    /// What sorts listed mail; shared with searches (`category:`). Changed
    /// through `sorter_mut`, which counts each change (`generation`).
    pub(super) sorter: Arc<Sorter>,
    /// Bumped by each change to `sorter`: the row pass's verdicts of
    /// another generation are worked out again.
    generation: u64,
    /// The tab shown.
    pub(super) tab: Tab,
    /// Each tab's unread listed mail, by `Category as usize`, and the
    /// whole inbox's.
    pub(super) unread: [usize; Category::ALL.len()],
    pub(super) all_unread: usize,
    /// Where the tabs' row is scrolled, on a desktop.
    pub(super) tabs_scroll: ScrollHandle,
    /// Listed mail only looked at quickly so far.
    wanted: bool,
    /// A whole look at it is running.
    looking: bool,
    /// When rows not held were last all looked through for a whole look
    /// and none was left to take (`sort_in_background`).
    unheld_done: Option<std::time::Instant>,
    /// What was found in mail before (`Store::looks`) has been read: until
    /// then, nothing is looked at closely again.
    looks_loaded: bool,
    /// The accounts' list revisions when who is known was last read, and
    /// when.
    known_read: Option<(Vec<u64>, std::time::Instant)>,
    known_loading: bool,
    /// Settings → Local AI → Sort the inbox: the inbox category model
    /// sorts too. Its model downloading, how far it has got, and what went
    /// wrong getting it.
    pub(super) ai_on: bool,
    pub(super) ai_busy: bool,
    pub(super) ai_progress: Arc<AtomicU64>,
    pub(super) ai_error: Option<String>,
}

/// Who is known is read again at most this often while mail changes.
const KNOWN_EVERY: Duration = Duration::from_secs(60);
/// How many messages one background look looks at closely (see
/// `sort_in_background`).
const CLOSE_LOOK_PART: usize = 4000;
/// How long rows not held go without being looked through again for a
/// whole look, once none was left to take (`Sorting::unheld_done`).
const UNHELD_AGAIN: std::time::Duration = std::time::Duration::from_secs(600);
/// How many messages not looked at yet the window looks at quickly itself
/// as a list is sorted (mail just arrived); the rest are looked at in the
/// background.
const QUICK_AT_MOST: usize = 48;
/// How many of a moved sender's messages the model learns from.
const LESSONS_PER_SENDER: usize = 12;
/// How wide the fade is at an end of the row of tabs with more past it.
const TABS_FADE: f32 = 56.;

impl Sorting {
    /// The sorter, to change: another generation of it.
    pub(super) fn sorter_mut(&mut self) -> &mut Sorter {
        self.generation += 1;
        Arc::make_mut(&mut self.sorter)
    }
    /// Which change to the sorter it is at (`sorter_mut`).
    pub(super) fn generation(&self) -> u64 {
        self.generation
    }
    pub(super) fn load(store: &Store) -> Self {
        let prefs = Categorizing::load(store);
        Self {
            tab: Self::first_tab(&prefs),
            sorter: Arc::new(Sorter::new(prefs)),
            generation: 0,
            unread: [0; Category::ALL.len()],
            all_unread: 0,
            tabs_scroll: ScrollHandle::new(),
            wanted: false,
            looking: false,
            unheld_done: None,
            looks_loaded: false,
            known_read: None,
            known_loading: false,
            ai_on: local_ai::categories_enabled(store),
            ai_busy: false,
            ai_progress: Arc::default(),
            ai_error: None,
        }
    }
    pub(super) fn prefs(&self) -> &Categorizing {
        &self.sorter.prefs
    }
    /// The tab the inbox opens on: the first in the row.
    fn first_tab(prefs: &Categorizing) -> Tab {
        prefs.row().first().map_or(Tab::All, |p| Tab::from(*p))
    }
    /// The tab rows not listed yet wait in: Primary's, or the first where
    /// Primary has none.
    pub(super) fn placeholder_tab(&self) -> Option<Category> {
        let tabs = self.prefs().tabs();
        if tabs.contains(&Category::Primary) {
            Some(Category::Primary)
        } else {
            tabs.first().copied()
        }
    }
    /// The tab the inbox opens on.
    pub(super) fn default_tab(&self) -> Tab {
        Self::first_tab(self.prefs())
    }
    /// The tabs shown, in order: the categories with one, and All Mail
    /// where it was put.
    pub(super) fn tabs(&self) -> Vec<Tab> {
        self.prefs().row().into_iter().map(Tab::from).collect()
    }
    /// Whether who is known has been read at least once: until then,
    /// everyone would look new to the Screener.
    pub(super) fn known_ready(&self) -> bool {
        self.known_read.is_some()
    }
    /// A tab's unread listed mail.
    pub(super) fn unread_in(&self, tab: Tab) -> usize {
        match tab {
            Tab::Is(c) => self.unread[c as usize],
            Tab::All => self.all_unread,
        }
    }
}

impl MailApp {
    /// Whether the open mailbox shows category tabs: an inbox (one
    /// account's, or every account's together), sorted, and not results
    /// or subscriptions shown in its place.
    pub(super) fn shows_categories(&self) -> bool {
        self.sorting.prefs().sorting()
            && self.folder == Folder::Inbox
            && self.lens == inbox_control::Lens::Inbox
            && self.local_results.is_none()
            && !self.subs_open
            && !self.summary_open
    }

    /// Before the list is filtered: looks quickly at listed mail not looked
    /// at yet (a whole look follows, `sort_in_background`). Returns the
    /// sorter when the list is sorted into tabs or `searching` asks for a
    /// category; `count_tabs` then counts each tab's unread mail.
    pub(super) fn sort_listed(&mut self, searching: bool) -> Option<Arc<Sorter>> {
        let tabs = self.shows_categories();
        self.sorting.unread = [0; Category::ALL.len()];
        self.sorting.all_unread = 0;
        if !tabs && !searching {
            return None;
        }
        // Looking quickly changes what the sorter knows of the messages it
        // looks at alone: their verdicts are worked out again, not every
        // message's (`sorter_mut`).
        let sorter = Arc::make_mut(&mut self.sorting.sorter);
        let fresh: Vec<usize> = self
            .messages
            .held_rows()
            .filter(|(_, m)| !m.pending && sorter.content(m).is_none())
            .take(QUICK_AT_MOST)
            .map(|(i, _)| i)
            .collect();
        let wanted = sorter.look_quickly_at_most(
            self.messages
                .held_rows()
                .map(|(_, m)| &**m)
                .filter(|m| !m.pending),
            QUICK_AT_MOST,
        );
        self.sorting.wanted |= !wanted.is_empty();
        let entries = self.messages.entries();
        sorter.forget_unlisted(entries.len(), entries.iter().map(|e| &*e.id));
        for i in fresh {
            self.messages.forget_verdict(i);
        }
        Some(self.sorting.sorter.clone())
    }

    /// Counts each tab's unread mail, by the rows' verdicts (`holding`:
    /// mail waiting for its delivery, worked out for the whole list).
    pub(super) fn count_tabs(&mut self, holding: Option<&crate::manage::delivery::Holding>) {
        let extras = &self.thread_extras;
        let listed = &self.messages;
        let hides_reading = self.hides_reading("");
        let mut unread = [0; Category::ALL.len()];
        let mut all = 0;
        for (i, e) in listed.entries().iter().enumerate() {
            let v = listed.verdict(i);
            // Mail waiting in the Screener, or for its delivery
            // (`manage::delivery`), isn't in the inbox's tabs.
            if e.unread()
                && !e.pending()
                && !extras.contains(&*e.id)
                && v.admitted()
                && !holding.is_some_and(|h| super::held(h, e, v))
                && !v.screened()
                && !(hides_reading && self.in_reading(e))
            {
                unread[v.tab as usize] += 1;
                all += 1;
            }
        }
        self.sorting.unread = unread;
        self.sorting.all_unread = all;
    }

    /// Keeps only the open tab's rows. Placeholders (rows not listed yet)
    /// stay in Primary (or the first tab, where Primary has none), where
    /// they hold their places until they load.
    pub(super) fn keep_tab(&mut self) {
        let Tab::Is(tab) = self.sorting.tab else {
            // All Mail keeps every row.
            return;
        };
        let waits_here = self.sorting.placeholder_tab() == Some(tab);
        let listed = &self.messages;
        self.visible.retain(|&i| {
            if listed.entries()[i].pending() {
                waits_here
            } else {
                listed.verdict(i).tab == tab
            }
        });
    }

    /// Looks closely, in the background, at listed mail only looked at
    /// quickly (for receipts, package updates and codes); the list is
    /// sorted again with what is found. Asked for as the window draws.
    pub(super) fn sort_in_background(&mut self, cx: &mut Context<Self>) {
        if !self.sorting.wanted || self.sorting.looking {
            return;
        }
        // Not while mail is being checked (at launch, every account at
        // once): the whole look, with the category model, competed with it
        // and with the window for the cores. Asked again as the window
        // draws once the checks are done.
        if !self.sync_requests.is_empty() || !self.sorting.looks_loaded {
            return;
        }
        self.sorting.wanted = false;
        let sorter = self.sorting.sorter.clone();
        // The newest first, a part at a time: a long list's whole look (at
        // launch, every message, with the category model where it's on)
        // kept the cores busy for minutes before any of it showed, and
        // copying the whole list for it held up the window. What's left
        // is asked for again once this part is kept (`sort_listed`).
        let wanted: Vec<Mail> = self
            .messages
            .held_rows()
            .map(|(_, m)| m)
            .filter(|m| !m.pending && sorter.wants_close_look(m))
            .take(CLOSE_LOOK_PART)
            .map(|m| {
                let mut copy = m.to_mail();
                copy.body = crate::manage::model::OptText::NONE;
                copy.html = crate::manage::model::OptText::NONE;
                copy
            })
            .collect();
        // Rows not held fill the part, read in the background a page at a
        // time; not looked through again for a while when they had nothing
        // left to look at.
        let entries = self.messages.entries();
        let unheld: Vec<Arc<str>> = if wanted.len() < CLOSE_LOOK_PART
            && self
                .sorting
                .unheld_done
                .is_none_or(|t| t.elapsed() >= UNHELD_AGAIN)
        {
            (0..entries.len())
                .filter(|&i| self.messages.row(i).is_none() && !entries[i].pending())
                .map(|i| entries[i].id.clone())
                .collect()
        } else {
            Vec::new()
        };
        if wanted.is_empty() && unheld.is_empty() {
            return;
        }
        let loader = self.messages.loader().filter(|_| !unheld.is_empty());
        self.sorting.looking = true;
        let ai = sorter.model();
        let store = self.backend.store.clone();
        cx.spawn(async move |this, cx| {
            let (found, part) = cx
                .background_executor()
                .spawn(async move {
                    let mut wanted = wanted;
                    if let Some(loader) = loader {
                        for page in unheld.chunks(500) {
                            if wanted.len() >= CLOSE_LOOK_PART {
                                break;
                            }
                            let ids: Vec<&str> = page.iter().map(|id| &**id).collect();
                            wanted.extend(
                                loader
                                    .read(&ids)
                                    .into_iter()
                                    .filter(|m| !m.pending && sorter.wants_close_look(m))
                                    .take(CLOSE_LOOK_PART - wanted.len())
                                    .map(MailRow::into_mail),
                            );
                        }
                    }
                    let part = wanted.len() >= CLOSE_LOOK_PART;
                    let found = cats::look_closely(&refs(&wanted), ai.as_deref());
                    // Kept, so the next launch needn't look again.
                    if let Err(e) = store.save_looks(&found) {
                        eprintln!("Picacho: couldn't keep the inbox tabs' looks: {e:#}");
                    }
                    (found, part)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.sorting.looking = false;
                // A whole part found: there may be more (rows not held
                // too); none: every row not held was looked at.
                if part {
                    this.sorting.wanted = true;
                } else {
                    this.sorting.unheld_done = Some(std::time::Instant::now());
                }
                // What it found changes those messages' verdicts alone.
                for (id, ..) in &found {
                    if let Some(i) = this.messages.position(id) {
                        this.messages.forget_verdict(i);
                    }
                }
                Arc::make_mut(&mut this.sorting.sorter).keep(found);
                this.filter(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Reads what sorting found in mail before (`Store::looks`), off the
    /// window's thread, at launch: a large mailbox was looked at again,
    /// whole, every time Picacho started.
    pub(super) fn load_looks(&mut self, cx: &mut Context<Self>) {
        let store = self.backend.store.clone();
        cx.spawn(async move |this, cx| {
            let looks = cx
                .background_executor()
                .spawn(async move { store.looks() })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.sorting.looks_loaded = true;
                match looks {
                    Ok(looks) if !looks.is_empty() => {
                        this.sorting.sorter_mut().keep(looks);
                        this.filter(cx);
                    }
                    Ok(_) => {}
                    Err(e) => eprintln!("Picacho: couldn't read the inbox tabs' looks: {e:#}"),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Reads who is known (people written to, the address book, your own
    /// addresses) again when mail changed, at most every `KNOWN_EVERY`:
    /// their mail is Primary.
    pub(super) fn load_known(&mut self, cx: &mut Context<Self>) {
        if self.sorting.known_loading
            || !(self.sorting.prefs().sorting() || self.control.screener.enabled)
            || self.accounts.is_empty()
        {
            return;
        }
        let revisions: Vec<u64> = self
            .accounts
            .iter()
            .map(|a| self.backend.store.list_revision(&a.id))
            .collect();
        if let Some((read, at)) = &self.sorting.known_read
            && (*read == revisions || (read.len() == revisions.len() && at.elapsed() < KNOWN_EVERY))
        {
            return;
        }
        self.sorting.known_loading = true;
        let accounts = self.accounts.clone();
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let known = cx
                .background_executor()
                .spawn(async move { Known::load(&backend, &accounts) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.sorting.known_loading = false;
                this.sorting.known_read = Some((revisions, std::time::Instant::now()));
                if *this.sorting.sorter.known != known {
                    this.sorting.sorter_mut().known = Arc::new(known);
                    this.filter(cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn save_categories(&mut self, cx: &mut Context<Self>) {
        self.sorting.prefs().save(&self.backend.store);
        if !self.sorting.tabs().contains(&self.sorting.tab) {
            self.sorting.tab = self.sorting.default_tab();
        }
        self.filter(cx);
        cx.notify();
    }

    pub(super) fn cat_action(&mut self, action: CatAction, w: &mut Window, cx: &mut Context<Self>) {
        match action {
            CatAction::Tab(tab) => self.show_tab(Tab::Is(tab), cx),
            CatAction::AllMail => self.show_tab(Tab::All, cx),
            CatAction::ScrollTabs(later) => self.scroll_tabs(later, cx),
            CatAction::ToggleEnabled => {
                let prefs = &mut self.sorting.sorter_mut().prefs;
                prefs.enabled = !prefs.enabled;
                self.sorting.tab = self.sorting.default_tab();
                self.save_categories(cx);
                self.load_known(cx);
            }
            CatAction::ToggleTab(c) => {
                self.sorting.sorter_mut().prefs.toggle_tab(c);
                self.save_categories(cx);
            }
            CatAction::MoveTab(c, to) => {
                if c != to {
                    self.sorting
                        .sorter_mut()
                        .prefs
                        .move_to(c.place(), to.place());
                    self.save_categories(cx);
                }
            }
            CatAction::Menu(ids) => {
                let entries = self.cat_menu_entries(&ids);
                if !entries.is_empty() {
                    self.open_menu_here(entries, w, cx);
                }
            }
            CatAction::MoveSenders(ids, c) => {
                let senders = self.senders_of(&ids);
                if senders.is_empty() {
                    return;
                }
                let prefs = &mut self.sorting.sorter_mut().prefs;
                for s in &senders {
                    prefs.set_sender(s, Some(c));
                }
                self.learn_from_moved(&senders, c);
                let label = self.sorting.prefs().fold(c).label();
                let text = match senders.as_slice() {
                    [one] => t!("categories-moved-sender", from = one, category = label),
                    _ => t!(
                        "categories-moved-senders",
                        count = senders.len(),
                        category = label
                    ),
                };
                self.save_categories(cx);
                self.notice(text, false, cx);
            }
            CatAction::ForgetSender(address) => {
                self.sorting.sorter_mut().prefs.set_sender(&address, None);
                self.save_categories(cx);
            }
        }
    }

    /// Shows a tab's mail, bringing the tab into view where the row of
    /// tabs is scrolled.
    fn show_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        if self.sorting.tab != tab {
            self.sorting.tab = tab;
            self.selection.clear();
            self.filter(cx);
            self.scroll_list_to_top();
        }
        let tabs = self.sorting.tabs();
        if let Some(i) = tabs.iter().position(|t| *t == tab) {
            for scroll in [&self.sorting.tabs_scroll, &self.mobile.categories_scroll] {
                // The first and last go all the way, past the row's
                // padding, so no fade is left over them.
                if i == 0 {
                    scroll.set_offset(point(px(0.), scroll.offset().y));
                } else if i + 1 == tabs.len() {
                    scroll.set_offset(point(-scroll.max_offset().x, scroll.offset().y));
                } else {
                    scroll.scroll_to_item(i);
                }
            }
        }
        cx.notify();
    }

    /// Scrolls the row of tabs most of its width toward its end (`later`)
    /// or its start, as far as it goes.
    fn scroll_tabs(&mut self, later: bool, cx: &mut Context<Self>) {
        let scroll = &self.sorting.tabs_scroll;
        let (offset, max) = (-scroll.offset().x, scroll.max_offset().x);
        let step = (scroll.bounds().size.width * 0.7).max(px(80.));
        let to = if later { offset + step } else { offset - step };
        let to = to.clamp(px(0.), max.max(px(0.)));
        scroll.set_offset(point(-to, scroll.offset().y));
        cx.notify();
    }

    /// The senders of these messages (none: the selection's), lowercase,
    /// each once, in order.
    fn senders_of(&self, ids: &[String]) -> Vec<String> {
        let chosen: HashSet<&str> = if ids.is_empty() {
            self.selection.iter().map(String::as_str).collect()
        } else {
            ids.iter().map(String::as_str).collect()
        };
        let mut seen = HashSet::new();
        self.messages
            .entries()
            .iter()
            .filter(|m| chosen.contains(&*m.id))
            .map(|m| m.from.trim().to_lowercase())
            .filter(|from| !from.is_empty() && seen.insert(from.clone()))
            .collect()
    }

    /// The message menu's entry for moving its sender to another tab.
    pub(super) fn cat_entries(&self, m: &Mail) -> Vec<Entry> {
        if !self.sorting.prefs().sorting()
            || m.from.trim().is_empty()
            || self.folder == Folder::Drafts
        {
            return vec![];
        }
        vec![entry(
            t!("categories-move-to-category"),
            "inboxes",
            Action::Categories(CatAction::Menu(vec![m.id.clone()])),
        )]
    }

    /// The tabs to move messages' senders to, the one they're in checked.
    pub(super) fn cat_menu_entries(&self, ids: &[String]) -> Vec<Entry> {
        let chosen: HashSet<&str> = if ids.is_empty() {
            self.selection.iter().map(String::as_str).collect()
        } else {
            ids.iter().map(String::as_str).collect()
        };
        let sorter = &self.sorting.sorter;
        // The tabs the list shows them under (their verdicts): the menu is
        // drawn every frame it's up.
        let listed = &self.messages;
        let current: HashSet<Category> = (0..listed.len())
            .filter(|&i| chosen.contains(listed.id(i)))
            .map(|i| listed.verdict(i).tab)
            .collect();
        let only = (current.len() == 1)
            .then(|| current.iter().next().copied())
            .flatten();
        sorter
            .prefs
            .tabs()
            .into_iter()
            .map(|c| {
                checked(
                    t!("categories-move-to", category = c.label()),
                    only == Some(c),
                    Action::Categories(CatAction::MoveSenders(ids.to_vec(), c)),
                )
            })
            .collect()
    }

    /// A tab's menu: moving it along the row, or hiding it (but All
    /// Mail's, which stays).
    pub(super) fn cat_tab_menu(&self, tab: Tab) -> Vec<Entry> {
        let prefs = self.sorting.prefs();
        let mut entries = Vec::new();
        if let Some(before) = prefs.neighbour(tab.place(), false, true) {
            entries.push(entry(
                t!("categories-move-earlier"),
                "",
                Action::Categories(CatAction::MoveTab(tab, before.into())),
            ));
        }
        if let Some(after) = prefs.neighbour(tab.place(), true, true) {
            entries.push(entry(
                t!("categories-move-later"),
                "",
                Action::Categories(CatAction::MoveTab(tab, after.into())),
            ));
        }
        if let Tab::Is(category) = tab {
            entries.push(entry(
                t!("categories-hide-tab"),
                "eye-off",
                Action::Categories(CatAction::ToggleTab(category)),
            ));
        }
        entries
    }

    /// The filter menu's switch for the inbox's tabs.
    pub(super) fn cat_filter_entries(&self) -> Vec<Entry> {
        if self.folder != Folder::Inbox || self.local_results.is_some() {
            return vec![];
        }
        vec![
            Entry::Separator,
            checked(
                t!("categories-show-categories"),
                self.sorting.prefs().enabled,
                Action::Categories(CatAction::ToggleEnabled),
            ),
        ]
    }

    /// The tabs above an inbox's list, while nothing is searched for: each
    /// category's, then All Mail. Where they don't all fit, the row
    /// scrolls (the wheel scrolls it sideways), and the side with more
    /// tabs past it fades out under an arrow that scrolls toward them.
    pub(super) fn category_tabs(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.shows_categories() || !Self::value(&self.search, cx).trim().is_empty() {
            return None;
        }
        let tabs = self.sorting.tabs();
        let count = tabs.len();
        let scroll = &self.sorting.tabs_scroll;
        let (offset, max) = (
            -f32::from(scroll.offset().x),
            f32::from(scroll.max_offset().x),
        );
        let row = div()
            .id("category-tabs")
            .debug_selector(|| "category-tabs".into())
            .role(Role::TabList)
            .aria_label(t!("categories-tabs"))
            .track_scroll(scroll)
            .overflow_x_scroll()
            .flex()
            .items_center()
            .gap_1()
            .children(
                tabs.into_iter()
                    .enumerate()
                    .map(|(i, tab)| self.category_tab(tab, i, count, cx)),
            );
        Some(
            div()
                .id("category-tabs-frame")
                .relative()
                .mt_2()
                .w_full()
                .min_w_0()
                .child(row)
                .when(offset > 0.5, |d| d.child(self.tabs_edge(false, cx)))
                .when(max - offset > 0.5, |d| d.child(self.tabs_edge(true, cx)))
                .into_any_element(),
        )
    }

    /// One tab: its icon, name and unread count; a drop target for
    /// messages, whose senders go there (but All Mail).
    fn category_tab(&self, tab: Tab, i: usize, count: usize, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let active = self.sorting.tab == tab;
        let unread = self.sorting.unread_in(tab);
        let selector = format!("category-tab-{}", tab.key());
        let spoken = if unread > 0 {
            let shown = fmt_count(unread);
            let count = t!("categories-unread", shown = shown, count = unread);
            format!("{}, {count}", tab.label())
        } else {
            tab.label().to_owned()
        };
        // (its color, a background in it, and what's drawn on that color)
        let (ink, tint, on_ink) = match tab.hue() {
            Some(hue) => (hue.ink(c), hue.tint(c), c.surface),
            None => (c.accent, c.soft, c.on_accent),
        };
        let fg = if active { ink } else { c.muted };
        div()
            .id(SharedString::from(selector.clone()))
            .debug_selector(move || selector)
            .role(Role::Tab)
            .aria_label(spoken)
            .aria_selected(active)
            .aria_position_in_set(i + 1)
            .aria_size_of_set(count)
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(ink)))
            .flex_shrink_0()
            .h(px(28.))
            .px_2()
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(radius_sm()))
            .border_1()
            .border_color(rgb(if active { ink } else { c.surface }))
            .text_size(c.ts(12.))
            .text_color(rgb(fg))
            .font_weight(if active {
                FontWeight::SEMIBOLD
            } else {
                FontWeight::MEDIUM
            })
            .whitespace_nowrap()
            .cursor_pointer()
            .when(active, |d| d.bg(rgb(tint)))
            .when(!active, |d| {
                d.hover(move |s| s.bg(rgb(c.bg)).text_color(rgb(c.text)))
            })
            .child(icon_el(tab.icon(), 14., ink))
            .child(tab.label())
            .when(unread > 0, |d| {
                d.child(
                    div()
                        .px(px(5.))
                        .h(px(16.))
                        .flex()
                        .items_center()
                        .rounded_full()
                        .bg(rgb(if active { ink } else { tint }))
                        .text_color(rgb(if active { on_ink } else { ink }))
                        .text_size(c.ts(10.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(fmt_count(unread)),
                )
            })
            .tooltip(move |w, cx| Tooltip::new(tab.about()).build(w, cx))
            // Dragged onto another tab, a tab (All Mail's too) takes its
            // place; right-clicked, it offers moving and hiding.
            .on_drag(
                CategoryDrag {
                    tab,
                    label: tab.label().to_owned(),
                },
                move |d: &CategoryDrag, offset, _, cx| {
                    cx.new(|_| organize::MailDragPreview {
                        label: d.label.clone().into(),
                        c,
                        offset,
                    })
                },
            )
            .drag_over::<CategoryDrag>(move |s, _, _, _| s.bg(rgb(tint)).border_color(rgb(ink)))
            .on_drop(cx.listener(move |this, d: &CategoryDrag, w, cx| {
                this.cat_action(CatAction::MoveTab(d.tab, tab), w, cx)
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let entries = this.cat_tab_menu(tab);
                    this.open_menu(e.position, entries, cx)
                }),
            )
            .map(|d| match tab {
                // Messages dropped on a category's tab: their senders go
                // there.
                Tab::Is(category) => d
                    .drag_over::<organize::MailDrag>(move |s, _, _, _| {
                        s.bg(rgb(tint)).border_color(rgb(ink)).text_color(rgb(ink))
                    })
                    .on_drop(cx.listener(move |this, d: &organize::MailDrag, w, cx| {
                        this.cat_action(CatAction::MoveSenders(d.ids.clone(), category), w, cx)
                    }))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(Action::Categories(CatAction::Tab(category)), w, cx)
                    })),
                Tab::All => d.on_click(cx.listener(|this, _, w, cx| {
                    this.handle(Action::Categories(CatAction::AllMail), w, cx)
                })),
            })
    }

    /// The end of the row of tabs with more past it (`later`: the
    /// trailing end): the tabs fade into the list's background under a
    /// round arrow that scrolls toward them. The fade takes no clicks; the
    /// tab under it still opens.
    fn tabs_edge(&self, later: bool, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let solid: Hsla = rgb(c.surface).into();
        let clear = Hsla { a: 0., ..solid };
        let (id, label, icon) = if later {
            (
                "category-tabs-later",
                t!("categories-more-tabs"),
                "chevron-right",
            )
        } else {
            (
                "category-tabs-earlier",
                t!("categories-earlier-tabs"),
                "chevron-left",
            )
        };
        div()
            .debug_selector(move || format!("{id}-fade"))
            .absolute()
            .top_0()
            .bottom_0()
            .w(px(TABS_FADE))
            .map(|d| if later { d.right_0() } else { d.left_0() })
            .flex()
            .items_center()
            .map(|d| {
                if later {
                    d.justify_end()
                } else {
                    d.justify_start()
                }
            })
            .bg(linear_gradient(
                if later { 270. } else { 90. },
                linear_color_stop(solid, 0.45),
                linear_color_stop(clear, 1.),
            ))
            .child(
                div()
                    .id(id)
                    .debug_selector(move || id.into())
                    .role(Role::Button)
                    .aria_label(label)
                    .size(px(24.))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(rgb(c.raised))
                    .border_1()
                    .border_color(rgb(c.border))
                    .shadow_md()
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.soft)))
                    .child(icon_el(icon, 14., c.text))
                    .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, w, cx| {
                        cx.stop_propagation();
                        this.handle(Action::Categories(CatAction::ScrollTabs(later)), w, cx)
                    })),
            )
    }

    /// In All Mail, the tag a row shows of the tab it is sorted into (none
    /// for Primary's).
    pub(super) fn row_category(&self, m: &Mail, size: f32) -> Option<AnyElement> {
        if self.sorting.tab != Tab::All || m.pending || !self.shows_categories() {
            return None;
        }
        let tab = self.sorting.sorter.tab_known(m);
        if tab == Category::Primary {
            return None;
        }
        let c = self.colors();
        let (ink, tint) = match hue_of(tab) {
            Some(hue) => (hue.ink(c), hue.tint(c)),
            None => (c.accent, c.soft),
        };
        let selector = format!("row-category-{}", m.id);
        Some(
            div()
                .id(SharedString::from(selector.clone()))
                .debug_selector(move || selector)
                .flex_shrink_0()
                .h(px(size + 6.))
                .px(px(5.))
                .flex()
                .items_center()
                .gap(px(3.))
                .rounded(px(radius_xs()))
                .bg(rgb(tint))
                .text_size(px(size))
                .text_color(rgb(ink))
                .font_weight(FontWeight::MEDIUM)
                .whitespace_nowrap()
                .child(icon_el(tab.icon(), size, ink))
                .child(tab.label())
                .into_any_element(),
        )
    }

    /// What an empty tab says: its icon, its name and what goes in it.
    pub(super) fn empty_tab(&self) -> (&'static str, String, Option<String>) {
        let tab = self.sorting.tab;
        if tab == Tab::All {
            return (tab.icon(), t!("ui-no-mail-here").into(), None);
        }
        (
            tab.icon(),
            t!("categories-nothing-in", category = tab.label()),
            Some(tab.about().to_owned()),
        )
    }

    /// Teaches the inbox category model, where it is on, that mail from
    /// `senders` (as listed now, the newest few of each) belongs in
    /// `category`, and keeps what it learned. Mail like it from other
    /// senders then goes there too; it is all sorted again.
    fn learn_from_moved(&mut self, senders: &[String], category: Category) {
        let Some(ai) = self.sorting.sorter.model() else {
            return;
        };
        // From what's saved: Settings Sync may have brought another
        // computer's learning since it was read.
        let saved = local_ai::categories_learned(&self.backend.store);
        let ai = if saved == ai.learned {
            ai
        } else {
            Arc::new(ai.with_learned(saved))
        };
        // Each sender's first few, picked by their entries: only those are
        // read where not held.
        let entries = self.messages.entries();
        let mut picked: Vec<usize> = Vec::new();
        for sender in senders {
            picked.extend(
                (0..entries.len())
                    .filter(|&i| {
                        !entries[i].pending() && entries[i].from.trim().eq_ignore_ascii_case(sender)
                    })
                    .take(LESSONS_PER_SENDER),
            );
        }
        let moved: Vec<&Mail> = self
            .messages
            .rows_at(&picked)
            .into_iter()
            .flatten()
            .map(|m| &**m)
            .collect();
        if moved.is_empty() {
            return;
        }
        let taught = ai.learn(&moved, category);
        if let Ok(json) = serde_json::to_string(&taught.learned) {
            self.backend
                .store
                .set_preference_soon(local_ai::CATEGORIES_LEARNED_PREFERENCE, &json);
        }
        self.sorting.sorter_mut().ai = Some(SortingAi(Arc::new(taught)));
    }

    /// Reads what the model learned again, after Settings Sync brought
    /// another computer's, and sorts the inbox by it.
    pub(super) fn reload_sort_learning(&mut self, cx: &mut Context<Self>) {
        let Some(ai) = self.sorting.sorter.model() else {
            return;
        };
        let saved = local_ai::categories_learned(&self.backend.store);
        if saved == ai.learned {
            return;
        }
        self.sorting.sorter_mut().ai = Some(SortingAi(Arc::new(ai.with_learned(saved))));
        self.filter(cx);
    }

    /// Forgets what the model learned from the mail moved.
    pub(super) fn forget_sort_learning(&mut self, cx: &mut Context<Self>) {
        if let Some(ai) = self.sorting.sorter.model() {
            self.sorting.sorter_mut().ai = Some(SortingAi(Arc::new(ai.forgetting())));
        }
        let _ = self
            .backend
            .store
            .remove_preference(local_ai::CATEGORIES_LEARNED_PREFERENCE);
        self.notice(t!("local-ai-picacho-forgot-how-you-sorted"), false, cx);
        self.filter(cx);
        cx.notify();
    }

    /// How many messages the model learned from here.
    pub(super) fn sort_lessons(&self) -> u32 {
        self.sorting
            .sorter
            .model()
            .map_or(0, |ai| ai.learned.lessons)
    }

    /// Loads the inbox category model at launch, or installs it where it
    /// should be there and isn't.
    pub(super) fn start_sort_ai(&mut self, cx: &mut Context<Self>) {
        if !self.sorting.ai_on {
            return;
        }
        let _ = local_ai::remove_stale(&self.backend.store);
        if local_ai::on_disk(&self.backend.store).has(&local_ai::CATEGORIES) {
            self.load_sort_ai(cx);
        } else {
            self.install_sort_ai(cx);
        }
    }
    fn load_sort_ai(&mut self, cx: &mut Context<Self>) {
        let ai = match local_ai::category_ai(&self.backend.store) {
            Ok(ai) => {
                self.sorting.ai_error = None;
                Some(SortingAi(Arc::new(ai)))
            }
            Err(e) => {
                self.sorting.ai_error = Some(format!("{e:#}"));
                None
            }
        };
        self.sorting.sorter_mut().ai = ai;
        self.filter(cx);
        cx.notify();
    }
    fn install_sort_ai(&mut self, cx: &mut Context<Self>) {
        if self.sorting.ai_busy {
            return;
        }
        self.sorting.ai_busy = true;
        self.sorting.ai_error = None;
        self.sorting.ai_progress.store(0, Ordering::Relaxed);
        let received = self.sorting.ai_progress.clone();
        cx.notify();
        self.task(
            cx,
            move |b| local_ai::CATEGORIES.install(&b.store, &received),
            |this, result, cx| {
                this.sorting.ai_busy = false;
                match result {
                    // Turned off while installing: don't keep it.
                    Ok(()) if !this.sorting.ai_on => {
                        let _ = local_ai::CATEGORIES.remove(&this.backend.store);
                    }
                    Ok(()) => this.load_sort_ai(cx),
                    Err(e) => {
                        this.sorting.ai_error = Some(format!("{e:#}"));
                        this.set_sort_ai(false, cx);
                    }
                }
                cx.notify();
            },
        );
        self.follow_download(cx);
    }
    /// Turns Settings → Local AI → Sort the inbox on (installing the model)
    /// or off (deleting it; what was learned is kept for next time).
    pub(super) fn set_sort_ai(&mut self, on: bool, cx: &mut Context<Self>) {
        let on = on && self.local_ai;
        self.sorting.ai_on = on;
        self.backend.store.set_preference_soon(
            local_ai::CATEGORIES_PREFERENCE,
            if on { "true" } else { "false" },
        );
        if on {
            self.start_sort_ai(cx);
        } else {
            if self.sorting.sorter.ai.is_some() {
                self.sorting.sorter_mut().ai = None;
                self.filter(cx);
            }
            if let Err(e) = local_ai::CATEGORIES.remove(&self.backend.store) {
                self.notice(format!("{e:#}"), true, cx);
            }
        }
        cx.notify();
    }

    /// Settings → Rules & Layout's cards for the inbox's categories.
    pub(super) fn categories_settings(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let prefs = self.sorting.prefs();
        let act = |a: CatAction| Action::Categories(a);
        let mut rows = Rows::new().row(self.switch_setting(
            t!("categories-sort-the-inbox"),
            t!("categories-sort-the-inbox-caption"),
            "categories-on".into(),
            prefs.enabled,
            act(CatAction::ToggleEnabled),
            cx,
        ));
        rows = self.shown_with(
            rows,
            prefs.enabled,
            t!("categories-sort-the-inbox"),
            |mut rows| {
                // Every category and All Mail in the order their tabs take,
                // each with its switch (All Mail stays) and the arrows that
                // move it; an empty space keeps them in line where there's
                // neither.
                let slot = if self.mobile.on { mobile::TOUCH } else { 34. };
                let switch_slot = if self.mobile.on {
                    mobile::TOUCH.max(51.)
                } else {
                    38.
                };
                for place in prefs.arranged() {
                    let tab = Tab::from(place);
                    let key = tab.key();
                    let arrow = |later: bool| match prefs.neighbour(place, later, false) {
                        Some(to) => self
                            .button(
                                format!("category-{}-{key}", if later { "down" } else { "up" }),
                                if later {
                                    t!("categories-move-down")
                                } else {
                                    t!("categories-move-up")
                                },
                                if later { "arrow-down" } else { "arrow-up" },
                                act(CatAction::MoveTab(tab, to.into())),
                                false,
                                cx,
                            )
                            .into_any_element(),
                        None => div().w(px(slot)).into_any_element(),
                    };
                    let arrows = div()
                        .flex()
                        .flex_shrink_0()
                        .gap_1()
                        .child(arrow(false))
                        .child(arrow(true));
                    let row = match tab {
                        Tab::Is(category) => self
                            .switch_setting(
                                category.label(),
                                category.about(),
                                format!("category-shown-{key}"),
                                !prefs.hidden.contains(&category),
                                act(CatAction::ToggleTab(category)),
                                cx,
                            )
                            .child(arrows),
                        Tab::All => div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(
                                self.setting_label(tab.label(), tab.about())
                                    .flex_1()
                                    .min_w_0(),
                            )
                            .child(div().flex_shrink_0().w(px(switch_slot)))
                            .child(arrows),
                    };
                    rows = rows.row(row);
                }
                rows
            },
        );
        let mut senders = Rows::new();
        if prefs.enabled {
            if prefs.senders.is_empty() {
                senders = senders.row(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("categories-senders-none")),
                );
            }
            for (i, (address, category)) in prefs.senders.iter().enumerate() {
                senders = senders.row(
                    div()
                        .id(SharedString::from(format!("category-sender-{i}")))
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(icon_el(
                            category.icon(),
                            14.,
                            hue_of(*category).map_or(c.accent, |h| h.ink(c)),
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(c.ts(13.))
                                .child(t!(
                                    "categories-sender-goes-to",
                                    from = address,
                                    category = category.label()
                                )),
                        )
                        .child(self.button(
                            format!("forget-category-sender-{i}"),
                            t!("categories-forget-sender"),
                            "",
                            act(CatAction::ForgetSender(address.clone())),
                            false,
                            cx,
                        )),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap_6()
            .child(self.settings_group(t!("categories-section"), rows))
            .child(self.settings_group(
                t!("subscriptions-reading"),
                Rows::new().row(self.switch_setting(
                    t!("subscriptions-reading-hide-inbox"),
                    t!("subscriptions-reading-hide-inbox-caption"),
                    "reading-hides-inbox-setting".into(),
                    self.reading_hides_inbox,
                    Action::ToggleReadingHidesInbox,
                    cx,
                )),
            ))
            .child(self.settings_group(t!("categories-senders"), senders))
    }
}
