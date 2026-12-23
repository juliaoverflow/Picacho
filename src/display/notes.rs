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
//! A note is written formatted (`rich_editor`) and kept as Markdown
//! (`manage::note_links`). It links to emails, events, tasks, contacts and
//! other notes, found by searching (`[[`, or the toolbar's Link To…); what
//! a note links to shows its notes in turn (backlinks): the event editor,
//! the task and contact editors, the reader, and other notes.
//!
//! What notes are and where they're kept is the backend's
//! (`manage::backend::journal`, `manage::backend::message_notes`).
use super::rich_editor::{Look, Mark, RichEditor, RichEvent, SlashCommand, SlashItem};
use super::*;
use crate::manage::backend::journal::{self as model, LOCAL_SOURCE, NoteDraft, UserNote};
use crate::manage::everywhere;
use crate::manage::note_links::{self as links, Linked};
use crate::manage::richtext::{ListKind, html as rhtml};
use std::time::Duration;
use web_time::Instant;

/// How often the window shares notes on messages and reads the notebooks
/// on servers (each decides itself whether it's time).
const SHARE_EVERY: Duration = Duration::from_secs(60);
/// The most notes listed at once: found by words beyond that.
const MOST_LISTED: usize = 500;
/// The most characters of a note's text shown in the list.
const SNIPPET: usize = 220;
/// The most notes listed as linking to something.
const MOST_BACKLINKS: usize = 20;
/// How long typing pauses before Link To… searches.
const LINK_PAUSE: Duration = Duration::from_millis(150);
/// A repeating note's entries listed: the last ones up to now, and the
/// next ones.
const SHOWN_ENTRIES_BEFORE: usize = 6;
const SHOWN_ENTRIES_AFTER: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum NoteAction {
    /// Only this notebook's notes (its id), or every notebook's.
    Notebook(Option<String>),
    /// Opens the editor for a new note.
    New,
    /// Opens the editor on a note: (notebook, UID).
    Edit(String, String),
    /// Opens the editor on one entry of a repeating note: (notebook, UID,
    /// the entry's RECURRENCE-ID).
    EditEntry(String, String, i64),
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
    /// Formats the selection in the editor.
    Format(NoteFormat),
    /// Opens the search for something to link to (Link To…), or closes it.
    LinkTo(bool),
    /// Links what that search found at this place, at the caret.
    PickLink(usize),
    /// Opens the Notes view on a note: (notebook, UID).
    Open(String, String),
    /// A new note about something, linking to it.
    NewAbout(About),
    /// Opens the note with this title (`[[Title]]`), or starts one.
    OpenTitled(String),
}

/// The formatting the note editor's toolbar offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum NoteFormat {
    Bold,
    Italic,
    Strike,
    Code,
    Heading,
    Bullets,
    Numbers,
    Quote,
}

/// What a new note is about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum About {
    /// An event (its UID), or one repeat of it (its original start).
    Event(String, Option<i64>),
    Task(String),
    Contact(String),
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
    /// One entry of a repeating note: (notebook, UID, its RECURRENCE-ID).
    Entry(String, String, i64),
}

pub(super) struct NotesView {
    pub(super) notebook: Option<String>,
    pub(super) search: Entity<InputState>,
    pub(super) title: Entity<InputState>,
    /// The note's text, formatted.
    pub(super) editor: Entity<RichEditor>,
    /// Its Markdown as opened, kept as it was unless the text is changed
    /// (`loaded`, the editor's revision then).
    original: String,
    loaded: u64,
    /// The title and tags as opened, to tell whether they changed.
    loaded_title: String,
    loaded_tags: String,
    pub(super) tags: Entity<InputState>,
    /// Link To…: its field, whether it's open, what it found and for which
    /// search.
    pub(super) link_input: Entity<InputState>,
    pub(super) linking: bool,
    pub(super) link_found: Option<std::rc::Rc<everywhere::Found>>,
    link_search: u64,
    pub(super) editing: Option<NoteEditing>,
    /// The rule and entries of the repeating note being edited, read when
    /// it opened (`Backend::note_entries`).
    pub(super) entries: Option<(String, Vec<model::NoteEntry>)>,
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
pub(super) struct Shown {
    key: (u64, u64),
    books: Vec<model::Notebook>,
    notes: Vec<(UserNote, String)>,
    /// Which notes link to what.
    pub(super) index: links::Index,
}

impl NotesView {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            notebook: None,
            search: input(t!("notes-find"), false, window, cx),
            title: input(t!("notes-title"), false, window, cx),
            editor: cx.new(|cx| {
                let mut r = RichEditor::new(
                    crate::manage::richtext::Doc::empty(),
                    t!("notes-write-here"),
                    // Set from the theme each time a note opens.
                    Look {
                        text: 0x1f2328,
                        muted: 0x6b7280,
                        accent: 0x2563eb,
                        border: 0xd0d7de,
                        soft: 0xeef2ff,
                        surface: 0xffffff,
                        danger: 0xd1242f,
                        dark: false,
                        size: 14.,
                    },
                    cx,
                );
                r.composer_entries = false;
                r.wiki_links = true;
                r.opens_links = true;
                r.slash_extra = vec![SlashItem {
                    command: SlashCommand::LinkTo,
                    label: t!("notes-link-to").to_owned(),
                    detail: t!("notes-link-to-detail").to_owned(),
                    icon: "link",
                    words: "link mention email event task contact note [[".into(),
                }];
                r
            }),
            original: String::new(),
            loaded: 0,
            loaded_title: String::new(),
            loaded_tags: String::new(),
            tags: input(t!("notes-tags-placeholder"), false, window, cx),
            link_input: input(t!("notes-link-to-placeholder"), false, window, cx),
            linking: false,
            link_found: None,
            link_search: 0,
            editing: None,
            entries: None,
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
    pub(super) fn lines(&self) -> [&Entity<InputState>; 5] {
        [
            &self.search,
            &self.title,
            &self.tags,
            &self.notebook_name,
            &self.link_input,
        ]
    }
}

/// Tags as typed in one field: split at commas, a `#` before each allowed.
fn tags_of(text: &str) -> Vec<String> {
    text.split(',')
        .map(|t| t.trim().trim_start_matches('#').trim().to_owned())
        .filter(|t| !t.is_empty())
        .collect()
}

/// The start of a note's text, on one line, for the list: its words,
/// without their Markdown.
fn snippet(text: &str) -> String {
    let flat = links::plain(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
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
                    // Team inboxes' internal notes, where kept as a list.
                    let _ = b.share_team_notes(a);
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
                self.keep_open_note(w, cx);
                Self::set(&self.notes.title, "", w, cx);
                self.load_note_text(String::new(), cx);
                Self::set(&self.notes.tags, "", w, cx);
                self.notes.loaded_title.clear();
                self.notes.loaded_tags.clear();
                self.notes.url.clear();
                // In the notebook shown, where it takes notes.
                self.notes.target = self
                    .notes
                    .notebook
                    .clone()
                    .filter(|id| self.backend.notebook(id).is_some_and(|nb| nb.writable))
                    .unwrap_or_else(|| self.backend.default_notebook());
                self.notes.error = None;
                self.notes.entries = None;
                self.notes.editing = Some(NoteEditing::New);
            }
            NoteAction::Edit(notebook, uid) => {
                if self.notes.editing != Some(NoteEditing::Note(notebook.clone(), uid.clone())) {
                    self.keep_open_note(w, cx);
                }
                let Some(n) = self.backend.user_note(&notebook, &uid) else {
                    return;
                };
                Self::set(&self.notes.title, n.journal.summary.clone(), w, cx);
                self.load_note_text(n.journal.description.clone(), cx);
                let tags = n.journal.categories.join(", ");
                Self::set(&self.notes.tags, tags.clone(), w, cx);
                self.notes.loaded_title = n.journal.summary.clone();
                self.notes.loaded_tags = tags;
                self.notes.url = n.journal.url.clone();
                self.notes.target = notebook.clone();
                self.notes.error = None;
                self.notes.entries = crate::manage::backend::Backend::note_entries(
                    &n,
                    chrono::Utc::now().timestamp(),
                );
                self.notes.editing = Some(NoteEditing::Note(notebook, uid));
            }
            NoteAction::EditEntry(notebook, uid, at) => {
                if self.notes.editing != Some(NoteEditing::Entry(notebook.clone(), uid.clone(), at))
                {
                    self.keep_open_note(w, cx);
                }
                let Some(n) = self.backend.user_note(&notebook, &uid) else {
                    return;
                };
                let entries = crate::manage::backend::Backend::note_entries(
                    &n,
                    chrono::Utc::now().timestamp(),
                );
                let Some(entry) = entries
                    .as_ref()
                    .and_then(|(_, all)| all.iter().find(|e| e.at == at))
                    .cloned()
                else {
                    return;
                };
                Self::set(&self.notes.title, entry.summary.clone(), w, cx);
                self.load_note_text(entry.description.clone(), cx);
                // An entry's tags, link and notebook are the note's.
                let tags = n.journal.categories.join(", ");
                Self::set(&self.notes.tags, tags.clone(), w, cx);
                self.notes.loaded_title = entry.summary;
                self.notes.loaded_tags = tags;
                self.notes.url = n.journal.url.clone();
                self.notes.target = notebook.clone();
                self.notes.error = None;
                self.notes.entries = entries;
                self.notes.editing = Some(NoteEditing::Entry(notebook, uid, at));
            }
            NoteAction::Target(id) => self.notes.target = id,
            NoteAction::Cancel => {
                self.notes.editing = None;
                self.notes.linking = false;
                self.notes.error = None;
            }
            NoteAction::Save => {
                let Some(editing) = self.notes.editing.clone() else {
                    return;
                };
                let draft = NoteDraft {
                    title: Self::value(&self.notes.title, cx),
                    body: self.note_text(cx),
                    tags: tags_of(&Self::value(&self.notes.tags, cx)),
                    url: self.notes.url.clone(),
                    notebook: self.notes.target.clone(),
                };
                // Kept here at once; written to its server after.
                let saved = match &editing {
                    NoteEditing::New => self.backend.add_user_note(&draft),
                    NoteEditing::Note(nb, uid) => self.backend.edit_user_note(nb, uid, &draft),
                    NoteEditing::Entry(nb, uid, at) => {
                        self.backend.edit_note_entry(nb, uid, *at, &draft)
                    }
                };
                match saved {
                    Ok(n) => {
                        self.notes.editing = None;
                        self.notes.linking = false;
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
            NoteAction::OpenLink(url) => self.open_note_link(url, w, cx),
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
            NoteAction::Format(f) => {
                self.notes.editor.update(cx, |r, cx| {
                    match f {
                        NoteFormat::Bold => r.toggle_mark(Mark::Bold, Some(w), cx),
                        NoteFormat::Italic => r.toggle_mark(Mark::Italic, Some(w), cx),
                        NoteFormat::Strike => r.toggle_mark(Mark::Strike, Some(w), cx),
                        NoteFormat::Code => r.toggle_mark(Mark::Code, Some(w), cx),
                        NoteFormat::Heading => r.toggle_heading(Some(w), cx),
                        NoteFormat::Bullets => r.toggle_list(ListKind::Bullets, Some(w), cx),
                        NoteFormat::Numbers => r.toggle_list(ListKind::Numbers, Some(w), cx),
                        NoteFormat::Quote => r.toggle_quote(Some(w), cx),
                    }
                    r.focus(w, cx);
                });
            }
            NoteAction::LinkTo(open) => {
                self.notes.linking = open && self.notes.editing.is_some();
                if self.notes.linking {
                    Self::set(&self.notes.link_input, "", w, cx);
                    self.notes.link_found = None;
                    self.notes.link_input.update(cx, |s, cx| s.focus(w, cx));
                } else {
                    self.notes.editor.update(cx, |r, cx| r.focus(w, cx));
                }
            }
            NoteAction::PickLink(i) => {
                let hit = self
                    .notes
                    .link_found
                    .as_ref()
                    .and_then(|f| f.hits.get(i))
                    .filter(|h| !h.url.is_empty())
                    .map(|h| (h.title.text.clone(), h.url.clone()));
                self.notes.linking = false;
                if let Some((label, url)) = hit {
                    self.notes.editor.update(cx, |r, cx| {
                        r.insert_linked(&label, &url, Some(w), cx);
                        r.focus(w, cx);
                    });
                }
            }
            NoteAction::Open(notebook, uid) => {
                use super::calendar_views::{AppView, CalAction};
                self.handle(Action::CancelEventEdit, w, cx);
                self.contact_editing = None;
                self.tasks.editing = None;
                let open = CalAction::Open(AppView::Notes);
                if self.mobile.on {
                    self.mobile_push(Action::Calendar(open), w, cx);
                } else if self.app_view != Some(AppView::Notes) {
                    self.cal_action(open, w, cx);
                }
                self.notes_action(NoteAction::Edit(notebook, uid), w, cx);
            }
            NoteAction::NewAbout(about) => self.new_note_about(about, w, cx),
            NoteAction::OpenTitled(title) => self.open_titled(title, w, cx),
        }
        cx.notify();
    }

    /// Saves the note being edited before another takes its place, where
    /// something in it changed (a link followed from it, another note
    /// opened); one that can't be saved (empty) is let go.
    fn keep_open_note(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.notes.editing.is_none() {
            return;
        }
        let changed = self.notes.editor.read(cx).revision != self.notes.loaded
            || Self::value(&self.notes.title, cx) != self.notes.loaded_title
            || Self::value(&self.notes.tags, cx) != self.notes.loaded_tags;
        if changed {
            self.notes_action(NoteAction::Save, w, cx);
        }
        self.notes.editing = None;
        self.notes.error = None;
    }

    /// Puts `markdown` in the editor, as a note's text opened.
    fn load_note_text(&mut self, markdown: String, cx: &mut Context<Self>) {
        let doc = if markdown.trim().is_empty() {
            crate::manage::richtext::Doc::empty()
        } else {
            rhtml::parse(&links::to_html(&markdown), false)
        };
        let look = composer::look_of(self.colors(), self.mobile.on);
        let loaded = self.notes.editor.update(cx, |r, cx| {
            r.look = look;
            r.set_doc(doc, cx);
            r.revision
        });
        self.notes.loaded = loaded;
        self.notes.original = markdown;
        self.notes.linking = false;
    }

    /// The edited note's text as Markdown: as it was opened, unless changed.
    pub(super) fn note_text(&self, cx: &App) -> String {
        let r = self.notes.editor.read(cx);
        if r.revision == self.notes.loaded {
            return self.notes.original.clone();
        }
        links::from_html(&r.html())
    }

    /// What the note editor tells the view: a link to search for, today's
    /// date or the time to write.
    pub(super) fn note_editor_event(
        &mut self,
        event: &RichEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            RichEvent::Slash(SlashCommand::LinkTo) => {
                self.notes_action(NoteAction::LinkTo(true), w, cx)
            }
            RichEvent::OpenLink(url) => self.notes_action(NoteAction::OpenLink(url.clone()), w, cx),
            RichEvent::Slash(SlashCommand::Date) | RichEvent::Slash(SlashCommand::Time) => {
                let now = chrono::Local::now();
                let text = if matches!(event, RichEvent::Slash(SlashCommand::Date)) {
                    now.local(t!("dates-month-day-year"))
                } else {
                    now.local(t!("dates-time"))
                };
                self.notes
                    .editor
                    .update(cx, |r, cx| r.insert_text(&text, Some(w), cx));
            }
            _ => cx.notify(),
        }
    }

    /// Link To…'s field changed: searched once typing pauses; Return links
    /// the first found.
    pub(super) fn link_input_event(
        &mut self,
        event: &InputEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                self.notes.link_search += 1;
                let generation = self.notes.link_search;
                let query = Self::value(&self.notes.link_input, cx);
                if query.trim().is_empty() {
                    self.notes.link_found = None;
                    cx.notify();
                    return;
                }
                let backend = self.backend.clone();
                let accounts = self.everywhere_accounts();
                cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(LINK_PAUSE).await;
                    let stale = this
                        .update(cx, |this, _| this.notes.link_search != generation)
                        .unwrap_or(true);
                    if stale {
                        return;
                    }
                    let found = cx
                        .background_executor()
                        .spawn(async move {
                            let mut scope = everywhere::Scope::new(5);
                            scope.accounts = Some(accounts);
                            everywhere::search(&backend, &query, &scope)
                        })
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        if this.notes.link_search == generation {
                            this.notes.link_found = found.ok().map(|mut f| {
                                f.hits.retain(|h| !h.url.is_empty());
                                std::rc::Rc::new(f)
                            });
                            cx.notify();
                        }
                    });
                })
                .detach();
            }
            InputEvent::PressEnter { .. } => {
                self.notes_action(NoteAction::PickLink(0), w, cx);
            }
            _ => {}
        }
    }

    /// Opens what a note links to: an email, event, task, contact or note
    /// here, other addresses as links in mail open.
    pub(super) fn open_note_link(&mut self, url: String, w: &mut Window, cx: &mut Context<Self>) {
        let Some((to, occurrence)) = links::parse_url(&url) else {
            self.open_email_link(url, cx);
            return;
        };
        let target = match to {
            Linked::Mail(_) => {
                self.app_view = None;
                self.open_email_link(url, cx);
                return;
            }
            Linked::Event(uid) => {
                let Some((start, all_day)) = self.event_time(&uid, occurrence) else {
                    self.notice(t!("notes-link-gone"), true, cx);
                    return;
                };
                everywhere::Target::Event {
                    uid,
                    start,
                    all_day,
                    occurrence,
                }
            }
            Linked::Task(uid) => everywhere::Target::Task { uid },
            Linked::Contact(uid) => everywhere::Target::Contact { uid },
            Linked::Address(address) => {
                let card = self
                    .backend
                    .contacts()
                    .into_iter()
                    .find(|c| c.emails.iter().any(|e| e.eq_ignore_ascii_case(&address)));
                match card {
                    Some(c) => everywhere::Target::Contact { uid: c.uid },
                    None => {
                        self.handle(Action::ComposeTo(address), w, cx);
                        return;
                    }
                }
            }
            Linked::Titled(title) => {
                self.open_titled(title, w, cx);
                return;
            }
            Linked::Note(uid) => {
                let found = self
                    .notes_shown()
                    .index
                    .note(&uid)
                    .map(|n| n.notebook.clone());
                match found {
                    Some(notebook) => everywhere::Target::Note { notebook, uid },
                    None => {
                        self.notice(t!("notes-link-gone"), true, cx);
                        return;
                    }
                }
            }
        };
        self.open_found(target, w, cx);
    }

    /// Opens the note titled `title` (`[[Title]]`), or starts one so titled.
    fn open_titled(&mut self, title: String, w: &mut Window, cx: &mut Context<Self>) {
        let found = self
            .notes_shown()
            .index
            .titled(&title)
            .map(|n| (n.notebook.clone(), n.uid.clone()));
        match found {
            Some((notebook, uid)) => self.notes_action(NoteAction::Open(notebook, uid), w, cx),
            None => self.open_note_draft(
                NoteDraft {
                    title,
                    ..Default::default()
                },
                w,
                cx,
            ),
        }
    }

    /// When event `uid` happens (the repeat starting at `occurrence`, else
    /// its next time), and whether all day.
    fn event_time(&self, uid: &str, occurrence: Option<i64>) -> Option<(i64, bool)> {
        let events = self.backend.cached_events();
        let s = events
            .iter()
            .find(|s| s.event.uid == uid && !s.event.task)?;
        if let Some(at) = occurrence {
            return Some((at, s.event.all_day));
        }
        let now = chrono::Utc::now().timestamp();
        let repeats = !s.event.recurrence.trim().is_empty() || !s.event.rdates.is_empty();
        if repeats {
            let times =
                crate::sync::ical::occurrences(&s.event, &s.overrides, now, now + 400 * 86_400);
            if let Some(o) = times.first() {
                return Some((o.start, o.all_day));
            }
        }
        Some((s.event.start, s.event.all_day))
    }

    /// A new note about an event, task or contact, opened in the Notes
    /// view: named after it, linking to it, and for an event the emails
    /// about it (its invitations' threads) linked too.
    fn new_note_about(&mut self, about: About, w: &mut Window, cx: &mut Context<Self>) {
        let notebook = self.backend.default_notebook();
        let draft = match &about {
            About::Event(uid, occurrence) => {
                let events = self.backend.cached_events();
                let Some(s) = events.iter().find(|s| &s.event.uid == uid) else {
                    return;
                };
                let summary = s.event.summary.trim().to_owned();
                let at = occurrence.unwrap_or(s.event.start);
                let day = chrono::DateTime::from_timestamp(at, 0)
                    .map(|d| {
                        if s.event.all_day {
                            d.date_naive().local(t!("dates-month-day-year"))
                        } else {
                            d.with_timezone(&chrono::Local)
                                .local(t!("dates-month-day-year"))
                        }
                    })
                    .unwrap_or_default();
                let title = t!("notes-about-event", event = summary.clone(), day = day);
                let url = links::event_url(uid, *occurrence);
                let uid = uid.clone();
                // Its emails are found in the index, off the window's thread.
                let backend = self.backend.clone();
                cx.spawn_in(w, async move |this, cx| {
                    let related = cx
                        .background_executor()
                        .spawn(async move { links::event_mail(&backend, &uid) })
                        .await;
                    let _ = this.update_in(cx, |this, w, cx| {
                        let d = links::draft_about(&title, &summary, &url, &related, &notebook);
                        this.open_note_draft(d, w, cx);
                    });
                })
                .detach();
                return;
            }
            About::Task(uid) => {
                let tasks = self.backend.cached_tasks();
                let Some(s) = tasks.iter().find(|s| &s.event.uid == uid) else {
                    return;
                };
                let summary = s.event.summary.trim().to_owned();
                links::draft_about(&summary, &summary, &links::task_url(uid), &[], &notebook)
            }
            About::Contact(uid) => {
                let Some(c) = self.backend.contacts().into_iter().find(|c| &c.uid == uid) else {
                    return;
                };
                let name = if c.name.trim().is_empty() {
                    c.emails.first().cloned().unwrap_or_default()
                } else {
                    c.name.trim().to_owned()
                };
                links::draft_about(&name, &name, &links::contact_url(uid), &[], &notebook)
            }
        };
        self.open_note_draft(draft, w, cx);
    }

    /// Opens the Notes view with `draft` in a new note's editor, unsaved.
    pub(super) fn open_note_draft(
        &mut self,
        draft: NoteDraft,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use super::calendar_views::{AppView, CalAction};
        self.handle(Action::CancelEventEdit, w, cx);
        self.contact_editing = None;
        self.tasks.editing = None;
        let open = CalAction::Open(AppView::Notes);
        if self.mobile.on {
            self.mobile_push(Action::Calendar(open), w, cx);
        } else if self.app_view != Some(AppView::Notes) {
            self.cal_action(open, w, cx);
        }
        self.notes_action(NoteAction::New, w, cx);
        Self::set(&self.notes.title, draft.title, w, cx);
        if !draft.notebook.is_empty() {
            self.notes.target = draft.notebook;
        }
        self.load_note_text(draft.body, cx);
        self.notes.editor.update(cx, |r, cx| {
            r.put_caret_near(usize::MAX, w, cx);
            r.focus(w, cx);
        });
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
        let Some(m) = self.messages.find(&id) else {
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
    pub(super) fn notes_shown(&self) -> std::rc::Rc<Shown> {
        let key = (
            crate::manage::store::journal_revision(),
            self.backend.store.preference_revision(),
        );
        if let Some(shown) = self.notes.cache.borrow().as_ref().filter(|s| s.key == key) {
            return shown.clone();
        }
        let all = self.backend.user_notes(None);
        let index = links::Index::build(&all);
        let notes = all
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
            index,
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
                    NoteEditing::Entry(..) => t!("notes-edit-entry"),
                })
                .p_3()
                .flex()
                .flex_col()
                .gap_3()
                .rounded(px(radius_lg()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .children(self.item_lock_note(super::event_server::Editor::Note))
                .child(
                    div()
                        .id("notes-editor-title")
                        .debug_selector(|| "notes-editor-title".into())
                        .child(field(Input::new(&self.notes.title), c, false)),
                )
                // The note's server's other notebooks: shown in, or copied to.
                .children(self.item_server_rows(super::event_server::Editor::Note, cx))
                .children(self.note_entries_row(&editing, cx))
                .child(self.note_toolbar(cx))
                .children(self.caret_link(cx))
                .children(self.link_picker(cx))
                .child(
                    div()
                        .id("notes-editor-body")
                        .debug_selector(|| "notes-editor-body".into())
                        .key_context("Composer")
                        .on_action(cx.listener(|this, _: &composer::Bold, w, cx| {
                            this.notes_action(NoteAction::Format(NoteFormat::Bold), w, cx)
                        }))
                        .on_action(cx.listener(|this, _: &composer::Italic, w, cx| {
                            this.notes_action(NoteAction::Format(NoteFormat::Italic), w, cx)
                        }))
                        .on_action(cx.listener(|this, _: &composer::Strike, w, cx| {
                            this.notes_action(NoteAction::Format(NoteFormat::Strike), w, cx)
                        }))
                        .on_action(cx.listener(|this, _: &composer::InlineCode, w, cx| {
                            this.notes_action(NoteAction::Format(NoteFormat::Code), w, cx)
                        }))
                        .on_action(cx.listener(|this, _: &composer::Heading, w, cx| {
                            this.notes_action(NoteAction::Format(NoteFormat::Heading), w, cx)
                        }))
                        .on_action(cx.listener(|this, _: &composer::Bullets, w, cx| {
                            this.notes_action(NoteAction::Format(NoteFormat::Bullets), w, cx)
                        }))
                        .on_action(cx.listener(|this, _: &composer::Numbers, w, cx| {
                            this.notes_action(NoteAction::Format(NoteFormat::Numbers), w, cx)
                        }))
                        .on_action(cx.listener(|this, _: &composer::QuoteLines, w, cx| {
                            this.notes_action(NoteAction::Format(NoteFormat::Quote), w, cx)
                        }))
                        .on_action(cx.listener(|this, _: &composer::InsertLink, w, cx| {
                            this.notes_action(NoteAction::LinkTo(true), w, cx)
                        }))
                        .h(px(if self.mobile.on { 240. } else { 300. }))
                        .rounded(px(radius_md()))
                        .border_1()
                        .border_color(rgb(c.border))
                        .bg(rgb(c.surface))
                        .overflow_hidden()
                        .child(self.notes.editor.clone()),
                )
                .children(self.note_links_panel(&data.index, &editing, cx))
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
                                NoteEditing::New | NoteEditing::Entry(..) => None,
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

/// The icon for what a link goes to.
pub(super) fn linked_icon(url: &str) -> &'static str {
    match links::parse_url(url) {
        Some((Linked::Mail(_), _)) => "mail",
        Some((Linked::Event(_), _)) => "calendar",
        Some((Linked::Task(_), _)) => "tasks",
        Some((Linked::Contact(_) | Linked::Address(_), _)) => "contact",
        Some((Linked::Note(_) | Linked::Titled(_), _)) => "sticky-note",
        None => "link",
    }
}

impl MailApp {
    /// The note editor's formatting buttons, and Link To….
    /// A repeating note's rule and entries (the last ones up to now and the
    /// next), each opening it alone; on an entry, the way back to the
    /// whole note.
    fn note_entries_row(&self, editing: &NoteEditing, cx: &Context<Self>) -> Option<AnyElement> {
        let (nb, uid, open) = match editing {
            NoteEditing::Note(nb, uid) => (nb, uid, None),
            NoteEditing::Entry(nb, uid, at) => (nb, uid, Some(*at)),
            NoteEditing::New => return None,
        };
        let (rule, entries) = self.notes.entries.as_ref()?;
        let c = self.colors();
        let act = |a: NoteAction| Action::Notes(a);
        let repeats = match crate::sync::ical::Rule::parse(rule) {
            Some(r) if crate::sync::ical::Rule::understood(rule) => r.describe(),
            _ if rule.is_empty() => t!("notes-repeats-on-dates").to_owned(),
            _ => t!("calendar-yes-on-a-schedule-of-its").to_owned(),
        };
        let now = chrono::Utc::now().timestamp();
        let past = entries.iter().filter(|e| e.at <= now).count();
        let shown = &entries[past.saturating_sub(SHOWN_ENTRIES_BEFORE)
            ..(past + SHOWN_ENTRIES_AFTER).min(entries.len())];
        let day = |e: &model::NoteEntry| {
            let at = chrono::DateTime::from_timestamp(e.at, 0).unwrap_or_default();
            let text = if e.all_day {
                at.local(t!("dates-weekday-month-day"))
            } else {
                at.with_timezone(&chrono::Local)
                    .local(t!("dates-weekday-month-day-time"))
            };
            if e.changed {
                t!("notes-entry-written", date = text)
            } else {
                text
            }
        };
        let mut links = div().flex().flex_wrap().gap_2();
        for e in shown {
            let label = day(e);
            links = links.child(if open == Some(e.at) {
                div()
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(label)
                    .into_any_element()
            } else {
                self.link(
                    &format!("notes-entry-{}", e.at),
                    &label,
                    act(NoteAction::EditEntry(nb.clone(), uid.clone(), e.at)),
                    cx,
                )
                .into_any_element()
            });
        }
        if open.is_some() {
            links = links.child(self.link(
                "notes-entry-whole",
                t!("notes-whole-note"),
                act(NoteAction::Edit(nb.clone(), uid.clone())),
                cx,
            ));
        }
        Some(
            div()
                .id("notes-entries")
                .debug_selector(|| "notes-entries".into())
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("notes-repeats", rule = repeats)),
                )
                .child(links)
                .into_any_element(),
        )
    }

    fn note_toolbar(&self, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let active = self.notes.editor.read(cx).active();
        let button = |id: &'static str,
                      label: &'static str,
                      icon: &'static str,
                      on: bool,
                      action: NoteAction| {
            self.icon_action(id, label, icon, Action::Notes(action), cx)
                .when(on, |d| d.bg(rgb(c.soft)))
        };
        let sep = || div().w(px(1.)).h(px(16.)).mx_1().bg(rgb(c.border));
        div()
            .id("notes-toolbar")
            .debug_selector(|| "notes-toolbar".into())
            .role(Role::Toolbar)
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(2.))
            // Pressing a button leaves the text focused, with its selection.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .child(button(
                "notes-bold",
                t!("composer-bold"),
                "bold",
                active.bold,
                NoteAction::Format(NoteFormat::Bold),
            ))
            .child(button(
                "notes-italic",
                t!("composer-italic"),
                "italic",
                active.italic,
                NoteAction::Format(NoteFormat::Italic),
            ))
            .child(button(
                "notes-strike",
                t!("composer-strikethrough"),
                "strikethrough",
                active.strike,
                NoteAction::Format(NoteFormat::Strike),
            ))
            .child(button(
                "notes-code",
                t!("composer-code"),
                "code",
                active.code,
                NoteAction::Format(NoteFormat::Code),
            ))
            .child(sep())
            .child(button(
                "notes-heading",
                t!("composer-heading"),
                "heading",
                active.heading,
                NoteAction::Format(NoteFormat::Heading),
            ))
            .child(button(
                "notes-bullets",
                t!("composer-bulleted-list"),
                "list",
                active.bullets,
                NoteAction::Format(NoteFormat::Bullets),
            ))
            .child(button(
                "notes-numbers",
                t!("composer-numbered-list"),
                "list-ordered",
                active.numbers,
                NoteAction::Format(NoteFormat::Numbers),
            ))
            .child(button(
                "notes-quote",
                t!("composer-quote"),
                "quote",
                active.quote,
                NoteAction::Format(NoteFormat::Quote),
            ))
            .child(sep())
            .child(button(
                "notes-link-to",
                t!("notes-link-to"),
                "link",
                self.notes.linking,
                NoteAction::LinkTo(!self.notes.linking),
            ))
    }

    /// The link the caret is on, to open it (⌘/Ctrl-click opens it too).
    fn caret_link(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let url = self.notes.editor.read(cx).link()?;
        if links::parse_url(&url).is_none() && crate::display::html::openable_url(&url).is_none() {
            return None;
        }
        let c = self.colors();
        Some(
            div()
                .id("notes-caret-link")
                .debug_selector(|| "notes-caret-link".into())
                .flex()
                .items_center()
                .gap_2()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(icon_el(linked_icon(&url), 13., c.accent))
                .child(div().flex_1().min_w_0().truncate().child(url.clone()))
                .child(self.link(
                    "notes-caret-link-open",
                    t!("notes-open-link"),
                    Action::Notes(NoteAction::OpenLink(url)),
                    cx,
                )),
        )
    }

    /// Link To…: a field searching everything, and what it found to link.
    fn link_picker(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        if !self.notes.linking {
            return None;
        }
        let c = self.colors();
        let mut list = div()
            .id("notes-link-results")
            .debug_selector(|| "notes-link-results".into())
            .role(Role::ListBox)
            .aria_label(t!("notes-link-to"))
            .flex()
            .flex_col()
            .max_h(px(240.))
            .overflow_y_scroll();
        let query = Self::value(&self.notes.link_input, cx);
        match &self.notes.link_found {
            Some(found) if !found.hits.is_empty() => {
                for (i, hit) in found.hits.iter().enumerate().take(15) {
                    list = list.child(self.found_row(
                        format!("notes-link-result-{i}"),
                        hit,
                        Action::Notes(NoteAction::PickLink(i)),
                        true,
                        cx,
                    ));
                }
            }
            Some(_) if !query.trim().is_empty() => {
                list = list.child(
                    div()
                        .px_2()
                        .py_2()
                        .text_size(c.ts(12.5))
                        .text_color(rgb(c.muted))
                        .child(t!("everywhere-nothing-found")),
                );
            }
            _ => {}
        }
        Some(
            div()
                .id("notes-link-picker")
                .debug_selector(|| "notes-link-picker".into())
                .role(Role::Group)
                .aria_label(t!("notes-link-to"))
                .p_2()
                .flex()
                .flex_col()
                .gap_2()
                .rounded(px(radius_md()))
                .border_1()
                .border_color(rgb(c.accent))
                .bg(rgb(c.bg))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(icon_el("link", 14., c.muted))
                        .child(
                            div()
                                .id("notes-link-input")
                                .debug_selector(|| "notes-link-input".into())
                                .flex_1()
                                .min_w_0()
                                .child(field(Input::new(&self.notes.link_input), c, false)),
                        )
                        .child(self.icon_action(
                            "notes-link-close",
                            t!("notes-cancel"),
                            "close",
                            Action::Notes(NoteAction::LinkTo(false)),
                            cx,
                        )),
                )
                .child(list),
        )
    }

    /// Below the note being edited: what it links to, and the notes that
    /// link to it.
    fn note_links_panel(
        &self,
        index: &links::Index,
        editing: &NoteEditing,
        cx: &Context<Self>,
    ) -> Option<Stateful<Div>> {
        let c = self.colors();
        let out: Vec<(String, String)> = self
            .notes
            .editor
            .read(cx)
            .links()
            .into_iter()
            .filter(|(_, url)| {
                links::parse_url(url).is_some() || crate::display::html::openable_url(url).is_some()
            })
            .collect();
        // `[[Title]]`s written: the note so titled, or one to start.
        let titled: Vec<(String, Option<&links::NoteRef>)> =
            links::wiki_titles(&self.notes.editor.read(cx).plain())
                .into_iter()
                .take(50)
                .map(|t| {
                    let n = index.titled(&t);
                    (t, n)
                })
                .collect();
        let back: Vec<&links::NoteRef> = match editing {
            NoteEditing::Note(_, uid) | NoteEditing::Entry(_, uid, _) => {
                index.linking(&[Linked::Note(uid.clone())])
            }
            NoteEditing::New => Vec::new(),
        };
        if out.is_empty() && back.is_empty() && titled.is_empty() {
            return None;
        }
        let heading = |text: &'static str| {
            div()
                .text_size(c.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.muted))
                .child(text)
        };
        let chip = |id: String, icon: &'static str, label: String, action: NoteAction| {
            let selector = id.clone();
            div()
                .id(SharedString::from(id))
                .debug_selector(move || selector)
                .role(Role::Link)
                .aria_label(label.clone())
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                .max_w(px(320.))
                .h(px(if self.mobile.on { 34. } else { 26. }))
                .px_2()
                .flex()
                .items_center()
                .gap_1()
                .rounded_full()
                .border_1()
                .border_color(rgb(c.border))
                .cursor_pointer()
                .text_size(c.ts(12.))
                .hover(move |s| s.bg(rgb(c.raised)))
                .child(icon_el(icon, 12., c.accent))
                .child(div().min_w_0().truncate().child(label))
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Notes(action.clone()), w, cx)
                }))
        };
        let mut panel = div()
            .id("notes-links")
            .debug_selector(|| "notes-links".into())
            .flex()
            .flex_col()
            .gap_2();
        if !out.is_empty() || !titled.is_empty() {
            let mut row = div().flex().flex_wrap().gap_1();
            for (i, (title, note)) in titled.into_iter().enumerate() {
                let (icon, label) = match note {
                    Some(_) => ("sticky-note", title.clone()),
                    None => ("plus", t!("notes-start-note", title = title.clone())),
                };
                row = row.child(chip(
                    format!("notes-titled-{i}"),
                    icon,
                    label,
                    match note {
                        Some(n) => NoteAction::Open(n.notebook.clone(), n.uid.clone()),
                        None => NoteAction::OpenTitled(title),
                    },
                ));
            }
            for (i, (label, url)) in out.into_iter().enumerate().take(50) {
                let label = if label.trim().is_empty() {
                    url.clone()
                } else {
                    label
                };
                row = row.child(chip(
                    format!("notes-link-{i}"),
                    linked_icon(&url),
                    label,
                    NoteAction::OpenLink(url),
                ));
            }
            panel = panel.child(heading(t!("notes-links-heading"))).child(row);
        }
        if !back.is_empty() {
            let mut row = div().flex().flex_wrap().gap_1();
            for (i, n) in back.into_iter().enumerate().take(MOST_BACKLINKS) {
                row = row.child(chip(
                    format!("notes-backlink-{i}"),
                    "sticky-note",
                    if n.title.is_empty() {
                        t!("notes-untitled").to_owned()
                    } else {
                        n.title.clone()
                    },
                    NoteAction::Open(n.notebook.clone(), n.uid.clone()),
                ));
            }
            panel = panel.child(heading(t!("notes-linked-from"))).child(row);
        }
        Some(panel)
    }

    /// The notes linking to any of `to`, newest first, for an editor or the
    /// reader: each opens the note; `about`, where given, offers a new note
    /// about it. Named `key`-notes-….
    pub(super) fn linked_notes(
        &self,
        key: &'static str,
        to: &[Linked],
        about: Option<About>,
        cx: &Context<Self>,
    ) -> Option<Stateful<Div>> {
        let c = self.colors();
        let data = self.notes_shown();
        let found = data.index.linking(to);
        if found.is_empty() && about.is_none() {
            return None;
        }
        let total = found.len();
        let mut rows = div().flex().flex_col().gap_1();
        for (i, n) in found.into_iter().enumerate().take(MOST_BACKLINKS) {
            let id = format!("{key}-linked-note-{i}");
            let selector = id.clone();
            let when = chrono::DateTime::from_timestamp(n.changed, 0)
                .filter(|_| n.changed > 0)
                .map(|d| {
                    d.with_timezone(&chrono::Local)
                        .local(t!("dates-month-day-year"))
                })
                .unwrap_or_default();
            let title = if n.title.is_empty() {
                t!("notes-untitled").to_owned()
            } else {
                n.title.clone()
            };
            let open = NoteAction::Open(n.notebook.clone(), n.uid.clone());
            rows = rows.child(
                div()
                    .id(SharedString::from(id))
                    .debug_selector(move || selector)
                    .role(Role::Link)
                    .aria_label(title.clone())
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                    .px_2()
                    .min_h(px(if self.mobile.on { mobile::TOUCH } else { 28. }))
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(radius_sm()))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.raised)))
                    .child(icon_el("sticky-note", 14., Hue::Amber.ink(c)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(13.))
                            .child(title),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(c.ts(11.5))
                            .text_color(rgb(c.muted))
                            .child(when),
                    )
                    .on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(Action::Notes(open.clone()), w, cx)
                    })),
            );
        }
        if total > MOST_BACKLINKS {
            rows = rows.child(
                div()
                    .px_2()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("notes-more-notes", n = total - MOST_BACKLINKS)),
            );
        }
        let new = about.map(|about| {
            self.link(
                &format!("{key}-new-linked-note"),
                t!("notes-new-linked-note"),
                Action::Notes(NoteAction::NewAbout(about)),
                cx,
            )
        });
        Some(
            div()
                .id(SharedString::from(format!("{key}-linked-notes")))
                .debug_selector(move || format!("{key}-linked-notes"))
                .role(Role::Group)
                .aria_label(t!("notes-notes"))
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .text_size(c.ts(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(rgb(c.muted))
                                .child(t!("notes-notes")),
                        )
                        .children(new),
                )
                .child(rows),
        )
    }

    /// The notes about a message's conversation, or the event it invites
    /// to, above its text; none, nothing shown.
    pub(super) fn linked_notes_card(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let mut to = links::thread_links(&m.message_id, m.references());
        if let Some(Some(inv)) = self.invitations.get(&m.id)
            && !inv.event.uid.is_empty()
        {
            to.push(Linked::Event(inv.event.uid.clone()));
        }
        if to.is_empty() || self.notes_shown().index.linking(&to).is_empty() {
            return None;
        }
        let list = self.linked_notes("reader", &to, None, cx)?;
        Some(
            div()
                .mb_4()
                .p_3()
                .rounded(px(radius_lg()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .child(list)
                .into_any_element(),
        )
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
