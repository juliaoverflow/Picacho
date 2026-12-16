//! Searching Settings: a field above the list of pages (on a phone, above
//! its list) that finds settings by their names and descriptions, any
//! other text on a page (buttons, choices, notes), the groups they're in
//! and the pages' own names, on every page, and opens the one chosen with
//! it marked and scrolled into view.
//!
//! What it searches is what Settings would draw now, in the language shown:
//! when typing starts, every page is built once (not drawn) while
//! `setting_label` and `settings_group` note each setting's name,
//! description and group (`noted`, `grouped`) and `i18n::listen` hears
//! every other message the page shows (`heard`). Rows a page shows only
//! once another setting is on or chosen are built too, through
//! `shown_with`, and noted as under that setting, so they're
//! found and opening one marks the setting that shows it. What a page
//! never offers here (another platform's, another kind of account's) isn't
//! found. The list is forgotten once the field is emptied, so the next
//! search sees Settings as it is then.
use super::diagnostics::{DevAction, DevTab};
use super::*;
use std::cell::{Cell, RefCell};

/// The most results listed; a word that short matches nearly everything.
const SHOWN: usize = 60;

/// What a result is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// A page, by its name.
    Page,
    /// A setting, by its name and description.
    Setting,
    /// Other text on a page: a button, a choice, a note.
    Text,
}

/// A setting, a page or a page's text, as Settings can find it.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Entry {
    pub(super) page: Page,
    /// The page's name, as the list of pages shows it.
    pub(super) place: String,
    /// The titled group it's in, if any.
    pub(super) group: String,
    /// Its name; for a page, the page's; for text, the text.
    pub(super) title: String,
    pub(super) caption: String,
    /// For text, the setting it's by (empty where none).
    pub(super) near: String,
    /// The setting whose value shows it, where it's hidden now (empty
    /// where it's shown).
    pub(super) under: String,
    /// Developer's subtab it's on, where that isn't the one shown.
    pub(super) tab: Option<DevTab>,
    pub(super) kind: Kind,
}

impl Entry {
    /// A page, found by its name.
    pub(super) fn page(page: Page, place: String) -> Self {
        Self {
            page,
            title: place.clone(),
            place,
            group: String::new(),
            caption: String::new(),
            near: String::new(),
            under: String::new(),
            tab: None,
            kind: Kind::Page,
        }
    }

    /// The setting to mark when it opens: itself, the one it's by, or the
    /// one that shows it.
    fn marked_setting(&self) -> String {
        match () {
            _ if !self.under.is_empty() => self.under.clone(),
            _ if self.kind == Kind::Setting => self.title.clone(),
            _ => self.near.clone(),
        }
    }
}

/// What a page offered as it was built, in order.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Piece {
    /// A message shown (`heard`).
    Text {
        text: String,
        group: Option<String>,
        under: Option<String>,
        tab: Option<DevTab>,
        /// One of a segmented control's or dropdown's choices (`chosen`).
        choice: bool,
    },
    /// A setting (`noted`).
    Setting {
        title: String,
        caption: String,
        group: Option<String>,
        under: Option<String>,
        tab: Option<DevTab>,
    },
}

impl Piece {
    fn group_mut(&mut self) -> &mut Option<String> {
        match self {
            Piece::Text { group, .. } | Piece::Setting { group, .. } => group,
        }
    }

    fn tab(&self) -> Option<DevTab> {
        match self {
            Piece::Text { tab, .. } | Piece::Setting { tab, .. } => *tab,
        }
    }
}

/// Settings' search gathering a page.
#[derive(Default)]
struct Noting {
    pieces: Vec<Piece>,
    /// The settings showing the hidden rows being built, outermost first.
    under: Vec<String>,
    /// Developer's subtab being built, where it isn't the one shown.
    tab: Option<DevTab>,
    /// The pieces before this one are a `Rows`' already (`claim`).
    claimed: usize,
}

impl Noting {
    fn under(&self) -> Option<String> {
        self.under.first().cloned()
    }
}

thread_local! {
    /// What the page being gathered offers, or None while Settings is
    /// just drawn.
    static NOTING: RefCell<Option<Noting>> = const { RefCell::new(None) };
}

/// Whether Settings' search is gathering a page now.
pub(super) fn gathering() -> bool {
    NOTING.with_borrow(Option::is_some)
}

/// Notes a setting `setting_label` draws, while the index is gathered.
pub(super) fn noted(title: &str, caption: &str) {
    NOTING.with_borrow_mut(|noting| {
        if let Some(n) = noting
            && !title.trim().is_empty()
        {
            let under = n.under();
            n.pieces.push(Piece::Setting {
                title: title.to_owned(),
                caption: caption.to_owned(),
                group: None,
                under,
                tab: n.tab,
            });
        }
    });
}

/// Notes text a page shows, while the index is gathered: every message
/// (`i18n::listen`), and the labels of shared controls (buttons, links,
/// choices), which may be names that aren't translated.
pub(super) fn heard(text: &str) {
    NOTING.with_borrow_mut(|noting| {
        if let Some(n) = noting {
            let text: String = text
                .chars()
                .filter(|c| !matches!(c, '\u{2066}'..='\u{2069}'))
                .collect();
            let text = text.trim();
            if text.chars().any(char::is_alphanumeric) {
                let under = n.under();
                n.pieces.push(Piece::Text {
                    text: text.to_owned(),
                    group: None,
                    under,
                    tab: n.tab,
                    choice: false,
                });
            }
        }
    });
}

/// How far back `chosen` looks for its choice, heard as a message.
const CHOICES_BACK: usize = 64;

/// Notes a segmented control's or dropdown's choice, while the index is
/// gathered: the message it was heard as is marked a choice, or it's
/// noted as one.
pub(super) fn chosen(label: &str) {
    let found = NOTING.with_borrow_mut(|noting| {
        let Some(n) = noting else {
            return true;
        };
        let len = n.pieces.len();
        let at = n.pieces[len.saturating_sub(CHOICES_BACK)..]
            .iter_mut()
            .rev()
            .find(|p| matches!(p, Piece::Text { text, choice: false, .. } if text == label.trim()));
        if let Some(Piece::Text { choice, .. }) = at {
            *choice = true;
            true
        } else {
            false
        }
    });
    if !found {
        heard(label);
        NOTING.with_borrow_mut(|noting| {
            if let Some(Piece::Text { text, choice, .. }) =
                noting.as_mut().and_then(|n| n.pieces.last_mut())
                && text == label.trim()
            {
                *choice = true;
            }
        });
    }
}

/// The pieces noted since a `Rows` last took its own, for a `Rows` adding
/// a row: they're that row's.
pub(super) fn claim() -> Vec<usize> {
    NOTING.with_borrow_mut(|noting| match noting {
        Some(n) => {
            let from = n.claimed;
            n.claimed = n.pieces.len();
            (from..n.claimed).collect()
        }
        None => Vec::new(),
    })
}

/// Puts a group's rows (`rows`, the pieces they took) into `title`'s
/// group, with what was noted since the last row (its title). A page may
/// build all its groups' rows before the groups themselves, so the rows
/// say which pieces are theirs.
pub(super) fn grouped(title: &str, rows: &[usize]) {
    NOTING.with_borrow_mut(|noting| {
        if let Some(n) = noting {
            for &i in rows {
                if let Some(piece) = n.pieces.get_mut(i) {
                    let group = piece.group_mut();
                    if group.is_none() {
                        *group = Some(title.to_owned());
                    }
                }
            }
            let tab = n.tab;
            let from = n.claimed.min(n.pieces.len());
            for piece in n.pieces[from..].iter_mut().rev() {
                // Not into another of Developer's subtabs.
                if piece.tab() != tab {
                    break;
                }
                let group = piece.group_mut();
                if group.is_some() {
                    break;
                }
                *group = Some(title.to_owned());
            }
        }
    });
}

/// Builds what a setting called `parent` shows, while it's hidden, so
/// what it offers is noted as under that setting.
fn noting_under<T>(parent: &str, build: impl FnOnce() -> T) -> T {
    NOTING.with_borrow_mut(|noting| {
        if let Some(n) = noting {
            n.under.push(parent.to_owned());
        }
    });
    let built = build();
    NOTING.with_borrow_mut(|noting| {
        if let Some(n) = noting {
            n.under.pop();
        }
    });
    built
}

/// Builds Developer's subtab `tab`, not the one shown, so what it offers
/// is noted as on it.
pub(super) fn noting_tab(tab: DevTab, build: impl FnOnce()) {
    let before = NOTING.with_borrow_mut(|noting| noting.as_mut().map(|n| n.tab.replace(tab)));
    build();
    NOTING.with_borrow_mut(|noting| {
        if let (Some(n), Some(before)) = (noting, before) {
            n.tab = before;
        }
    });
}

/// Runs `build` with what it offers noted, and gives that back.
fn noting(build: impl FnOnce()) -> Vec<Piece> {
    NOTING.with_borrow_mut(|noting| *noting = Some(Noting::default()));
    crate::i18n::listen(Some(heard));
    build();
    crate::i18n::listen(None);
    NOTING
        .with_borrow_mut(|noting| noting.take())
        .map(|n| n.pieces)
        .unwrap_or_default()
}

/// What a page offered (`pieces`, in the order it was built) as entries.
///
/// A setting's text goes with the setting whose name was heard before it
/// and which was noted after it: `setting_row(t!(name), t!(caption),
/// button)` hears the name, the caption and the button's label, then
/// notes the setting. Text that falls between settings goes with the one
/// above it. A setting's own name and description, the groups' and the
/// page's names aren't listed again as text, and the same text in a group
/// is listed once.
pub(super) fn entries(page: &Page, place: &str, pieces: &[Piece]) -> Vec<Entry> {
    // The setting each text goes with, by its place among the pieces:
    // first the texts between a setting's name and the setting.
    let mut by: Vec<Option<usize>> = vec![None; pieces.len()];
    for (k, piece) in pieces.iter().enumerate() {
        let Piece::Setting { title, .. } = piece else {
            continue;
        };
        let named = (0..k)
            .rev()
            .take_while(|&j| pieces[j].tab() == piece.tab())
            .find(|&j| {
                by[j].is_none() && matches!(&pieces[j], Piece::Text { text, .. } if text == title)
            });
        if let Some(start) = named {
            for b in &mut by[start..k] {
                b.get_or_insert(k);
            }
        }
    }
    // Then, within its group (on its subtab), a choice goes with the
    // setting after it (a control is built before the setting showing it),
    // and other text with the setting above it, else the one after it.
    let group_of = |piece: &Piece| match piece {
        Piece::Text { group, .. } | Piece::Setting { group, .. } => (group.clone(), piece.tab()),
    };
    let setting_in = |range: &mut dyn Iterator<Item = usize>,
                      group: &(Option<String>, Option<DevTab>)| {
        range
            .take_while(|&i| group_of(&pieces[i]) == *group)
            .find(|&i| matches!(pieces[i], Piece::Setting { .. }))
    };
    for j in 0..pieces.len() {
        let Piece::Text { choice, .. } = &pieces[j] else {
            continue;
        };
        if by[j].is_some() {
            continue;
        }
        let group = &group_of(&pieces[j]);
        let above = setting_in(&mut (0..j).rev(), group);
        let after = setting_in(&mut (j + 1..pieces.len()), group);
        by[j] = if *choice {
            after.or(above)
        } else {
            above.or(after)
        };
    }
    let mut known: Vec<&str> = vec![place];
    for piece in pieces {
        match piece {
            Piece::Setting {
                title,
                caption,
                group,
                ..
            } => {
                known.extend([title.as_str(), caption.as_str()]);
                known.extend(group.as_deref());
            }
            Piece::Text { group, .. } => known.extend(group.as_deref()),
        }
    }
    let mut out: Vec<Entry> = Vec::new();
    for (j, piece) in pieces.iter().enumerate() {
        let entry = match piece {
            Piece::Setting {
                title,
                caption,
                group,
                under,
                tab,
            } => Entry {
                page: page.clone(),
                place: place.to_owned(),
                group: group.clone().unwrap_or_default(),
                title: title.clone(),
                caption: caption.clone(),
                near: String::new(),
                under: under.clone().unwrap_or_default(),
                tab: *tab,
                kind: Kind::Setting,
            },
            Piece::Text {
                text,
                group,
                under,
                tab,
                choice,
            } => {
                if known.contains(&text.as_str()) || (!choice && fragment(pieces, j)) {
                    continue;
                }
                let near = match by[j].map(|k| &pieces[k]) {
                    Some(Piece::Setting { title, .. }) => title.clone(),
                    _ => String::new(),
                };
                Entry {
                    page: page.clone(),
                    place: place.to_owned(),
                    group: group.clone().unwrap_or_default(),
                    title: text.clone(),
                    caption: String::new(),
                    near,
                    under: under.clone().unwrap_or_default(),
                    tab: *tab,
                    kind: Kind::Text,
                }
            }
        };
        // A page drawing something twice (a phone's and a computer's, a
        // button per row) lists it once.
        let again = out.iter().any(|e| {
            e.kind == entry.kind
                && e.title == entry.title
                && e.group == entry.group
                && (e.caption == entry.caption || entry.kind == Kind::Text)
        });
        if !again {
            out.push(entry);
        }
    }
    out
}

/// How far ahead `fragment` looks for the message a text went into.
const FRAGMENT_AHEAD: usize = 3;

/// Whether the text at `j` was a piece of a message heard just after it
/// ("your passcode" in "Ask for your passcode when…"), not shown alone.
fn fragment(pieces: &[Piece], j: usize) -> bool {
    let Piece::Text { text, .. } = &pieces[j] else {
        return false;
    };
    pieces[j + 1..].iter().take(FRAGMENT_AHEAD).any(|p| {
        let longer = |t: &String| t.len() > text.len() && t.contains(text.as_str());
        match p {
            Piece::Text { text: t, .. } => longer(t),
            Piece::Setting { title, caption, .. } => longer(title) || longer(caption),
        }
    })
}

/// A character as searching compares it: without accents, lowercase.
fn fold(text: &str) -> String {
    text.chars().map(super::palette::fold).collect()
}

/// How well one folded word is found in a folded text: at its start, at
/// the start of a word in it, or anywhere in it.
fn found_in(word: &str, text: &str) -> Option<i32> {
    let mut best = None;
    for (at, _) in text.match_indices(word) {
        let starts_word = text[..at]
            .chars()
            .next_back()
            .is_none_or(|before| !before.is_alphanumeric());
        let score = match (at, starts_word) {
            (0, _) => 3,
            (_, true) => 2,
            _ => 1,
        };
        best = best.max(Some(score));
        if score == 3 {
            break;
        }
    }
    best
}

/// The entries matching `query`, best first: every word of it in the
/// name, the page's, group's or nearby setting's name, or the description,
/// a setting's name counting most, then other text; among equals, in
/// Settings' own order.
pub(super) fn matching<'a>(entries: &'a [Entry], query: &str) -> Vec<&'a Entry> {
    let query = fold(query.trim());
    let words: Vec<&str> = query.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(i32, usize)> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| {
            let title = fold(&e.title);
            let around = fold(&format!("{} {} {}", e.place, e.group, e.near));
            let caption = fold(&e.caption);
            let weight = if e.kind == Kind::Text { 6 } else { 10 };
            let mut score = 0;
            for word in &words {
                let best = [
                    found_in(word, &title).map(|s| weight * s),
                    found_in(word, &around).map(|s| 3 * s),
                    found_in(word, &caption),
                ]
                .into_iter()
                .flatten()
                .max()?;
                score += best;
            }
            // The words as typed, together, in the name.
            if words.len() > 1 && title.contains(&*query) {
                score += 15;
            }
            // A page named as typed before what's on it.
            if e.kind == Kind::Page {
                score += 5;
            }
            Some((score, i))
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    found.into_iter().map(|(_, i)| &entries[i]).collect()
}

/// What `shown_with` adds hidden rows to, to see what they'd offer.
pub(super) trait Fresh: Sized {
    fn fresh() -> Self;
    /// Takes in what hidden rows offered (`hidden`, built only to be
    /// searched), so it goes in the same group.
    fn adopt(self, _hidden: Self) -> Self {
        self
    }
}
impl Fresh for Rows {
    fn fresh() -> Self {
        Rows::new()
    }
    fn adopt(self, hidden: Self) -> Self {
        self.adopt_noted(hidden)
    }
}
impl<T> Fresh for Vec<T> {
    fn fresh() -> Self {
        Vec::new()
    }
}
impl Fresh for Div {
    fn fresh() -> Self {
        div()
    }
}

/// What's done with Settings' search.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum FindAction {
    /// Opens a result's page, marking what it found.
    Open(Box<Entry>),
    /// Opens the best result (Enter in the field).
    OpenFirst,
    /// Empties the field.
    Clear,
}

/// What a result opened, marked on its page until another page opens.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Mark {
    pub(super) page: Page,
    /// The setting to tint (empty where none).
    pub(super) setting: String,
    /// The text found, ringed where a button or link shows it.
    pub(super) text: String,
}

/// Settings' search.
pub(super) struct Finding {
    pub(super) input: Entity<InputState>,
    /// Everything on every page, gathered when typing starts.
    index: Option<Rc<Vec<Entry>>>,
    pub(super) mark: Option<Mark>,
    /// Scrolls the page to the mark once it's drawn (`settings_mark_anchor`).
    pub(super) reveal: Rc<Cell<bool>>,
}

impl Finding {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            input: input(t!("settings-search-placeholder"), false, window, cx),
            index: None,
            mark: None,
            reveal: Rc::default(),
        }
    }

    /// What is typed, trimmed.
    pub(super) fn query(&self, cx: &App) -> String {
        self.input.read(cx).value().trim().to_owned()
    }

    /// Whether Settings shows results instead of a page.
    pub(super) fn searching(&self, cx: &App) -> bool {
        !self.input.read(cx).value().trim().is_empty()
    }
}

impl MailApp {
    /// Settings' pages, in the order the list of pages shows them.
    pub(super) fn settings_pages(&self) -> Vec<Page> {
        let mut pages = vec![
            Page::General,
            Page::Appearance,
            Page::Reading,
            Page::Composing,
            Page::Forwarding,
            Page::Contacts,
            Page::Calendar,
            Page::Encryption,
            Page::Privacy,
            Page::Network,
            Page::Translation,
            Page::LocalAi,
            Page::Organizing,
            Page::InboxControl,
            Page::Workspaces,
            Page::Backup,
            Page::Storage,
        ];
        if crate::manage::backend::dav_server::AVAILABLE
            || crate::manage::backend::ios_bridge::AVAILABLE
        {
            pages.push(Page::ConnectedApps);
        }
        if self.shows_shortcuts() {
            pages.push(Page::Shortcuts);
        }
        pages.push(Page::Developer);
        pages.extend(
            tree::sidebar_ordered(&self.tree, &self.accounts)
                .into_iter()
                .map(|(_, a)| Page::Account(a.id.clone())),
        );
        if self.mobile.on {
            pages.push(Page::About);
        }
        pages
    }

    /// A page's name, as the list of pages shows it.
    pub(super) fn settings_page_title(&self, page: &Page) -> String {
        match page {
            Page::General => t!("settings-general").into(),
            Page::Appearance => t!("settings-appearance").into(),
            Page::Reading => t!("settings-reading").into(),
            Page::Composing => t!("settings-composing").into(),
            Page::Forwarding => t!("settings-forwarding").into(),
            Page::Contacts => t!("settings-contacts").into(),
            Page::Calendar => t!("settings-calendar").into(),
            Page::Encryption => t!("settings-encryption").into(),
            Page::Privacy => t!("settings-privacy").into(),
            Page::Network => t!("settings-network").into(),
            Page::Translation => t!("translate-translation").into(),
            Page::Developer => t!("developer-title").into(),
            Page::LocalAi => t!("settings-local-ai").into(),
            Page::Organizing => t!("settings-rules-layout").into(),
            Page::InboxControl => t!("settings-inbox-control").into(),
            Page::Workspaces => t!("settings-workspaces").into(),
            Page::Workspace(id) => self
                .workspaces
                .get(id)
                .map(|w| w.name.clone())
                .unwrap_or_else(|| t!("settings-workspaces").into()),
            Page::Shortcuts => t!("settings-keyboard-shortcuts").into(),
            Page::Backup => t!("settings-backup-sync").into(),
            Page::Storage => t!("storage-title").into(),
            Page::ConnectedApps => t!("dav-server-title").into(),
            Page::About => t!("settings-about-picacho").into(),
            Page::Account(id) => self
                .accounts
                .iter()
                .find(|a| &a.id == id)
                .map(|a| a.label().to_owned())
                .unwrap_or_else(|| t!("mobile-settings-mailbox").into()),
        }
    }

    /// Every page and what's on it, as Settings would draw it now, with
    /// what other settings would show. Builds every page (without drawing
    /// it), so it's gathered once a search starts, not as Settings draws.
    pub(super) fn settings_index(&self, cx: &Context<Self>) -> Vec<Entry> {
        let mut out = Vec::new();
        for page in self.settings_pages() {
            let place = self.settings_page_title(&page);
            out.push(Entry::page(page.clone(), place.clone()));
            let pieces = noting(|| drop(self.page_body(&page, cx)));
            out.extend(entries(&page, &place, &pieces));
        }
        out
    }

    /// `add`ed to `rows` while `shown`. Otherwise `rows` as they are,
    /// though while Settings' search gathers, what `add` would offer is
    /// noted as shown by the setting named `parent`, so it's found.
    pub(super) fn shown_with<T: Fresh>(
        &self,
        rows: T,
        shown: bool,
        parent: &str,
        add: impl FnOnce(T) -> T,
    ) -> T {
        if shown {
            add(rows)
        } else {
            if gathering() {
                let hidden = noting_under(parent, || add(T::fresh()));
                return rows.adopt(hidden);
            }
            rows
        }
    }

    /// Whether Settings is open (here or in a window of its own).
    fn settings_showing(&self) -> bool {
        self.modal == Some(Modal::Settings) || self.settings_window.is_some()
    }

    /// Whether the setting called `title`, on the page shown, is what a
    /// result opened.
    pub(super) fn marks_setting(&self, title: &str) -> bool {
        self.settings_find
            .mark
            .as_ref()
            .is_some_and(|m| m.page == self.page && !m.setting.is_empty() && m.setting == title)
            && self.settings_showing()
    }

    /// Whether `label`, a button's or link's on the page shown, is the text
    /// a result found; and whether it's to be scrolled to (no setting
    /// marked with it).
    pub(super) fn marks_text(&self, label: &str) -> Option<bool> {
        let m = self.settings_find.mark.as_ref()?;
        (m.page == self.page && m.text == label && self.settings_showing())
            .then_some(m.setting.is_empty())
    }

    /// Keeps the index while something is typed, gathers it when typing
    /// starts and forgets it once the field is empty.
    pub(super) fn settings_search_changed(&mut self, cx: &mut Context<Self>) {
        if !self.settings_find.searching(cx) {
            self.settings_find.index = None;
        } else if self.settings_find.index.is_none() {
            self.settings_find.index = Some(Rc::new(self.settings_index(cx)));
        }
        cx.notify();
    }

    /// What matches what is typed, best first, at most `SHOWN`.
    fn settings_found(&self, cx: &App) -> Vec<Entry> {
        let Some(index) = &self.settings_find.index else {
            return Vec::new();
        };
        matching(index, &self.settings_find.query(cx))
            .into_iter()
            .take(SHOWN)
            .cloned()
            .collect()
    }

    pub(super) fn settings_search_action(
        &mut self,
        action: FindAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            FindAction::Open(entry) => {
                self.handle(Action::SettingsPage(entry.page.clone()), w, cx);
                if let Some(tab) = entry.tab {
                    self.handle(Action::Developer(DevAction::Tab(tab)), w, cx);
                }
                if self.mobile.on {
                    self.mobile.settings_page = true;
                    self.mobile_pushed(cx);
                }
                if entry.kind != Kind::Page {
                    let mark = Mark {
                        page: entry.page.clone(),
                        setting: entry.marked_setting(),
                        text: if entry.kind == Kind::Text {
                            entry.title.clone()
                        } else {
                            String::new()
                        },
                    };
                    self.settings_find.reveal.set(true);
                    self.settings_find.mark = Some(mark);
                }
                // Hidden now: say which setting shows it.
                if !entry.under.is_empty() {
                    let text = t!(
                        "settings-search-change-to-show",
                        parent = entry.under.as_str(),
                        setting = entry.title.as_str()
                    );
                    self.notice(text, false, cx);
                }
                self.settings_search_action(FindAction::Clear, w, cx);
            }
            FindAction::OpenFirst => {
                if let Some(first) = self.settings_found(cx).into_iter().next() {
                    self.settings_search_action(FindAction::Open(Box::new(first)), w, cx);
                }
            }
            FindAction::Clear => {
                let input = self.settings_find.input.clone();
                input.update(cx, |s, cx| s.set_text("", w, cx));
                self.settings_search_changed(cx);
            }
        }
    }

    /// The search field, for above the list of pages.
    pub(super) fn settings_search_field(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        div()
            .id("settings-search")
            .debug_selector(|| "settings-search".into())
            .w_full()
            .flex_shrink_0()
            // Escape typed in the field reaches here as the field's own
            // action, not the window's Close.
            .on_action(
                cx.listener(|this, _: &gpui_component::input::Escape, w, cx| {
                    if this.settings_find.searching(cx) {
                        this.settings_search_action(FindAction::Clear, w, cx);
                    } else {
                        w.dispatch_action(Box::new(Close), cx);
                    }
                }),
            )
            .child(
                field(
                    Input::new(&self.settings_find.input)
                        .prefix(icon_el("search", 13., c.muted))
                        .cleanable(true),
                    c,
                    false,
                )
                .text_size(c.ts(13.)),
            )
            .into_any_element()
    }

    /// What matches what is typed, in place of a page.
    pub(super) fn settings_results(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let query = self.settings_find.query(cx);
        let found = self.settings_found(cx);
        let heading = if found.is_empty() {
            t!("settings-search-nothing", query = query)
        } else {
            t!("settings-search-results", count = found.len())
        };
        let rows = found.into_iter().enumerate().map(|(i, e)| {
            let id = format!("settings-found-{i}");
            let selector = id.clone();
            // Where it is: the page, its group and, for text, the setting
            // it's by.
            let place = if e.kind == Kind::Page {
                t!("settings-search-a-page").to_owned()
            } else {
                let mut parts = vec![e.place.as_str()];
                if !e.group.is_empty() && e.group != e.place {
                    parts.push(&e.group);
                }
                if !e.near.is_empty() && e.near != e.group {
                    parts.push(&e.near);
                }
                parts.join(" › ")
            };
            let under = (!e.under.is_empty())
                .then(|| t!("settings-search-under", parent = e.under.as_str()));
            let text = e.kind == Kind::Text;
            let open = FindAction::Open(Box::new(e.clone()));
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector)
                .role(Role::Button)
                .aria_label(format!("{}, {place}", e.title))
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                .when(i > 0, |d| d.border_t_1().border_color(rgb(c.border)))
                .when(c.touch, |d| d.min_h(px(mobile::TOUCH)))
                .px_4()
                .py_2()
                .flex()
                .flex_col()
                .justify_center()
                .gap(px(2.))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.surface)))
                .child(
                    div()
                        .text_size(c.ts(13.))
                        .when(!text, |d| d.font_weight(FontWeight::MEDIUM))
                        .text_color(rgb(c.text))
                        .line_clamp(2)
                        .child(e.title.clone()),
                )
                .child(
                    div()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.accent))
                        .truncate()
                        .child(place),
                )
                .when(!e.caption.is_empty(), |d| {
                    d.child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .line_clamp(2)
                            .child(e.caption.clone()),
                    )
                })
                .when_some(under, |d, under| {
                    d.child(
                        div()
                            .text_size(c.ts(12.))
                            .italic()
                            .text_color(rgb(c.muted))
                            .child(under),
                    )
                })
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::SettingsSearch(open.clone()), w, cx)
                }))
        });
        let rows: Vec<_> = rows.collect();
        self.settings_column()
            .gap_2()
            .child(
                div()
                    .id("settings-search-heading")
                    .debug_selector(|| "settings-search-heading".into())
                    .role(Role::Status)
                    .aria_live(Live::Polite)
                    .aria_label(heading.clone())
                    .px_1()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(heading),
            )
            .when(!rows.is_empty(), |d| {
                d.child(
                    div()
                        .id("settings-search-results")
                        .debug_selector(|| "settings-search-results".into())
                        .role(Role::List)
                        .w_full()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .rounded(px(radius_lg()))
                        .border_1()
                        .border_color(rgb(c.border))
                        .bg(rgb(c.raised))
                        .children(rows),
                )
            })
            .into_any_element()
    }

    /// An empty layer over the marked setting that, once drawn after a
    /// result opened its page, scrolls the page so it shows.
    pub(super) fn settings_mark_anchor(&self) -> impl IntoElement {
        let reveal = self.settings_find.reveal.clone();
        let scroll = self.settings_scroll.clone();
        canvas(
            move |bounds, w, cx| {
                if !reveal.replace(false) {
                    return;
                }
                let window = w.window_handle();
                // Once this frame is drawn, outside the page's own layout.
                cx.defer(move |cx| {
                    let page = scroll.bounds();
                    let offset = scroll.offset();
                    let max = scroll.max_offset().y.max(px(0.));
                    // A third of the way down, with what's above it in sight.
                    let room = (page.size.height / 3.).max(px(12.));
                    let y = (offset.y - (bounds.top() - page.top() - room))
                        .max(-max)
                        .min(px(0.));
                    scroll.set_offset(point(offset.x, y));
                    let _ = window.update(cx, |_, w, _| w.refresh());
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}
