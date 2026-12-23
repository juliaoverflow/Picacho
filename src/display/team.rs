//! Team inboxes in the window (`manage::backend::team`): the folder's menu
//! turns one on, rows in it show where each conversation stands, the reader
//! shows the conversation's status, assignee, who else is replying and the
//! team's internal notes, and an open reply to one tells the team (and
//! warns when someone else is replying already).
use super::*;
use crate::manage::backend::team::{self, Replying, Status, TeamNote, ThreadState};
use gpui::EntityId;
use std::time::Duration;
use web_time::Instant;

/// How often the open conversation's notes and who is replying are read
/// again while it stays open.
const RECHECK: Duration = Duration::from_secs(30);
/// How often an open reply says again that the person is replying.
const RENEW: Duration = Duration::from_millis(team::REPLYING_REFRESH_MS as u64);
/// The most conversations whose notes are kept in memory.
const KEPT: usize = 200;
/// How often team folders' newest mail is looked at for conversations a
/// new message reopened.
const CARRY_EVERY: Duration = Duration::from_secs(120);

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum TeamAction {
    /// Uses a folder as a team inbox, or stops: (account, mailbox, on).
    SetFolder(String, Mailbox, bool),
    /// The open conversation's status.
    SetStatus(Status),
    AssignMe,
    /// Assigns the open conversation to a teammate, by address.
    AssignTo(String),
    Unassign,
    /// Shows (or hides) the field for assigning by address.
    ToggleAssign,
    /// Assigns to the address typed.
    AssignTyped,
    AddNote,
    /// Removes one of the open conversation's notes, by id.
    RemoveNote(String),
    /// Takes off the open conversation's replying labels, left behind.
    ClearReplying,
}

/// The open conversation: its account, thread key, and messages in the
/// team folder (ids).
type Key = (String, String);

/// A reply open in a composer, said to the team.
struct Mine {
    account: Account,
    mail: Mail,
    thread: String,
    said: Option<Instant>,
}

pub(super) struct Team {
    /// Team folders, as (account, `Mailbox::key`).
    pub(super) folders: HashSet<(String, String)>,
    notes: HashMap<Key, Vec<TeamNote>>,
    replying: HashMap<Key, Vec<Replying>>,
    asked: HashMap<Key, Instant>,
    /// A state just set, shown until the list has it.
    pending: HashMap<Key, ThreadState>,
    pub(super) note_input: Entity<TextareaState>,
    pub(super) assign_input: Entity<InputState>,
    pub(super) member_input: Entity<InputState>,
    /// Who the person set themselves as (`team::parse_member`).
    member: Option<team::Member>,
    assigning: bool,
    busy: bool,
    mine: HashMap<EntityId, Mine>,
    /// Composers looked at that answer nothing in a team inbox.
    not_team: HashSet<EntityId>,
    resolving: HashSet<EntityId>,
    /// When team folders were last looked at for reopened conversations.
    carried: Option<Instant>,
}

impl Team {
    pub(super) fn new(backend: &Backend, window: &mut Window, cx: &mut App) -> Self {
        let member_input = input(t!("team-settings-member-placeholder"), false, window, cx);
        let saved = backend.team_member_setting();
        member_input.update(cx, |s, cx| s.set_text(saved, window, cx));
        Self {
            folders: backend
                .team_folders()
                .into_iter()
                .map(|f| (f.account, f.mailbox))
                .collect(),
            notes: HashMap::new(),
            replying: HashMap::new(),
            asked: HashMap::new(),
            pending: HashMap::new(),
            note_input: textarea(t!("team-note-placeholder"), window, cx),
            assign_input: input(t!("team-assign-placeholder"), false, window, cx),
            member_input,
            member: team::parse_member(&backend.team_member_setting()),
            assigning: false,
            busy: false,
            mine: HashMap::new(),
            not_team: HashSet::new(),
            resolving: HashSet::new(),
            carried: None,
        }
    }
}

/// Names a teammate by address: "You", a name they gave, or the address.
fn named(address: &str, me: &str, names: &HashMap<String, String>) -> String {
    if address == me {
        t!("team-you").to_owned()
    } else {
        names
            .get(address)
            .filter(|n| !n.is_empty())
            .cloned()
            .unwrap_or_else(|| address.to_owned())
    }
}

pub(super) fn status_label(status: Status) -> String {
    match status {
        Status::Unassigned => t!("team-status-unassigned"),
        Status::Assigned => t!("team-status-assigned"),
        Status::Waiting => t!("team-status-waiting"),
        Status::Resolved => t!("team-status-resolved"),
    }
    .to_owned()
}

impl MailApp {
    /// The person's address to the team working in account `id`'s
    /// folders, without asking the store (`Backend::team_member`).
    fn team_me(&self, id: &str) -> String {
        match &self.team.member {
            Some(m) => m.address.clone(),
            None => self
                .accounts
                .iter()
                .find(|a| a.id == id)
                .map(|a| a.email.trim().to_lowercase())
                .unwrap_or_default(),
        }
    }

    /// Whether the open conversation's notes and who is replying are due
    /// to be read (again).
    pub(super) fn team_check_due(&self, m: &Mail) -> bool {
        self.in_team_folder(m)
            && !m.pending
            && self
                .team
                .asked
                .get(&Self::team_key(m))
                .is_none_or(|at| at.elapsed() >= RECHECK)
    }

    /// Whether message `m` is in a team inbox.
    pub(super) fn in_team_folder(&self, m: &Mail) -> bool {
        !self.team.folders.is_empty()
            && self
                .team
                .folders
                .contains(&(m.account.to_string(), team::mailbox_key_of(m)))
    }

    /// Whether a folder can be a team inbox: a server folder of an account
    /// that keeps labels on the server.
    pub(super) fn takes_team(&self, id: &str, mailbox: &Mailbox) -> bool {
        let shared = self
            .accounts
            .iter()
            .any(|a| a.id == id && Backend::shares_lists(a));
        shared
            && match mailbox {
                Mailbox::Standard(f) => matches!(f, Folder::Inbox | Folder::Archive),
                Mailbox::Remote(_) => true,
            }
    }

    /// The folder menu's entry turning a team inbox on or off.
    pub(super) fn team_entry(&self, id: &str, mailbox: &Mailbox) -> Option<Entry> {
        if !self.takes_team(id, mailbox) {
            return None;
        }
        let on = self.team.folders.contains(&(id.to_owned(), mailbox.key()));
        Some(entry(
            if on {
                t!("team-folder-off")
            } else {
                t!("team-folder-on")
            },
            "inboxes",
            Action::Team(TeamAction::SetFolder(id.into(), mailbox.clone(), !on)),
        ))
    }

    /// The open conversation's messages in `m`'s team folder, from the
    /// list (oldest first), `m` among them.
    fn team_thread(&self, m: &Mail) -> Vec<Mail> {
        let key = team::mailbox_key_of(m);
        let mut out: Vec<Mail> = self
            .thread(m)
            .iter()
            .filter_map(|&i| {
                let e = self.messages.entry(i)?;
                let mut probe = e.probe();
                probe.id = e.id.to_string();
                (*probe.account == *m.account && team::mailbox_key_of(&probe) == key)
                    .then_some(probe)
            })
            .collect();
        if !out.iter().any(|x| x.id == m.id) {
            out.push(m.clone());
        }
        out
    }

    fn team_key(m: &Mail) -> Key {
        (m.account.to_string(), team::thread_key(m))
    }

    /// The conversation's state as the list has it (or as just set).
    pub(super) fn team_state(&self, m: &Mail) -> ThreadState {
        if let Some(state) = self.team.pending.get(&Self::team_key(m)) {
            return state.clone();
        }
        let thread = self.team_thread(m);
        let refs: Vec<&Mail> = thread.iter().collect();
        team::thread_state(&refs)
    }

    /// A row's chip in a team inbox: its status, and who has it.
    pub(super) fn team_chip(&self, m: &Mail, size: f32) -> Option<AnyElement> {
        if m.pending || !self.in_team_folder(m) {
            return None;
        }
        let c = self.colors();
        let state = team::state_of_labels(m.labels()).unwrap_or_default();
        let me = self.team_me(&m.account);
        let status = status_label(state.status);
        let text = match &state.assignee {
            Some(who) => t!(
                "team-status-with-assignee",
                status = status,
                name = named(who, &me, &HashMap::new())
            ),
            None => status,
        };
        let (fg, bg) = match state.status {
            Status::Unassigned => (c.danger, c.danger),
            Status::Assigned => (c.accent, c.accent),
            Status::Waiting => (c.warning, c.warning),
            Status::Resolved => (c.success, c.success),
        };
        let selector = format!("team-chip-{}", m.id);
        Some(
            div()
                .id(SharedString::from(selector.clone()))
                .debug_selector(move || selector)
                .flex_shrink_0()
                .max_w(px(size * 16.))
                .h(px(size + 6.))
                .px(px(5.))
                .flex()
                .items_center()
                .rounded(px(radius_xs()))
                .bg(rgba((bg << 8) | 0x1f))
                .text_size(px(size))
                .text_color(rgb(fg))
                .font_weight(FontWeight::MEDIUM)
                .child(div().min_w_0().truncate().child(text))
                .into_any_element(),
        )
    }

    /// Reads the open conversation's notes and who is replying, and writes
    /// a reopened state back: when first shown, then every `RECHECK`.
    pub(super) fn check_team(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if !self.in_team_folder(m) || m.pending || m.id.is_empty() {
            return;
        }
        let key = Self::team_key(m);
        if self
            .team
            .asked
            .get(&key)
            .is_some_and(|at| at.elapsed() < RECHECK)
        {
            return;
        }
        if self.team.asked.len() > KEPT {
            self.team.asked.clear();
            self.team.notes.clear();
            self.team.replying.clear();
        }
        self.team.asked.insert(key.clone(), Instant::now());
        // Kept here first, at once.
        if !self.team.notes.contains_key(&key) {
            let here = self.backend.team_notes_here(&key.0, &key.1);
            self.team.notes.insert(key.clone(), here);
        }
        let Some(a) = self.account_of(m).filter(|a| !self.account_blocked(&a.id)) else {
            return;
        };
        let ids: Vec<String> = self.team_thread(m).into_iter().map(|t| t.id).collect();
        let mail = m.clone();
        let thread = key.1.clone();
        self.task(
            cx,
            move |b| {
                let thread_mails: Vec<Mail> = ids
                    .iter()
                    .filter_map(|id| b.store.message(id).ok().flatten())
                    .collect();
                let carried = b.carry_thread_state(&a, &thread_mails).unwrap_or(false);
                let notes = b.read_team_notes(&a, &mail, &thread, false);
                let replying = b.replying_now(&a, &thread_mails, &thread);
                Ok((carried, notes, replying))
            },
            move |this, result, cx| {
                let Ok((carried, notes, replying)) = result else {
                    return;
                };
                if let Ok(notes) = notes {
                    this.team.notes.insert(key.clone(), notes);
                }
                if let Ok(replying) = replying {
                    this.team.replying.insert(key.clone(), replying);
                }
                if carried {
                    this.team.pending.remove(&key);
                    this.reload_cached(cx);
                }
                cx.notify();
            },
        );
    }

    /// The reader's team panel for `m`, in a team inbox.
    pub(super) fn team_panel(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        if !self.in_team_folder(m) || m.pending {
            return None;
        }
        let c = self.colors();
        let key = Self::team_key(m);
        let me = self.team_me(&m.account);
        let state = self.team_state(m);
        let notes = self.team.notes.get(&key).cloned().unwrap_or_default();
        let mut replying = self.team.replying.get(&key).cloned().unwrap_or_default();
        // Labels come with the list, read or not from the server just now.
        for t in self.team_thread(m) {
            for who in team::replying_in_labels(t.labels()) {
                if who != me && !replying.iter().any(|r| r.who == who) {
                    replying.push(Replying {
                        who,
                        name: String::new(),
                        until: 0,
                    });
                }
            }
        }
        let mut names: HashMap<String, String> = HashMap::new();
        for n in &notes {
            names.insert(n.author.clone(), n.name.clone());
        }
        for r in &replying {
            if !r.name.is_empty() {
                names.insert(r.who.clone(), r.name.clone());
            }
        }
        let act = |action: TeamAction| Action::Team(action);
        let status_options: Vec<(String, Action, bool)> = Status::ALL
            .iter()
            .map(|s| {
                (
                    status_label(*s),
                    act(TeamAction::SetStatus(*s)),
                    *s == state.status,
                )
            })
            .collect();
        let assignee = state.assignee.as_deref().map(|who| named(who, &me, &names));
        let mut panel = div()
            .id("team-panel")
            .debug_selector(|| "team-panel".into())
            .mb_4()
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.surface))
            .flex()
            .flex_col()
            .gap_2()
            .text_size(c.ts(12.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("inboxes", 14., c.muted))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("team-panel-title")),
                    )
                    .when(state.reopened, |d| {
                        d.child(div().text_color(rgb(c.muted)).child(t!("team-reopened")))
                    }),
            )
            .child(
                self.segmented("team-status", status_options, cx)
                    .max_w(px(460.)),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().min_w(px(140.)).truncate().child(
                        match (&state.assignee, &assignee) {
                            (Some(who), _) if *who == me => t!("team-assigned-to-you").to_owned(),
                            (_, Some(name)) => t!("team-assigned-to", name = name.clone()),
                            _ => t!("team-nobody-assigned").to_owned(),
                        },
                    ))
                    .when(state.assignee.as_deref() != Some(me.as_str()), |d| {
                        d.child(self.button(
                            "team-assign-me",
                            t!("team-assign-to-me"),
                            "user",
                            act(TeamAction::AssignMe),
                            false,
                            cx,
                        ))
                    })
                    .child(self.button(
                        "team-assign-to",
                        t!("team-assign-to"),
                        "user-plus",
                        act(TeamAction::ToggleAssign),
                        false,
                        cx,
                    ))
                    .when(state.assignee.is_some(), |d| {
                        d.child(self.button(
                            "team-unassign",
                            t!("team-unassign"),
                            "",
                            act(TeamAction::Unassign),
                            false,
                            cx,
                        ))
                    }),
            );
        if self.team.assigning {
            let teammates = self.teammates(m, &me, &notes);
            panel = panel.child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .children(teammates.into_iter().enumerate().map(|(i, who)| {
                        let label = named(&who, &me, &names);
                        self.button(
                            format!("team-teammate-{i}"),
                            &label,
                            "",
                            act(TeamAction::AssignTo(who)),
                            false,
                            cx,
                        )
                    }))
                    .child(
                        div()
                            .id("team-assign-field")
                            .debug_selector(|| "team-assign-field".into())
                            .w(px(240.))
                            .max_w_full()
                            .child(field(Input::new(&self.team.assign_input), c, false)),
                    )
                    .child(self.button(
                        "team-assign",
                        t!("team-assign"),
                        "check",
                        act(TeamAction::AssignTyped),
                        true,
                        cx,
                    )),
            );
        }
        if !replying.is_empty() {
            let who: Vec<String> = replying
                .iter()
                .map(|r| named(&r.who, &me, &names))
                .collect();
            // A label says nothing of when: it may be left from a reply
            // whose Picacho quit.
            let lasting = replying.iter().any(|r| r.until == 0);
            panel = panel.child(
                div()
                    .id("team-replying")
                    .debug_selector(|| "team-replying".into())
                    .px_2()
                    .py_1()
                    .rounded(px(radius_sm()))
                    .bg(rgba((c.warning << 8) | 0x24))
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("warning", 13., c.warning))
                    .child(div().flex_1().min_w_0().child(t!(
                        "team-replying",
                        names = who.join(", "),
                        count = who.len()
                    )))
                    .when(lasting, |d| {
                        d.child(self.button(
                            "team-replying-clear",
                            t!("team-replying-clear"),
                            "",
                            act(TeamAction::ClearReplying),
                            false,
                            cx,
                        ))
                    }),
            );
        }
        let mut list = div()
            .id("team-notes")
            .debug_selector(|| "team-notes".into())
            .mt_1()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("sticky-note", 13., c.muted))
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("team-notes-title")),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_color(rgb(c.muted))
                            .child(t!("team-notes-caption")),
                    ),
            );
        for (i, n) in notes.iter().enumerate() {
            let author = if n.name.is_empty() || n.author == me {
                named(&n.author, &me, &HashMap::new())
            } else {
                n.name.clone()
            };
            list = list.child(
                div()
                    .id(SharedString::from(format!("team-note-{i}")))
                    .debug_selector(move || format!("team-note-{i}"))
                    .px_3()
                    .py_2()
                    .rounded(px(radius_sm()))
                    .bg(rgb(c.raised))
                    .flex()
                    .items_start()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .flex()
                                    .gap_2()
                                    .child(
                                        div()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .truncate()
                                            .child(author),
                                    )
                                    .child(
                                        div()
                                            .text_color(rgb(c.muted))
                                            .child(date_short(n.at / 1000)),
                                    ),
                            )
                            .child(div().whitespace_normal().child(n.text.clone())),
                    )
                    .when(n.author == me, |d| {
                        d.child(self.button(
                            format!("team-note-remove-{i}"),
                            t!("team-remove-note"),
                            "",
                            act(TeamAction::RemoveNote(n.id.clone())),
                            false,
                            cx,
                        ))
                    }),
            );
        }
        list = list.child(
            div()
                .flex()
                .flex_wrap()
                .items_end()
                .gap_2()
                .child(
                    div()
                        .id("team-note-text")
                        .debug_selector(|| "team-note-text".into())
                        .flex_1()
                        .min_w(px(200.))
                        .h(px(64.))
                        .child(
                            textarea_field(Textarea::new(&self.team.note_input), c, false).h_full(),
                        ),
                )
                .child(self.button(
                    "team-add-note",
                    t!("team-add-note"),
                    "sticky-note",
                    act(TeamAction::AddNote),
                    true,
                    cx,
                )),
        );
        Some(panel.child(list).into_any_element())
    }

    /// Teammates to assign to: those named in the team folder's listed
    /// labels and the conversation's notes, the person first.
    fn teammates(&self, m: &Mail, me: &str, notes: &[TeamNote]) -> Vec<String> {
        let key = team::mailbox_key_of(m);
        let mut out = vec![me.to_owned()];
        let mut add = |who: String| {
            if !who.is_empty() && !out.contains(&who) && out.len() < 12 {
                out.push(who);
            }
        };
        for n in notes {
            add(n.author.clone());
        }
        for e in self.messages.entries() {
            if e.account() != &*m.account || e.labels().is_empty() {
                continue;
            }
            if e.mailbox().key() != key {
                continue;
            }
            if let Some(who) = team::state_of_labels(e.labels()).and_then(|s| s.assignee) {
                add(who);
            }
        }
        out
    }

    pub(super) fn team_action(
        &mut self,
        action: TeamAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            TeamAction::SetFolder(id, mailbox, on) => {
                let key = (id.clone(), mailbox.key());
                if on {
                    self.team.folders.insert(key);
                } else {
                    self.team.folders.remove(&key);
                }
                self.task(
                    cx,
                    move |b| b.set_team_folder(&id, &mailbox, on),
                    move |this, result, cx| match result {
                        Ok(()) => this.notice(
                            if on {
                                t!("team-folder-now-team")
                            } else {
                                t!("team-folder-no-longer-team")
                            },
                            false,
                            cx,
                        ),
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            TeamAction::ToggleAssign => {
                self.team.assigning = !self.team.assigning;
                if self.team.assigning {
                    Self::set(&self.team.assign_input, "", w, cx);
                    self.team.assign_input.update(cx, |s, cx| s.focus(w, cx));
                }
            }
            TeamAction::SetStatus(status) => {
                let Some(m) = self.selected_ref().cloned() else {
                    return;
                };
                let now = self.team_state(&m);
                let assignee = match (status, now.assignee) {
                    (Status::Assigned, None) => Some(self.team_me(&m.account)),
                    (_, who) => who,
                };
                self.set_team_state(&m, ThreadState::new(status, assignee), cx);
            }
            TeamAction::AssignMe | TeamAction::AssignTo(_) | TeamAction::AssignTyped => {
                let Some(m) = self.selected_ref().cloned() else {
                    return;
                };
                let who = match action {
                    TeamAction::AssignTo(who) => who,
                    TeamAction::AssignTyped => {
                        let typed = Self::value(&self.team.assign_input, cx);
                        match team::parse_member(&typed) {
                            Some(member) => member.address,
                            None => {
                                self.notice(t!("team-member-not-an-address"), true, cx);
                                return;
                            }
                        }
                    }
                    _ => self.team_me(&m.account),
                };
                self.team.assigning = false;
                let now = self.team_state(&m);
                let status = match now.status {
                    Status::Unassigned => Status::Assigned,
                    other => other,
                };
                self.set_team_state(&m, ThreadState::new(status, Some(who)), cx);
            }
            TeamAction::Unassign => {
                let Some(m) = self.selected_ref().cloned() else {
                    return;
                };
                let now = self.team_state(&m);
                let status = match now.status {
                    Status::Assigned => Status::Unassigned,
                    other => other,
                };
                self.set_team_state(&m, ThreadState::new(status, None), cx);
            }
            TeamAction::ClearReplying => {
                let Some(m) = self.selected_ref().cloned() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else {
                    return;
                };
                let key = Self::team_key(&m);
                let ids: Vec<String> = self.team_thread(&m).into_iter().map(|t| t.id).collect();
                let probes: Vec<Mail> = ids
                    .into_iter()
                    .map(|id| Mail {
                        id,
                        ..Mail::default()
                    })
                    .collect();
                self.team.replying.remove(&key);
                self.task(
                    cx,
                    move |b| b.clear_replying(&a, &probes),
                    move |this, result, cx| {
                        if let Err(e) = result {
                            this.notice(format!("{e:#}"), true, cx);
                        }
                        this.team.asked.remove(&key);
                        this.reload_cached(cx);
                    },
                );
            }
            TeamAction::AddNote | TeamAction::RemoveNote(_) => {
                let Some(m) = self.selected_ref().cloned() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else {
                    return;
                };
                if self.team.busy {
                    return;
                }
                let text = Self::value(&self.team.note_input, cx);
                if matches!(action, TeamAction::AddNote) {
                    if text.trim().is_empty() {
                        return;
                    }
                    Self::set(&self.team.note_input, "", w, cx);
                }
                self.team.busy = true;
                let key = Self::team_key(&m);
                let thread = key.1.clone();
                self.task(
                    cx,
                    move |b| match action {
                        TeamAction::RemoveNote(id) => b.remove_team_note(&a, &m, &thread, &id),
                        _ => b.add_team_note(&a, &m, &thread, &text),
                    },
                    move |this, result, cx| {
                        this.team.busy = false;
                        match result {
                            Ok(notes) => {
                                this.team.notes.insert(key, notes);
                            }
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                        cx.notify();
                    },
                );
            }
        }
        cx.notify();
    }

    /// Sets the open conversation's state on its messages in the team
    /// folder, shown at once.
    fn set_team_state(&mut self, m: &Mail, state: ThreadState, cx: &mut Context<Self>) {
        let Some(a) = self.account_of(m) else {
            return;
        };
        let key = Self::team_key(m);
        self.team.pending.insert(key.clone(), state.clone());
        let ids: Vec<String> = self.team_thread(m).into_iter().map(|t| t.id).collect();
        let id = a.id.clone();
        self.task(
            cx,
            move |b| {
                let thread: Vec<Mail> = ids
                    .iter()
                    .filter_map(|id| b.store.message(id).ok().flatten())
                    .collect();
                b.set_thread_state(&a, &thread, &state)
            },
            move |this, result, cx| {
                this.account_result(&id, IssueSource::Change, &result, cx);
                this.team.pending.remove(&key);
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                }
                this.reload_cached(cx);
                cx.notify();
            },
        );
    }

    /// Keeps the team told of the replies open here: each reply to a
    /// conversation in a team inbox is said once it opens (warning when
    /// someone else is replying already) and again every `RENEW`, and no
    /// longer once its composer is gone.
    pub(super) fn team_replies_tick(&mut self, cx: &mut Context<Self>) {
        let open: HashSet<EntityId> = self.composers.iter().map(|c| c.entity_id()).collect();
        self.team.not_team.retain(|id| open.contains(id));
        let gone: Vec<EntityId> = self
            .team
            .mine
            .keys()
            .filter(|id| !open.contains(id))
            .copied()
            .collect();
        for id in gone {
            if let Some(mine) = self.team.mine.remove(&id) {
                self.task(
                    cx,
                    move |b| b.set_replying(&mine.account, &[mine.mail], &mine.thread, false),
                    |_, _, _| {},
                );
            }
        }
        if self.team.folders.is_empty() {
            return;
        }
        let due: Vec<EntityId> = self
            .team
            .mine
            .iter()
            .filter(|(_, m)| m.said.is_none_or(|at| at.elapsed() >= RENEW))
            .map(|(id, _)| *id)
            .collect();
        for id in due {
            let Some(mine) = self.team.mine.get_mut(&id) else {
                continue;
            };
            mine.said = Some(Instant::now());
            let (a, mail, thread) = (mine.account.clone(), mine.mail.clone(), mine.thread.clone());
            self.task(
                cx,
                move |b| b.set_replying(&a, &[mail], &thread, true),
                |_, _, _| {},
            );
        }
        // New replies: whether they answer mail in a team inbox.
        let folders: Vec<(String, String)> = self.team.folders.iter().cloned().collect();
        let fresh: Vec<(EntityId, String, String)> = self
            .composers
            .iter()
            .filter(|c| {
                let id = c.entity_id();
                !self.team.mine.contains_key(&id)
                    && !self.team.not_team.contains(&id)
                    && !self.team.resolving.contains(&id)
            })
            .filter_map(|c| {
                let d = &c.read(cx).draft;
                (!d.reply_id.is_empty())
                    .then(|| (c.entity_id(), d.reply_id.clone(), d.references.clone()))
            })
            .collect();
        for (id, reply_id, references) in fresh {
            self.team.resolving.insert(id);
            let accounts = self.accounts.clone();
            let folders = folders.clone();
            self.task(
                cx,
                move |b| {
                    for (account, mailbox) in &folders {
                        let Some(a) = accounts.iter().find(|a| a.id == *account) else {
                            continue;
                        };
                        let copy = b
                            .store
                            .copies_of(account, &reply_id)?
                            .into_iter()
                            .find(|m| team::mailbox_key_of(m) == *mailbox);
                        let Some(mut mail) = copy else {
                            continue;
                        };
                        // The draft knows the whole conversation's start.
                        if mail.references().is_empty() && !references.is_empty() {
                            mail.set_references(references.clone());
                        }
                        let thread = team::thread_key(&mail);
                        let others = b.replying_now(a, std::slice::from_ref(&mail), &thread)?;
                        b.set_replying(a, std::slice::from_ref(&mail), &thread, true)?;
                        return Ok(Some((a.clone(), mail, thread, others)));
                    }
                    Ok(None)
                },
                move |this, result, cx| {
                    this.team.resolving.remove(&id);
                    let found = match result {
                        Ok(found) => found,
                        Err(_) => {
                            // Tried again at the next tick.
                            return;
                        }
                    };
                    let Some((account, mail, thread, others)) = found else {
                        this.team.not_team.insert(id);
                        return;
                    };
                    let me = this.team_me(&account.id);
                    if !others.is_empty() {
                        let names: Vec<String> = others
                            .iter()
                            .map(|r| {
                                if r.name.is_empty() {
                                    r.who.clone()
                                } else {
                                    r.name.clone()
                                }
                            })
                            .filter(|n| *n != me)
                            .collect();
                        this.notice(
                            t!(
                                "team-replying",
                                names = names.join(", "),
                                count = names.len()
                            ),
                            true,
                            cx,
                        );
                    }
                    let key = (account.id.clone(), thread.clone());
                    this.team.replying.insert(key, others);
                    this.team.mine.insert(
                        id,
                        Mine {
                            account,
                            mail,
                            thread,
                            said: Some(Instant::now()),
                        },
                    );
                    cx.notify();
                },
            );
        }
    }

    /// Every `CARRY_EVERY`: each team folder's newest mail written back
    /// where a new message reopened its conversation or lacks its labels,
    /// so the list says so before anyone opens it.
    pub(super) fn carry_team_folders(&mut self, cx: &mut Context<Self>) {
        if self.team.folders.is_empty()
            || self
                .team
                .carried
                .is_some_and(|at| at.elapsed() < CARRY_EVERY)
        {
            return;
        }
        self.team.carried = Some(Instant::now());
        let folders: Vec<(Account, String)> = self
            .team
            .folders
            .iter()
            .filter_map(|(id, key)| {
                let a = self.accounts.iter().find(|a| a.id == *id)?;
                (!self.account_blocked(id)).then(|| (a.clone(), key.clone()))
            })
            .collect();
        self.task(
            cx,
            move |b| {
                let mut changed = false;
                for (a, key) in &folders {
                    changed |= b.carry_team_folder(a, key).unwrap_or(false);
                }
                Ok(changed)
            },
            |this, result, cx| {
                if result.unwrap_or(false) {
                    this.reload_cached(cx);
                }
            },
        );
    }

    /// At start: the folders, and replying labels left from before.
    pub(super) fn start_team(&mut self, cx: &mut Context<Self>) {
        let accounts = self.accounts.clone();
        self.task(cx, move |b| b.clear_replying_marks(&accounts), |_, _, _| {});
    }

    /// Keeps who the person is to their team as typed in Settings.
    pub(super) fn save_team_member(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let typed = Self::value(&self.team.member_input, cx);
        if typed.trim() == self.backend.team_member_setting() {
            return;
        }
        match self.backend.set_team_member(&typed) {
            Ok(()) => {
                let kept = self.backend.team_member_setting();
                self.team.member = team::parse_member(&kept);
                Self::set(&self.team.member_input, kept, w, cx);
            }
            Err(e) => self.notice(format!("{e:#}"), true, cx),
        }
        cx.notify();
    }

    /// Settings' Team Inboxes group: who the person is to their team.
    pub(super) fn team_settings(&self) -> Rows {
        let c = self.colors();
        Rows::new().row(
            self.setting_row(
                t!("team-settings-member"),
                t!("team-settings-member-caption"),
                div()
                    .id("team-member")
                    .debug_selector(|| "team-member".into())
                    .w(px(300.))
                    .max_w_full()
                    .child(field(Input::new(&self.team.member_input), c, false)),
            ),
        )
    }
}
