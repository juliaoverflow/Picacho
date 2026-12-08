//! The Notes view: notes of their own, in notebooks on this computer or on
//! a CalDAV server (journal entries), from the sidebar (and from Mailboxes
//! on phones) beside Calendar, Tasks and Contacts. Notes are found by
//! words, written with a title, text and tags, moved between notebooks,
//! and made from email ("Add to Notes" on a message or the text chosen in
//! it), which they open again. Notebooks are made, renamed and deleted
//! here.
//!
//! Notes on single messages, shown in the reader, are kept with the
//! messages instead (`server_extras`); whether they're shared with the
//! accounts' other computers is chosen at the bottom of this view.
//!
//! What notes are and where they're kept is the backend's
//! (`manage::backend::journal`, `manage::backend::message_notes`).
use super::*;
use crate::manage::backend::journal::{self as model, LOCAL_SOURCE, NoteDraft, UserNote};
use std::time::{Duration, Instant};

/// How often the window shares notes on messages and reads the notebooks
/// on servers (each decides itself whether it's time).
const SHARE_EVERY: Duration = Duration::from_secs(60);
/// The most notes listed at once: found by words beyond that.
const MOST_LISTED: usize = 500;
/// The most characters of a note's text shown in the list.
const SNIPPET: usize = 220;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum NoteAction {
    /// Only this notebook's notes (its id), or every notebook's.
    Notebook(Option<String>),
    /// Opens the editor for a new note.
    New,
    /// Opens the editor on a note: (notebook, UID).
    Edit(String, String),
    /// The notebook the edited note goes to (its id).
    Target(String),
    Save,
    Cancel,
    /// Deletes a note: (notebook, UID).
    Delete(String, String),
    /// Opens the email a note links to (its `mid:` link), or the link.
    OpenLink(String),
    /// Adds a note about a message (its id), with the text chosen in it.
    FromMail(String, Option<String>),
    /// Writes what changed here to the servers and reads theirs.
    Sync,
    /// Starts naming a new notebook.
    NewNotebook,
    /// The source a new notebook goes to.
    NotebookSource(String),
    /// Starts renaming a notebook (its id).
    RenameNotebook(String),
    SaveNotebook,
    CancelNotebook,
    /// Deletes a notebook (its id) with its notes.
    DeleteNotebook(String),
    /// Makes a notebook (its id) the one new notes go to.
    DefaultNotebook(String),
    /// Shares notes on messages with the accounts' other computers, or not.
    ShareMessageNotes(bool),
}

/// A notebook being named: a new one in a source, or one being renamed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum NotebookNaming {
    New(String),
    Rename(String),
}

/// The note editor: a new note, or the one being changed (notebook, UID).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum NoteEditing {
    New,
    Note(String, String),
}

pub(super) struct NotesView {
    pub(super) notebook: Option<String>,
    pub(super) search: Entity<InputState>,
    pub(super) title: Entity<InputState>,
    pub(super) body: Entity<TextareaState>,
    pub(super) tags: Entity<InputState>,
    pub(super) editing: Option<NoteEditing>,
    /// The notebook the edited note goes to, and its link.
    pub(super) target: String,
    pub(super) url: String,
    pub(super) naming: Option<NotebookNaming>,
    pub(super) notebook_name: Entity<InputState>,
    pub(super) busy: bool,
    pub(super) error: Option<String>,
    /// When notes were last shared and read on their own.
    pub(super) shared: Option<Instant>,
    /// The notebooks and notes, read once for each change to them (the
    /// page is drawn often, notes seldom change).
    cache: std::cell::RefCell<Option<std::rc::Rc<Shown>>>,
}

/// What the Notes view shows, as read: for which revision of the notes and
/// preferences, the notebooks, and each note with what it's found by.
struct Shown {
    key: (u64, u64),
    books: Vec<model::Notebook>,
    notes: Vec<(UserNote, String)>,
}

impl NotesView {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            notebook: None,
            search: input(t!("notes-find"), false, window, cx),
            title: input(t!("notes-title"), false, window, cx),
            body: textarea(t!("notes-write-here"), window, cx),
            tags: input(t!("notes-tags-placeholder"), false, window, cx),
            editing: None,
            target: String::new(),
            url: String::new(),
            naming: None,
            notebook_name: input(t!("notes-notebook-name"), false, window, cx),
            busy: false,
            error: None,
            shared: None,
            cache: Default::default(),
        }
    }
    /// Forgets the notebooks and notes read, so they're read again (taken
    /// from another computer, maybe in another process).
    pub(super) fn forget_shown(&self) {
        *self.cache.borrow_mut() = None;
    }
    /// The text fields, for a phone's keyboard.
    pub(super) fn lines(&self) -> [&Entity<InputState>; 4] {
        [&self.search, &self.title, &self.tags, &self.notebook_name]
    }
}

/// Tags as typed in one field: split at commas, a `#` before each allowed.
fn tags_of(text: &str) -> Vec<String> {
    text.split(',')
        .map(|t| t.trim().trim_start_matches('#').trim().to_owned())
        .filter(|t| !t.is_empty())
        .collect()
}

/// The start of a note's text, on one line, for the list.
fn snippet(text: &str) -> String {
    let flat = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match flat.char_indices().nth(SNIPPET) {
        Some((at, _)) => format!("{}…", flat[..at].trim_end()),
        None => flat,
    }
}

impl MailApp {
    /// Runs a notes job in the background, the view busy meanwhile; its
    /// text is the notice shown when done, its error the view's.
    fn notes_run(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<String> + Send + 'static,
    ) {
        if self.notes.busy {
            return;
        }
        self.notes.busy = true;
        self.notes.error = None;
        self.task(cx, job, |this, result, cx| {
            this.notes.busy = false;
            match result {
                Ok(done) if done.is_empty() => {}
                Ok(done) => this.notice(done, false, cx),
                Err(e) => this.notes.error = Some(format!("{e:#}")),
            }
            cx.notify();
        });
    }

    /// Writes notes changed here to their servers, quietly, after a change.
    fn push_notes_quietly(&mut self, cx: &mut Context<Self>) {
        self.task(cx, |b| b.sync_notes(), |_, _, cx| cx.notify());
    }

    /// Reads the notebooks on servers again, quietly (opening the view).
    pub(super) fn sync_notes_quietly(&mut self, cx: &mut Context<Self>) {
        self.task(cx, |b| b.sync_notes_due(), |_, _, cx| cx.notify());
    }

    /// Now and then: notes on messages shared with the accounts' other
    /// computers (each account's list when it's time), and the notebooks
    /// on servers read again when it's time.
    pub(super) fn share_notes(&mut self, cx: &mut Context<Self>) {
        if self
            .notes
            .shared
            .is_some_and(|at| at.elapsed() < SHARE_EVERY)
        {
            return;
        }
        self.notes.shared = Some(Instant::now());
        let accounts: Vec<Account> = self
            .accounts
            .iter()
            .filter(|a| !self.account_blocked(&a.id))
            .cloned()
            .collect();
        self.task(
            cx,
            move |b| {
                let mut changed = false;
                for a in &accounts {
                    changed |= b.share_message_notes(a, false).unwrap_or(false);
                    // Pins Picacho keeps, shared the same way; the window
                    // reads them again when they changed (`pins_revision`).
                    let _ = b.share_pins(a, false);
                }
                let read = b.sync_notes_due().unwrap_or(false);
                Ok((changed, read))
            },
            |this, result: anyhow::Result<(bool, bool)>, cx| {
                if let Ok((changed, read)) = result {
                    if changed {
                        this.reread_message_notes();
                    }
                    if this.org.overlay.pins.stale() {
                        this.reload_pins(cx);
                    }
                    if changed || read {
                        cx.notify();
                    }
                }
            },
        );
    }

    pub(super) fn notes_action(
        &mut self,
        action: NoteAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            NoteAction::Notebook(nb) => self.notes.notebook = nb,
            NoteAction::New => {
                Self::set(&self.notes.title, "", w, cx);
                Self::set(&self.notes.body, "", w, cx);
                Self::set(&self.notes.tags, "", w, cx);
                self.notes.url.clear();
                // In the notebook shown, where it takes notes.
                self.notes.target = self
                    .notes
                    .notebook
                    .clone()
                    .filter(|id| self.backend.notebook(id).is_some_and(|nb| nb.writable))
                    .unwrap_or_else(|| self.backend.default_notebook());
                self.notes.error = None;
                self.notes.editing = Some(NoteEditing::New);
            }
            NoteAction::Edit(notebook, uid) => {
                let Some(n) = self.backend.user_note(&notebook, &uid) else {
                    return;
                };
                Self::set(&self.notes.title, n.journal.summary.clone(), w, cx);
                Self::set(&self.notes.body, n.journal.description.clone(), w, cx);
                Self::set(&self.notes.tags, n.journal.categories.join(", "), w, cx);
                self.notes.url = n.journal.url.clone();
                self.notes.target = notebook.clone();
                self.notes.error = None;
                self.notes.editing = Some(NoteEditing::Note(notebook, uid));
            }
            NoteAction::Target(id) => self.notes.target = id,
            NoteAction::Cancel => {
                self.notes.editing = None;
                self.notes.error = None;
            }
            NoteAction::Save => {
                let Some(editing) = self.notes.editing.clone() else {
                    return;
                };
                let draft = NoteDraft {
                    title: Self::value(&self.notes.title, cx),
                    body: Self::value(&self.notes.body, cx),
                    tags: tags_of(&Self::value(&self.notes.tags, cx)),
                    url: self.notes.url.clone(),
                    notebook: self.notes.target.clone(),
                };
                // Kept here at once; written to its server after.
                let saved = match &editing {
                    NoteEditing::New => self.backend.add_user_note(&draft),
                    NoteEditing::Note(nb, uid) => self.backend.edit_user_note(nb, uid, &draft),
                };
                match saved {
                    Ok(n) => {
                        self.notes.editing = None;
                        self.notes.error = None;
                        if n.waiting {
                            self.push_notes_quietly(cx);
                        }
                    }
                    Err(e) => self.notes.error = Some(format!("{e:#}")),
                }
            }
            NoteAction::Delete(notebook, uid) => {
                if self.notes.editing == Some(NoteEditing::Note(notebook.clone(), uid.clone())) {
                    self.notes.editing = None;
                }
                match self.backend.delete_user_note(&notebook, &uid) {
                    Ok(()) => {
                        self.notice(t!("notes-deleted"), false, cx);
                        if self
                            .backend
                            .notebook(&notebook)
                            .is_some_and(|nb| !nb.local())
                        {
                            self.push_notes_quietly(cx);
                        }
                    }
                    Err(e) => self.notes.error = Some(format!("{e:#}")),
                }
            }
            NoteAction::OpenLink(url) => {
                if url.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("mid:")) {
                    self.app_view = None;
                }
                self.open_email_link(url, cx);
            }
            NoteAction::FromMail(id, selection) => self.add_mail_note(id, selection, cx),
            NoteAction::Sync => {
                self.notes_run(cx, |b| {
                    let n = b.sync_notes()?;
                    Ok(t!("notes-read", n = n))
                });
            }
            NoteAction::NewNotebook => {
                let source = self
                    .notes
                    .notebook
                    .as_ref()
                    .and_then(|id| self.backend.notebook(id))
                    .map_or_else(|| LOCAL_SOURCE.to_owned(), |nb| nb.source);
                Self::set(&self.notes.notebook_name, "", w, cx);
                self.notes.error = None;
                self.notes.naming = Some(NotebookNaming::New(source));
            }
            NoteAction::NotebookSource(id) => {
                if matches!(self.notes.naming, Some(NotebookNaming::New(_))) {
                    self.notes.naming = Some(NotebookNaming::New(id));
                }
            }
            NoteAction::RenameNotebook(id) => {
                let name = self
                    .backend
                    .notebook(&id)
                    .map(|nb| nb.name)
                    .unwrap_or_default();
                Self::set(&self.notes.notebook_name, name, w, cx);
                self.notes.error = None;
                self.notes.naming = Some(NotebookNaming::Rename(id));
            }
            NoteAction::CancelNotebook => {
                self.notes.naming = None;
                self.notes.error = None;
            }
            NoteAction::SaveNotebook => {
                let Some(naming) = self.notes.naming.clone() else {
                    return;
                };
                let name = Self::value(&self.notes.notebook_name, cx).trim().to_owned();
                if name.is_empty() {
                    self.notes.error = Some(t!("manage-journal-give-the-notebook-a-name").into());
                    cx.notify();
                    return;
                }
                self.notes.naming = None;
                self.notes_run(cx, move |b| match naming {
                    NotebookNaming::New(source) => {
                        let made = b.create_notebook(&source, &name)?;
                        Ok(t!("notes-notebook-made", name = made.name))
                    }
                    NotebookNaming::Rename(id) => {
                        b.rename_notebook(&id, &name)?;
                        Ok(t!("notes-notebook-renamed", name = name))
                    }
                });
            }
            NoteAction::DeleteNotebook(id) => {
                if self.notes.notebook.as_ref() == Some(&id) {
                    self.notes.notebook = None;
                }
                if self.notes.naming == Some(NotebookNaming::Rename(id.clone())) {
                    self.notes.naming = None;
                }
                self.notes_run(cx, move |b| {
                    b.delete_notebook(&id)
                        .map(|()| t!("notes-notebook-deleted").into())
                });
            }
            NoteAction::DefaultNotebook(id) => {
                if let Err(e) = self.backend.set_default_notebook(&id) {
                    self.notes.error = Some(format!("{e:#}"));
                }
            }
            NoteAction::ShareMessageNotes(on) => {
                if let Err(e) = self.backend.set_message_notes_shared(on) {
                    self.notes.error = Some(format!("{e:#}"));
                } else if on {
                    // Shared at the next look.
                    self.notes.shared = None;
                }
            }
        }
        cx.notify();
    }

    /// "Add to Notes": a note about message `id` at once, where new notes
    /// go, linking back to it; the text chosen in it in its text.
    pub(super) fn add_mail_note(
        &mut self,
        id: String,
        selection: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(m) = self.messages.iter().find(|m| m.id == id) else {
            return;
        };
        let draft = NoteDraft::from_mail(m, selection.as_deref());
        self.menu = None;
        match self.backend.add_user_note(&draft) {
            Ok(n) => {
                self.notice_undo(
                    t!("notes-added-to-notes", title = n.title()),
                    Undo::NoteAdded(n.notebook.clone(), n.journal.uid.clone()),
                    cx,
                );
                if n.waiting {
                    self.push_notes_quietly(cx);
                }
            }
            Err(e) => self.notice(format!("{e:#}"), true, cx),
        }
    }

    /// Takes back a note just added (Undo).
    pub(super) fn remove_added_note(
        &mut self,
        notebook: String,
        uid: String,
        cx: &mut Context<Self>,
    ) {
        match self.backend.delete_user_note(&notebook, &uid) {
            Ok(()) => {
                if self
                    .backend
                    .notebook(&notebook)
                    .is_some_and(|nb| !nb.local())
                {
                    self.push_notes_quietly(cx);
                }
            }
            Err(e) => self.notice(format!("{e:#}"), true, cx),
        }
        cx.notify();
    }

    /// The notebooks and notes to show, read again only when they changed.
    fn notes_shown(&self) -> std::rc::Rc<Shown> {
        let key = (
            crate::manage::store::journal_revision(),
            self.backend.store.preference_revision(),
        );
        if let Some(shown) = self.notes.cache.borrow().as_ref().filter(|s| s.key == key) {
            return shown.clone();
        }
        let notes = self
            .backend
            .user_notes(None)
            .into_iter()
            .map(|mut n| {
                // What other apps wrote isn't shown: not kept twice.
                n.journal.source = String::new();
                let text = n.search_text();
                (n, text)
            })
            .collect();
        let shown = std::rc::Rc::new(Shown {
            key,
            books: self.backend.notebooks(),
            notes,
        });
        *self.notes.cache.borrow_mut() = Some(shown.clone());
        shown
    }

    /// The Notes view's page: notebooks to choose from, the editor, the
    /// notes found, and whether notes on messages are shared.
    pub(super) fn notes_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let act = |a: NoteAction| Action::Notes(a);
        let busy = self.notes.busy;
        let data = self.notes_shown();
        let books = &data.books;
        let default = self.backend.default_notebook();
        let shown = self
            .notes
            .notebook
            .as_ref()
            .and_then(|id| books.iter().find(|nb| &nb.id == id))
            .cloned();
        let name_of = |id: &str| {
            books
                .iter()
                .find(|nb| nb.id == id)
                .map(|nb| nb.name.clone())
                .unwrap_or_default()
        };
        let words = Self::value(&self.notes.search, cx);
        let found: Vec<&UserNote> = data
            .notes
            .iter()
            .filter(|(n, _)| shown.as_ref().is_none_or(|nb| nb.id == n.notebook))
            .filter(|(_, text)| model::has_words(text, &words))
            .map(|(n, _)| n)
            .collect();
        let total = found.len();

        // The page's title, and where.
        let title = shown
            .as_ref()
            .map_or_else(|| t!("notes-all-notes").to_owned(), |nb| nb.name.clone());
        let within = shown.as_ref().map(|nb| self.backend.notebook_place(nb));
        let header = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x_3()
            .gap_y_2()
            .child(
                div()
                    .flex_1()
                    .min_w(px(200.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .id("notes-title")
                            .debug_selector(|| "notes-title".into())
                            .role(Role::Heading)
                            .text_size(c.ts(22.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .children(within.map(|w| {
                        div()
                            .text_size(c.ts(12.5))
                            .text_color(rgb(c.muted))
                            .child(w)
                    })),
            )
            .child(
                self.icon_action(
                    "notes-sync",
                    if busy {
                        t!("notes-reading")
                    } else {
                        t!("notes-read-now")
                    },
                    "refresh",
                    act(NoteAction::Sync),
                    cx,
                )
                .when(busy, |d| d.opacity(0.6)),
            )
            // Beside the page's other actions, as Contacts' and Tasks' are.
            .child(
                self.icon_action(
                    "notes-new-notebook",
                    t!("notes-new-notebook"),
                    "book-plus",
                    act(NoteAction::NewNotebook),
                    cx,
                )
                .when(
                    matches!(self.notes.naming, Some(NotebookNaming::New(_))),
                    |d| d.bg(rgb(c.soft)),
                ),
            )
            .child(self.button(
                "notes-new",
                t!("notes-new-note"),
                "plus",
                act(NoteAction::New),
                true,
                cx,
            ));

        // Notebooks, as chips.
        let chip = |id: String, label: String, on: bool, action: NoteAction| {
            let selector = id.clone();
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector)
                .role(Role::Button)
                .aria_label(label.clone())
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                .px_3()
                .h(px(if self.mobile.on { 34. } else { 26. }))
                .flex()
                .items_center()
                .rounded_full()
                .cursor_pointer()
                .text_size(c.ts(12.))
                .bg(rgb(if on { c.soft } else { c.bg }))
                .text_color(rgb(if on { c.accent } else { c.muted }))
                .when(on, |d| d.font_weight(FontWeight::MEDIUM))
                .hover(move |s| s.text_color(rgb(c.text)))
                .child(label)
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Notes(action.clone()), w, cx)
                }))
        };
        let mut chips = div().flex().flex_wrap().gap_1().items_center().child(chip(
            "notes-notebook-all".into(),
            t!("notes-all-notebooks").into(),
            self.notes.notebook.is_none(),
            NoteAction::Notebook(None),
        ));
        for (i, nb) in books.iter().enumerate() {
            let label = if nb.id == default {
                format!("★ {}", nb.name)
            } else {
                nb.name.clone()
            };
            chips = chips.child(chip(
                format!("notes-notebook-{i}"),
                label,
                self.notes.notebook.as_deref() == Some(nb.id.as_str()),
                NoteAction::Notebook(Some(nb.id.clone())),
            ));
        }
        // The notebook shown: made the default, renamed, deleted.
        let mut tools: Vec<Stateful<Div>> = Vec::new();
        if let Some(nb) = &shown {
            if nb.writable && nb.id != default {
                tools.push(self.link(
                    "notes-make-default",
                    t!("notes-make-default-notebook"),
                    act(NoteAction::DefaultNotebook(nb.id.clone())),
                    cx,
                ));
            }
            if nb.writable {
                tools.push(self.link(
                    "notes-rename-notebook",
                    t!("notes-rename-notebook"),
                    act(NoteAction::RenameNotebook(nb.id.clone())),
                    cx,
                ));
            }
            if nb.id != model::DEFAULT_LOCAL && nb.writable {
                tools.push(
                    self.link(
                        "notes-delete-notebook",
                        t!("notes-delete-notebook"),
                        Self::ask(
                            t!("notes-delete-notebook-title"),
                            t!("notes-delete-notebook-body", name = Self::named(&nb.name)),
                            t!("notes-delete"),
                            act(NoteAction::DeleteNotebook(nb.id.clone())),
                        ),
                        cx,
                    )
                    .text_color(rgb(c.danger)),
                );
            }
        }
        let chips = chips.children(tools);

        // The notebook being named, and for a new one where it goes.
        let naming = self.notes.naming.clone().map(|naming| {
            let heading = match &naming {
                NotebookNaming::New(_) => t!("notes-new-notebook"),
                NotebookNaming::Rename(_) => t!("notes-rename-notebook"),
            };
            let sources = match &naming {
                NotebookNaming::New(chosen) => {
                    let sources = self.backend.notebook_sources();
                    (sources.len() > 1).then(|| {
                        self.dropdown(
                            "notes-notebook-source",
                            sources
                                .into_iter()
                                .map(|(id, label)| {
                                    let on = &id == chosen;
                                    (label, act(NoteAction::NotebookSource(id)), on)
                                })
                                .collect(),
                            cx,
                        )
                    })
                }
                NotebookNaming::Rename(_) => None,
            };
            div()
                .id("notes-notebook-naming")
                .debug_selector(|| "notes-notebook-naming".into())
                .role(Role::Group)
                .aria_label(heading)
                .p_3()
                .flex()
                .flex_col()
                .gap_3()
                .rounded(px(radius_lg()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .child(
                    div()
                        .text_size(c.ts(13.))
                        .font_weight(FontWeight::MEDIUM)
                        .child(heading),
                )
                .children(sources)
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("notes-notebook-name")
                                .debug_selector(|| "notes-notebook-name".into())
                                .flex_1()
                                .min_w(px(200.))
                                .child(field(Input::new(&self.notes.notebook_name), c, busy)),
                        )
                        .child(self.button(
                            "notes-notebook-cancel",
                            t!("notes-cancel"),
                            "",
                            act(NoteAction::CancelNotebook),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            "notes-notebook-save",
                            t!("notes-save"),
                            "check",
                            act(NoteAction::SaveNotebook),
                            true,
                            cx,
                        )),
                )
        });

        let error = self.notes.error.clone().map(|e| {
            div()
                .id("notes-error")
                .debug_selector(|| "notes-error".into())
                .px_3()
                .py_2()
                .rounded(px(radius_md()))
                .bg(rgb(c.soft))
                .text_size(c.ts(12.))
                .text_color(rgb(c.danger))
                .child(e)
        });

        let search = div()
            .id("notes-search")
            .debug_selector(|| "notes-search".into())
            .flex()
            .items_center()
            .gap_2()
            .child(icon_el("search", 15., c.muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(field(Input::new(&self.notes.search), c, false)),
            );

        let editor = self.notes.editing.clone().map(|editing| {
            let writable: Vec<&model::Notebook> = books.iter().filter(|nb| nb.writable).collect();
            let targets = (writable.len() > 1).then(|| {
                self.dropdown(
                    "notes-target",
                    writable
                        .iter()
                        .map(|nb| {
                            (
                                nb.name.clone(),
                                act(NoteAction::Target(nb.id.clone())),
                                nb.id == self.notes.target,
                            )
                        })
                        .collect(),
                    cx,
                )
            });
            let link = self.notes.url.clone();
            div()
                .id("notes-editor")
                .debug_selector(|| "notes-editor".into())
                .role(Role::Group)
                .aria_label(match editing {
                    NoteEditing::New => t!("notes-new-note"),
                    NoteEditing::Note(..) => t!("notes-edit-note"),
                })
                .p_3()
                .flex()
                .flex_col()
                .gap_3()
                .rounded(px(radius_lg()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .child(
                    div()
                        .id("notes-editor-title")
                        .debug_selector(|| "notes-editor-title".into())
                        .child(field(Input::new(&self.notes.title), c, false)),
                )
                .child(
                    div()
                        .id("notes-editor-body")
                        .debug_selector(|| "notes-editor-body".into())
                        .h(px(if self.mobile.on { 220. } else { 260. }))
                        .child(textarea_field(Textarea::new(&self.notes.body), c, false).h_full()),
                )
                .child(
                    div()
                        .id("notes-editor-tags")
                        .debug_selector(|| "notes-editor-tags".into())
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon_el("tags", 14., c.muted))
                        .child(div().flex_1().min_w_0().child(field(
                            Input::new(&self.notes.tags),
                            c,
                            false,
                        ))),
                )
                .children(targets)
                .when(!link.is_empty(), |d| {
                    d.child(div().flex().child(self.link(
                        "notes-editor-link",
                        t!("notes-open-the-email"),
                        act(NoteAction::OpenLink(link.clone())),
                        cx,
                    )))
                })
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .justify_end()
                        .gap_2()
                        .when_some(
                            match &editing {
                                NoteEditing::Note(nb, uid) => Some((nb.clone(), uid.clone())),
                                NoteEditing::New => None,
                            },
                            |d, (nb, uid)| {
                                d.child(self.button(
                                    "notes-editor-delete",
                                    t!("notes-delete"),
                                    "trash",
                                    act(NoteAction::Delete(nb, uid)),
                                    false,
                                    cx,
                                ))
                            },
                        )
                        .child(self.button(
                            "notes-editor-cancel",
                            t!("notes-cancel"),
                            "",
                            act(NoteAction::Cancel),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            "notes-editor-save",
                            t!("notes-save"),
                            "check",
                            act(NoteAction::Save),
                            true,
                            cx,
                        )),
                )
        });

        // The notes found.
        let mut list = div()
            .id("notes-list")
            .debug_selector(|| "notes-list".into())
            .role(Role::List)
            .flex()
            .flex_col()
            .gap_2();
        if found.is_empty() {
            list = list.child(
                div()
                    .py_6()
                    .text_size(c.ts(13.))
                    .text_color(rgb(c.muted))
                    .child(if words.trim().is_empty() {
                        t!("notes-no-notes-yet")
                    } else {
                        t!("notes-no-notes-found")
                    }),
            );
        }
        for (i, n) in found.iter().take(MOST_LISTED).enumerate() {
            let edit = NoteAction::Edit(n.notebook.clone(), n.journal.uid.clone());
            let when = chrono::DateTime::from_timestamp(n.changed(), 0)
                .filter(|_| n.changed() > 0)
                .map(|d| {
                    d.with_timezone(&chrono::Local)
                        .local(t!("dates-month-day-year"))
                })
                .unwrap_or_default();
            let mut meta = vec![when];
            if shown.is_none() {
                meta.push(name_of(&n.notebook));
            }
            if n.waiting {
                meta.push(t!("notes-not-yet-on-the-server").to_owned());
            }
            meta.retain(|m| !m.is_empty());
            let id = format!("notes-item-{i}");
            let selector = id.clone();
            let title = n.title();
            let link = (!n.journal.url.is_empty()).then(|| n.journal.url.clone());
            list = list.child(
                div()
                    .id(SharedString::from(id))
                    .debug_selector(move || selector)
                    .role(Role::ListItem)
                    .aria_label(title.clone())
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                    .px_3()
                    .py_2()
                    .flex()
                    .items_start()
                    .gap_3()
                    .rounded(px(radius_md()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .bg(rgb(c.bg))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.raised)))
                    .child(icon_el("sticky-note", 15., c.muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(c.ts(13.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate()
                                    .child(if title.is_empty() {
                                        t!("notes-untitled").to_owned()
                                    } else {
                                        title
                                    }),
                            )
                            .when(!n.journal.summary.trim().is_empty(), |d| {
                                let text = snippet(&n.journal.description);
                                d.when(!text.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .text_size(c.ts(12.5))
                                            .text_color(rgb(c.muted))
                                            .line_clamp(2)
                                            .child(text),
                                    )
                                })
                            })
                            .when(!n.journal.categories.is_empty(), |d| {
                                d.child(
                                    div().text_size(c.ts(11.5)).text_color(rgb(c.accent)).child(
                                        n.journal
                                            .categories
                                            .iter()
                                            .map(|t| format!("#{t}"))
                                            .collect::<Vec<_>>()
                                            .join(" "),
                                    ),
                                )
                            })
                            .child(
                                div()
                                    .text_size(c.ts(11.5))
                                    .text_color(rgb(c.muted))
                                    .child(meta.join(" · ")),
                            ),
                    )
                    .when_some(link, |d, url| {
                        d.child(self.icon_action(
                            format!("notes-item-{i}-link"),
                            t!("notes-open-the-email"),
                            "mail",
                            act(NoteAction::OpenLink(url)),
                            cx,
                        ))
                    })
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(Action::Notes(edit.clone()), w, cx)
                    })),
            );
        }
        if total > MOST_LISTED {
            list = list.child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("notes-more-notes", n = total - MOST_LISTED)),
            );
        }

        // Notes on messages: shared, or kept here alone.
        let sharing = self.switch_setting(
            t!("notes-share-message-notes"),
            t!("notes-share-message-notes-caption"),
            "notes-share-message-notes".into(),
            self.backend.message_notes_shared(),
            act(NoteAction::ShareMessageNotes(
                !self.backend.message_notes_shared(),
            )),
            cx,
        );

        div()
            .flex()
            .flex_col()
            .gap_5()
            .child(header)
            .child(chips)
            .children(naming)
            .children(error)
            .children(editor)
            .child(search)
            .child(list)
            .child(
                div()
                    .pt_4()
                    .border_t_1()
                    .border_color(rgb(c.border))
                    .child(sharing),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn tags_and_snippets_read_as_typed() {
        assert_eq!(tags_of(" #home, work ,, "), ["home", "work"]);
        assert_eq!(snippet("a\n\n b"), "a b");
        assert!(snippet(&"x ".repeat(400)).ends_with('…'));
    }
}
