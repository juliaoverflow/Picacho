//! The Quick Filter bar above the message list: one-click toggles that
//! narrow the open list to Unread, Starred, Contacts' (senders in the
//! address book), with Attachments, or Tagged mail (any tag, or the tags
//! picked in its row), and a text field matched against the senders,
//! recipients, subjects and text of the listed mail, each of which can be
//! turned off (its scope toggles).
//!
//! Toggles combine: Unread and Starred lists the unread starred mail. The
//! text's words must each be found in one of the scopes turned on; a word
//! in "quotes" is matched whole, spaces and all. Body looks at the text of
//! downloaded mail through the full-text index (every word in the text),
//! and otherwise at the preview the list already has.
//!
//! The bar's being shown, whether it keeps its filters from one mailbox to
//! the next (pinned), and the scopes are kept for the next start (window
//! state, `quick_filter`); the toggles and text last the session, and only
//! the open mailbox unless it is pinned. The View menu's Unread, Starred
//! and Has Attachments (and their commands) show only that one filter, as
//! they always did; All Messages clears them all.
use super::*;

/// The window-state preference keeping the bar's choices.
pub(super) const PREFERENCE: &str = "quick_filter";
/// The most messages the full-text index is asked for (Body scope).
const BODY_MATCHES: usize = 20_000;
/// The most tags the Tags row offers (the most used; any picked as well).
const MAX_TAG_CHOICES: usize = 40;
/// The most characters of the text that are matched; a paste of a whole
/// email isn't a filter, and would cost every row a long comparison.
const MAX_TEXT: usize = 256;
/// The most words of the text that are matched.
const MAX_WORDS: usize = 16;
/// The longest the preference is read when it's longer (edited by hand).
const MAX_PREFERENCE: usize = 4096;

/// A one-click filter of the bar. `All` is none of them: the View menu's
/// All Messages.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Filter {
    All,
    Unread,
    Starred,
    /// From someone in the address book.
    Contacts,
    Attachments,
    /// With a tag (label, keyword): any, or one of those picked.
    Tags,
}

impl Filter {
    /// The bar's toggles, in its order.
    pub(super) const TOGGLES: [Self; 5] = [
        Self::Unread,
        Self::Starred,
        Self::Contacts,
        Self::Attachments,
        Self::Tags,
    ];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::All => t!("ui-all-messages"),
            Self::Unread => t!("ui-unread"),
            Self::Starred => t!("ui-starred"),
            Self::Contacts => t!("quick-filter-contacts"),
            Self::Attachments => t!("ui-has-attachments"),
            Self::Tags => t!("quick-filter-tags"),
        }
    }

    /// Its name on the bar, where room is short.
    fn short_label(self) -> &'static str {
        match self {
            Self::Attachments => t!("quick-filter-attachments"),
            other => other.label(),
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::All => "filter",
            Self::Unread => "mail",
            Self::Starred => "star-filled",
            Self::Contacts => "contact",
            Self::Attachments => "paperclip",
            Self::Tags => "tag",
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Self::All => t!("ui-all-messages"),
            Self::Unread => t!("quick-filter-unread-tip"),
            Self::Starred => t!("quick-filter-starred-tip"),
            Self::Contacts => t!("quick-filter-contacts-tip"),
            Self::Attachments => t!("quick-filter-attachments-tip"),
            Self::Tags => t!("quick-filter-tags-tip"),
        }
    }

    fn bit(self) -> u8 {
        match self {
            Self::All => 0,
            Self::Unread => 1,
            Self::Starred => 1 << 1,
            Self::Contacts => 1 << 2,
            Self::Attachments => 1 << 3,
            Self::Tags => 1 << 4,
        }
    }

    /// Its name for the bar's elements (`quick-filter-unread`).
    fn key(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Unread => "unread",
            Self::Starred => "starred",
            Self::Contacts => "contacts",
            Self::Attachments => "attachments",
            Self::Tags => "tags",
        }
    }
}

/// Where the text is looked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Scope {
    /// The sender's name and address.
    Sender,
    /// To and Cc.
    Recipients,
    Subject,
    /// The text (downloaded) or its preview.
    Body,
}

impl Scope {
    pub(super) const ALL: [Self; 4] = [Self::Sender, Self::Recipients, Self::Subject, Self::Body];

    fn label(self) -> &'static str {
        match self {
            Self::Sender => t!("quick-filter-sender"),
            Self::Recipients => t!("quick-filter-recipients"),
            Self::Subject => t!("quick-filter-subject"),
            Self::Body => t!("quick-filter-body"),
        }
    }

    /// Its name in the preference.
    fn key(self) -> &'static str {
        match self {
            Self::Sender => "sender",
            Self::Recipients => "recipients",
            Self::Subject => "subject",
            Self::Body => "body",
        }
    }

    fn bit(self) -> u8 {
        match self {
            Self::Sender => 1,
            Self::Recipients => 1 << 1,
            Self::Subject => 1 << 2,
            Self::Body => 1 << 3,
        }
    }
}

/// The scopes turned on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Scopes(u8);

impl Default for Scopes {
    /// Sender, recipients and subject: what the list shows. The text is
    /// asked for (it costs a look in the index).
    fn default() -> Self {
        Self(Scope::Sender.bit() | Scope::Recipients.bit() | Scope::Subject.bit())
    }
}

impl Scopes {
    pub(super) fn has(self, s: Scope) -> bool {
        self.0 & s.bit() != 0
    }

    /// Turns `s` on or off; the last one stays on, since text matched
    /// nowhere would hide everything.
    fn toggle(&mut self, s: Scope) {
        let next = self.0 ^ s.bit();
        if next != 0 {
            self.0 = next;
        }
    }
}

/// What the bar asks of a message: its toggles, tags and text. Read on
/// the list's filtering threads.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Criteria {
    on: u8,
    /// The tags picked (as the server names them), sorted: a message with
    /// any of them is kept. None picked: any tag.
    tags: Vec<String>,
    /// The text as typed (trimmed, at most `MAX_TEXT` characters).
    text: String,
    /// Its words (or quoted phrases), lowercase.
    words: Vec<String>,
    pub(super) scopes: Scopes,
}

/// What filtering looks up besides the message itself.
#[derive(Clone, Copy, Default)]
pub(super) struct Lookup<'a> {
    /// The open message: Unread keeps it while it's read.
    pub(super) open: Option<&'a str>,
    /// The address book's addresses, lowercase; `None` until read.
    pub(super) contacts: Option<&'a HashSet<String>>,
    /// Messages whose downloaded text has every word (Body scope).
    pub(super) body: Option<&'a HashSet<String>>,
}

impl Criteria {
    pub(super) fn is_on(&self, f: Filter) -> bool {
        self.on & f.bit() != 0
    }

    /// Whether anything narrows the list.
    pub(super) fn active(&self) -> bool {
        self.on != 0 || !self.words.is_empty()
    }

    /// How many toggles are on, and the text as one more.
    pub(super) fn count(&self) -> usize {
        self.on.count_ones() as usize + usize::from(!self.words.is_empty())
    }

    /// Turns `f` on or off (`All`: everything off). Turning Tags off
    /// forgets the tags picked.
    pub(super) fn toggle(&mut self, f: Filter) {
        if f == Filter::All {
            self.on = 0;
            self.tags.clear();
            return;
        }
        self.on ^= f.bit();
        if !self.is_on(Filter::Tags) {
            self.tags.clear();
        }
    }

    /// Only `f` on (`All`: none), as the View menu's commands have it.
    /// The text stays: it's in the field, for all to see.
    pub(super) fn set_only(&mut self, f: Filter) {
        self.on = f.bit();
        self.tags.clear();
    }

    /// Everything off, the text too.
    pub(super) fn clear(&mut self) {
        self.on = 0;
        self.tags.clear();
        self.set_text("");
    }

    pub(super) fn tags(&self) -> &[String] {
        &self.tags
    }

    /// Picks tag `tag`, or no longer; picking one turns Tags on.
    pub(super) fn toggle_tag(&mut self, tag: &str) {
        match self.tags.binary_search_by(|t| t.as_str().cmp(tag)) {
            Ok(at) => {
                self.tags.remove(at);
            }
            Err(at) => {
                self.tags.insert(at, tag.to_owned());
                self.on |= Filter::Tags.bit();
            }
        }
    }

    pub(super) fn text(&self) -> &str {
        &self.text
    }

    /// The words the full-text index is asked for: the Body scope's, when
    /// it's on and they have letters enough to be worth it.
    pub(super) fn body_words(&self) -> Option<Vec<String>> {
        let letters: usize = self.words.iter().map(|w| w.chars().count()).sum();
        (self.scopes.has(Scope::Body) && letters >= 2).then(|| self.words.clone())
    }

    /// Takes the text typed; whether it changed what's matched.
    pub(super) fn set_text(&mut self, typed: &str) -> bool {
        let text: String = typed.trim().chars().take(MAX_TEXT).collect();
        if text == self.text {
            return false;
        }
        self.words = words(&text);
        self.text = text;
        true
    }

    /// Whether `m` passes the toggles, tags and text.
    #[cfg(test)]
    pub(super) fn keeps(&self, m: &Mail, look: &Lookup<'_>) -> bool {
        self.keeps_entry(&super::ListEntry::of(m), look) && self.text_keeps(m, look)
    }

    /// Whether a message passes the toggles and tags, by its entry in the
    /// list (`text_keeps` decides the text).
    pub(super) fn keeps_entry(&self, e: &super::ListEntry, look: &Lookup<'_>) -> bool {
        if self.on == 0 {
            return true;
        }
        // Opening a message reads it; it stays listed while it is open.
        if self.is_on(Filter::Unread) && !(e.unread() || look.open == Some(&*e.id)) {
            return false;
        }
        if self.is_on(Filter::Starred) && !e.starred() {
            return false;
        }
        if self.is_on(Filter::Attachments) && !e.has_attachments() {
            return false;
        }
        if self.is_on(Filter::Tags) && !self.tagged(e.labels()) {
            return false;
        }
        if self.is_on(Filter::Contacts) && !look.contacts.is_some_and(|book| in_book(&e.from, book))
        {
            return false;
        }
        true
    }

    /// The text's words, lowercase.
    pub(super) fn words(&self) -> &[String] {
        &self.words
    }
    /// Whether `m` passes the text (none typed passes every message).
    pub(super) fn text_keeps(&self, m: &Mail, look: &Lookup<'_>) -> bool {
        self.words.is_empty() || self.text_matches(m, look)
    }

    fn tagged(&self, labels: &[crate::manage::shared_str::SharedStr]) -> bool {
        if self.tags.is_empty() {
            labels
                .iter()
                .any(|l| !crate::manage::backend::team::is_team_label(l))
        } else {
            labels
                .iter()
                .any(|l| self.tags.binary_search_by(|t| t.as_str().cmp(l)).is_ok())
        }
    }

    fn text_matches(&self, m: &Mail, look: &Lookup<'_>) -> bool {
        let scopes = self.scopes;
        // Every word in the downloaded text, as the index found.
        if scopes.has(Scope::Body) && look.body.is_some_and(|ids| ids.contains(&m.id)) {
            return true;
        }
        self.words.iter().all(|w| {
            (scopes.has(Scope::Sender) && (has(&m.sender, w) || has(&m.from, w)))
                || (scopes.has(Scope::Recipients) && (has(&m.to, w) || has(m.cc(), w)))
                || (scopes.has(Scope::Subject) && has(&m.subject, w))
                || (scopes.has(Scope::Body)
                    && (has(&m.snippet, w) || m.body.as_deref().is_some_and(|b| has(b, w))))
        })
    }
}

/// The words of `text`, lowercase: a "quoted phrase" is one, spaces and
/// all. At most `MAX_WORDS`, each once.
fn words(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut push = |w: &str| {
        let w = w.trim().to_lowercase();
        if !w.is_empty() && !out.contains(&w) && out.len() < MAX_WORDS {
            out.push(w);
        }
    };
    for (n, part) in text.split('"').enumerate() {
        // Odd parts were between quotes; an unclosed quote runs to the end.
        if n % 2 == 1 {
            push(part);
        } else {
            part.split_whitespace().for_each(&mut push);
        }
    }
    out
}

/// Whether `hay` holds `word` (lowercase) in any case; without
/// lowercasing a copy of `hay` where both are ASCII, as most are.
fn has(hay: &str, word: &str) -> bool {
    if word.is_empty() {
        return true;
    }
    if word.len() > hay.len().saturating_mul(3) {
        // Lowercasing at most triples a string's bytes.
        return false;
    }
    if hay.is_ascii() && word.is_ascii() {
        let (h, w) = (hay.as_bytes(), word.as_bytes());
        return w.len() <= h.len() && h.windows(w.len()).any(|x| x.eq_ignore_ascii_case(w));
    }
    hay.to_lowercase().contains(word)
}

/// Whether address `from` is in the address book (lowercase addresses).
fn in_book(from: &str, book: &HashSet<String>) -> bool {
    let from = from.trim();
    if from.is_empty() {
        return false;
    }
    if from.bytes().any(|b| b.is_ascii_uppercase()) || !from.is_ascii() {
        book.contains(&from.to_lowercase())
    } else {
        book.contains(from)
    }
}

/// What the preference keeps.
#[derive(Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
struct Saved {
    #[serde(default)]
    shown: bool,
    #[serde(default)]
    sticky: bool,
    #[serde(default)]
    scopes: Vec<String>,
}

/// The bar's shown, pinned and scopes, from the preference; anything
/// unreadable as it was at first (hidden, unpinned, the usual scopes).
fn parse_saved(value: Option<&str>) -> (bool, bool, Scopes) {
    let saved: Saved = value
        .filter(|v| v.len() <= MAX_PREFERENCE)
        .and_then(|v| serde_json::from_str(v).ok())
        .unwrap_or_default();
    let bits = saved
        .scopes
        .iter()
        .filter_map(|k| Scope::ALL.into_iter().find(|s| s.key() == k))
        .fold(0, |bits, s| bits | s.bit());
    let scopes = if bits == 0 {
        Scopes::default()
    } else {
        Scopes(bits)
    };
    (saved.shown, saved.sticky, scopes)
}

fn saved_value(shown: bool, sticky: bool, scopes: Scopes) -> String {
    let saved = Saved {
        shown,
        sticky,
        scopes: Scope::ALL
            .into_iter()
            .filter(|s| scopes.has(*s))
            .map(|s| s.key().to_owned())
            .collect(),
    };
    serde_json::to_string(&saved).unwrap_or_default()
}

/// The words the full-text index was asked about, and the messages it
/// found (`None` while it's asked).
type BodyHits = (Vec<String>, Option<Arc<HashSet<String>>>);

/// A tag the Tags row offers.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TagChoice {
    /// As the server names it.
    pub(super) raw: String,
    /// As shown.
    pub(super) shown: String,
    pub(super) color: Option<u32>,
}

/// The bar's state.
pub(super) struct QuickFilter {
    pub(super) shown: bool,
    /// Keeps its filters when another mailbox opens.
    pub(super) sticky: bool,
    pub(super) criteria: Criteria,
    pub(super) input: Entity<InputState>,
    /// The address book's addresses, once read, and the preferences'
    /// revision they were read at (cards are kept there).
    contacts: Option<Arc<HashSet<String>>>,
    contacts_read: Option<u64>,
    contacts_loading: bool,
    /// The full-text index's answer for these words (`None` while asked).
    body: Option<BodyHits>,
    /// What the Tags row offers, found as the list is filtered.
    pub(super) tag_choices: Vec<TagChoice>,
}

impl QuickFilter {
    pub(super) fn new(
        store: &crate::manage::store::Store,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let (shown, sticky, scopes) = parse_saved(store.preference(PREFERENCE).as_deref());
        Self {
            shown,
            sticky,
            criteria: Criteria {
                scopes,
                ..Criteria::default()
            },
            input: input(t!("quick-filter-placeholder"), false, window, cx),
            contacts: None,
            contacts_read: None,
            contacts_loading: false,
            body: None,
            tag_choices: Vec::new(),
        }
    }

    /// The messages whose downloaded text has the bar's words (Body
    /// scope), as `lookup` gives them, shared.
    pub(super) fn body_hits(&self) -> Option<Arc<HashSet<String>>> {
        self.body
            .as_ref()
            .filter(|(w, _)| self.criteria.body_words().as_ref() == Some(w))
            .and_then(|(_, ids)| ids.clone())
    }

    /// What the list's filter looks up, besides the open message.
    pub(super) fn lookup(&self) -> (Option<&HashSet<String>>, Option<&HashSet<String>>) {
        let body = self
            .body
            .as_ref()
            .filter(|(w, _)| self.criteria.body_words().as_ref() == Some(w))
            .and_then(|(_, ids)| ids.as_deref());
        (self.contacts.as_deref(), body)
    }

    fn save(&self, store: &crate::manage::store::Store) {
        store.set_preference_soon(
            PREFERENCE,
            &saved_value(self.shown, self.sticky, self.criteria.scopes),
        );
    }
}

/// What the bar does.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum QuickAction {
    /// Shows or hides the bar. Hidden, its filters are cleared.
    ToggleBar,
    Toggle(Filter),
    Scope(Scope),
    /// Picks a tag (as the server names it), or no longer.
    Tag(String),
    /// Keeps the filters from one mailbox to the next, or no longer.
    Sticky,
    /// Turns every filter off and empties the text.
    Clear,
}

impl MailApp {
    pub(super) fn quick_filter_action(
        &mut self,
        action: QuickAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            QuickAction::ToggleBar => {
                self.quick.shown = !self.quick.shown;
                if self.quick.shown {
                    self.quick.input.update(cx, |s, cx| s.focus(w, cx));
                } else {
                    self.clear_quick(w, cx);
                }
                self.quick.save(&self.backend.store);
            }
            QuickAction::Toggle(f) => {
                self.quick.criteria.toggle(f);
                self.quick_changed(cx);
            }
            QuickAction::Scope(s) => {
                self.quick.criteria.scopes.toggle(s);
                self.quick.save(&self.backend.store);
                self.quick_changed(cx);
            }
            QuickAction::Tag(tag) => {
                self.quick.criteria.toggle_tag(&tag);
                self.quick_changed(cx);
            }
            QuickAction::Sticky => {
                self.quick.sticky = !self.quick.sticky;
                self.quick.save(&self.backend.store);
            }
            QuickAction::Clear => self.clear_quick(w, cx),
        }
        cx.notify();
    }

    /// The View menu's (and its commands') filters: only `f` (`All`: every
    /// filter off, the text too).
    pub(super) fn set_quick_only(&mut self, f: Filter, w: &mut Window, cx: &mut Context<Self>) {
        if f == Filter::All {
            self.clear_quick(w, cx);
        } else {
            self.quick.criteria.set_only(f);
            self.quick_changed(cx);
        }
    }

    fn clear_quick(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.quick.criteria.clear();
        if !Self::value(&self.quick.input, cx).is_empty() {
            Self::set(&self.quick.input, "", w, cx);
        }
        self.quick_changed(cx);
    }

    /// Another mailbox opened: unless pinned, its list starts unfiltered.
    pub(super) fn quick_left_mailbox(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.quick.sticky {
            return;
        }
        self.quick.criteria.clear();
        if !Self::value(&self.quick.input, cx).is_empty() {
            Self::set(&self.quick.input, "", w, cx);
        }
        self.quick.body = None;
    }

    /// A tab's filters, as it left them (its mailbox just opened).
    pub(super) fn restore_quick(
        &mut self,
        criteria: Criteria,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = criteria.text().to_owned();
        self.quick.criteria = criteria;
        if Self::value(&self.quick.input, cx) != text {
            Self::set(&self.quick.input, text, w, cx);
        }
        self.quick_changed(cx);
    }

    /// The text field changed.
    pub(super) fn quick_typed(&mut self, cx: &mut Context<Self>) {
        let typed = Self::value(&self.quick.input, cx);
        if self.quick.criteria.set_text(&typed) {
            self.quick_changed(cx);
            self.scroll_list_to_top();
        }
    }

    /// Escape in the text field: empties it, or leaves it when empty.
    /// Whether it was the field's.
    pub(super) fn quick_escape(&mut self, w: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.quick.shown || !self.quick.input.read(cx).focus_handle(cx).is_focused(w) {
            return false;
        }
        if Self::value(&self.quick.input, cx).is_empty() {
            w.blur(cx);
        } else {
            Self::set(&self.quick.input, "", w, cx);
            self.quick_typed(cx);
        }
        cx.notify();
        true
    }

    /// Filters the list again, reading what the filters need first.
    fn quick_changed(&mut self, cx: &mut Context<Self>) {
        self.load_quick_contacts(cx);
        self.look_up_quick_body(cx);
        self.filter(cx);
    }

    /// Reads the address book's addresses, when Contacts is on and they
    /// may have changed since (a card is a preference).
    pub(super) fn load_quick_contacts(&mut self, cx: &mut Context<Self>) {
        if !self.quick.criteria.is_on(Filter::Contacts) || self.quick.contacts_loading {
            return;
        }
        let revision = self.backend.store.preference_revision();
        if self.quick.contacts_read == Some(revision) {
            return;
        }
        self.quick.contacts_loading = true;
        self.task(
            cx,
            |b| {
                Ok(b.contacts()
                    .into_iter()
                    .flat_map(|card| card.emails)
                    .map(|e| e.trim().to_lowercase())
                    .filter(|e| !e.is_empty())
                    .collect::<HashSet<String>>())
            },
            move |this, result, cx| {
                this.quick.contacts_loading = false;
                this.quick.contacts_read = Some(revision);
                let book = result.unwrap_or_default();
                if this.quick.contacts.as_deref() != Some(&book) {
                    this.quick.contacts = Some(Arc::new(book));
                    this.filter(cx);
                }
                // Changed while they were read: read again when mail is
                // next counted (`refresh_counts`), not straight away, so
                // preferences that change often don't keep it reading.
            },
        );
    }

    /// Asks the full-text index for the messages whose text has every
    /// word, when the Body scope is on.
    fn look_up_quick_body(&mut self, cx: &mut Context<Self>) {
        let Some(words) = self.quick.criteria.body_words() else {
            self.quick.body = None;
            return;
        };
        if self.quick.body.as_ref().is_some_and(|(w, _)| *w == words) {
            return;
        }
        self.quick.body = Some((words.clone(), None));
        self.task(
            cx,
            {
                let words = words.clone();
                move |b| b.store.body_text_matches(&words, BODY_MATCHES)
            },
            move |this, result, cx| {
                // Typed on since: that answer is the one waited for.
                if !this.quick.body.as_ref().is_some_and(|(w, _)| *w == words) {
                    return;
                }
                this.quick.body = Some((words, Some(Arc::new(result.unwrap_or_default()))));
                this.filter(cx);
            },
        );
    }

    /// The tags the Tags row offers: the listed mail's most used, by name,
    /// and any picked that none of it has any more.
    pub(super) fn find_tag_choices(&mut self) {
        if !(self.quick.shown || self.mobile.on) || !self.quick.criteria.is_on(Filter::Tags) {
            self.quick.tag_choices.clear();
            return;
        }
        let mut counts: HashMap<&str, (usize, &super::ListEntry)> = HashMap::new();
        for m in self.messages.entries().iter().filter(|m| !m.pending()) {
            for l in m.labels() {
                if crate::manage::backend::team::is_team_label(l) {
                    continue;
                }
                counts.entry(l.as_str()).or_insert((0, m)).0 += 1;
            }
        }
        let mut found: Vec<(&str, usize, &super::ListEntry)> =
            counts.into_iter().map(|(l, (n, m))| (l, n, m)).collect();
        found.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        found.truncate(MAX_TAG_CHOICES);
        let mut choices: Vec<TagChoice> = found
            .into_iter()
            .map(|(raw, _, m)| {
                let shown = self.shown_label(m.account(), raw);
                TagChoice {
                    raw: raw.to_owned(),
                    color: self.labels.color_of(&shown),
                    shown: label_colors::label_name(&shown).into_owned(),
                }
            })
            .collect();
        for raw in self.quick.criteria.tags() {
            if !choices.iter().any(|c| c.raw == *raw) {
                choices.push(TagChoice {
                    raw: raw.clone(),
                    shown: label_colors::label_name(raw).into_owned(),
                    color: self.labels.color_of(raw),
                });
            }
        }
        choices.sort_by_cached_key(|c| c.shown.to_lowercase());
        self.quick.tag_choices = choices;
    }

    /// The bar, when shown: its toggles and pin, the text field, the
    /// text's scopes once something is typed, and the Tags row.
    pub(super) fn quick_filter_bar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.quick.shown {
            return None;
        }
        let c = self.colors();
        let criteria = &self.quick.criteria;
        let act = |a: QuickAction| Action::QuickFilter(a);
        let mut toggles = div()
            .id("quick-filter-toggles")
            .debug_selector(|| "quick-filter-toggles".into())
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1()
            .child(self.quick_pin(cx));
        for f in Filter::TOGGLES {
            toggles = toggles.child(self.quick_chip(
                format!("quick-filter-{}", f.key()),
                f.short_label(),
                Some(f.icon()),
                criteria.is_on(f),
                f.tip(),
                act(QuickAction::Toggle(f)),
                cx,
            ));
        }
        if criteria.active() {
            toggles = toggles.child(
                div()
                    .id("quick-filter-clear")
                    .debug_selector(|| "quick-filter-clear".into())
                    .ml_auto()
                    .px_2()
                    .h(px(24.))
                    .flex()
                    .items_center()
                    .gap_1()
                    .rounded(px(radius_sm()))
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.soft)).text_color(rgb(c.accent)))
                    .child(icon_el("close", 10., c.muted))
                    .child(t!("quick-filter-clear"))
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.handle(Action::QuickFilter(QuickAction::Clear), w, cx)
                    })),
            );
        }
        let typed = !criteria.text().is_empty();
        let field = field(Input::new(&self.quick.input), c, false)
            .prefix(icon_el("filter", 13., c.muted))
            .h(px(28.))
            .text_size(c.ts(12.))
            .bg(rgb(c.bg));
        let mut bar = div()
            .id("quick-filter-bar")
            .debug_selector(|| "quick-filter-bar".into())
            .pt_2()
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(toggles)
            .child(
                div()
                    .id("quick-filter-text")
                    .debug_selector(|| "quick-filter-text".into())
                    .child(field),
            );
        if typed {
            let mut scopes = div()
                .id("quick-filter-scopes")
                .debug_selector(|| "quick-filter-scopes".into())
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .child(
                    div()
                        .pr_1()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(t!("quick-filter-match-in")),
                );
            for s in Scope::ALL {
                scopes = scopes.child(self.quick_chip(
                    format!("quick-filter-scope-{}", s.key()),
                    s.label(),
                    None,
                    criteria.scopes.has(s),
                    s.label(),
                    act(QuickAction::Scope(s)),
                    cx,
                ));
            }
            bar = bar.child(scopes);
        }
        if criteria.is_on(Filter::Tags) {
            bar = bar.child(self.quick_tags(cx));
        }
        Some(bar.into_any_element())
    }

    /// The Tags row: the tags to pick from, any of which keeps a message.
    pub(super) fn quick_tags(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let picked = self.quick.criteria.tags();
        let mut row = div()
            .id("quick-filter-tag-row")
            .debug_selector(|| "quick-filter-tag-row".into())
            .flex()
            .flex_wrap()
            .items_center()
            .gap_1();
        if self.quick.tag_choices.is_empty() {
            return row
                .child(
                    div()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(t!("quick-filter-no-tags")),
                )
                .into_any_element();
        }
        row = row.child(
            div()
                .pr_1()
                .text_size(c.ts(11.))
                .text_color(rgb(c.muted))
                .child(if picked.is_empty() {
                    t!("quick-filter-any-tag")
                } else {
                    t!("quick-filter-any-of")
                }),
        );
        for (n, choice) in self.quick.tag_choices.iter().enumerate() {
            let on = picked.binary_search(&choice.raw).is_ok();
            let raw = choice.raw.clone();
            let selector = format!("quick-filter-tag-{n}");
            let color = choice.color;
            row = row.child(
                div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector)
                    .max_w(px(160.))
                    .px_2()
                    .h(px(22.))
                    .flex()
                    .items_center()
                    .gap_1()
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(if on { c.accent } else { c.border }))
                    .when(on, |d| d.bg(rgb(c.soft)))
                    .text_size(c.ts(11.))
                    .text_color(rgb(if on { c.accent } else { c.text }))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.soft)))
                    .when_some(color, |d, color| d.child(swatch_dot(color, 7., c)))
                    .child(div().min_w_0().truncate().child(choice.shown.clone()))
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(Action::QuickFilter(QuickAction::Tag(raw.clone())), w, cx)
                    })),
            );
        }
        row.into_any_element()
    }

    /// The pin keeping the filters from one mailbox to the next.
    fn quick_pin(&self, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let on = self.quick.sticky;
        let tip = if on {
            t!("quick-filter-unpin")
        } else {
            t!("quick-filter-pin")
        };
        div()
            .id("quick-filter-pin")
            .debug_selector(|| "quick-filter-pin".into())
            .size(px(24.))
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .rounded(px(radius_sm()))
            .when(on, |d| d.bg(rgb(c.soft)))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.soft)))
            .child(icon_el("pin", 13., if on { c.accent } else { c.muted }))
            .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
            .on_click(cx.listener(|this, _, w, cx| {
                this.handle(Action::QuickFilter(QuickAction::Sticky), w, cx)
            }))
    }

    /// One of the bar's toggles: on, in the accent color.
    #[allow(clippy::too_many_arguments)]
    fn quick_chip(
        &self,
        id: String,
        label: &'static str,
        icon: Option<&'static str>,
        on: bool,
        tip: &'static str,
        action: Action,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let fg = if on { c.accent } else { c.muted };
        let selector = id.clone();
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .px_2()
            .h(px(24.))
            .flex()
            .flex_shrink_0()
            .items_center()
            .gap_1()
            .rounded_full()
            .border_1()
            .border_color(rgb(if on { c.accent } else { c.border }))
            .when(on, |d| d.bg(rgb(c.soft)))
            .text_size(c.ts(11.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(fg))
            .cursor_pointer()
            .hover(move |s| s.bg(rgb(c.soft)))
            .when_some(icon, |d, icon| d.child(icon_el(icon, 11., fg)))
            .child(label)
            .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
    }

    /// The header's chip saying the list is filtered while the bar is
    /// hidden (the bar says so itself), clearing them when clicked.
    pub(super) fn quick_chip_label(&self) -> Option<String> {
        let criteria = &self.quick.criteria;
        if self.quick.shown || !criteria.active() {
            return None;
        }
        let on: Vec<Filter> = Filter::TOGGLES
            .into_iter()
            .filter(|f| criteria.is_on(*f))
            .collect();
        Some(match (on.as_slice(), criteria.text().is_empty()) {
            ([one], true) => one.label().to_owned(),
            ([], false) => criteria.text().to_owned(),
            _ => t!("quick-filter-filters", count = criteria.count()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    fn mail(id: &str) -> Mail {
        Mail {
            id: id.into(),
            from: "ana@example.com".into(),
            sender: "Ana Lima".into(),
            to: "bo@example.org".into(),
            subject: "Quarterly report".into(),
            snippet: "The numbers are in".into(),
            ..Mail::default()
        }
    }

    fn criteria(text: &str) -> Criteria {
        let mut c = Criteria::default();
        c.set_text(text);
        c
    }

    #[test]
    fn toggles_combine_and_all_turns_them_off() {
        let mut c = Criteria::default();
        assert!(!c.active());
        let mut m = mail("1");
        let look = Lookup::default();
        assert!(c.keeps(&m, &look));
        c.toggle(Filter::Unread);
        c.toggle(Filter::Starred);
        assert!(c.active() && c.is_on(Filter::Unread) && c.is_on(Filter::Starred));
        assert!(!c.keeps(&m, &look));
        m.unread = true;
        assert!(!c.keeps(&m, &look), "unread but not starred");
        m.starred = true;
        assert!(c.keeps(&m, &look));
        c.toggle(Filter::Starred);
        assert!(!c.is_on(Filter::Starred) && c.is_on(Filter::Unread));
        c.toggle(Filter::All);
        assert!(!c.active());
        c.set_only(Filter::Attachments);
        assert!(c.is_on(Filter::Attachments) && c.count() == 1);
        assert!(!c.keeps(&m, &look));
    }

    #[test]
    fn unread_keeps_the_open_message() {
        let mut c = Criteria::default();
        c.toggle(Filter::Unread);
        let m = mail("1");
        assert!(!c.keeps(&m, &Lookup::default()));
        let open = Lookup {
            open: Some("1"),
            ..Lookup::default()
        };
        assert!(c.keeps(&m, &open));
    }

    #[test]
    fn contacts_are_senders_in_the_address_book() {
        let mut c = Criteria::default();
        c.toggle(Filter::Contacts);
        let mut m = mail("1");
        // Not read yet: nothing is known to be a contact.
        assert!(!c.keeps(&m, &Lookup::default()));
        let book: HashSet<String> = ["ana@example.com".to_owned()].into();
        let look = Lookup {
            contacts: Some(&book),
            ..Lookup::default()
        };
        assert!(c.keeps(&m, &look));
        m.from = "  ANA@Example.com ".into();
        assert!(c.keeps(&m, &look), "in any case");
        m.from = "cy@example.com".into();
        assert!(!c.keeps(&m, &look));
        m.from = String::new().into();
        assert!(!c.keeps(&m, &look));
    }

    #[test]
    fn tags_are_any_tag_or_one_of_those_picked() {
        let mut c = Criteria::default();
        c.toggle(Filter::Tags);
        let look = Lookup::default();
        let mut m = mail("1");
        assert!(!c.keeps(&m, &look));
        m.set_labels(vec!["Work".into(), "$label1".into()]);
        assert!(c.keeps(&m, &look));
        c.toggle_tag("Home");
        assert!(!c.keeps(&m, &look));
        c.toggle_tag("Work");
        assert_eq!(c.tags(), ["Home", "Work"]);
        assert!(c.keeps(&m, &look));
        c.toggle_tag("Work");
        c.toggle_tag("Home");
        assert!(c.tags().is_empty() && c.keeps(&m, &look));
        // Picking a tag turns Tags on; turning it off forgets them.
        let mut c = Criteria::default();
        c.toggle_tag("Work");
        assert!(c.is_on(Filter::Tags));
        c.toggle(Filter::Tags);
        assert!(c.tags().is_empty() && !c.active());
    }

    #[test]
    fn text_is_matched_in_the_scopes_turned_on() {
        let look = Lookup::default();
        let m = mail("1");
        assert!(criteria("ana").keeps(&m, &look));
        assert!(criteria("LIMA").keeps(&m, &look), "the name, any case");
        assert!(criteria("bo@example").keeps(&m, &look));
        assert!(criteria("quarterly ana").keeps(&m, &look), "words anywhere");
        assert!(!criteria("quarterly zed").keeps(&m, &look), "every word");
        // The preview is the body's, off until asked for.
        assert!(!criteria("numbers").keeps(&m, &look));
        let mut c = criteria("numbers");
        c.scopes.toggle(Scope::Body);
        assert!(c.keeps(&m, &look));
        // Subject alone.
        let mut c = criteria("ana");
        c.scopes.toggle(Scope::Sender);
        c.scopes.toggle(Scope::Recipients);
        assert!(!c.keeps(&m, &look));
        // The last scope stays on.
        c.scopes.toggle(Scope::Subject);
        assert!(c.scopes.has(Scope::Subject));
        // A quoted phrase is one word.
        assert!(criteria("\"quarterly report\"").keeps(&m, &look));
        assert!(!criteria("\"report quarterly\"").keeps(&m, &look));
        // Non-ASCII, any case.
        let mut m = mail("2");
        m.subject = "Ÿour Ünïcode".into();
        assert!(criteria("ÿour ünï").keeps(&m, &look));
    }

    #[test]
    fn the_index_finds_words_in_downloaded_text() {
        let mut c = criteria("wombat");
        let m = mail("1");
        let found: HashSet<String> = ["1".to_owned()].into();
        let look = Lookup {
            body: Some(&found),
            ..Lookup::default()
        };
        // Only with Body on.
        assert!(!c.keeps(&m, &look));
        assert!(c.body_words().is_none());
        c.scopes.toggle(Scope::Body);
        assert_eq!(c.body_words(), Some(vec!["wombat".to_owned()]));
        assert!(c.keeps(&m, &look));
        // One letter isn't worth asking about.
        let mut c = criteria("w");
        c.scopes.toggle(Scope::Body);
        assert!(c.body_words().is_none());
    }

    #[test]
    fn text_is_bounded() {
        let long = "word ".repeat(1000);
        let c = criteria(&long);
        assert_eq!(c.text().chars().count(), MAX_TEXT.min(long.trim().len()));
        // Each once (the cut may leave the start of one more).
        assert_eq!(c.words[0], "word");
        assert!(c.words.len() <= 2, "{:?}", c.words);
        let many: String = (0..100).map(|n| format!("w{n} ")).collect();
        assert_eq!(criteria(&many).words.len(), MAX_WORDS);
        // Unclosed quotes and empty quotes.
        assert_eq!(criteria("\"open phrase").words, vec!["open phrase"]);
        assert!(criteria("\"\" \"  \"").words.is_empty());
        let mut c = criteria("x");
        assert!(!c.set_text("  x  "), "the same text");
        assert!(c.set_text(""));
        assert!(!c.active());
    }

    #[test]
    fn has_matches_in_any_case_without_reading_past_the_end() {
        assert!(has("Hello World", "world"));
        assert!(!has("Hi", "hello"));
        assert!(has("ÉCOLE", "école"));
        assert!(has("abc", ""));
        assert!(!has("", "a"));
    }

    #[test]
    fn the_preference_is_read_leniently() {
        assert_eq!(parse_saved(None), (false, false, Scopes::default()));
        assert_eq!(
            parse_saved(Some("not json")),
            (false, false, Scopes::default())
        );
        let mut scopes = Scopes::default();
        scopes.toggle(Scope::Body);
        scopes.toggle(Scope::Recipients);
        let value = saved_value(true, true, scopes);
        assert_eq!(parse_saved(Some(&value)), (true, true, scopes));
        // Unknown scopes are left out; none known is the usual ones.
        assert_eq!(
            parse_saved(Some(r#"{"shown":true,"scopes":["elsewhere"]}"#)),
            (true, false, Scopes::default())
        );
        let huge = format!(r#"{{"shown":true,"x":"{}"}}"#, "a".repeat(MAX_PREFERENCE));
        assert_eq!(parse_saved(Some(&huge)), (false, false, Scopes::default()));
    }
}
