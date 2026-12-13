//! Organizing mail on this computer (see `manage::organize`): the list
//! grouped by conversation, pinned messages, muted and watched conversations, saved
//! searches in the sidebar, blocked senders and rules applied here, list
//! density and where the reader goes; and Settings → Rules & Layout.
use super::*;
use crate::manage::categories::Category;
use crate::manage::junk::JunkSet;
use crate::manage::list_columns::{ColumnKind, ListView};
use crate::manage::organize::{
    Condition, Density, FolderRef, ReaderLayout, Rule, RuleAction, RuleField, RuleOp, RuleWhen,
    SavedSearch,
};
use crate::manage::pins::{FolderFull, LEAST_PER_FOLDER, MOST_PER_FOLDER, server_keeps};
use crate::manage::rule_effects::{commands, extensions};
use crate::manage::sounds::{Builtin, Sound};
use crate::manage::threading::{Plan as ThreadPlan, mergeable_of, plan_merge_of, plan_split_of};

/// Messages dragged from the list to a sidebar folder.
#[derive(Clone)]
pub(super) struct MailDrag {
    pub(super) ids: Vec<String>,
    pub(super) label: String,
}
/// What follows the pointer while messages are dragged.
pub(super) struct MailDragPreview {
    pub(super) label: SharedString,
    pub(super) c: Colors,
    pub(super) offset: Point<Pixels>,
}
impl Render for MailDragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let c = self.c;
        div()
            .pl(px((f32::from(self.offset.x) - 12.).max(0.)))
            .pt(px((f32::from(self.offset.y) - 10.).max(0.)))
            .child(
                div()
                    .h(px(28.))
                    .max_w(px(260.))
                    .px_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(radius_sm()))
                    .bg(rgb(c.raised))
                    .border_1()
                    .border_color(rgb(c.border))
                    .shadow_md()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.text))
                    .child(icon_el("mail", 14., c.accent))
                    .child(div().min_w_0().truncate().child(self.label.clone())),
            )
    }
}

/// Search All Mail on This Computer's results: every account's mail on
/// this computer that matches, listed on their own, and where they were
/// opened from, which Done goes back to.
pub(super) struct LocalResults {
    pub(super) back: Option<(String, Mailbox)>,
    /// A saved search's results: its name, and the folders it looks in.
    pub(super) saved: Option<SavedOpen>,
}

/// The saved search whose results are listed: its name for the title,
/// and the folders it looks in (none: every account's mail).
#[derive(Clone, Debug, PartialEq)]
pub(super) struct SavedOpen {
    pub(super) name: String,
    pub(super) folders: Arc<[FolderRef]>,
}
impl SavedOpen {
    /// Whether `m` is in one of its folders (any, without folders).
    pub(super) fn admits(&self, m: &Mail) -> bool {
        self.folders.is_empty() || self.folders.iter().any(|f| f.holds(m))
    }
}

/// The rule action the form adds, before what it needs is typed or chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum RuleKind {
    #[default]
    MarkRead,
    Star,
    Archive,
    Spam,
    Trash,
    MoveTo,
    CopyTo,
    Label,
    Silence,
    Forward,
    Redirect,
    AutoReply,
    DeleteForever,
    PlaySound,
    RunCommand,
    RunExtension,
    RunPlugin,
}
/// The field a kind of action is given its value in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KindInput {
    /// A folder or label's name.
    Name,
    /// Addresses to send to.
    Addresses,
    Command,
}
impl RuleKind {
    const ALL: [Self; 17] = [
        Self::MarkRead,
        Self::Star,
        Self::Archive,
        Self::Spam,
        Self::Trash,
        Self::MoveTo,
        Self::CopyTo,
        Self::Label,
        Self::Silence,
        Self::Forward,
        Self::Redirect,
        Self::AutoReply,
        Self::DeleteForever,
        Self::PlaySound,
        Self::RunCommand,
        Self::RunExtension,
        Self::RunPlugin,
    ];
    fn label(self) -> &'static str {
        match self {
            Self::MarkRead => t!("organize-mark-read"),
            Self::Star => t!("organize-star"),
            Self::Archive => t!("organize-archive"),
            Self::Spam => t!("organize-spam"),
            Self::Trash => t!("organize-trash"),
            Self::MoveTo => t!("organize-move-to-folder"),
            Self::CopyTo => t!("organize-copy-to-folder"),
            Self::Label => t!("organize-label"),
            Self::Silence => t!("organize-dont-notify"),
            Self::Forward => t!("organize-forward"),
            Self::Redirect => t!("organize-redirect"),
            Self::AutoReply => t!("organize-reply-with-template"),
            Self::DeleteForever => t!("organize-delete-permanently"),
            Self::PlaySound => t!("organize-play-sound"),
            Self::RunCommand => t!("organize-run-command"),
            Self::RunExtension => t!("organize-run-extension"),
            Self::RunPlugin => t!("organize-run-plugin"),
        }
    }
    /// The field its value is typed in, if it has one.
    fn input(self) -> Option<KindInput> {
        match self {
            Self::MoveTo | Self::CopyTo | Self::Label => Some(KindInput::Name),
            Self::Forward | Self::Redirect => Some(KindInput::Addresses),
            Self::RunCommand => Some(KindInput::Command),
            _ => None,
        }
    }
    /// Whether rules applied `when` offer it: after sending, nothing that
    /// answers or only concerns arriving mail; commands and extensions
    /// only where they run.
    fn offered(self, when: RuleWhen) -> bool {
        let after_sending = !matches!(self, Self::AutoReply | Self::Silence | Self::Spam);
        (when == RuleWhen::Arriving || after_sending)
            && (self != Self::RunCommand || commands::AVAILABLE)
            && (self != Self::RunExtension || extensions::AVAILABLE)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum OrgAction {
    ToggleThreaded,
    /// Pins a message (its id in the list) to the top of its folder, or
    /// unpins it; with the selection it's part of.
    TogglePin(String),
    /// How many messages a folder keeps pinned on top.
    SetPinLimit(usize),
    /// Splits a message (its id in the list), and its replies, off its
    /// conversation into one of their own.
    SplitThread(String),
    /// Merges the conversations of the selected messages into one.
    MergeThreads,
    /// Groups a conversation split or merged by hand (one of its
    /// messages' id) as its headers and server say again.
    RestoreThread(String),
    /// Mutes or unmutes a message's conversation (its id in the list).
    ToggleMute(String),
    /// Watches or stops watching a message's conversation (its id in the
    /// list): its new mail is highlighted and always announced.
    ToggleWatch(String),
    /// Blocks or unblocks a message's sender (its id in the list).
    BlockSender(String),
    Unblock(String),
    /// Blocks the address or @domain typed in Settings.
    AddBlocked,
    /// Keeps what is typed in the search as a saved search.
    SaveSearch,
    /// Searches every account's mail on this computer for what is typed.
    SearchEverywhere,
    /// Opens the folder the search names (`folder:`, `in:`), keeping it.
    SearchInNamedFolder,
    /// Leaves those results for where they were opened from.
    CloseLocalResults,
    OpenSavedSearch(usize),
    RemoveSavedSearch(usize),
    /// Moves a saved search one place up (-1) or down (1).
    MoveSavedSearch(usize, isize),
    /// Opens the virtual folder editor in Settings for a new one, looking
    /// in this mailbox to begin with, when one is given.
    NewVirtualFolder(Option<(String, Mailbox)>),
    /// Opens a saved search in the virtual folder editor.
    EditSavedSearch(usize),
    /// Adds a folder to the virtual folder being edited, or takes it out.
    VirtualFolderToggle(FolderRef),
    /// Keeps the virtual folder being edited.
    SaveVirtualFolder,
    /// Leaves the virtual folder being edited.
    CancelVirtualFolder,
    /// Adds a mailbox to the favorites, or takes it out.
    ToggleFavorite(String, Mailbox),
    /// Moves a favorite one place up (-1) or down (1).
    MoveFavorite(usize, isize),
    RemoveFavorite(usize),
    /// Comfortable or compact cards (leaving the table).
    SetDensity(Density),
    SetLayout(ReaderLayout),
    /// Cards or the table (`list_table`).
    SetView(ListView),
    /// Shows or hides one of the table's columns.
    ToggleColumn(ColumnKind),
    /// Moves a column (the first) to where another is (the second), as
    /// dropping its header there does.
    MoveColumn(ColumnKind, ColumnKind),
    /// Moves a column one place left (-1) or right (1).
    ShiftColumn(ColumnKind, isize),
    /// Puts the table's columns back as they first were.
    ResetColumns,
    /// Sorts by a column, as clicking its header does.
    SortByColumn(ColumnKind),
    /// Opens the menu of columns from the filter menu.
    ColumnsMenu,
    RuleField(RuleField),
    RuleOp(RuleOp),
    /// The condition being added holds when its test doesn't.
    RuleNegate,
    /// The category a Category condition names.
    RuleCategory(Category),
    RuleKind(RuleKind),
    /// Whether the rule applies to arriving mail or mail just sent.
    RuleWhen(RuleWhen),
    /// The template an automatic reply sends (its name).
    RuleTemplate(String),
    /// The sound a rule plays (heard as it is chosen).
    RuleSound(Builtin),
    /// The extension a rule sends mail to (its id).
    RuleExtension(String),
    /// The plugin and its rule action a rule runs.
    RulePlugin(crate::manage::organize::PluginRule),
    /// Allows a rule's commands and extensions on this computer.
    AllowCommands(usize),
    /// Adds the condition typed to the rule being put together.
    AddCondition,
    RemoveCondition(usize),
    /// Adds the action chosen to the rule being put together.
    AddAction,
    RemoveAction(usize),
    /// Any condition is enough (OR), or all must hold (AND).
    RuleAny(bool),
    /// No later rule applies to mail the rule matched.
    RuleStop,
    /// Keeps the rule put together (a new one, or the one edited).
    SaveRule,
    /// Puts a rule back in the form, to change it.
    EditRule(usize),
    /// Leaves the rule put together.
    CancelRule,
    /// Moves a rule one place earlier.
    RaiseRule(usize),
    ToggleRule(usize),
    RemoveRule(usize),
    /// Applies blocked senders and rules to mail in the inboxes now.
    ApplyRulesNow,
}

/// Settings' fields for rules and blocked senders.
pub(super) struct OrgUi {
    pub(super) rule_text: Entity<InputState>,
    pub(super) rule_header: Entity<InputState>,
    pub(super) rule_name: Entity<InputState>,
    /// Addresses a forward or redirect goes to.
    pub(super) rule_to: Entity<InputState>,
    /// The command a rule runs.
    pub(super) rule_command: Entity<InputState>,
    pub(super) block: Entity<InputState>,
    pub(super) field: RuleField,
    pub(super) op: RuleOp,
    pub(super) negate: bool,
    pub(super) category: Category,
    pub(super) kind: RuleKind,
    /// The template chosen for an automatic reply (its name).
    pub(super) template: String,
    /// The sound chosen for Play Sound.
    pub(super) sound: Builtin,
    /// The extension chosen for Send to Extension (its id).
    pub(super) extension: String,
    /// The plugin and rule action chosen for Send to Plugin.
    pub(super) plugin: Option<crate::manage::organize::PluginRule>,
    /// The rule being put together: its conditions and actions so far.
    pub(super) draft: Rule,
    /// Where the rule being changed was, when one is.
    pub(super) editing: Option<usize>,
    /// The virtual folder editor's name and search fields.
    pub(super) vf_name: Entity<InputState>,
    pub(super) vf_query: Entity<InputState>,
    /// The virtual folder being put together, while the editor is open.
    pub(super) vf: Option<VirtualDraft>,
}

/// A virtual folder in the editor: the saved search it changes (none: a
/// new one), and the folders chosen so far.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct VirtualDraft {
    pub(super) editing: Option<usize>,
    pub(super) folders: Vec<FolderRef>,
}
impl OrgUi {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            rule_text: input(
                t!("organize-text-to-look-for-as-newsletter"),
                false,
                window,
                cx,
            ),
            rule_header: input(t!("organize-header-name"), false, window, cx),
            rule_name: input(t!("organize-folder-or-label-name"), false, window, cx),
            rule_to: input(t!("organize-addresses-to-send-to"), false, window, cx),
            rule_command: input(t!("organize-command-to-run"), false, window, cx),
            block: input(t!("organize-address-or-domain-to-block"), false, window, cx),
            field: RuleField::default(),
            op: RuleOp::default(),
            negate: false,
            category: Category::Promotions,
            kind: RuleKind::default(),
            template: String::new(),
            sound: Builtin::Chime,
            extension: String::new(),
            plugin: None,
            draft: Rule {
                enabled: true,
                ..Rule::default()
            },
            editing: None,
            vf_name: input(t!("organize-virtual-folder-name"), false, window, cx),
            vf_query: input(t!("organize-virtual-folder-query"), false, window, cx),
            vf: None,
        }
    }
}

impl MailApp {
    pub(super) fn save_org(&mut self, cx: &mut Context<Self>) {
        // Kept with each account's address, for other devices.
        self.org.adopt_accounts(&self.accounts);
        self.org.save(&self.backend.store);
        cx.notify();
    }

    /// Pins `id` (with the selection it's part of) to the top of its
    /// folder, or unpins it: shown at once, then kept at its server or on
    /// this computer (`Backend::set_pinned`), and put back as it was if
    /// that fails. A folder already holding its limit says so rather than
    /// pinning.
    fn toggle_pin(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(e) = self.messages.entry_of(id) else {
            return;
        };
        let pin = !entry_pinned(&self.org, e);
        let ids: Vec<String> = if self.selection.len() > 1 && self.selection.contains(id) {
            self.selection.iter().cloned().collect()
        } else {
            vec![id.to_owned()]
        };
        self.set_pins(ids, pin, cx);
    }
    /// `toggle_pin` of the messages `ids`: pinned, or unpinned. A large
    /// selection's rows are read off the window's thread first
    /// (`wait_for_rows`).
    fn set_pins(&mut self, ids: Vec<String>, pin: bool, cx: &mut Context<Self>) {
        if self.wait_for_rows(&ids, cx, {
            let ids = ids.clone();
            move |this, cx| this.set_pins(ids, pin, cx)
        }) {
            return;
        }
        let ids: HashSet<String> = ids.into_iter().collect();
        let org = &self.org;
        let chosen: Vec<Mail> = self
            .messages
            .picked_rows(|m| ids.contains(&*m.id) && !m.pending() && entry_pinned(org, m) != pin)
            .map(|m| m.to_mail())
            .collect();
        if chosen.is_empty() {
            return;
        }
        let most = self.org.pin_limit();
        if pin {
            // What the list already shows pinned in each folder: past the
            // limit, nothing is asked of the server. (It checks again,
            // counting what isn't listed.)
            let mut counts: HashMap<(String, String), usize> = HashMap::new();
            for x in self
                .messages
                .entries()
                .iter()
                .filter(|x| !x.pending() && entry_pinned(&self.org, x))
            {
                *counts
                    .entry((x.account().to_owned(), x.mailbox().key()))
                    .or_default() += 1;
            }
            for x in &chosen {
                let n = counts
                    .entry((x.account.to_string(), x.mailbox().key()))
                    .or_default();
                *n += 1;
                if *n > most {
                    self.notice(FolderFull { most }.to_string(), true, cx);
                    return;
                }
            }
        }
        // Shown at once.
        let chosen_ids: HashSet<&str> = chosen.iter().map(|m| m.id.as_str()).collect();
        let keeps: HashMap<String, bool> = self
            .accounts
            .iter()
            .map(|a| (a.id.clone(), server_keeps(a)))
            .collect();
        let pins = std::sync::Arc::make_mut(&mut self.org.overlay.pins);
        self.messages.update_where(
            |x| chosen_ids.contains(&*x.id),
            |x| {
                if keeps.get(&*x.account).copied().unwrap_or(false) {
                    x.set_pinned(pin);
                    if !pin {
                        pins.set(x, false);
                    }
                } else {
                    pins.set(x, pin);
                }
            },
        );
        self.filter(cx);
        cx.notify();
        let mut groups: Vec<(Account, Vec<Mail>)> = Vec::new();
        for x in chosen {
            let Some(a) = self.account_of(&x) else {
                continue;
            };
            match groups.iter_mut().find(|(g, _)| g.id == a.id) {
                Some((_, list)) => list.push(x),
                None => groups.push((a, vec![x])),
            }
        }
        for (a, before) in groups {
            let generation = self.load_generation;
            // Each message's server pin as it was, to put back on failure.
            let previous: HashMap<String, bool> =
                before.iter().map(|m| (m.id.clone(), m.pinned())).collect();
            self.task(
                cx,
                move |b| {
                    b.set_pinned(&a, &before, pin, most)?;
                    Ok(crate::manage::pins::LocalPins::load(&b.store))
                },
                move |this, result, cx| match result {
                    Ok(pins) => {
                        this.org.overlay.pins = std::sync::Arc::new(pins);
                        this.filter(cx);
                    }
                    Err(e) => {
                        if generation == this.load_generation {
                            this.messages.update_where(
                                |x| previous.contains_key(&*x.id),
                                |x| {
                                    if let Some(&old) = previous.get(&x.id) {
                                        x.set_pinned(old);
                                    }
                                },
                            );
                        }
                        this.reload_pins(cx);
                        this.notice(format!("{e:#}"), true, cx);
                    }
                },
            );
        }
    }

    /// Reads the pins kept on this computer from the store again, off the
    /// window's thread.
    pub(super) fn reload_pins(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            |b| Ok(crate::manage::pins::LocalPins::load(&b.store)),
            |this, result, cx| {
                if let Ok(pins) = result {
                    this.org.overlay.pins = std::sync::Arc::new(pins);
                    this.filter(cx);
                }
            },
        );
    }

    /// Keeps a split or merge (`plan`): the list regroups at once, the
    /// store is written in the background, and a failure puts the
    /// conversations back as the store has them.
    fn save_thread_plan(&mut self, plan: ThreadPlan, done: &str, cx: &mut Context<Self>) {
        std::sync::Arc::make_mut(&mut self.org.overlay.threads).apply(&plan);
        self.selection.clear();
        self.filter(cx);
        self.notice(done.to_owned(), false, cx);
        self.task(
            cx,
            move |b| plan.save(&b.store),
            |this, result, cx| {
                if let Err(e) = result {
                    this.reload_threads(cx);
                    this.notice(format!("{e:#}"), true, cx);
                }
            },
        );
    }

    /// Groups the conversation `id` was split or merged into by hand as
    /// its headers and server say again.
    fn restore_thread(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(m) = self.messages.find(id) else {
            return;
        };
        let Some(group) = self.org.threads().manual_of(m).map(str::to_owned) else {
            return;
        };
        let account = m.account.clone();
        std::sync::Arc::make_mut(&mut self.org.overlay.threads).forget(&account, &group);
        self.filter(cx);
        self.notice(t!("threading-grouped-automatically"), false, cx);
        self.task(
            cx,
            move |b| b.store.forget_thread_group(&account, &group),
            |this, result, cx| {
                if let Err(e) = result {
                    this.reload_threads(cx);
                    this.notice(format!("{e:#}"), true, cx);
                }
            },
        );
    }

    /// Reads conversations split or merged by hand from the store again,
    /// off the window's thread.
    fn reload_threads(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            |b| Ok(crate::manage::threading::ThreadOverrides::load(&b.store)),
            |this, result, cx| {
                if let Ok(threads) = result {
                    this.org.overlay.threads = std::sync::Arc::new(threads);
                    this.filter(cx);
                }
            },
        );
    }

    /// The list's rows once filtered: grouped by conversation when asked
    /// (outside Drafts), as split or merged by hand, and pinned messages
    /// (conversations holding one) first, anchored above newer mail. A
    /// folder lifts no more than its limit (`Organizing::pin_limit`), the
    /// first in the list's order; more pinned elsewhere stay in place,
    /// marked.
    ///
    /// With conversations shown as trees, an open conversation is then
    /// listed whole in reply order, indented (`thread::tree_rows`).
    pub(super) fn organize_rows(&mut self) {
        self.thread_counts.clear();
        self.list_tree.clear();
        let listed = &self.messages;
        let entries = listed.entries();
        let org = &self.org;
        let extras = &self.thread_extras;
        // Mail of other folders brought in to complete a conversation
        // isn't this list's to lift.
        let pinned = |i: usize| {
            let e = &entries[i];
            !e.pending() && entry_pinned(org, e) && !extras.contains(&*e.id)
        };
        let mut members = HashMap::new();
        let lifted: HashSet<usize> =
            if org.threaded && self.folder != Folder::Drafts && self.visible.len() > 1 {
                let fresh = matches!(
                    &self.conversation_index,
                    Some((revision, ov, index))
                        if *revision == listed.revision()
                            && ov == org.threads()
                            && index.fits(entries)
                );
                if !fresh {
                    // The old one goes first: two of a long list's at once
                    // is twice the memory.
                    self.conversation_index = None;
                    self.conversation_index = Some((
                        listed.revision(),
                        org.threads().clone(),
                        thread::ConversationIndex::new(entries, org.threads()),
                    ));
                }
                let (_, _, index) = self.conversation_index.as_ref().expect("made above");
                let grouped =
                    thread::group_with(entries, &self.visible, org.threads(), index, pinned);
                self.visible = grouped.kept;
                self.thread_counts = grouped.counts;
                members = grouped.members;
                grouped.marked
            } else {
                // Not grouped: no index kept for it.
                self.conversation_index = None;
                self.visible
                    .iter()
                    .copied()
                    .filter(|&i| pinned(i))
                    .collect()
            };
        self.lift_pinned(lifted);
        if self.thread_tree && !members.is_empty() {
            let open = &self.open_threads;
            let entries = self.messages.entries();
            let (rows, marks) = thread::tree_rows(
                entries,
                &self.visible,
                &members,
                &mut self.thread_counts,
                |conversation| conversation.iter().any(|&i| open.contains(&entries[i].id)),
            );
            self.visible = rows;
            self.list_tree = marks;
        }
    }

    /// Lifts the rows of `lifted` (pinned, or holding a pinned message)
    /// above the rest, up to each folder's limit, in the list's order.
    fn lift_pinned(&mut self, lifted: HashSet<usize>) {
        if lifted.is_empty() {
            return;
        }
        let messages = self.messages.entries();
        let org = &self.org;
        let most = org.pin_limit();
        let mut per_folder: HashMap<(&str, String), usize> = HashMap::new();
        // Stable: each part keeps the list's order.
        let (top, rest): (Vec<usize>, Vec<usize>) = self.visible.iter().partition(|&&i| {
            if !lifted.contains(&i) {
                return false;
            }
            let m = &messages[i];
            let n = per_folder
                .entry((m.account(), m.mailbox().key()))
                .or_default();
            *n += 1;
            *n <= most
        });
        if !top.is_empty() {
            self.visible = top.into_iter().chain(rest).collect();
        }
    }

    /// Acts on messages dropped on a sidebar mailbox. Into one of their
    /// own account's mailboxes they move (onto Starred, they're starred);
    /// onto All Mail, those in the inbox, Spam or Trash are archived, the
    /// rest being there already; onto Drafts, each starts a new draft and
    /// stays. Onto another account's mailbox they move to that account
    /// (`Backend::move_to_account`). The unified mailboxes take each
    /// message into its own account's.
    pub(super) fn drop_mail(
        &mut self,
        account: &str,
        mailbox: &Mailbox,
        d: &MailDrag,
        cx: &mut Context<Self>,
    ) {
        if self.wait_for_rows(&d.ids, cx, {
            let (account, mailbox, d) = (account.to_owned(), mailbox.clone(), d.clone());
            move |this, cx| this.drop_mail(&account, &mailbox, &d, cx)
        }) {
            return;
        }
        // A set: a drag of thousands, checked against every listed message.
        let ids: HashSet<&str> = d.ids.iter().map(String::as_str).collect();
        let dragged: Vec<Mail> = self
            .messages
            .picked_rows(|m| ids.contains(&*m.id))
            .map(|m| m.to_mail())
            .collect();
        if dragged.is_empty() {
            return;
        }
        if *mailbox == Mailbox::Standard(Folder::Drafts) {
            self.drop_as_drafts(account, dragged, cx);
            return;
        }
        let (own, others): (Vec<Mail>, Vec<Mail>) = dragged
            .into_iter()
            .partition(|m| m.account == account || account == ALL_MAIL);
        if !others.is_empty() {
            self.move_to_account(account, mailbox, others, cx);
        }
        if own.is_empty() {
            return;
        }
        let (ids, change): (Vec<String>, Change) = match mailbox {
            Mailbox::Remote(name) => (
                own.iter().map(|m| m.id.clone()).collect(),
                Change::MoveTo(name.clone()),
            ),
            Mailbox::Standard(Folder::Starred) => (
                own.iter().map(|m| m.id.clone()).collect(),
                Change::Star(true),
            ),
            // All Mail holds everything but Spam, Trash (and the inbox, on
            // Gmail, whose All Mail is its archive): what's elsewhere is
            // archived.
            Mailbox::Standard(Folder::All) => {
                let ids: Vec<String> = own
                    .iter()
                    .filter(|m| matches!(m.folder, Folder::Inbox | Folder::Junk | Folder::Trash))
                    .map(|m| m.id.clone())
                    .collect();
                if ids.is_empty() {
                    self.notice(t!("organize-already-in-all-mail"), false, cx);
                    return;
                }
                (ids, Change::Move(Folder::Archive))
            }
            Mailbox::Standard(Folder::Drafts | Folder::Other) => return,
            Mailbox::Standard(folder) => (
                own.iter().map(|m| m.id.clone()).collect(),
                Change::Move(*folder),
            ),
        };
        // Already there: nothing to do.
        if let Change::Move(f) = &change
            && account != ALL_MAIL
            && self.account.as_deref() == Some(account)
            && self.folder == *f
        {
            return;
        }
        self.selection.retain(|s| !ids.contains(s));
        self.apply(ids, change, cx);
    }

    /// Messages dropped on Drafts: each starts a new draft (in the
    /// account dropped on, or its own on the unified Drafts), to send again
    /// or change; the messages stay where they are.
    fn drop_as_drafts(&mut self, account: &str, dragged: Vec<Mail>, cx: &mut Context<Self>) {
        let mut groups: Vec<(Account, Account, Vec<Mail>)> = Vec::new();
        for m in dragged {
            let Some(from) = self.account_of(&m) else {
                continue;
            };
            let to_id = if account == ALL_MAIL {
                m.account.to_string()
            } else {
                account.to_owned()
            };
            let Some(to) = self.accounts.iter().find(|a| a.id == to_id).cloned() else {
                continue;
            };
            match groups
                .iter_mut()
                .find(|(f, t, _)| f.id == from.id && t.id == to.id)
            {
                Some((_, _, mails)) => mails.push(m),
                None => groups.push((from, to, vec![m])),
            }
        }
        if groups.is_empty() {
            return;
        }
        self.task(
            cx,
            move |b| {
                let mut made = 0;
                for (from, to, mails) in &groups {
                    made += b.copy_as_drafts(from, mails, to)?.len();
                }
                Ok(made)
            },
            |this, result: anyhow::Result<usize>, cx| match result {
                Ok(n) => {
                    this.notice(t!("organize-started-in-drafts", n = n), false, cx);
                    if this.folder == Folder::Drafts {
                        this.refresh(cx);
                    }
                    this.refresh_counts(cx);
                }
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// Messages dropped on another account's mailbox: moved there, each
    /// account's in one go. They leave the list once moved.
    fn move_to_account(
        &mut self,
        account: &str,
        mailbox: &Mailbox,
        mails: Vec<Mail>,
        cx: &mut Context<Self>,
    ) {
        let Some(to) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        let mut groups: Vec<(Account, Vec<Mail>)> = Vec::new();
        for m in mails {
            let Some(from) = self.account_of(&m) else {
                continue;
            };
            match groups.iter_mut().find(|(f, _)| f.id == from.id) {
                Some((_, list)) => list.push(m),
                None => groups.push((from, vec![m])),
            }
        }
        if groups.is_empty() {
            return;
        }
        let name = if to.name.is_empty() {
            to.email.clone()
        } else {
            to.name.clone()
        };
        let n: usize = groups.iter().map(|(_, l)| l.len()).sum();
        self.notice(t!("organize-moving-to", n = n, name = name), false, cx);
        let mailbox = mailbox.clone();
        self.task(
            cx,
            move |b| {
                let mut total = crate::manage::backend::archive::Moved::default();
                let mut gone = Vec::new();
                for (from, mails) in &groups {
                    let moved = b.move_to_account(from, mails, &to, &mailbox)?;
                    total.done += moved.done;
                    total.skipped += moved.skipped;
                    if moved.skipped == 0 {
                        gone.extend(mails.iter().map(|m| m.id.clone()));
                    }
                }
                Ok((total, gone))
            },
            move |this,
                  result: anyhow::Result<(crate::manage::backend::archive::Moved, Vec<String>)>,
                  cx| match result {
                Ok((moved, gone)) => {
                    this.notice(
                        moved.notice(crate::manage::backend::archive::Done::MovedTo(&name)),
                        false,
                        cx,
                    );
                    this.selection.retain(|s| !gone.contains(s));
                    let left: HashSet<&str> = gone.iter().map(String::as_str).collect();
                    this.messages.retain(|m| !left.contains(&*m.id));
                    if this.selected.as_ref().is_some_and(|s| gone.contains(s)) {
                        this.selected = None;
                    }
                    this.filter(cx);
                    this.reload_cached(cx);
                    this.refresh_counts(cx);
                }
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// `m`'s conversation among the listed messages (`conversation::
    /// conversation`), as indexes, oldest first: by their entries, so
    /// without their rows.
    pub(super) fn listed_conversation(&self, m: &Mail) -> Vec<usize> {
        crate::manage::conversation::conversation_of(
            self.messages.entries(),
            &crate::manage::conversation::Facted::new(m),
            self.org.threads(),
        )
    }

    /// The key a split or merge keeps the listed message `i` under
    /// (`threading::key_of`): its row's id where it has no Message-ID,
    /// else its Message-ID, read from its row.
    fn override_key(&self, i: usize) -> Option<(u8, String)> {
        let e = self.messages.entry(i)?;
        if e.facts.message == 0 {
            return Some((crate::manage::threading::KIND_ROW, e.id.to_string()));
        }
        self.messages
            .row(i)
            .map(|m| crate::manage::threading::key_of(m))
    }

    /// Opens a conversation's row in the list as a tree of its messages
    /// (conversations shown as trees), or closes it to one row again.
    pub(super) fn toggle_list_thread(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(m) = self.messages.held_or_read(index).cloned() else {
            return;
        };
        let rows = self.listed_conversation(&m);
        let ids = rows.iter().map(|&i| self.messages.id(i));
        if !self.open_threads.remove_all(ids) {
            self.open_threads.insert(m.id.clone());
        }
        // Still open next time Picacho starts, on this computer.
        self.backend.store.set_preference_soon(
            thread::OPEN_THREADS_PREFERENCE,
            &self.open_threads.to_preference(),
        );
        self.filter(cx);
        cx.notify();
    }

    /// Where a row sits in its conversation's tree, drawn before it: its
    /// indent, and on a conversation's row the chevron that opens and
    /// closes it (conversations shown as trees in a grouped list).
    pub(super) fn list_tree_lead(&self, index: usize, cx: &Context<Self>) -> Option<AnyElement> {
        let t = *self.list_tree.get(&index)?;
        let c = self.colors();
        let step = if self.mobile.on { 12. } else { 14. };
        let size = if self.mobile.on { 28. } else { 18. };
        let id = self.messages.entry(index)?.id.to_string();
        Some(match t.head {
            Some(open) => div()
                .id(SharedString::from(format!("thread-toggle-{id}")))
                .debug_selector({
                    let id = id.clone();
                    move || format!("thread-toggle-{id}")
                })
                .flex_shrink_0()
                .size(px(size))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius_sm()))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.raised)))
                .role(Role::Button)
                .aria_label(if open {
                    t!("organize-close-conversation")
                } else {
                    t!("organize-open-conversation")
                })
                .aria_expanded(open)
                .child(icon_el(
                    if open {
                        "chevron-down"
                    } else {
                        "chevron-right"
                    },
                    12.,
                    c.muted,
                ))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, w, cx| {
                    cx.stop_propagation();
                    this.handle(Action::ToggleListThread(index), w, cx)
                }))
                .into_any_element(),
            None => div()
                .flex_shrink_0()
                .h(px(size))
                .flex()
                .items_center()
                .justify_end()
                // One step a level, at most six; the head's chevron's width
                // first, so replies start past it.
                .w(px(size + step * (t.depth.min(6).saturating_sub(1)) as f32))
                .child(icon_el("corner-down-right", 11., c.muted))
                .into_any_element(),
        })
    }

    /// The height of a message list row.
    pub(super) fn row_height(&self) -> f32 {
        if self.shows_table() {
            return super::list_table::TABLE_ROW_HEIGHT;
        }
        match self.org.density {
            Density::Comfortable => ROW_HEIGHT,
            Density::Compact => COMPACT_ROW_HEIGHT,
        }
    }

    /// The stripe down the left edge of a row in a watched conversation,
    /// which highlights it in the list.
    pub(super) fn watch_stripe(&self, m: &Mail) -> Option<Div> {
        if m.pending || !self.org.is_watched(m) {
            return None;
        }
        let c = self.colors();
        Some(
            div()
                .absolute()
                .left_0()
                .top_0()
                .bottom_0()
                .w(px(3.))
                .bg(rgb(c.accent)),
        )
    }

    /// Small marks a row shows after its subject: pinned, muted or
    /// watched, and how many messages its conversation holds.
    pub(super) fn row_marks(&self, index: usize, m: &Mail) -> Div {
        let c = self.colors();
        let count = self.thread_counts.get(&index).copied().unwrap_or(0);
        // A phone's rows are larger, and so are their marks.
        let (icon, badge, text) = if self.mobile.on {
            (14., 20., 12.)
        } else {
            (12., 16., 10.)
        };
        div()
            .flex()
            .items_center()
            .gap(px(4.))
            .flex_shrink_0()
            .when(self.org.is_pinned(m), |d| {
                let selector = format!("pin-mark-{}", m.id);
                d.child(
                    div()
                        .id(SharedString::from(selector.clone()))
                        .debug_selector(move || selector)
                        .flex_shrink_0()
                        .role(Role::Image)
                        .aria_label(t!("pins-pinned"))
                        .child(icon_el("pin", icon, c.accent))
                        .tooltip(|w, cx| Tooltip::new(t!("pins-pinned")).build(w, cx)),
                )
            })
            .when(self.org.is_muted(m), |d| {
                d.child(icon_el("bell-off", icon, c.muted))
            })
            .when(self.org.is_watched(m), |d| {
                let selector = format!("watch-mark-{}", m.id);
                d.child(
                    div()
                        .id(SharedString::from(selector.clone()))
                        .debug_selector(move || selector)
                        .flex_shrink_0()
                        .role(Role::Image)
                        .aria_label(t!("organize-watched-conversation"))
                        .child(icon_el("bell-ring", icon, c.accent))
                        .tooltip(|w, cx| {
                            Tooltip::new(t!("organize-watched-conversation")).build(w, cx)
                        }),
                )
            })
            .when(count > 1, |d| {
                d.child(
                    div()
                        .px(px(5.))
                        .h(px(badge))
                        .rounded(px(badge / 2.))
                        .bg(rgb(c.soft))
                        .flex()
                        .items_center()
                        .text_size(px(text))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(c.muted))
                        .child(count.to_string()),
                )
            })
    }

    /// The context menu's entries for organizing one message.
    pub(super) fn org_entries(&self, m: &Mail) -> Vec<Entry> {
        let mut entries = vec![
            Entry::Separator,
            entry(
                if self.org.is_pinned(m) {
                    t!("organize-unpin")
                } else {
                    t!("organize-pin-to-top")
                },
                "pin",
                Action::Organize(OrgAction::TogglePin(m.id.clone())),
            ),
        ];
        entries.extend(self.thread_entries(m));
        entries.extend([
            entry(
                if self.org.is_muted(m) {
                    t!("organize-unmute-conversation")
                } else {
                    t!("organize-mute-conversation")
                },
                "bell-off",
                Action::Organize(OrgAction::ToggleMute(m.id.clone())),
            ),
            entry(
                if self.org.is_watched(m) {
                    t!("organize-stop-watching-conversation")
                } else {
                    t!("organize-watch-conversation")
                },
                "bell-ring",
                Action::Organize(OrgAction::ToggleWatch(m.id.clone())),
            ),
        ]);
        // One of several selected: they print and save together.
        let together = self.selection.len() > 1 && self.selection.contains(&m.id);
        let conversation = !together && self.has_conversation(m);
        // A phone or tablet without the system's printing offers none.
        if crate::display::html::print::printing_available() {
            entries.push(entry(
                t!("organize-print"),
                "print",
                if together && !self.mobile.on {
                    Action::Tools(super::tools::ToolAction::PrintPreview(
                        self.selected_in_order(),
                    ))
                } else {
                    Action::Tools(super::tools::ToolAction::Print(m.id.clone()))
                },
            ));
            if conversation {
                entries.push(entry(
                    t!("print-print-conversation"),
                    "print",
                    Action::Tools(super::tools::ToolAction::PrintConversation(m.id.clone())),
                ));
            }
        }
        entries.push(entry(
            t!("ui-save-as-pdf"),
            "download",
            Action::Tools(super::tools::ToolAction::SavePdf(if together {
                self.selected_in_order()
            } else {
                vec![m.id.clone()]
            })),
        ));
        if conversation {
            entries.push(entry(
                t!("print-save-conversation-as-pdf"),
                "download",
                Action::Tools(super::tools::ToolAction::SaveConversationPdf(m.id.clone())),
            ));
        }
        if !m.from.is_empty() {
            entries.push(if self.org.is_blocked(&m.from) {
                entry(
                    t!("organize-unblock", from = m.from),
                    "ban",
                    Action::Organize(OrgAction::BlockSender(m.id.clone())),
                )
            } else {
                danger(
                    t!("organize-block", from = m.from),
                    "ban",
                    Action::Organize(OrgAction::BlockSender(m.id.clone())),
                )
            });
        }
        entries
    }

    /// The context menu's entries for splitting `m`'s conversation, merging
    /// the selected messages' conversations, and undoing either: each only
    /// where it would change something.
    fn thread_entries(&self, m: &Mail) -> Vec<Entry> {
        if m.pending {
            return Vec::new();
        }
        let ov = self.org.threads();
        let mut entries = Vec::new();
        // Merging: the selection it's part of, where that's several
        // conversations of one account (`threading::MOST_PICKS` messages at
        // most).
        let picked = self.thread_picks(&m.id);
        if mergeable_of(self.messages.entries(), &picked, ov) {
            entries.push(entry(
                t!("threading-merge-conversations"),
                "merge",
                Action::Organize(OrgAction::MergeThreads),
            ));
        }
        // Asked only whether it could: no keys are read for it.
        if let Some(at) = self.messages.position(&m.id)
            && plan_split_of(self.messages.entries(), at, ov, |_| {
                Some((0, String::new()))
            })
            .is_ok()
        {
            entries.push(entry(
                t!("threading-split-from-conversation"),
                "split",
                Action::Organize(OrgAction::SplitThread(m.id.clone())),
            ));
        }
        if ov.manual_of(m).is_some() {
            entries.push(entry(
                t!("threading-group-automatically"),
                "rotate-ccw",
                Action::Organize(OrgAction::RestoreThread(m.id.clone())),
            ));
        }
        entries
    }

    /// The messages a merge from `id`'s menu takes: the selection, where
    /// `id` is part of it.
    fn thread_picks(&self, id: &str) -> Vec<usize> {
        if self.selection.len() < 2 || !self.selection.contains(id) {
            return Vec::new();
        }
        self.selection_picks()
    }
    /// The selected rows, as indexes into `messages`, in the list's order.
    fn selection_picks(&self) -> Vec<usize> {
        self.visible
            .iter()
            .copied()
            .filter(|&i| self.selection.contains(self.messages.id(i)))
            .collect()
    }

    /// The filter menu's organizing entries.
    pub(super) fn org_filter_entries(&self) -> Vec<Entry> {
        let table = self.shows_table();
        let mut entries = vec![
            Entry::Separator,
            checked(
                t!("organize-group-by-conversation"),
                self.org.threaded,
                Action::Organize(OrgAction::ToggleThreaded),
            ),
            checked(
                t!("organize-comfortable-rows"),
                !table && self.org.density == Density::Comfortable,
                Action::Organize(OrgAction::SetDensity(Density::Comfortable)),
            ),
            checked(
                t!("organize-compact-rows"),
                !table && self.org.density == Density::Compact,
                Action::Organize(OrgAction::SetDensity(Density::Compact)),
            ),
        ];
        // A phone keeps the cards.
        if !self.mobile.on {
            entries.push(checked(
                t!("list-table-table-with-columns"),
                table,
                Action::Organize(OrgAction::SetView(ListView::Table)),
            ));
            if table {
                entries.push(entry(
                    t!("list-table-choose-columns"),
                    "table",
                    Action::Organize(OrgAction::ColumnsMenu),
                ));
            }
        }
        entries.extend([
            checked(
                t!("organize-reader-beside-list"),
                self.org.layout == ReaderLayout::Beside,
                Action::Organize(OrgAction::SetLayout(ReaderLayout::Beside)),
            ),
            checked(
                t!("organize-reader-below-list"),
                self.org.layout == ReaderLayout::Below,
                Action::Organize(OrgAction::SetLayout(ReaderLayout::Below)),
            ),
        ]);
        entries
    }

    pub(super) fn org_action(&mut self, action: OrgAction, w: &mut Window, cx: &mut Context<Self>) {
        match action {
            OrgAction::ToggleThreaded => {
                self.org.threaded = !self.org.threaded;
                self.save_org(cx);
                self.filter(cx);
            }
            OrgAction::TogglePin(id) => self.toggle_pin(&id, cx),
            OrgAction::SetPinLimit(most) => {
                self.org.pin_limit = Some(crate::manage::pins::limit(most));
                self.save_org(cx);
                self.filter(cx);
            }
            OrgAction::SplitThread(id) => {
                let Some(at) = self.messages.position(&id) else {
                    return;
                };
                let key = |i| self.override_key(i);
                match plan_split_of(self.messages.entries(), at, self.org.threads(), key) {
                    Ok(plan) => self.save_thread_plan(plan, t!("threading-split-done"), cx),
                    Err(e) => self.notice(format!("{e:#}"), true, cx),
                }
            }
            OrgAction::MergeThreads => {
                let picked = self.selection_picks();
                let key = |i| self.override_key(i);
                match plan_merge_of(self.messages.entries(), &picked, self.org.threads(), key) {
                    Ok(plan) => self.save_thread_plan(plan, t!("threading-merge-done"), cx),
                    Err(e) => self.notice(format!("{e:#}"), true, cx),
                }
            }
            OrgAction::RestoreThread(id) => self.restore_thread(&id, cx),
            OrgAction::ToggleMute(id) => {
                let Some(m) = self.messages.find(&id).cloned() else {
                    return;
                };
                // Muting stops watching it (`Organizing::toggle_mute`).
                if !self.org.toggle_mute(&m) {
                    self.notice(t!("organize-conversation-unmuted"), false, cx);
                } else {
                    // What's there now is read too.
                    let entries = self.messages.entries();
                    let ids: Vec<String> = self
                        .listed_conversation(&m)
                        .into_iter()
                        .filter(|&i| entries[i].unread())
                        .map(|i| entries[i].id.to_string())
                        .collect();
                    if !ids.is_empty() {
                        self.apply(ids, Change::Read(true), cx);
                    }
                    self.notice(
                        t!("organize-conversation-muted-new-messages-in-it"),
                        false,
                        cx,
                    );
                }
                self.save_org(cx);
                self.filter(cx);
            }
            OrgAction::ToggleWatch(id) => {
                let Some(m) = self.messages.find(&id).cloned() else {
                    return;
                };
                // Watching unmutes it (`Organizing::toggle_watch`).
                if self.org.toggle_watch(&m) {
                    self.notice(
                        t!("organize-conversation-watched-new-messages-in-it"),
                        false,
                        cx,
                    );
                } else {
                    self.notice(t!("organize-stopped-watching-conversation"), false, cx);
                }
                self.save_org(cx);
                self.filter(cx);
            }
            OrgAction::BlockSender(id) => {
                let Some(m) = self.messages.find(&id).cloned() else {
                    return;
                };
                if self.org.toggle_block(&m.from) {
                    // Everything from them listed here goes too.
                    let from = m.from.to_lowercase();
                    let ids: Vec<String> = self
                        .messages
                        .entries()
                        .iter()
                        .filter(|x| x.from.to_lowercase() == from && x.folder != Folder::Trash)
                        .map(|x| x.id.to_string())
                        .collect();
                    self.save_org(cx);
                    self.notice(
                        t!("organize-blocked-their-mail-goes-to-trash", from = m.from),
                        false,
                        cx,
                    );
                    if !ids.is_empty() {
                        self.apply(ids, Change::Move(Folder::Trash), cx);
                    }
                } else {
                    self.save_org(cx);
                    self.notice(t!("organize-unblocked", from = m.from), false, cx);
                }
            }
            OrgAction::Unblock(address) => {
                self.org.blocked.retain(|b| b != &address);
                self.save_org(cx);
            }
            OrgAction::AddBlocked => {
                let text = Self::value(&self.org_ui.block, cx).trim().to_lowercase();
                if text.is_empty() || (!text.contains('@')) {
                    self.notice(t!("organize-type-an-address-or-and-a"), true, cx);
                    return;
                }
                if (!self.org.is_blocked(&text) || text.starts_with('@'))
                    && !self.org.blocked.contains(&text)
                {
                    self.org.blocked.push(text);
                }
                Self::set(&self.org_ui.block, "", w, cx);
                self.save_org(cx);
            }
            OrgAction::SaveSearch => {
                let query = Self::value(&self.search, cx).trim().to_owned();
                if query.is_empty() {
                    return;
                }
                // Searching in a virtual folder keeps its folders.
                let folders = self.open_saved_folders();
                let saved = SavedSearch {
                    name: query.clone(),
                    query,
                    folders,
                }
                .cleaned();
                let Some(saved) = saved else {
                    return;
                };
                if self.org.saved_searches.len() >= crate::manage::organize::MAX_SAVED_SEARCHES {
                    self.notice(t!("organize-too-many-saved-searches"), true, cx);
                    return;
                }
                if !self
                    .org
                    .saved_searches
                    .iter()
                    .any(|s| s.query == saved.query && s.folders == saved.folders)
                {
                    self.org.saved_searches.push(saved);
                    self.save_org(cx);
                    self.refresh_counts(cx);
                    self.notice(t!("organize-saved-its-in-the-sidebar-under"), false, cx);
                }
            }
            OrgAction::SearchEverywhere => {
                let query = Self::value(&self.search, cx).trim().to_owned();
                if query.is_empty() {
                    return;
                }
                // Every account's mail, whether or not the sidebar shows
                // All Accounts (which stays as it is).
                let account = if self.accounts.len() > 1 {
                    ALL_MAIL.to_owned()
                } else {
                    match self.accounts.first() {
                        Some(a) => a.id.clone(),
                        None => return,
                    }
                };
                let back = match self.local_results.take() {
                    Some(r) => r.back,
                    None => self.account.clone().map(|a| (a, self.mailbox())),
                };
                self.open_mailbox(Some(account), Folder::All.into(), w, cx);
                self.local_results = Some(LocalResults { back, saved: None });
                self.handle(Action::SearchFor(query), w, cx);
            }
            OrgAction::SearchInNamedFolder => {
                self.search_in_named_folder(w, cx);
            }
            OrgAction::CloseLocalResults => {
                let Some(r) = self.local_results.take() else {
                    return;
                };
                match r.back {
                    Some((account, mailbox)) if self.place_exists(&account, &mailbox) => {
                        self.open_mailbox(Some(account), mailbox, w, cx)
                    }
                    _ => {
                        let first = self.first_account();
                        self.open_mailbox(first, Folder::Inbox.into(), w, cx);
                    }
                }
            }
            OrgAction::OpenSavedSearch(i) => {
                let Some(saved) = self.org.saved_searches.get(i).cloned() else {
                    return;
                };
                self.open_saved_search(saved, w, cx);
            }
            OrgAction::RemoveSavedSearch(i) => {
                if i < self.org.saved_searches.len() {
                    self.org.saved_searches.remove(i);
                    // The editor no longer changes what it was opened for.
                    if let Some(draft) = &mut self.org_ui.vf {
                        match draft.editing {
                            Some(e) if e == i => draft.editing = None,
                            Some(e) if e > i => draft.editing = Some(e - 1),
                            _ => {}
                        }
                    }
                    self.save_org(cx);
                }
            }
            a @ (OrgAction::MoveSavedSearch(..)
            | OrgAction::NewVirtualFolder(_)
            | OrgAction::EditSavedSearch(_)
            | OrgAction::VirtualFolderToggle(_)
            | OrgAction::SaveVirtualFolder
            | OrgAction::CancelVirtualFolder
            | OrgAction::ToggleFavorite(..)
            | OrgAction::MoveFavorite(..)
            | OrgAction::RemoveFavorite(_)) => self.folders_action(a, w, cx),
            OrgAction::SetDensity(d) => {
                self.org.density = d;
                self.org.view = ListView::Cards;
                self.save_org(cx);
                self.list_revision += 1;
            }
            OrgAction::SetLayout(l) => {
                self.org.layout = l;
                self.save_org(cx);
            }
            a @ (OrgAction::SetView(_)
            | OrgAction::ToggleColumn(_)
            | OrgAction::MoveColumn(..)
            | OrgAction::ShiftColumn(..)
            | OrgAction::ResetColumns
            | OrgAction::SortByColumn(_)
            | OrgAction::ColumnsMenu) => self.table_action(a, w, cx),
            OrgAction::RuleField(f) => {
                self.org_ui.field = f;
                if !f.ops().contains(&self.org_ui.op) {
                    self.org_ui.op = f.ops().first().copied().unwrap_or_default();
                }
                cx.notify();
            }
            OrgAction::RuleOp(op) => {
                self.org_ui.op = op;
                cx.notify();
            }
            OrgAction::RuleNegate => {
                self.org_ui.negate = !self.org_ui.negate;
                cx.notify();
            }
            OrgAction::RuleCategory(c) => {
                self.org_ui.category = c;
                cx.notify();
            }
            OrgAction::RuleKind(k) => {
                self.org_ui.kind = k;
                // What's installed now.
                if k == RuleKind::RunExtension {
                    self.load_extensions(cx);
                }
                // The first plugin's first rule action, until another is
                // chosen.
                if k == RuleKind::RunPlugin && self.org_ui.plugin.is_none() {
                    self.org_ui.plugin = self.plugin_rule_choices().into_iter().next().map(|c| c.0);
                }
                // The first template, until another is chosen.
                if k == RuleKind::AutoReply
                    && !self
                        .compose_options
                        .templates
                        .iter()
                        .any(|t| t.name == self.org_ui.template)
                {
                    self.org_ui.template = self
                        .compose_options
                        .templates
                        .first()
                        .map(|t| t.name.clone())
                        .unwrap_or_default();
                }
                cx.notify();
            }
            OrgAction::RuleWhen(when) => {
                self.org_ui.draft.when = when;
                if !self.org_ui.kind.offered(when) {
                    self.org_ui.kind = RuleKind::default();
                }
                cx.notify();
            }
            OrgAction::RuleTemplate(name) => {
                self.org_ui.template = name;
                cx.notify();
            }
            OrgAction::RuleSound(sound) => {
                self.org_ui.sound = sound;
                crate::manage::sounds::play(&Sound::Builtin(sound), true);
                cx.notify();
            }
            OrgAction::RuleExtension(id) => {
                self.org_ui.extension = id;
                cx.notify();
            }
            OrgAction::RulePlugin(chosen) => {
                self.org_ui.plugin = Some(chosen);
                cx.notify();
            }
            OrgAction::AllowCommands(i) => {
                if let Some(r) = self.org.rules.get(i) {
                    commands::approve(&self.backend.store, r.commands());
                    extensions::approve(&self.backend.store, r.extensions());
                    self.load_extensions(cx);
                }
                cx.notify();
            }
            OrgAction::AddCondition => {
                if let Err(problem) = self.take_condition(w, cx) {
                    self.notice(problem, true, cx);
                }
            }
            OrgAction::RemoveCondition(i) => {
                if i < self.org_ui.draft.conditions.len() {
                    self.org_ui.draft.conditions.remove(i);
                }
            }
            OrgAction::AddAction => {
                if let Err(problem) = self.take_action(w, cx) {
                    self.notice(problem, true, cx);
                }
            }
            OrgAction::RemoveAction(i) => {
                if i < self.org_ui.draft.actions.len() {
                    self.org_ui.draft.actions.remove(i);
                }
            }
            OrgAction::RuleAny(any) => self.org_ui.draft.any = any,
            OrgAction::RuleStop => self.org_ui.draft.stop = !self.org_ui.draft.stop,
            OrgAction::SaveRule => {
                // What's typed and not yet added is taken as the last
                // condition and action.
                let typed = !Self::value(&self.org_ui.rule_text, cx).trim().is_empty()
                    || (self.org_ui.field == RuleField::Attachment
                        && self.org_ui.draft.conditions.is_empty());
                if typed && let Err(problem) = self.take_condition(w, cx) {
                    self.notice(problem, true, cx);
                    return;
                }
                let chosen = self.org_ui.draft.actions.is_empty() || !self.kind_text(cx).is_empty();
                if chosen && let Err(problem) = self.take_action(w, cx) {
                    self.notice(problem, true, cx);
                    return;
                }
                let rule = Rule {
                    enabled: true,
                    ..self.org_ui.draft.clone()
                };
                if let Some(problem) = rule.problem() {
                    self.notice(problem, true, cx);
                    return;
                }
                // Put together here: its commands are allowed here, and its
                // extensions as installed here.
                commands::approve(&self.backend.store, rule.commands());
                extensions::approve(&self.backend.store, rule.extensions());
                if rule.extensions().next().is_some() {
                    self.load_extensions(cx);
                }
                match self.org_ui.editing.take() {
                    Some(i) if i < self.org.rules.len() => {
                        self.org.rules[i] = Rule {
                            enabled: self.org.rules[i].enabled,
                            ..rule
                        }
                    }
                    _ => self.org.rules.push(rule),
                }
                commands::forget_unused(&self.backend.store, &self.org.rules);
                self.org_ui.draft = Rule {
                    enabled: true,
                    ..Rule::default()
                };
                self.save_org(cx);
            }
            OrgAction::EditRule(i) => {
                if let Some(r) = self.org.rules.get(i) {
                    self.org_ui.draft = r.clone();
                    self.org_ui.editing = Some(i);
                }
            }
            OrgAction::CancelRule => {
                self.org_ui.draft = Rule {
                    enabled: true,
                    ..Rule::default()
                };
                self.org_ui.editing = None;
                Self::set(&self.org_ui.rule_text, "", w, cx);
                Self::set(&self.org_ui.rule_name, "", w, cx);
                Self::set(&self.org_ui.rule_to, "", w, cx);
                Self::set(&self.org_ui.rule_command, "", w, cx);
            }
            OrgAction::RaiseRule(i) => {
                if i > 0 && i < self.org.rules.len() {
                    self.org.rules.swap(i - 1, i);
                    match self.org_ui.editing {
                        Some(e) if e == i => self.org_ui.editing = Some(i - 1),
                        Some(e) if e == i - 1 => self.org_ui.editing = Some(i),
                        _ => {}
                    }
                    self.save_org(cx);
                }
            }
            OrgAction::ToggleRule(i) => {
                if let Some(r) = self.org.rules.get_mut(i) {
                    r.enabled = !r.enabled;
                    self.save_org(cx);
                }
            }
            OrgAction::ApplyRulesNow => self.apply_rules_now(cx),
            OrgAction::RemoveRule(i) => {
                if i < self.org.rules.len() {
                    self.org.rules.remove(i);
                    match self.org_ui.editing {
                        Some(e) if e == i => self.org_ui.editing = None,
                        Some(e) if e > i => self.org_ui.editing = Some(e - 1),
                        _ => {}
                    }
                    commands::forget_unused(&self.backend.store, &self.org.rules);
                    self.save_org(cx);
                }
            }
        }
        cx.notify();
    }

    /// Adds the condition typed in Settings to the rule being put
    /// together, or says what's missing.
    fn take_condition(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), &'static str> {
        let ui = &self.org_ui;
        let value = match ui.field {
            RuleField::Category => ui.category.key().to_owned(),
            RuleField::Attachment => String::new(),
            _ => Self::value(&ui.rule_text, cx).trim().to_owned(),
        };
        let condition = Condition {
            field: ui.field,
            op: ui
                .field
                .ops()
                .contains(&ui.op)
                .then_some(ui.op)
                .or(ui.field.ops().first().copied())
                .unwrap_or_default(),
            value,
            header: if ui.field == RuleField::Header {
                Self::value(&ui.rule_header, cx).trim().to_owned()
            } else {
                String::new()
            },
            negate: ui.negate,
        };
        if let Some(problem) = condition.problem() {
            return Err(problem);
        }
        if !self.org_ui.draft.conditions.contains(&condition) {
            self.org_ui.draft.conditions.push(condition);
        }
        self.org_ui.negate = false;
        Self::set(&self.org_ui.rule_text, "", w, cx);
        cx.notify();
        Ok(())
    }

    /// The field the chosen kind of action is typed in, if any.
    fn kind_field(&self) -> Option<&Entity<InputState>> {
        Some(match self.org_ui.kind.input()? {
            KindInput::Name => &self.org_ui.rule_name,
            KindInput::Addresses => &self.org_ui.rule_to,
            KindInput::Command => &self.org_ui.rule_command,
        })
    }

    /// What is typed for the chosen kind of action, trimmed.
    fn kind_text(&self, cx: &Context<Self>) -> String {
        self.kind_field()
            .map(|f| Self::value(f, cx).trim().to_owned())
            .unwrap_or_default()
    }

    /// Adds the action chosen in Settings to the rule being put together,
    /// or says what's missing.
    fn take_action(&mut self, w: &mut Window, cx: &mut Context<Self>) -> Result<(), &'static str> {
        let text = self.kind_text(cx);
        let ui = &self.org_ui;
        if !ui.kind.offered(ui.draft.when) {
            return Err(t!("manage-organize-not-after-sending"));
        }
        let named = |make: fn(String) -> RuleAction| {
            if text.is_empty() {
                Err(t!("organize-type-the-folder-or-labels-name"))
            } else {
                Ok(make(text.clone()))
            }
        };
        let action = match ui.kind {
            RuleKind::MarkRead => RuleAction::MarkRead,
            RuleKind::Star => RuleAction::Star,
            RuleKind::Archive => RuleAction::Archive,
            RuleKind::Spam => RuleAction::Spam,
            RuleKind::Trash => RuleAction::Trash,
            RuleKind::Silence => RuleAction::Silence,
            RuleKind::DeleteForever => RuleAction::DeleteForever,
            RuleKind::MoveTo => named(RuleAction::MoveTo)?,
            RuleKind::CopyTo => named(RuleAction::CopyTo)?,
            RuleKind::Label => named(RuleAction::Label)?,
            // Kept as checked: plain addresses, comma-separated.
            RuleKind::Forward => {
                RuleAction::Forward(crate::manage::organize::rule_recipients(&text)?.join(", "))
            }
            RuleKind::Redirect => {
                RuleAction::Redirect(crate::manage::organize::rule_recipients(&text)?.join(", "))
            }
            RuleKind::AutoReply => RuleAction::AutoReply(ui.template.clone()),
            RuleKind::PlaySound => RuleAction::PlaySound(Sound::Builtin(ui.sound)),
            RuleKind::RunCommand => RuleAction::RunCommand(text.clone()),
            RuleKind::RunExtension if ui.extension.is_empty() => {
                return Err(t!("manage-organize-choose-an-extension"));
            }
            RuleKind::RunExtension => RuleAction::RunExtension(ui.extension.clone()),
            RuleKind::RunPlugin => match &ui.plugin {
                Some(p) => RuleAction::RunPlugin(p.clone()),
                None => return Err(t!("manage-organize-choose-a-plugin")),
            },
        };
        if let Some(problem) = action.problem() {
            return Err(problem);
        }
        let draft = &mut self.org_ui.draft;
        if action.moves() && draft.actions.iter().any(RuleAction::moves) {
            return Err(t!("manage-organize-a-rule-moves-mail-once"));
        }
        if !draft.actions.contains(&action) {
            draft.actions.push(action);
        }
        if let Some(field) = self.kind_field().cloned() {
            Self::set(&field, "", w, cx);
        }
        cx.notify();
        Ok(())
    }

    /// Applies the junk filter, blocked senders, muted conversations and
    /// rules to mail that just arrived in an account's inbox
    /// (`organize::apply_to_arrivals`). `held`: new mail to announce once
    /// the junk filter has judged it (`note_inbox`), but what it calls junk.
    pub(super) fn apply_arrival_rules(
        &mut self,
        account: &str,
        fresh: Vec<Mail>,
        held: Vec<Mail>,
        cx: &mut Context<Self>,
    ) {
        let filtering = self.junk.settings.applies(account);
        let rules = self.org.applies_to_arrivals();
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        if fresh.is_empty() || !(filtering || rules) {
            if !held.is_empty() {
                let held: Vec<&Mail> = held.iter().collect();
                self.announce_new_mail(&a, &held);
            }
            return;
        }
        if !filtering {
            self.apply_arrivals_judged(a, fresh, JunkSet::default(), cx);
            return;
        }
        let (judging, judged) = (a.clone(), fresh.clone());
        self.task(
            cx,
            move |b| Ok(crate::manage::junk::verdicts(&b, &judging, &judged)),
            move |this, result: anyhow::Result<JunkSet>, cx| {
                // Should judging fail, nothing is junk: everything is announced.
                let junk = result.unwrap_or_default();
                let left: Vec<&Mail> = held.iter().filter(|m| !junk.contains(&m.id)).collect();
                if !left.is_empty() {
                    this.announce_new_mail(&a, &left);
                }
                if rules || !junk.is_empty() {
                    this.apply_arrivals_judged(a, fresh, junk, cx);
                }
            },
        );
    }

    /// Makes the junk filter's verdicts and the rules' changes to new mail
    /// on the server.
    fn apply_arrivals_judged(
        &mut self,
        a: Account,
        fresh: Vec<Mail>,
        junk: JunkSet,
        cx: &mut Context<Self>,
    ) {
        self.task(
            cx,
            move |b| crate::manage::organize::apply_to_arrivals(&b, &a, &fresh, &junk),
            move |this, result: anyhow::Result<()>, cx| {
                if let Err(e) = result {
                    this.notice(
                        t!("organize-a-rule-couldnt-be-applied", e = format!("{:#}", e)),
                        true,
                        cx,
                    );
                }
                this.reload_cached(cx);
                this.refresh_counts(cx);
            },
        );
    }

    /// Applies blocked senders and rules to the mail in every inbox now.
    fn apply_rules_now(&mut self, cx: &mut Context<Self>) {
        if self.applying_rules {
            return;
        }
        if self.org.blocked.is_empty() && !self.org.rules.iter().any(|r| r.enabled) {
            self.notice(t!("organize-add-a-rule-or-block-a"), true, cx);
            return;
        }
        self.applying_rules = true;
        let accounts = self.accounts.clone();
        // Read by the task as saved: saving queues the preference, which
        // reads give back at once.
        self.task(
            cx,
            move |b| crate::manage::organize::apply_to_inboxes(&b, &accounts),
            |this, result: anyhow::Result<usize>, cx| {
                this.applying_rules = false;
                match result {
                    Ok(0) => this.notice(t!("organize-no-mail-in-your-inboxes-matches"), false, cx),
                    Ok(1) => this.notice(t!("organize-rules-applied-to-1-message"), false, cx),
                    Ok(n) => this.notice(
                        t!(
                            "organize-rules-applied-to-messages",
                            shown = fmt_count(n),
                            count = n
                        ),
                        false,
                        cx,
                    ),
                    Err(e) => this.notice(
                        t!(
                            "organize-rules-couldnt-be-applied-everywhere",
                            e = format!("{:#}", e)
                        ),
                        true,
                        cx,
                    ),
                }
                this.reload_cached(cx);
                this.refresh_counts(cx);
            },
        );
        cx.notify();
    }

    /// Links under the search field: keep the search, or search every
    /// account's mail on this computer (subjects, people, text and
    /// attachments, from the local index); and what is still being looked
    /// up.
    pub(super) fn search_extras(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let query = Self::value(&self.search, cx).trim().to_owned();
        if query.is_empty() {
            return None;
        }
        let c = self.colors();
        let saved = self.org.saved_searches.iter().any(|s| s.query == query);
        let everywhere = self.local_results.is_some();
        let searching_text = matches!(&self.body_matches, Some((q, None)) if *q == query);
        // Mail found by meaning (Local AI's search model) besides the words.
        let by_meaning = matches!(
            &self.body_matches,
            Some((q, Some(hits))) if *q == query && hits.similar_only() > 0
        );
        let asking_servers = matches!(&self.undownloaded_search, Some((q, true)) if *q == query);
        Some(
            div()
                .id("search-extras")
                .pt_2()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x_3()
                .gap_y_1()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .when(!saved, |d| {
                    d.child(self.link(
                        "save-search",
                        t!("organize-save-search"),
                        Action::Organize(OrgAction::SaveSearch),
                        cx,
                    ))
                })
                // `in:sent` typed in the Inbox: Sent holds what it finds.
                .when_some(self.searched_mailbox(&query), |d, target| {
                    let folder = match &target {
                        Mailbox::Remote(name) => {
                            self.folder_label(self.account.as_deref().unwrap_or_default(), name)
                        }
                        other => other.folder().label().to_owned(),
                    };
                    d.child(self.link(
                        "search-named-folder",
                        &t!("organize-search-in-folder", folder = folder),
                        Action::Organize(OrgAction::SearchInNamedFolder),
                        cx,
                    ))
                })
                .when(!everywhere, |d| {
                    d.child(self.link(
                        "search-everywhere",
                        t!("organize-search-all-mail-on-this-computer"),
                        Action::Organize(OrgAction::SearchEverywhere),
                        cx,
                    ))
                })
                .when(by_meaning && !searching_text, |d| {
                    d.child(
                        div()
                            .id("search-by-meaning")
                            .debug_selector(|| "search-by-meaning".into())
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(icon_el("sparkles", 11., c.muted))
                            .child(t!("organize-includes-mail-similar-in-meaning")),
                    )
                })
                // What is still being looked up goes after the links, in
                // whatever room is left (basis 0, so it never wraps the row
                // or moves the links while typing), cut short if need be.
                .when(searching_text || asking_servers, |d| {
                    d.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .child(div().flex_none().child(spinner(11., c.muted)))
                            .child(div().min_w_0().truncate().child(if searching_text {
                                t!("organize-searching-message-text")
                            } else {
                                t!("organize-asking-the-server-about-mail-not")
                            })),
                    )
                })
                .into_any_element(),
        )
    }

    /// The list's title while Search All Mail on This Computer's results
    /// show: what they are, how many, and Done to go back.
    pub(super) fn local_results_title(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let results = self.local_results.as_ref()?;
        let c = self.colors();
        let count = self.visible.len();
        // A saved search's: its name, and how much it found.
        let (title, caption) = match &results.saved {
            Some(saved) => (
                saved.name.clone(),
                match count {
                    0 => t!("organize-saved-search-found-nothing").to_owned(),
                    n => t!(
                        "organize-saved-search-found",
                        shown = fmt_count(n),
                        count = n
                    ),
                },
            ),
            None => (
                t!("organize-results-on-this-computer").to_owned(),
                match count {
                    0 => t!("organize-no-messages-found-in-every-accounts").to_owned(),
                    1 => t!("organize-1-message-from-every-accounts-mail").to_owned(),
                    n => t!(
                        "organize-messages-from-every-accounts-mail",
                        shown = fmt_count(n),
                        count = n
                    ),
                },
            ),
        };
        Some(
            div()
                .flex()
                .items_center()
                .gap_2()
                .min_w_0()
                .child(
                    self.button(
                        "local-results-done",
                        t!("organize-back-to-where-you-were"),
                        "chevron-left",
                        Action::Organize(OrgAction::CloseLocalResults),
                        false,
                        cx,
                    )
                    .h(px(28.))
                    .w(px(28.))
                    .rounded(px(radius_sm())),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .child(
                            div()
                                .truncate()
                                .text_size(c.ts(15.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(c.ts(11.))
                                .text_color(rgb(c.muted))
                                .child(caption),
                        ),
                )
                .into_any_element(),
        )
    }

    /// Looks up the words typed in the search (beside any `from:`-style
    /// operators, which the list itself matches) in the local full-text
    /// index of subjects, people, text and attachments, for the list to
    /// show those too. Then asks the servers about mail whose text isn't
    /// here yet (`search_undownloaded_soon`).
    pub(super) fn search_texts_soon(&mut self, cx: &mut Context<Self>) {
        self.look_up_texts(true, cx);
    }

    /// `search_texts_soon`; without `ask_servers`, the index is looked in
    /// again (more of it was filled in) and what servers found stays.
    pub(super) fn look_up_texts(&mut self, ask_servers: bool, cx: &mut Context<Self>) {
        let typed = Self::value(&self.search, cx).trim().to_owned();
        // Not lowercased first: `OR` is an operator, `or` a word.
        let search = crate::manage::search::Search::parse(&typed);
        if !search.wants_text_lookup() {
            self.body_matches = None;
            self.undownloaded_search = None;
            return;
        }
        let earlier = match &self.body_matches {
            Some((q, ids)) if *q == typed => {
                if ask_servers {
                    return;
                }
                ids.clone()
            }
            _ => None,
        };
        if ask_servers {
            self.body_matches = Some((typed.clone(), None));
            self.undownloaded_search = None;
        }
        let asked = search.clone();
        self.task(
            cx,
            // Words in an `OR` or a group are looked up one at a time, with
            // those all of the search needs; `body:` terms in the text alone.
            move |b| {
                asked.look_up_text(
                    &mut |with, without| b.store.search_texts(with, without, 20_000),
                    &mut |phrase| {
                        b.store
                            .body_text_matches(std::slice::from_ref(&phrase.to_owned()), 20_000)
                    },
                )
            },
            move |this, result: anyhow::Result<crate::manage::search::TextHits>, cx| {
                let current = this.body_matches.as_ref().is_some_and(|(q, _)| *q == typed);
                if !current {
                    return;
                }
                let mut hits = result.unwrap_or_default();
                if let Some(earlier) = earlier {
                    hits.merge(&earlier);
                }
                this.body_matches = Some((typed.clone(), Some(Arc::new(hits))));
                this.filter(cx);
                // Then mail close in meaning, where searching by meaning
                // is on (Local AI's search model), once typing pauses.
                this.search_by_meaning_soon(typed.clone(), cx);
                if ask_servers {
                    this.search_undownloaded_soon(typed, search.text_query(), cx);
                }
                cx.notify();
            },
        );
    }

    /// Mail downloaded only in part (its headers and preview) has no text
    /// in the local index: once typing pauses, the servers of the listed
    /// accounts that have such mail in this mailbox are asked for the
    /// search's words, and what they find is listed with the rest.
    fn search_undownloaded_soon(&mut self, typed: String, words: String, cx: &mut Context<Self>) {
        if words.is_empty() || self.subs_open || self.summary_open || self.folder == Folder::Drafts
        {
            return;
        }
        // `account:` leaves out the servers of the accounts it rules out.
        let search = crate::manage::search::Search::parse(&typed).with_accounts(&self.accounts);
        // A virtual folder leaves out the servers of accounts it doesn't look in.
        let within = self.open_saved_folders();
        let accounts: Vec<Account> = self
            .accounts
            .iter()
            .filter(|a| {
                self.shows(&a.id)
                    && (within.is_empty() || within.iter().any(|f| f.account == a.id))
                    && a.provider != Provider::Pop3
                    && !self.account_blocked(&a.id)
                    && search.may_match_account(a)
            })
            .cloned()
            .collect();
        if accounts.is_empty() {
            return;
        }
        let mailbox = self.mailbox();
        let generation = self.load_generation;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(UNDOWNLOADED_PAUSE).await;
            let _ = this.update(cx, |this, cx| {
                let current = generation == this.load_generation
                    && this.body_matches.as_ref().is_some_and(|(q, _)| *q == typed)
                    && Self::value(&this.search, cx).trim() == typed;
                if !current {
                    return;
                }
                this.undownloaded_search = Some((typed.clone(), true));
                cx.notify();
                let asked = mailbox.clone();
                this.task(
                    cx,
                    move |b| {
                        let mut found = Vec::new();
                        for a in &accounts {
                            if !b.store.has_undownloaded(&a.id, &asked)? {
                                continue;
                            }
                            // One server that can't be reached leaves the
                            // others' matches.
                            if let Ok(r) = b.search_server(a, &asked, &words, UNDOWNLOADED_RESULTS)
                            {
                                found.extend(r.mails);
                            }
                        }
                        Ok(found)
                    },
                    move |this, result: anyhow::Result<Vec<Mail>>, cx| {
                        let current = generation == this.load_generation
                            && this.body_matches.as_ref().is_some_and(|(q, _)| *q == typed);
                        if !current {
                            return;
                        }
                        this.undownloaded_search = Some((typed.clone(), false));
                        let Ok(found) = result else {
                            return;
                        };
                        if found.is_empty() {
                            return;
                        }
                        let mut hits = this
                            .body_matches
                            .as_ref()
                            .and_then(|(_, hits)| hits.as_deref().cloned())
                            .unwrap_or_default();
                        hits.add_found(found.iter().map(|m| m.id.clone()));
                        let new: Vec<Mail> = found
                            .into_iter()
                            .filter(|m| !this.messages.contains(&m.id))
                            .collect();
                        if !new.is_empty() {
                            let new = this.backend.with_readable_previews(new);
                            this.messages.extend(new.into_iter().map(MailRow::new));
                            this.messages.sort_newest();
                        }
                        this.body_matches = Some((typed, Some(Arc::new(hits))));
                        this.filter(cx);
                    },
                );
            });
        })
        .detach();
    }

    /// Adds mail cached before the full-text index to it, then reads the
    /// text of downloaded attachments into it, a batch at a time, off the
    /// interface's thread. Called again as mail downloads; one pass runs
    /// at a time.
    pub(super) fn index_texts(&mut self, cx: &mut Context<Self>) {
        // The vectors searching by meaning reads follow the same mail.
        self.index_vectors(cx);
        if self.indexing {
            self.index_again = true;
            return;
        }
        self.indexing = true;
        let store = self.backend.store.clone();
        cx.spawn(async move |this, cx| {
            loop {
                let mut attachments = false;
                // Each phase goes through the messages once a pass, from
                // where its last batch ended; the text phase is done once
                // before the attachments', not again before each of their
                // batches.
                let mut texts_at = Some(String::new());
                let mut attachments_at = String::new();
                loop {
                    let store = store.clone();
                    let at = (texts_at.take(), std::mem::take(&mut attachments_at));
                    let added = cx
                        .background_executor()
                        .spawn(async move {
                            let (texts, mut attachments) = at;
                            if let Some(mut texts) = texts {
                                let n = store.index_texts(&mut texts, 500)?;
                                if n > 0 {
                                    return Ok((n, Some(texts), attachments, false));
                                }
                            }
                            let n = store.index_attachments(&mut attachments, 20)?;
                            anyhow::Ok((n, None, attachments, true))
                        })
                        .await;
                    let gone = this.update(cx, |this, _| this.retired).unwrap_or(true);
                    if gone {
                        return;
                    }
                    match added {
                        Ok((0, ..)) => break,
                        Ok((_, texts, at, a)) => {
                            texts_at = texts;
                            attachments_at = at;
                            attachments |= a;
                        }
                        Err(e) => {
                            eprintln!("Picacho: the search index couldn't be completed: {e:#}");
                            break;
                        }
                    }
                    // Other work gets the cache in between.
                    cx.background_executor()
                        .timer(Duration::from_millis(150))
                        .await;
                }
                let again = this
                    .update(cx, |this, cx| {
                        // A search typed meanwhile finds what was added.
                        if attachments && this.body_matches.is_some() {
                            this.look_up_texts(false, cx);
                        }
                        let again = std::mem::take(&mut this.index_again);
                        if !again {
                            this.indexing = false;
                        }
                        again
                    })
                    .unwrap_or(false);
                if !again {
                    break;
                }
            }
        })
        .detach();
    }

    /// Settings → Rules & Layout.
    pub(super) fn organizing_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let org = &self.org;
        let act = |a: OrgAction| Action::Organize(a);
        let table = self.shows_table();
        let mut views = vec![
            (
                t!("organize-comfortable").into(),
                act(OrgAction::SetDensity(Density::Comfortable)),
                !table && org.density == Density::Comfortable,
            ),
            (
                t!("organize-compact").into(),
                act(OrgAction::SetDensity(Density::Compact)),
                !table && org.density == Density::Compact,
            ),
        ];
        // A phone keeps the cards.
        if !self.mobile.on {
            views.push((
                t!("list-table-table").into(),
                act(OrgAction::SetView(ListView::Table)),
                table,
            ));
        }
        let density = self
            .segmented("density", views, cx)
            .max_w(px(if self.mobile.on { 300. } else { 420. }));
        let layout = self
            .segmented(
                "reader-layout",
                vec![
                    (
                        t!("organize-beside-the-list").into(),
                        act(OrgAction::SetLayout(ReaderLayout::Beside)),
                        org.layout == ReaderLayout::Beside,
                    ),
                    (
                        t!("organize-below-the-list").into(),
                        act(OrgAction::SetLayout(ReaderLayout::Below)),
                        org.layout == ReaderLayout::Below,
                    ),
                ],
                cx,
            )
            .max_w(px(300.));
        // How many messages a folder keeps pinned on top.
        let pin_limit = self
            .segmented(
                "pin-limit",
                (LEAST_PER_FOLDER..=MOST_PER_FOLDER)
                    .map(|n| {
                        (
                            n.to_string(),
                            act(OrgAction::SetPinLimit(n)),
                            org.pin_limit() == n,
                        )
                    })
                    .collect(),
                cx,
            )
            .max_w(px(240.));
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let row = |id: String, text: String, trailing: AnyElement| {
            div()
                .id(SharedString::from(id))
                .flex()
                .items_center()
                .gap_3()
                .child(div().flex_1().min_w_0().text_size(c.ts(13.)).child(text))
                .child(trailing)
        };
        let layout_rows = Rows::new()
            .row(self.setting_row(t!("organize-rows"), "", density))
            .map(|rows| {
                self.shown_with(rows, table, t!("organize-rows"), |rows| {
                    rows.row(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(self.setting_label(
                                t!("list-table-columns"),
                                t!("list-table-columns-detail"),
                            ))
                            .child(self.column_chips(cx)),
                    )
                })
            })
            // A phone shows the message over the list, or beside it on a
            // wide screen, wherever this says.
            .when(!self.mobile.on, |rows| {
                rows.row(self.setting_row(t!("organize-reader"), "", layout))
            })
            .row(self.switch_setting(
                t!("organize-group-by-conversation-2"),
                "",
                "threaded".into(),
                org.threaded,
                act(OrgAction::ToggleThreaded),
                cx,
            ))
            .row(self.setting_row(
                t!("pins-per-folder"),
                t!("pins-per-folder-detail"),
                pin_limit,
            ));
        let saved = self.saved_search_rows(cx);
        let mut blocked = Rows::new();
        for (i, b) in org.blocked.iter().enumerate() {
            blocked = blocked.row(row(
                format!("blocked-row-{i}"),
                b.clone(),
                self.button(
                    format!("unblock-{i}"),
                    t!("organize-unblock-2"),
                    "",
                    act(OrgAction::Unblock(b.clone())),
                    false,
                    cx,
                )
                .into_any_element(),
            ));
        }
        blocked = blocked.row(
            div()
                .flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .child(field(Input::new(&self.org_ui.block), c, false)),
                )
                .child(self.button(
                    "add-blocked",
                    t!("organize-block-2"),
                    "",
                    act(OrgAction::AddBlocked),
                    true,
                    cx,
                )),
        );
        let mut rules = Rows::new();
        for (i, r) in org.rules.iter().enumerate() {
            let editing = self.org_ui.editing == Some(i);
            rules = rules.row(
                div()
                    .id(SharedString::from(format!("rule-row-{i}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(220.))
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .text_size(c.ts(13.))
                            .when(!r.name.is_empty(), |d| {
                                d.child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(r.name.clone()),
                                )
                            })
                            .child(r.describe())
                            .when(r.stop, |d| d.child(small(t!("organize-then-stop").into())))
                            .when_some(self.rule_not_allowed(r), |d, (why, allow)| {
                                d.child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_size(c.ts(12.))
                                                .text_color(rgb(c.danger))
                                                .child(why),
                                        )
                                        .when(allow, |d| {
                                            d.child(self.button(
                                                format!("allow-commands-{i}"),
                                                t!("organize-allow-command"),
                                                "",
                                                act(OrgAction::AllowCommands(i)),
                                                false,
                                                cx,
                                            ))
                                        }),
                                )
                            })
                            .when(editing, |d| {
                                d.child(small(t!("organize-being-changed-below").into()))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(self.switch(
                                format!("rule-on-{i}"),
                                r.enabled,
                                act(OrgAction::ToggleRule(i)),
                                cx,
                            ))
                            .when(i > 0, |d| {
                                d.child(self.button(
                                    format!("raise-rule-{i}"),
                                    t!("organize-move-up"),
                                    "chevron-up",
                                    act(OrgAction::RaiseRule(i)),
                                    false,
                                    cx,
                                ))
                            })
                            .child(self.button(
                                format!("edit-rule-{i}"),
                                t!("organize-edit-rule"),
                                "",
                                act(OrgAction::EditRule(i)),
                                false,
                                cx,
                            ))
                            .child(self.button(
                                format!("remove-rule-{i}"),
                                t!("organize-remove-rule"),
                                "trash",
                                act(OrgAction::RemoveRule(i)),
                                false,
                                cx,
                            )),
                    ),
            );
        }
        rules = rules.row(self.rule_form(cx));
        self.settings_column()
            // A virtual folder being put together comes first, where
            // opening it from the sidebar shows it.
            .children(self.virtual_folder_editor(cx))
            .child(self.settings_group(t!("organize-layout"), layout_rows))
            .child(self.categories_settings(cx))
            .child(self.label_settings(cx))
            .child(self.settings_group(t!("organize-saved-searches-2"), saved))
            .child(self.settings_group(t!("organize-favorites-2"), self.favorite_rows(cx)))
            .child(self.settings_group(t!("organize-blocked-senders"), blocked))
            .child(self.junk_settings(cx))
            .child(self.settings_group(t!("organize-rules"), rules))
            .child(self.extension_settings(cx))
            // Last: a folder's Cleanup Rule… opens its editor at the bottom.
            .child(self.retention_settings(cx))
            .into_any_element()
    }
}

impl MailApp {
    /// Why rule `r` won't do all it says on this computer (a command not
    /// allowed, an extension not installed or not allowed, as last read),
    /// with whether allowing them here would do; `None` when it will.
    fn rule_not_allowed(&self, r: &Rule) -> Option<(&'static str, bool)> {
        let store = &self.backend.store;
        let commands_blocked = !r.commands().all(|c| commands::approved(store, c));
        let view = &self.ext_view;
        let missing = view.loaded
            && r.extensions()
                .any(|id| !view.installed.iter().any(|e| e.id == id));
        let blocked = view.loaded && !r.extensions().all(|id| view.allowed(id));
        // Plugins are allowed in Settings → Plugins, after their
        // permissions are seen: never from a rule.
        if let Some(why) = self.rule_plugin_problem(r) {
            return Some((why, false));
        }
        if !(commands_blocked || blocked) {
            return None;
        }
        if !commands::AVAILABLE {
            return Some((t!("manage-organize-commands-arent-run-here"), false));
        }
        Some(if commands_blocked {
            (t!("organize-command-not-allowed-here"), true)
        } else if missing {
            (t!("organize-extension-not-installed-here"), false)
        } else {
            (t!("organize-extension-not-allowed-here"), true)
        })
    }

    /// Putting a rule together: its conditions (each added in turn), all
    /// or any of them, its actions in order, and whether later rules still
    /// apply.
    fn rule_form(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let ui = &self.org_ui;
        let draft = &ui.draft;
        let act = |a: OrgAction| Action::Organize(a);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let chip = |id: String, text: String, remove: OrgAction| {
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id.clone())
                .max_w_full()
                .h(px(26.))
                .pl_2()
                .pr_1()
                .flex()
                .items_center()
                .gap_1()
                .rounded(px(radius_lg()))
                .bg(rgb(c.soft))
                .text_size(c.ts(12.))
                .text_color(rgb(c.text))
                .child(div().min_w_0().truncate().child(text.clone()))
                .child(
                    div()
                        .id("remove")
                        .role(Role::Button)
                        .aria_label(t!("organize-remove-part", part = text))
                        .size(px(18.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.border)))
                        .child(icon_el("close", 10., c.muted))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.handle(Action::Organize(remove.clone()), w, cx)
                        })),
                )
        };
        let conditions =
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .children(draft.conditions.iter().enumerate().map(|(i, cond)| {
                    chip(
                        format!("rule-condition-{i}"),
                        cond.describe(),
                        OrgAction::RemoveCondition(i),
                    )
                }));
        let actions =
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .children(draft.actions.iter().enumerate().map(|(i, a)| {
                    chip(
                        format!("rule-action-{i}"),
                        a.label(),
                        OrgAction::RemoveAction(i),
                    )
                }));
        let fields = self.segmented(
            "rule-field",
            RuleField::ALL
                .iter()
                .map(|f| {
                    (
                        f.label().to_owned(),
                        act(OrgAction::RuleField(*f)),
                        ui.field == *f,
                    )
                })
                .collect(),
            cx,
        );
        let ops = ui.field.ops();
        let op = if ops.contains(&ui.op) {
            ui.op
        } else {
            ops.first().copied().unwrap_or_default()
        };
        let comparisons = (ops.len() > 1).then(|| {
            self.segmented(
                "rule-op",
                ops.iter()
                    .map(|o| (o.label().to_owned(), act(OrgAction::RuleOp(*o)), op == *o))
                    .collect(),
                cx,
            )
        });
        let value: AnyElement = match ui.field {
            RuleField::Attachment => {
                small(t!("organize-attachment-condition").into()).into_any_element()
            }
            RuleField::Category => self
                .segmented(
                    "rule-category",
                    Category::ALL
                        .iter()
                        .map(|cat| {
                            (
                                cat.label().to_owned(),
                                act(OrgAction::RuleCategory(*cat)),
                                ui.category == *cat,
                            )
                        })
                        .collect(),
                    cx,
                )
                .into_any_element(),
            RuleField::Header => div()
                .flex()
                .gap_2()
                .child(
                    div()
                        .w(px(160.))
                        .child(field(Input::new(&ui.rule_header), c, false)),
                )
                .child(
                    div()
                        .flex_1()
                        .child(field(Input::new(&ui.rule_text), c, false)),
                )
                .into_any_element(),
            _ => field(Input::new(&ui.rule_text), c, false).into_any_element(),
        };
        let kinds = self.segmented(
            "rule-kind",
            RuleKind::ALL
                .iter()
                .filter(|k| k.offered(draft.when))
                .map(|k| {
                    (
                        k.label().to_owned(),
                        act(OrgAction::RuleKind(*k)),
                        ui.kind == *k,
                    )
                })
                .collect(),
            cx,
        );
        let when = self
            .segmented(
                "rule-when",
                vec![
                    (
                        t!("organize-when-mail-arrives").into(),
                        act(OrgAction::RuleWhen(RuleWhen::Arriving)),
                        draft.when == RuleWhen::Arriving,
                    ),
                    (
                        t!("organize-after-sending").into(),
                        act(OrgAction::RuleWhen(RuleWhen::Sent)),
                        draft.when == RuleWhen::Sent,
                    ),
                ],
                cx,
            )
            .max_w(px(360.));
        // What the chosen kind of action needs: a name, addresses or a
        // command typed, or a template or sound chosen.
        let templates = &self.compose_options.templates;
        let action_value: Option<AnyElement> = match ui.kind {
            RuleKind::AutoReply if templates.is_empty() => {
                Some(small(t!("organize-no-templates-yet").into()).into_any_element())
            }
            RuleKind::AutoReply => Some(
                self.dropdown(
                    "rule-template",
                    templates
                        .iter()
                        .map(|t| {
                            (
                                t.name.clone(),
                                act(OrgAction::RuleTemplate(t.name.clone())),
                                ui.template == t.name,
                            )
                        })
                        .collect(),
                    cx,
                )
                .into_any_element(),
            ),
            RuleKind::RunExtension if self.ext_view.installed.is_empty() => {
                Some(small(t!("organize-no-extensions-yet").into()).into_any_element())
            }
            RuleKind::RunPlugin => {
                let choices = self.plugin_rule_choices();
                if choices.is_empty() {
                    Some(small(t!("organize-no-plugin-rules").into()).into_any_element())
                } else {
                    Some(
                        self.dropdown(
                            "rule-plugin",
                            choices
                                .into_iter()
                                .map(|(rule, label)| {
                                    let on = ui.plugin.as_ref() == Some(&rule);
                                    (label, act(OrgAction::RulePlugin(rule)), on)
                                })
                                .collect(),
                            cx,
                        )
                        .into_any_element(),
                    )
                }
            }
            RuleKind::RunExtension => Some(
                self.dropdown(
                    "rule-extension",
                    self.ext_view
                        .installed
                        .iter()
                        .map(|e| {
                            (
                                e.name.clone(),
                                act(OrgAction::RuleExtension(e.id.clone())),
                                ui.extension == e.id,
                            )
                        })
                        .collect(),
                    cx,
                )
                .into_any_element(),
            ),
            RuleKind::PlaySound => Some(
                self.segmented(
                    "rule-sound",
                    Builtin::ALL
                        .iter()
                        .map(|b| {
                            (
                                b.label().to_owned(),
                                act(OrgAction::RuleSound(*b)),
                                ui.sound == *b,
                            )
                        })
                        .collect(),
                    cx,
                )
                .into_any_element(),
            ),
            _ => None,
        };
        let caption: Option<&'static str> = match ui.kind {
            RuleKind::Forward => Some(t!("organize-forward-caption")),
            RuleKind::Redirect => Some(t!("organize-redirect-caption")),
            RuleKind::AutoReply if !templates.is_empty() => Some(t!("organize-reply-caption")),
            RuleKind::DeleteForever => Some(t!("organize-delete-caption")),
            RuleKind::RunCommand => Some(t!("organize-command-caption")),
            RuleKind::RunExtension if !self.ext_view.installed.is_empty() => {
                Some(t!("organize-extension-caption"))
            }
            RuleKind::RunPlugin if !self.plugin_rule_choices().is_empty() => {
                Some(t!("organize-plugin-caption"))
            }
            RuleKind::CopyTo => Some(t!("organize-copy-caption")),
            _ => None,
        };
        let typed = self.kind_field().cloned();
        let several = draft.conditions.len() > 1;
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(if ui.editing.is_some() {
                        t!("organize-change-rule")
                    } else {
                        t!("organize-new-rule")
                    }),
            )
            .child(when)
            .child(small(t!("organize-when").into()))
            .when(!draft.conditions.is_empty(), |d| d.child(conditions))
            .when(several, |d| {
                d.child(
                    self.segmented(
                        "rule-any",
                        vec![
                            (
                                t!("organize-all-conditions").into(),
                                act(OrgAction::RuleAny(false)),
                                !draft.any,
                            ),
                            (
                                t!("organize-any-condition").into(),
                                act(OrgAction::RuleAny(true)),
                                draft.any,
                            ),
                        ],
                        cx,
                    )
                    .max_w(px(360.)),
                )
            })
            .child(fields)
            .children(comparisons)
            .child(value)
            .child(
                div()
                    .flex()
                    // Add Condition goes under the switch where both don't fit.
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        self.switch_setting(
                            t!("organize-doesnt-match"),
                            "",
                            "rule-negate".into(),
                            ui.negate,
                            act(OrgAction::RuleNegate),
                            cx,
                        )
                        .flex_1(),
                    )
                    .child(self.button(
                        "add-condition",
                        t!("organize-add-condition"),
                        "plus",
                        act(OrgAction::AddCondition),
                        false,
                        cx,
                    )),
            )
            .child(small(t!("organize-then").into()))
            .when(!draft.actions.is_empty(), |d| d.child(actions))
            .child(kinds)
            .children(action_value)
            .children(caption.map(|t| small(t.into())))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(160.))
                            .when_some(typed, |d, f| d.child(field(Input::new(&f), c, false))),
                    )
                    .child(self.button(
                        "add-action",
                        t!("organize-add-action"),
                        "plus",
                        act(OrgAction::AddAction),
                        false,
                        cx,
                    )),
            )
            .child(self.switch_setting(
                t!("organize-stop-other-rules"),
                t!("organize-stop-other-rules-caption"),
                "rule-stop".into(),
                draft.stop,
                act(OrgAction::RuleStop),
                cx,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(if self.applying_rules {
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(spinner(12., c.muted))
                            .child(t!("organize-applying"))
                            .into_any_element()
                    } else {
                        self.button(
                            "apply-rules",
                            t!("organize-apply-rules-now"),
                            "",
                            act(OrgAction::ApplyRulesNow),
                            false,
                            cx,
                        )
                        .into_any_element()
                    })
                    .when(
                        ui.editing.is_some()
                            || !draft.conditions.is_empty()
                            || !draft.actions.is_empty(),
                        |d| {
                            d.child(self.button(
                                "cancel-rule",
                                t!("organize-cancel"),
                                "",
                                act(OrgAction::CancelRule),
                                false,
                                cx,
                            ))
                        },
                    )
                    .child(self.button(
                        "add-rule",
                        if ui.editing.is_some() {
                            t!("organize-save-rule")
                        } else {
                            t!("organize-add-rule")
                        },
                        "plus",
                        act(OrgAction::SaveRule),
                        true,
                        cx,
                    )),
            )
    }
}

/// A compact row: sender and subject, no preview.
pub(super) const COMPACT_ROW_HEIGHT: f32 = 58.;
/// How long typing pauses before servers are asked about mail whose text
/// isn't here (`search_undownloaded_soon`).
const UNDOWNLOADED_PAUSE: Duration = Duration::from_millis(800);
/// The most matches each server lists for it.
const UNDOWNLOADED_RESULTS: usize = 200;

/// Whether a listed message is pinned (`Organizing::is_pinned`), by its
/// entry.
pub(super) fn entry_pinned(org: &crate::manage::organize::Organizing, e: &ListEntry) -> bool {
    org.is_pinned_parts(e.pinned_at_server(), &e.id, || e.mailbox().key())
}
