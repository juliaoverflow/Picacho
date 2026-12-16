//! What the event, task, contact and note editors do on the item's CalDAV
//! or CardDAV server besides saving it (`manage::backend::calendar_edits`):
//! while an item is open in its editor it's locked there, where the server
//! locks (WebDAV LOCK), so no one else changes it meanwhile; where the
//! server binds (RFC 5842), the editor's Also In row shows it in more of
//! that server's collections, the same item in each; and its Copy To row
//! copies it to another of them (WebDAV COPY), an item of its own there.
//!
//! Each editor is followed as it's drawn (`follow_item_editors`, from
//! `sync_item_editors`): an item opened asks its server (off the window's
//! thread) and locks it, the lock is kept on while the editor stays open
//! (refreshed at half its time), and it's released when the editor closes,
//! or another item is opened in it. Saving and deleting an event release
//! its lock themselves once done (`hand_over_event_lock`), so the lock is
//! never let go of while the save that holds it is under way.
use super::summarize::off_thread;
use super::*;
use crate::manage::backend::calendar_edits::{BindChoice, EditItem, EditLock, EditSession};
use std::time::Duration;

/// The least time between refreshes of a lock.
const SHORTEST_REFRESH: u64 = 30;
/// How soon a lock that couldn't be refreshed (the server unreachable) is
/// tried again.
const REFRESH_AGAIN: u64 = 60;

/// An editor whose item is on a server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Editor {
    Event,
    Task,
    Contact,
    Note,
}

impl Editor {
    const ALL: [Editor; 4] = [Editor::Event, Editor::Task, Editor::Contact, Editor::Note];
    /// Names its elements (`event-lock`, `task-also-in`…).
    fn key(self) -> &'static str {
        match self {
            Editor::Event => "event",
            Editor::Task => "task",
            Editor::Contact => "contact",
            Editor::Note => "note",
        }
    }
}

/// An editor's dealings with its item's server.
#[derive(Default)]
pub(super) struct ItemServer {
    /// The item open in the editor, as last followed.
    pub(super) item: Option<EditItem>,
    /// Moves on with each item opened, so answers about another are
    /// dropped.
    turn: u64,
    /// What its server said, once it has.
    pub(super) session: Option<EditSession>,
    /// The server's other collections it can be shown in too, or copied
    /// to: read with the session, and again after each change.
    pub(super) choices: Vec<BindChoice>,
    /// A collection the item is being shown in, taken out of or copied to
    /// (href).
    working: Option<String>,
    /// What the last change came to: an error, or that it was copied.
    error: Option<String>,
    copied: Option<String>,
}

impl ItemServer {
    /// The UID of the item open, as followed.
    pub(super) fn uid(&self) -> Option<&str> {
        self.item.as_ref().map(|i| match i {
            EditItem::Event(uid) | EditItem::Task(uid) | EditItem::Card(uid) => uid.as_str(),
            EditItem::Note { uid, .. } => uid.as_str(),
        })
    }
}

/// Half of a lock's `seconds`, when it's refreshed; never sooner than
/// `SHORTEST_REFRESH`.
fn half(seconds: u32) -> Duration {
    Duration::from_secs((u64::from(seconds) / 2).max(SHORTEST_REFRESH))
}

impl MailApp {
    fn item_server(&self, editor: Editor) -> &ItemServer {
        match editor {
            Editor::Event => &self.event_server,
            Editor::Task => &self.task_server,
            Editor::Contact => &self.contact_server,
            Editor::Note => &self.note_server,
        }
    }
    fn item_server_mut(&mut self, editor: Editor) -> &mut ItemServer {
        match editor {
            Editor::Event => &mut self.event_server,
            Editor::Task => &mut self.task_server,
            Editor::Contact => &mut self.contact_server,
            Editor::Note => &mut self.note_server,
        }
    }

    /// The item `editor` has open, where it's one already saved.
    fn open_item(&self, editor: Editor) -> Option<EditItem> {
        match editor {
            Editor::Event => self
                .event_editing
                .clone()
                .filter(|uid| !uid.is_empty())
                .map(EditItem::Event),
            Editor::Task => match &self.tasks.editing {
                Some(super::tasks::Editing::Task(uid)) if !uid.is_empty() => {
                    Some(EditItem::Task(uid.clone()))
                }
                _ => None,
            },
            Editor::Contact => self
                .contact_editing
                .clone()
                .filter(|uid| !uid.is_empty())
                .map(EditItem::Card),
            Editor::Note => match &self.notes.editing {
                Some(
                    super::notes::NoteEditing::Note(notebook, uid)
                    | super::notes::NoteEditing::Entry(notebook, uid, _),
                ) if !uid.is_empty() => Some(EditItem::Note {
                    notebook: notebook.clone(),
                    uid: uid.clone(),
                }),
                _ => None,
            },
        }
    }

    /// Follows the editors (before each drawing): an item opened is opened
    /// on its server, one closed (or replaced) is released there.
    pub(super) fn follow_item_editors(&mut self, cx: &mut Context<Self>) {
        for editor in Editor::ALL {
            self.follow_item_editor(editor, cx);
        }
    }

    fn follow_item_editor(&mut self, editor: Editor, cx: &mut Context<Self>) {
        let open = self.open_item(editor);
        if open == self.item_server(editor).item {
            return;
        }
        if let Some(old) = self.item_server_mut(editor).item.take() {
            off_thread(self, cx, move |b| b.end_item_edit(&old), |_, _, _| {});
        }
        let server = self.item_server_mut(editor);
        server.turn += 1;
        server.session = None;
        server.choices.clear();
        server.working = None;
        server.error = None;
        server.copied = None;
        server.item = open.clone();
        let Some(item) = open else {
            return;
        };
        // Tests have no server to ask (nor a keychain to read its password
        // from): they say what it answered (`event_server_tests`).
        if cfg!(test) {
            return;
        }
        let turn = server.turn;
        off_thread(
            self,
            cx,
            move |b| {
                let session = b.begin_item_edit(&item)?;
                let choices = if session.binds || session.copies {
                    b.item_bind_choices(&item)
                } else {
                    Vec::new()
                };
                Ok((session, choices))
            },
            move |this, result: anyhow::Result<(EditSession, Vec<BindChoice>)>, cx| {
                if this.item_server(editor).turn != turn {
                    return;
                }
                // A server that can't be asked now: edited as without one.
                let Ok((session, choices)) = result else {
                    return;
                };
                let server = this.item_server_mut(editor);
                server.session = Some(session);
                server.choices = choices;
                if let EditLock::Held { seconds } = session.lock {
                    this.refresh_item_lock_after(editor, half(seconds), turn, cx);
                }
            },
        );
    }

    /// Keeps the open item's lock on: refreshed after `wait`.
    fn refresh_item_lock_after(
        &mut self,
        editor: Editor,
        wait: Duration,
        turn: u64,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(wait).await;
            let _ = this.update(cx, |this, cx| {
                let Some(item) = this.item_server(editor).item.clone() else {
                    return;
                };
                if this.item_server(editor).turn != turn {
                    return;
                }
                off_thread(
                    this,
                    cx,
                    move |b| b.refresh_item_lock(&item),
                    move |this, result, cx| {
                        if this.item_server(editor).turn != turn {
                            return;
                        }
                        let Some(session) = this.item_server_mut(editor).session.as_mut() else {
                            return;
                        };
                        match result {
                            Ok(lock) => {
                                session.lock = lock;
                                if let EditLock::Held { seconds } = lock {
                                    this.refresh_item_lock_after(editor, half(seconds), turn, cx);
                                }
                            }
                            // Unreachable for now: the lock may be kept
                            // still, and is tried again soon.
                            Err(_) => {
                                this.refresh_item_lock_after(
                                    editor,
                                    Duration::from_secs(REFRESH_AGAIN),
                                    turn,
                                    cx,
                                );
                            }
                        }
                    },
                );
            });
        })
        .detach();
    }

    /// The open event's uid, no longer followed: the save or delete about
    /// to close the editor releases its lock itself once done
    /// (`end_event_edit`), rather than the editor's closing racing it.
    /// None while another calendar job runs (`calendar_run` won't start
    /// this one): the editor's closing releases it then.
    pub(super) fn hand_over_event_lock(&mut self) -> Option<String> {
        if self.calendar_busy {
            return None;
        }
        let item = self.event_server.item.take()?;
        self.event_server.turn += 1;
        self.event_server.session = None;
        self.event_server.choices.clear();
        match item {
            EditItem::Event(uid) => Some(uid),
            _ => None,
        }
    }

    /// Shows the open item in collection `href` too (`on`), or takes it
    /// out of it.
    pub(super) fn bind_open_item(
        &mut self,
        editor: Editor,
        href: String,
        on: bool,
        cx: &mut Context<Self>,
    ) {
        self.change_open_item(editor, href, None, cx, move |b, item, href| {
            if on {
                b.bind_item(item, href)
            } else {
                b.unbind_item(item, href)
            }
        });
    }

    /// Copies the open item to collection `href`.
    pub(super) fn copy_open_item(&mut self, editor: Editor, href: String, cx: &mut Context<Self>) {
        let name = self
            .item_server(editor)
            .choices
            .iter()
            .find(|c| c.href == href)
            .map(|c| c.name.clone())
            .unwrap_or_default();
        let done = (!name.is_empty()).then_some(name);
        self.change_open_item(editor, href, done, cx, move |b, item, href| {
            b.copy_item(item, href)
        });
    }

    /// Changes which of its server's collections the open item is in
    /// (`change`, off the window's thread), then reads them again. `done`:
    /// the collection's name, to say it was copied there.
    fn change_open_item(
        &mut self,
        editor: Editor,
        href: String,
        done: Option<String>,
        cx: &mut Context<Self>,
        change: impl FnOnce(&Backend, &EditItem, &str) -> anyhow::Result<()> + Send + 'static,
    ) {
        let Some(item) = self.item_server(editor).item.clone() else {
            return;
        };
        if self.item_server(editor).working.is_some() {
            return;
        }
        let server = self.item_server_mut(editor);
        server.working = Some(href.clone());
        server.error = None;
        server.copied = None;
        let turn = server.turn;
        off_thread(
            self,
            cx,
            move |b| {
                let changed = change(&b, &item, &href);
                // As it is now, whether or not that worked.
                Ok((changed, b.item_bind_choices(&item)))
            },
            move |this, result: anyhow::Result<(anyhow::Result<()>, Vec<BindChoice>)>, cx| {
                if this.item_server(editor).turn != turn {
                    return;
                }
                let server = this.item_server_mut(editor);
                server.working = None;
                match result {
                    Ok((changed, choices)) => {
                        server.choices = choices;
                        match changed {
                            Ok(()) => server.copied = done,
                            Err(e) => server.error = Some(format!("{e:#}")),
                        }
                    }
                    Err(e) => server.error = Some(format!("{e:#}")),
                }
                cx.notify();
            },
        );
    }

    /// At the top of an editor: that the item is locked while it's edited,
    /// or that someone else is editing it.
    pub(super) fn item_lock_note(&self, editor: Editor) -> Option<AnyElement> {
        let lock = self.item_server(editor).session?.lock;
        let c = self.colors();
        let event = editor == Editor::Event;
        let (icon, color, text) = match lock {
            EditLock::Held { .. } if event => {
                ("lock", c.muted, t!("calendar-locked-while-you-edit"))
            }
            EditLock::Held { .. } => ("lock", c.muted, t!("calendar-locked-while-you-edit-item")),
            EditLock::Taken => (
                "warning",
                c.danger,
                if event {
                    t!("calendar-someone-else-is-editing-it")
                } else {
                    t!("calendar-someone-else-is-editing-item")
                },
            ),
            EditLock::Unsupported => return None,
        };
        let id = format!("{}-lock", editor.key());
        let selector = id.clone();
        Some(
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector.clone())
                .flex()
                .items_center()
                .gap_2()
                .text_size(c.ts(11.5))
                .text_color(rgb(color))
                .child(icon_el(icon, 13., color))
                .child(div().flex_1().min_w_0().whitespace_normal().child(text))
                .into_any_element(),
        )
    }

    /// At the top of the event editor (`item_lock_note`).
    pub(super) fn event_lock_note(&self) -> Option<AnyElement> {
        self.item_lock_note(Editor::Event)
    }

    /// Under the calendar: the event's Also In and Copy To rows.
    pub(super) fn event_also_in(&self, uid: &str, cx: &Context<Self>) -> Option<AnyElement> {
        (self.event_server.uid() == Some(uid)).then(|| self.item_server_rows(Editor::Event, cx))?
    }

    /// An editor's rows for its item's server: the server's other
    /// collections it can be shown in too, each on (it's there) or off,
    /// where the server binds; and those it can be copied to.
    pub(super) fn item_server_rows(
        &self,
        editor: Editor,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let server = self.item_server(editor);
        let session = server.session?;
        if server.item.is_none() || server.choices.is_empty() || !(session.binds || session.copies)
        {
            return None;
        }
        let c = self.colors();
        let key = editor.key();
        let colors = self.calendar_colors();
        let busy = server.working.clone();
        let heading = |text: &str| {
            div()
                .text_size(c.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        let row = |id: String, label: &str| {
            let selector = id.clone();
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector.clone())
                .role(Role::Group)
                .aria_label(label.to_owned())
                .flex()
                .flex_wrap()
                .gap_2()
        };
        let mut out = div().flex().flex_col().gap_1();
        if session.binds {
            let mut chips = row(format!("{key}-also-in"), t!("calendar-also-in"));
            for (i, choice) in server.choices.iter().enumerate() {
                let working = busy.as_deref() == Some(choice.href.as_str());
                let chip = self.choice_chip(
                    format!("{key}-also-in-{i}"),
                    choice.name.clone(),
                    if working {
                        t!("calendar-also-in-working").to_owned()
                    } else {
                        String::new()
                    },
                    colors.get(&choice.href).copied(),
                    choice.bound,
                    Action::Items(super::item_editors::ItemAction::AlsoIn(
                        editor,
                        choice.href.clone(),
                        !choice.bound,
                    )),
                    cx,
                );
                chips = chips.child(
                    chip.when(choice.bound, |d| {
                        d.border_color(rgb(c.accent)).bg(rgb(c.soft))
                    })
                    .when(working, |d| d.opacity(0.6)),
                );
            }
            out = out
                .child(heading(t!("calendar-also-in")))
                .child(chips)
                .child(
                    div()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .whitespace_normal()
                        .child(if editor == Editor::Event {
                            t!("calendar-the-same-event-in-each")
                        } else {
                            t!("calendar-the-same-item-in-each")
                        }),
                );
        }
        // Copies go where it isn't already.
        let copy_to: Vec<(usize, &BindChoice)> = server
            .choices
            .iter()
            .enumerate()
            .filter(|(_, c)| !c.bound)
            .collect();
        if session.copies && !copy_to.is_empty() {
            let mut chips = row(format!("{key}-copy-to"), t!("calendar-copy-to"));
            for (i, choice) in copy_to {
                let working = busy.as_deref() == Some(choice.href.as_str());
                chips = chips.child(
                    self.choice_chip(
                        format!("{key}-copy-to-{i}"),
                        choice.name.clone(),
                        if working {
                            t!("calendar-copying").to_owned()
                        } else {
                            String::new()
                        },
                        colors.get(&choice.href).copied(),
                        false,
                        Action::Items(super::item_editors::ItemAction::CopyTo(
                            editor,
                            choice.href.clone(),
                        )),
                        cx,
                    )
                    .when(working, |d| d.opacity(0.6)),
                );
            }
            out = out
                .child(heading(t!("calendar-copy-to")))
                .child(chips)
                .child(
                    div()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .whitespace_normal()
                        .child(t!("calendar-a-copy-of-its-own")),
                );
        }
        Some(
            out.children(server.copied.clone().map(|name| {
                let id = format!("{key}-copied");
                let selector = id.clone();
                div()
                    .id(SharedString::from(id))
                    .debug_selector(move || selector.clone())
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .whitespace_normal()
                    .child(t!("calendar-copied-to", name = name))
            }))
            .children(server.error.clone().map(|e| {
                let id = format!("{key}-also-in-error");
                let selector = id.clone();
                div()
                    .id(SharedString::from(id))
                    .debug_selector(move || selector.clone())
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.danger))
                    .whitespace_normal()
                    .child(e)
            }))
            .into_any_element(),
        )
    }
}
