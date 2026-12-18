//! Notes of their own (the Notes view): titled text, with tags and a link
//! back to the email a note was made from, in notebooks.
//!
//! A notebook is kept on this computer, or is a calendar on a CalDAV
//! server that takes journal entries (VJOURNAL, RFC 5545 §3.6.3), in any
//! of the calendar sources set up (`pim_sources`): its notes are that
//! calendar's entries, which other apps that keep journals show too (and
//! Picacho shows theirs). A zero-access Pinal account's sealed calendars
//! keep notebooks the same way where notes are turned on for its source
//! (off until then, `set_account_notes`): each entry sealed here, as its
//! events are (`pinal.rs`); so does a Proton account's Proton Drive, a
//! folder per notebook and a file per note (`proton_pim.rs`). A notebook "Notes" on this computer is always
//! there, so a note can be written before any server is set up.
//!
//! Every change is made here first, at once, and written to its server
//! afterwards (`sync_notes`): a note changed or deleted here waits, marked
//! (`JournalState`), until its server takes it, so nothing typed is lost
//! offline. A note changed on the server meanwhile (its ETag no longer the
//! one read) isn't written over: the server's stays as it is, and the
//! change made here is kept beside it as a note of its own. Reading a
//! notebook downloads only what changed since it was last read where the
//! server can say (a sync token or ctag).
//!
//! Notebooks on this computer are shared, encrypted, with the person's
//! other computers through the account chosen for settings sync, where
//! the Notebooks group is chosen (`share`): the way to have them on each
//! computer for accounts whose calendars keep no journals (Google,
//! iCloud, Microsoft, Exchange, JMAP).
use super::*;
use crate::manage::store::{JournalRow, JournalState};
use crate::sync::caldav::{self, Journal};

#[path = "journal_pinal.rs"]
mod pinal;
#[path = "journal_share.rs"]
mod share;
pub use share::SharedNote;
pub(crate) use share::check_shared_notebooks;

/// Notebooks kept on this computer are of this source.
pub const LOCAL_SOURCE: &str = "local";
/// The notebook always there, on this computer.
pub const DEFAULT_LOCAL: &str = "local:notes";
const LOCAL_PREFIX: &str = "local:";
/// The notebook new notes go to when none is chosen.
const DEFAULT_NOTEBOOK: &str = "notes_default_notebook";
/// When the notebooks on servers were last read (Unix seconds).
const SYNCED_AT: &str = "notes_synced_at";
/// How often the notebooks on servers are read again on their own.
const SYNC_EVERY: i64 = 10 * 60;
/// The longest title, notebook name and text a note takes, in octets.
const MAX_TITLE: usize = 1024;
const MAX_NAME: usize = 255;
pub const MAX_BODY: usize = 256 * 1024;
/// The most tags a note takes, and the longest.
const MAX_TAGS: usize = 32;
const MAX_TAG: usize = 128;
/// The most notebooks kept of one server.
const MAX_NOTEBOOKS: usize = 200;
/// How far before and past now a repeating note's entries are listed.
const ENTRIES_BEHIND: i64 = 2 * 366 * 86_400;
const ENTRIES_AHEAD: i64 = 366 * 86_400;
/// The most series of entries extended in one notebook at a sync.
const MAX_SERIES_EXTENDED: usize = 20;

/// An entry of a repeating note (`Backend::note_entries`).
pub use crate::sync::caldav::JournalOccurrence as NoteEntry;

/// Held while notes are changed here and while a write to a server is
/// settled, so an edit made during a sync isn't marked written unseen.
static EDITS: Mutex<()> = Mutex::new(());
/// Held while the notebooks on servers are read and written.
static SYNCING: Mutex<()> = Mutex::new(());

/// How a calendar source keeps notebooks.
enum NoteServer {
    /// Its CalDAV server, password and TLS settings.
    Dav(caldav::Server, String, crate::sync::trust::Tls),
    /// A zero-access Pinal account's sealed calendars, and the session
    /// that reaches them once one is opened.
    Pinal(Box<Account>, pinal::Session),
    /// A Proton account's Proton Drive.
    Drive(Box<Account>),
}

/// A notebook: on this computer, or a calendar on a CalDAV server.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Notebook {
    /// `local:…` for one on this computer, else its calendar's address.
    pub id: String,
    pub name: String,
    /// `LOCAL_SOURCE`, or the calendar source it's on (`pim_sources`).
    pub source: String,
    #[serde(default)]
    pub writable: bool,
    /// `#RRGGBB` where the server keeps a colour.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub color: String,
    /// The calendar, with its state when last read, for one on a server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calendar: Option<caldav::Calendar>,
    /// It was read whole once: later reads ask only for what changed.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub read: bool,
    /// When it was made or renamed here (milliseconds since the epoch; 0:
    /// before that was kept), for one on this computer: the newer name
    /// wins where it's shared with other computers (`share`).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub changed: i64,
}

fn is_zero(n: &i64) -> bool {
    *n == 0
}

impl Notebook {
    /// Whether it's kept on this computer.
    pub fn local(&self) -> bool {
        self.source == LOCAL_SOURCE
    }
}

/// A note of the Notes view.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct UserNote {
    /// The notebook it's in (its id).
    pub notebook: String,
    /// The note itself, as a journal entry.
    pub journal: Journal,
    /// Where it is on its server, and the version read (none for one on
    /// this computer, or one not yet written there).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub href: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub etag: String,
    /// It still has to be written to its server.
    #[serde(skip)]
    pub waiting: bool,
}

impl UserNote {
    pub fn uid(&self) -> &str {
        &self.journal.uid
    }
    /// Its title, else the first line of its text.
    pub fn title(&self) -> String {
        let title = self.journal.summary.trim();
        if !title.is_empty() {
            return title.to_owned();
        }
        first_line(&self.journal.description)
    }
    /// When it last changed (else when it was made).
    pub fn changed(&self) -> i64 {
        if self.journal.modified > 0 {
            self.journal.modified
        } else {
            self.journal.created
        }
    }
    /// What it's found by: its title, text and tags, in lowercase.
    pub fn search_text(&self) -> String {
        format!(
            "{}\n{}\n{}",
            self.journal.summary,
            self.journal.description,
            self.journal.categories.join(" ")
        )
        .to_lowercase()
    }
}

/// Whether `text` (in lowercase, `UserNote::search_text`) has each of
/// `words`, whatever its case.
pub fn has_words(text: &str, words: &str) -> bool {
    words
        .split_whitespace()
        .all(|w| text.contains(w.to_lowercase().as_str()))
}

/// The first line of `text`, short enough to name a note.
fn first_line(text: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or_default();
    match line.char_indices().nth(120) {
        Some((at, _)) => format!("{}…", line[..at].trim_end()),
        None => line.to_owned(),
    }
}

/// `text` no longer than `most` octets, cut at a character.
fn bounded(text: &str, most: usize) -> String {
    let mut at = text.len().min(most);
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    text[..at].to_owned()
}

/// A note as written in the Notes view, to add or to change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NoteDraft {
    pub title: String,
    pub body: String,
    pub tags: Vec<String>,
    /// Where there's more about it: an email's `mid:` link.
    pub url: String,
    /// The notebook it goes to (its id); empty: where new notes go.
    pub notebook: String,
}

impl NoteDraft {
    /// A note about email `m`: named after its subject, with the text
    /// chosen in it (if any), who it's from and a link back to it.
    pub fn from_mail(m: &Mail, selection: Option<&str>) -> Self {
        let chosen = selection.map(str::trim).filter(|s| !s.is_empty());
        let subject = m.subject.trim();
        let title = match chosen {
            Some(text) if subject.is_empty() => first_line(text),
            _ if subject.is_empty() => t!("manage-journal-no-subject").to_owned(),
            _ => subject.to_owned(),
        };
        let mut body = Vec::new();
        if let Some(text) = chosen {
            body.push(text.to_owned());
        }
        let from = m.from.trim();
        if !from.is_empty() {
            let when = chrono::DateTime::from_timestamp(m.date, 0)
                .map(|d| {
                    d.with_timezone(&chrono::Local)
                        .format("%Y-%m-%d %H:%M")
                        .to_string()
                })
                .unwrap_or_default();
            body.push(t!("manage-journal-from-email", from = from, when = when));
        }
        Self {
            title,
            body: body.join("\n\n"),
            url: super::calendar::tasks::mail_link(&m.message_id),
            ..Default::default()
        }
    }
    /// Its tags as kept: without a `#` before them, each once (whatever
    /// its case), bounded.
    fn clean_tags(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for t in &self.tags {
            let t = t.trim().trim_start_matches('#').trim();
            let t: String = t.chars().filter(|c| !c.is_control()).collect();
            if !t.is_empty()
                && out.len() < MAX_TAGS
                && !out.iter().any(|o| o.eq_ignore_ascii_case(&t))
            {
                out.push(bounded(&t, MAX_TAG));
            }
        }
        out
    }
    /// Checks it can be kept: a title or some text, neither too long.
    fn check(&self) -> Result<()> {
        ensure!(
            !self.title.trim().is_empty() || !self.body.trim().is_empty(),
            t!("manage-journal-write-something-first")
        );
        ensure!(
            self.title.trim().len() <= MAX_TITLE && self.body.len() <= MAX_BODY,
            t!("manage-journal-the-note-is-too-long")
        );
        let url = self.url.trim();
        ensure!(
            url.len() <= 4096 && !url.chars().any(char::is_control),
            t!("manage-journal-that-link-cant-be-kept")
        );
        Ok(())
    }
    /// Writes what it says into entry `j`.
    fn apply(&self, j: &mut Journal) {
        j.summary = self
            .title
            .trim()
            .chars()
            .filter(|c| !c.is_control())
            .collect();
        j.description = self
            .body
            .replace("\r\n", "\n")
            .chars()
            .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
            .collect::<String>()
            .trim_end()
            .to_owned();
        j.categories = self.clean_tags();
        j.url = self.url.trim().to_owned();
    }
}

/// A notebook's name as given: trimmed, not empty, one line, not too long.
fn notebook_name(name: &str) -> Result<String> {
    let name = name.trim();
    ensure!(
        !name.is_empty(),
        t!("manage-journal-give-the-notebook-a-name")
    );
    ensure!(
        name.len() <= MAX_NAME && !name.chars().any(char::is_control),
        t!("manage-journal-that-name-cant-be-used")
    );
    Ok(name.to_owned())
}

fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// A row as a note.
fn note_of(row: &JournalRow) -> Option<UserNote> {
    let mut note: UserNote = serde_json::from_str(&row.data).ok()?;
    note.notebook = row.notebook.clone();
    note.waiting = row.state != JournalState::Clean;
    Some(note)
}

impl Backend {
    /// Every notebook: this computer's first ("Notes" first of them), then
    /// each server's, by name. Notebooks of servers no longer set up
    /// aren't listed.
    pub fn notebooks(&self) -> Vec<Notebook> {
        let mut found: Vec<Notebook> = self
            .store
            .journal_notebooks()
            .into_iter()
            .filter_map(|(id, source, data)| {
                let mut nb: Notebook = serde_json::from_str(&data).ok()?;
                nb.id = id;
                nb.source = source;
                Some(nb)
            })
            .collect();
        let sources: Vec<String> = self.note_server_sources();
        found.retain(|nb| nb.local() || sources.contains(&nb.source));
        if !found.iter().any(|nb| nb.id == DEFAULT_LOCAL) {
            found.push(Notebook {
                id: DEFAULT_LOCAL.to_owned(),
                name: t!("manage-journal-notes").to_owned(),
                source: LOCAL_SOURCE.to_owned(),
                writable: true,
                ..Default::default()
            });
        }
        found.sort_by(|a, b| {
            (
                !a.local(),
                a.id != DEFAULT_LOCAL,
                a.source.clone(),
                a.name.to_lowercase(),
            )
                .cmp(&(
                    !b.local(),
                    b.id != DEFAULT_LOCAL,
                    b.source.clone(),
                    b.name.to_lowercase(),
                ))
        });
        found
    }
    /// The notebook `id`, if it's listed.
    pub fn notebook(&self, id: &str) -> Option<Notebook> {
        self.notebooks().into_iter().find(|nb| nb.id == id)
    }
    /// The calendar sources where notebooks can be: those whose server is
    /// CalDAV's own (`Server::dav`), and zero-access Pinal ones with notes
    /// turned on.
    fn note_server_sources(&self) -> Vec<String> {
        self.calendar_source_ids()
            .into_iter()
            .filter(|id| {
                self.in_calendar_source(id, || {
                    self.calendar_server().is_some_and(|s| {
                        s.dav()
                            || ((!s.pinal_account.is_empty() || !s.proton_account.is_empty())
                                && self.account_notes_on())
                    })
                })
            })
            .collect()
    }
    /// The calendar sources whose accounts can keep notes once turned on
    /// (`set_account_notes`): zero-access Pinal accounts (in their sealed
    /// calendars) and Proton accounts (in their Proton Drive).
    pub fn note_account_sources(&self) -> Vec<String> {
        self.calendar_source_ids()
            .into_iter()
            .filter(|id| {
                self.in_calendar_source(id, || {
                    self.calendar_server().is_some_and(|s| {
                        !s.pinal_account.is_empty() || !s.proton_account.is_empty()
                    })
                })
            })
            .collect()
    }
    /// Whether calendar source `source` keeps notes in its sealed calendars.
    pub fn account_notes(&self, source: &str) -> bool {
        self.note_account_sources().iter().any(|s| s == source)
            && self.in_calendar_source(source, || self.account_notes_on())
    }
    /// Turns notes in zero-access calendar source `source`'s sealed
    /// calendars on (its notebooks read with the next sync) or off. Off,
    /// the notebooks there leave this device, the account's own left as
    /// they are; changes made here not yet written are written first, and
    /// it stays on where that fails, so nothing typed is lost.
    pub fn set_account_notes(&self, source: &str, on: bool) -> Result<()> {
        ensure!(
            self.note_account_sources().iter().any(|s| s == source),
            t!("manage-journal-that-server-cant-keep-notebooks")
        );
        if on {
            return self.in_calendar_source(source, || self.set_account_notes_on(true));
        }
        let _syncing = SYNCING.lock().unwrap_or_else(|e| e.into_inner());
        let books: Vec<String> = self
            .store
            .journal_notebooks()
            .into_iter()
            .filter(|(_, s, _)| s == source)
            .map(|(id, _, _)| id)
            .collect();
        if books
            .iter()
            .any(|id| !self.store.journal_waiting(id).is_empty())
        {
            self.sync_note_source(source)
                .with_context(|| t!("manage-journal-notes-still-to-write"))?;
        }
        if books
            .iter()
            .any(|id| !self.store.journal_waiting(id).is_empty())
        {
            bail!(t!("manage-journal-notes-still-to-write"));
        }
        self.in_calendar_source(source, || self.set_account_notes_on(false))?;
        let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
        for id in &books {
            self.store.remove_journal_notebook(id)?;
        }
        if books
            .iter()
            .any(|id| self.store.preference(DEFAULT_NOTEBOOK).as_deref() == Some(id))
        {
            self.store.remove_preference(DEFAULT_NOTEBOOK)?;
        }
        Ok(())
    }
    /// Where notebooks can be made: (source, what it's called), this
    /// computer first.
    pub fn notebook_sources(&self) -> Vec<(String, String)> {
        let mut out = vec![(
            LOCAL_SOURCE.to_owned(),
            t!("manage-journal-on-this-computer").to_owned(),
        )];
        out.extend(self.note_server_sources().into_iter().map(|id| {
            let label = self.calendar_source_label(&id);
            (id, label)
        }));
        out
    }
    /// What a notebook's source is called: this computer, or its server.
    pub fn notebook_place(&self, nb: &Notebook) -> String {
        if nb.local() {
            t!("manage-journal-on-this-computer").to_owned()
        } else {
            self.calendar_source_label(&nb.source)
        }
    }
    /// The notes of `notebook` (or of every notebook listed), newest first.
    pub fn user_notes(&self, notebook: Option<&str>) -> Vec<UserNote> {
        let listed: HashSet<String> = self.notebooks().into_iter().map(|nb| nb.id).collect();
        self.store
            .journal_notes(notebook)
            .iter()
            .filter(|r| listed.contains(&r.notebook))
            .filter_map(note_of)
            .collect()
    }
    /// Note `uid` of `notebook`, unless deleted.
    pub fn user_note(&self, notebook: &str, uid: &str) -> Option<UserNote> {
        self.store
            .journal_note(notebook, uid)
            .filter(|r| r.state != JournalState::Deleted)
            .as_ref()
            .and_then(note_of)
    }
    /// The notebook new notes go to: the one chosen, where it's still
    /// there and can be written, else "Notes" on this computer.
    pub fn default_notebook(&self) -> String {
        let chosen = self.store.preference(DEFAULT_NOTEBOOK).unwrap_or_default();
        if self.notebook(&chosen).is_some_and(|nb| nb.writable) {
            return chosen;
        }
        DEFAULT_LOCAL.to_owned()
    }
    /// Makes `id` the notebook new notes go to.
    pub fn set_default_notebook(&self, id: &str) -> Result<()> {
        ensure!(
            self.notebook(id).is_some_and(|nb| nb.writable),
            t!("manage-journal-that-notebook-cant-take-notes")
        );
        self.store.set_preference(DEFAULT_NOTEBOOK, id)
    }
    /// The notebook `id`, to write in.
    fn writable_notebook(&self, id: &str) -> Result<Notebook> {
        let nb = self
            .notebook(id)
            .with_context(|| t!("manage-journal-that-notebook-is-no-longer-there"))?;
        ensure!(
            nb.writable,
            t!("manage-journal-that-notebook-cant-take-notes")
        );
        Ok(nb)
    }
    /// Keeps `note`, as changed here: written to its server with the next
    /// sync, unless its notebook is on this computer.
    fn keep_note(&self, nb: &Notebook, note: &UserNote) -> Result<()> {
        let state = if nb.local() {
            JournalState::Clean
        } else {
            JournalState::Dirty
        };
        self.store.save_journal_note(
            &nb.id,
            note.uid(),
            note.changed(),
            state,
            &serde_json::to_string(note)?,
        )
    }
    /// Adds a note as written in the Notes view: in the notebook chosen,
    /// else where new notes go.
    pub fn add_user_note(&self, d: &NoteDraft) -> Result<UserNote> {
        d.check()?;
        let id = if d.notebook.is_empty() {
            self.default_notebook()
        } else {
            d.notebook.clone()
        };
        let nb = self.writable_notebook(&id)?;
        let at = now();
        let mut journal = Journal {
            uid: format!("{}@picacho", uuid::Uuid::new_v4()),
            created: at,
            modified: at,
            date: at,
            ..Default::default()
        };
        d.apply(&mut journal);
        let note = UserNote {
            notebook: nb.id.clone(),
            journal,
            waiting: !nb.local(),
            ..Default::default()
        };
        let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
        self.keep_note(&nb, &note)?;
        Ok(note)
    }
    /// Changes note `uid` of `notebook` as written in the Notes view; one
    /// moved to another notebook is made there (with what other apps put
    /// in it) and deleted from the one it was in.
    pub fn edit_user_note(&self, notebook: &str, uid: &str, d: &NoteDraft) -> Result<UserNote> {
        d.check()?;
        let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
        let mut note = self
            .user_note(notebook, uid)
            .with_context(|| t!("manage-journal-that-note-is-no-longer-there"))?;
        let target = if d.notebook.is_empty() {
            notebook.to_owned()
        } else {
            d.notebook.clone()
        };
        let nb = self.writable_notebook(&target)?;
        d.apply(&mut note.journal);
        note.journal.modified = now().max(note.journal.modified + 1);
        note.journal.sequence = note.journal.sequence.saturating_add(1);
        if target != notebook {
            // A new entry there; its server names it anew.
            let mut moved = note.clone();
            moved.notebook = nb.id.clone();
            moved.href.clear();
            moved.etag.clear();
            moved.waiting = !nb.local();
            if self.store.journal_note(&nb.id, uid).is_some() {
                moved.journal.uid = format!("{}@picacho", uuid::Uuid::new_v4());
                moved.journal.source.clear();
            }
            self.keep_note(&nb, &moved)?;
            self.forget_note(notebook, uid)?;
            return Ok(moved);
        }
        note.waiting = !nb.local();
        self.keep_note(&nb, &note)?;
        Ok(note)
    }
    /// The entries of repeating note `note` (a journal entry with RRULE or
    /// RDATE, as other journal apps write them): its rule (empty where
    /// only RDATEs give its times) and its entries from two years before
    /// `now` to a year after, the latest 400 at most. `None` for a note
    /// that doesn't repeat.
    pub fn note_entries(note: &UserNote, now: i64) -> Option<(String, Vec<NoteEntry>)> {
        let rule = caldav::journal_repeat_rule(&note.journal)?;
        let entries =
            caldav::journal_occurrences(&note.journal, now - ENTRIES_BEHIND, now + ENTRIES_AHEAD);
        Some((rule, entries))
    }
    /// Gives entry `at` (its RECURRENCE-ID) of repeating note `uid` in
    /// `notebook` the title and text written in the Notes view, as an
    /// override of its own (its tags, link and notebook are the note's).
    /// Kept here at once and written to its server with the next sync.
    pub fn edit_note_entry(
        &self,
        notebook: &str,
        uid: &str,
        at: i64,
        d: &NoteDraft,
    ) -> Result<UserNote> {
        d.check()?;
        let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
        let mut note = self
            .user_note(notebook, uid)
            .with_context(|| t!("manage-journal-that-note-is-no-longer-there"))?;
        let nb = self.writable_notebook(notebook)?;
        let mut entry = Journal::default();
        d.apply(&mut entry);
        note.journal = caldav::journal_with_occurrence(
            &note.journal,
            at,
            &entry.summary,
            &entry.description,
            now(),
        )?;
        note.waiting = !nb.local();
        self.keep_note(&nb, &note)?;
        Ok(note)
    }
    /// Makes the next members of the series of entries mastered in
    /// notebook `nb` (draft-ietf-calext-icalendar-series §8.2), as notes
    /// waiting to be written, and moves each master's LAST-SERIES-ID on.
    /// A master with a change of its own still to write is left for the
    /// next sync. Members get the UIDs `series::member_uid` gives, so each
    /// is made once wherever it's worked out.
    fn extend_journal_series(&self, nb: &Notebook) -> Result<()> {
        use crate::sync::ical::series;
        let now = now();
        let rows = self.store.journal_notes_all(&nb.id);
        let notes: Vec<(UserNote, bool)> = rows
            .iter()
            .filter(|r| r.state != JournalState::Deleted)
            .filter_map(|r| note_of(r).map(|n| (n, r.state == JournalState::Clean)))
            .collect();
        let mut made: HashMap<String, Vec<i64>> = HashMap::new();
        let mut known: HashSet<&str> = HashSet::new();
        for (n, _) in &notes {
            known.insert(n.uid());
            if let Some(m) =
                series::first_component(&n.journal.source).and_then(|c| series::member_in(&c))
            {
                made.entry(m.master).or_default().push(m.id);
            }
        }
        let mut extended = 0;
        let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
        for (n, clean) in &notes {
            if !clean || extended >= MAX_SERIES_EXTENDED {
                continue;
            }
            let Some(component) = series::first_component(&n.journal.source) else {
                continue;
            };
            let Some(master) = series::master_in(&component)
                .filter(|m| !m.split && m.uid == n.journal.uid && m.kind == "VJOURNAL")
            else {
                continue;
            };
            let existing = made.get(&master.uid).cloned().unwrap_or_default();
            let at = series::next_members(&master, &existing, now);
            let Some(&last) = at.last() else { continue };
            extended += 1;
            for t in at {
                let uid = series::member_uid(&master.uid, t);
                if known.contains(uid.as_str()) {
                    continue;
                }
                let text = format!(
                    "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Pinal Technologies//Picacho//EN\r\n{}END:VCALENDAR\r\n",
                    series::member_text(&component, &master, t, &uid, now)
                );
                let Some(mut journal) = caldav::parse_journal(&text) else {
                    continue;
                };
                journal.created = now;
                journal.modified = now;
                self.keep_note(
                    nb,
                    &UserNote {
                        notebook: nb.id.clone(),
                        journal,
                        waiting: true,
                        ..Default::default()
                    },
                )?;
            }
            let mut moved_on = n.clone();
            moved_on.journal.source = series::replace_first_component(
                &n.journal.source,
                &series::with_last_series_id(&component, last, now),
            );
            moved_on.waiting = true;
            self.keep_note(nb, &moved_on)?;
        }
        Ok(())
    }
    /// Keeps note entry `j` as another app wrote it (the local CalDAV
    /// server's apps), every property of its kept (`Journal::source`): in
    /// place of the note of its UID in `notebook`, or new there. Written to
    /// its server with the next sync, as a change made here is.
    pub fn put_note_entry(&self, notebook: &str, mut j: Journal) -> Result<UserNote> {
        let nb = self.writable_notebook(notebook)?;
        ensure!(
            !j.uid.trim().is_empty(),
            t!("sync-caldav-the-event-has-no-identifier")
        );
        ensure!(
            j.summary.len() <= MAX_TITLE && j.description.len() <= MAX_BODY,
            t!("manage-journal-the-note-is-too-long")
        );
        j.categories.truncate(MAX_TAGS);
        let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
        let at = now();
        let note = match self.user_note(&nb.id, &j.uid) {
            Some(mut kept) => {
                j.modified = j.modified.max(at).max(kept.journal.modified + 1);
                j.sequence = j.sequence.max(kept.journal.sequence);
                kept.journal = j;
                kept.waiting = !nb.local();
                kept
            }
            None => {
                if j.created <= 0 {
                    j.created = at;
                }
                j.modified = j.modified.max(at);
                UserNote {
                    notebook: nb.id.clone(),
                    journal: j,
                    waiting: !nb.local(),
                    ..Default::default()
                }
            }
        };
        self.keep_note(&nb, &note)?;
        Ok(note)
    }
    /// Deletes note `uid` of `notebook`: at once on this computer, else
    /// with the next sync. Callers hold `EDITS`.
    fn forget_note(&self, notebook: &str, uid: &str) -> Result<()> {
        let Some(row) = self.store.journal_note(notebook, uid) else {
            return Ok(());
        };
        let note = note_of(&row);
        let on_server = note.as_ref().is_some_and(|n| !n.href.is_empty());
        if on_server {
            self.store
                .save_journal_note(notebook, uid, now(), JournalState::Deleted, &row.data)
        } else {
            self.store.remove_journal_note(notebook, uid)?;
            if let Some(note) = note {
                share::note_removed(&self.store, notebook, &note)?;
            }
            Ok(())
        }
    }
    /// Deletes note `uid` of `notebook`.
    pub fn delete_user_note(&self, notebook: &str, uid: &str) -> Result<()> {
        let nb = self.writable_notebook(notebook)?;
        let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
        self.forget_note(&nb.id, uid)
    }
    /// Makes a notebook named `name` in `source`: on this computer, or a
    /// calendar for notes alone on that source's server.
    pub fn create_notebook(&self, source: &str, name: &str) -> Result<Notebook> {
        let name = notebook_name(name)?;
        let nb = if source == LOCAL_SOURCE {
            Notebook {
                id: format!("{LOCAL_PREFIX}{}", uuid::Uuid::new_v4()),
                name,
                source: LOCAL_SOURCE.to_owned(),
                writable: true,
                changed: share::now_ms(),
                ..Default::default()
            }
        } else {
            ensure!(
                self.note_server_sources().iter().any(|s| s == source),
                t!("manage-journal-that-server-cant-keep-notebooks")
            );
            let cal = self.on_note_server(source, |ns| self.ns_create(ns, &name))?;
            Notebook {
                id: cal.href.clone(),
                name: cal.name.clone(),
                source: source.to_owned(),
                writable: true,
                color: cal.color.clone(),
                calendar: Some(cal),
                read: false,
                changed: 0,
            }
        };
        self.save_notebook(&nb)?;
        Ok(nb)
    }
    fn save_notebook(&self, nb: &Notebook) -> Result<()> {
        self.store
            .save_journal_notebook(&nb.id, &nb.source, &serde_json::to_string(nb)?)
    }
    /// Renames notebook `id` (on its server too).
    pub fn rename_notebook(&self, id: &str, name: &str) -> Result<()> {
        let name = notebook_name(name)?;
        let mut nb = self
            .notebook(id)
            .with_context(|| t!("manage-journal-that-notebook-is-no-longer-there"))?;
        if !nb.local() {
            self.on_note_server(&nb.source, |ns| self.ns_rename(ns, &nb.id, &name))?;
            if let Some(cal) = nb.calendar.as_mut() {
                cal.name = name.clone();
            }
        } else {
            nb.changed = share::now_ms().max(nb.changed + 1);
        }
        nb.name = name;
        self.save_notebook(&nb)
    }
    /// Moves note `uid` from notebook `from` to notebook `to`, both on one
    /// CalDAV server, there (MOVE, or REBIND where it binds), keeping the
    /// entry whole. False where it can't be moved so (notebooks on this
    /// computer or apart, Pinal's and Proton Drive's, a change of it
    /// waiting to be written): the caller writes it there instead.
    pub fn move_note_on_server(&self, from: &str, to: &str, uid: &str) -> Result<bool> {
        let (Some(src), Some(dst)) = (self.notebook(from), self.notebook(to)) else {
            return Ok(false);
        };
        if src.local() || dst.local() || src.source != dst.source || !dst.writable {
            return Ok(false);
        }
        // Not held over the request: the server may be slow, or (in tests)
        // this same process.
        let found = {
            let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
            self.store
                .journal_note(&src.id, uid)
                .and_then(|row| note_of(&row))
        };
        let Some(note) = found.filter(|n| !n.waiting && !n.href.is_empty()) else {
            return Ok(false);
        };
        let at = caldav::Stored {
            href: note.href.clone(),
            etag: note.etag.clone(),
            calendar: src.id.clone(),
            ..Default::default()
        };
        let moved = self.on_note_server(&src.source, |ns| match ns {
            NoteServer::Dav(server, password, tls) => {
                caldav::move_event(server, password, tls.clone(), &at, &dst.id).map(Some)
            }
            _ => Ok(None),
        })?;
        let Some(moved) = moved else {
            return Ok(false);
        };
        // Changed or deleted here meanwhile: that's kept, and written to
        // where it is now with the next sync.
        let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
        let (state, mut now) = self
            .store
            .journal_note(&src.id, uid)
            .and_then(|row| note_of(&row).map(|n| (row.state, n)))
            .unwrap_or((JournalState::Clean, note));
        now.notebook = dst.id.clone();
        now.href = moved.href;
        now.etag = moved.etag;
        self.store.save_journal_note(
            &dst.id,
            uid,
            now.changed(),
            state,
            &serde_json::to_string(&now)?,
        )?;
        self.store.remove_journal_note(&src.id, uid)?;
        Ok(true)
    }
    /// Gives notebook `id` colour `color` (`#RRGGBB`): on this computer, or
    /// on its CalDAV server, where notebooks are calendars. False where its
    /// account keeps no colour for it.
    pub fn recolor_notebook(&self, id: &str, color: &str) -> Result<bool> {
        let mut nb = self
            .notebook(id)
            .with_context(|| t!("manage-journal-that-notebook-is-no-longer-there"))?;
        if nb.local() {
            nb.changed = share::now_ms().max(nb.changed + 1);
        } else {
            let set = self.on_note_server(&nb.source, |ns| match ns {
                NoteServer::Dav(server, password, tls) => {
                    caldav::rename_calendar(server, password, tls.clone(), &nb.id, &nb.name, color)
                        .map(|()| true)
                }
                _ => Ok(false),
            })?;
            if !set {
                return Ok(false);
            }
            if let Some(cal) = nb.calendar.as_mut() {
                cal.color = color.to_owned();
            }
        }
        nb.color = color.to_owned();
        self.save_notebook(&nb)?;
        Ok(true)
    }
    /// Deletes notebook `id` with its notes (on its server too). "Notes" on
    /// this computer stays.
    pub fn delete_notebook(&self, id: &str) -> Result<()> {
        ensure!(
            id != DEFAULT_LOCAL,
            t!("manage-journal-this-notebook-stays")
        );
        let nb = self
            .notebook(id)
            .with_context(|| t!("manage-journal-that-notebook-is-no-longer-there"))?;
        if !nb.local() {
            self.on_note_server(&nb.source, |ns| self.ns_remove(ns, &nb.id))?;
        }
        let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
        if nb.local() {
            share::notebook_removed(&self.store, &nb)?;
        }
        self.store.remove_journal_notebook(&nb.id)?;
        if self.store.preference(DEFAULT_NOTEBOOK).as_deref() == Some(id) {
            self.store.remove_preference(DEFAULT_NOTEBOOK)?;
        }
        Ok(())
    }
    /// Runs `work` with how calendar source `source` keeps notebooks: its
    /// CalDAV server (with its password and TLS settings), or its sealed
    /// Pinal calendars where notes are turned on there.
    fn on_note_server<T>(
        &self,
        source: &str,
        work: impl FnOnce(&NoteServer) -> Result<T>,
    ) -> Result<T> {
        self.in_calendar_source(source, || {
            let server = self
                .calendar_server()
                .with_context(|| t!("manage-journal-that-server-cant-keep-notebooks"))?;
            if server.dav() {
                let password = self.calendar_password()?;
                let tls = self.calendar_tls(&server)?;
                return work(&NoteServer::Dav(server, password, tls));
            }
            ensure!(
                (!server.pinal_account.is_empty() || !server.proton_account.is_empty())
                    && self.account_notes_on(),
                t!("manage-journal-that-server-cant-keep-notebooks")
            );
            if let Some(a) = self.calendar_proton(&server)? {
                return work(&NoteServer::Drive(Box::new(a)));
            }
            let a = self
                .calendar_pinal(&server)?
                .with_context(|| t!("manage-journal-that-server-cant-keep-notebooks"))?;
            work(&NoteServer::Pinal(Box::new(a), pinal::Session::default()))
        })
    }
    /// The calendars of `ns` that take journal entries.
    fn ns_notebooks(&self, ns: &NoteServer) -> Result<Vec<caldav::Calendar>> {
        match ns {
            NoteServer::Dav(server, password, tls) => {
                caldav::journal_notebooks(server, password, tls.clone())
            }
            NoteServer::Pinal(a, s) => self.pinal_notebooks(a, s),
            NoteServer::Drive(a) => self.drive_notebooks(a),
        }
    }
    /// `caldav::read_journals`, for `ns`.
    fn ns_read(
        &self,
        ns: &NoteServer,
        cal: &caldav::Calendar,
        previous: Option<&crate::sync::dav::State>,
        known: &[(String, String)],
    ) -> Result<caldav::JournalRead> {
        match ns {
            NoteServer::Dav(server, password, tls) => {
                caldav::read_journals(server, password, tls.clone(), cal, previous, known)
            }
            NoteServer::Pinal(a, s) => self.pinal_read_journals(a, s, cal, previous, known),
            NoteServer::Drive(a) => self.drive_read_journals(a, cal, known),
        }
    }
    /// `caldav::save_journal`, for `ns`: refused with `dav::Changed` where
    /// the entry changed there since `etag`.
    fn ns_save(
        &self,
        ns: &NoteServer,
        cal: &caldav::Calendar,
        href: &str,
        etag: &str,
        j: &Journal,
    ) -> Result<(String, String, Journal)> {
        match ns {
            NoteServer::Dav(server, password, tls) => {
                caldav::save_journal(server, password, tls.clone(), cal, href, etag, j)
            }
            NoteServer::Pinal(a, s) => self.pinal_save_journal(a, s, cal, href, etag, j),
            NoteServer::Drive(a) => self.drive_save_journal(a, cal, href, etag, j),
        }
    }
    /// `caldav::delete_journal`, for `ns`.
    fn ns_delete(&self, ns: &NoteServer, collection: &str, href: &str, etag: &str) -> Result<()> {
        match ns {
            NoteServer::Dav(server, password, tls) => {
                caldav::delete_journal(server, password, tls.clone(), collection, href, etag)
            }
            NoteServer::Pinal(a, s) => self.pinal_delete_journal(a, s, collection, href, etag),
            NoteServer::Drive(a) => self.drive_delete_journal(a, href, etag),
        }
    }
    /// Makes a calendar for notes alone named `name` on `ns`.
    fn ns_create(&self, ns: &NoteServer, name: &str) -> Result<caldav::Calendar> {
        match ns {
            NoteServer::Dav(server, password, tls) => {
                caldav::create_notebook(server, password, tls.clone(), name)
            }
            NoteServer::Pinal(a, s) => self.pinal_create_notebook(a, s, name),
            NoteServer::Drive(a) => self.drive_create_notebook(a, name),
        }
    }
    /// Renames notebook `id` on `ns`.
    fn ns_rename(&self, ns: &NoteServer, id: &str, name: &str) -> Result<()> {
        match ns {
            NoteServer::Dav(server, password, tls) => {
                caldav::rename_calendar(server, password, tls.clone(), id, name, "")
            }
            NoteServer::Pinal(a, s) => self.pinal_rename_notebook(a, s, id, name),
            NoteServer::Drive(a) => self.drive_rename_notebook(a, id, name),
        }
    }
    /// Deletes notebook `id` on `ns`.
    fn ns_remove(&self, ns: &NoteServer, id: &str) -> Result<()> {
        match ns {
            NoteServer::Dav(server, password, tls) => {
                caldav::delete_calendar(server, password, tls.clone(), id)
            }
            NoteServer::Pinal(a, s) => self.pinal_delete_notebook(a, s, id),
            NoteServer::Drive(a) => self.drive_delete_notebook(a, id),
        }
    }
    /// Reads the notebooks on servers again when it's time (`SYNC_EVERY`):
    /// whether it did.
    pub fn sync_notes_due(&self) -> Result<bool> {
        let last: i64 = self
            .store
            .preference(SYNCED_AT)
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let waiting = self
            .notebooks()
            .iter()
            .any(|nb| !nb.local() && !self.store.journal_waiting(&nb.id).is_empty());
        if now() - last < SYNC_EVERY && !waiting {
            return Ok(false);
        }
        self.sync_notes()?;
        Ok(true)
    }
    /// Writes what changed here to the notebooks' servers, then reads what
    /// changed there: each CalDAV server's notebooks found anew (ones no
    /// longer there forgotten). Returns how many notes the servers keep.
    /// A server failing doesn't stop the others; all of them failing is an
    /// error.
    pub fn sync_notes(&self) -> Result<usize> {
        let _syncing = SYNCING.lock().unwrap_or_else(|e| e.into_inner());
        // Notebooks of sources no longer set up go.
        let sources = self.note_server_sources();
        for (id, source, _) in self.store.journal_notebooks() {
            if source != LOCAL_SOURCE && !sources.contains(&source) {
                self.store.remove_journal_notebook(&id)?;
            }
        }
        let mut count = 0;
        let mut failed = None;
        let mut worked = 0;
        for source in &sources {
            match self.sync_note_source(source) {
                Ok(n) => {
                    count += n;
                    worked += 1;
                }
                Err(e) => failed = Some(e),
            }
        }
        if let Some(e) = failed
            && worked == 0
        {
            return Err(e);
        }
        self.store.set_preference(SYNCED_AT, &now().to_string())?;
        Ok(count)
    }
    /// `sync_notes` for one calendar source.
    fn sync_note_source(&self, source: &str) -> Result<usize> {
        self.on_note_server(source, |ns| {
            let found = self.ns_notebooks(ns)?;
            let kept: Vec<Notebook> = self
                .notebooks()
                .into_iter()
                .filter(|nb| nb.source == source)
                .collect();
            // Those no longer on the server go, with their notes; one with
            // changes still to write stays (a server listing only some of
            // its calendars for a while mustn't lose them).
            for nb in &kept {
                if !found.iter().any(|c| c.href == nb.id)
                    && self.store.journal_waiting(&nb.id).is_empty()
                {
                    self.store.remove_journal_notebook(&nb.id)?;
                }
            }
            let mut count = 0;
            let mut failed = None;
            for cal in found.into_iter().take(MAX_NOTEBOOKS) {
                let before = kept.iter().find(|nb| nb.id == cal.href).cloned();
                match self.sync_notebook(ns, source, cal, before) {
                    Ok(n) => count += n,
                    Err(e) => failed = Some(e),
                }
            }
            match failed {
                Some(e) if count == 0 => Err(e),
                _ => Ok(count),
            }
        })
    }
    /// Writes what waits of one notebook to its server, then reads it.
    fn sync_notebook(
        &self,
        ns: &NoteServer,
        source: &str,
        cal: caldav::Calendar,
        before: Option<Notebook>,
    ) -> Result<usize> {
        let mut nb = before.unwrap_or_else(|| Notebook {
            id: cal.href.clone(),
            source: source.to_owned(),
            ..Default::default()
        });
        nb.name = if cal.name.trim().is_empty() {
            t!("manage-journal-unnamed-notebook").to_owned()
        } else {
            cal.name.clone()
        };
        nb.writable = cal.writable;
        nb.color = cal.color.clone();
        // Series of entries made ahead (draft-ietf-calext-icalendar-series)
        // get their next members, written with the rest just below.
        if cal.writable && nb.read {
            self.extend_journal_series(&nb)?;
        }
        // Written first, so what's read next has it.
        let conflicted = if cal.writable {
            self.push_notebook(ns, &cal, &nb.id)?
        } else {
            false
        };
        // A conflict: read whole, so the server's version is read again.
        let previous = nb
            .calendar
            .as_ref()
            .filter(|_| nb.read && !conflicted)
            .map(|c| c.state.clone());
        let rows = self.store.journal_notes_all(&nb.id);
        let mut by_href: HashMap<String, String> = HashMap::new();
        let mut known = Vec::new();
        for row in &rows {
            if let Some(note) = note_of(row)
                && !note.href.is_empty()
            {
                by_href.insert(note.href.clone(), row.uid.clone());
                if row.state == JournalState::Clean {
                    known.push((note.href, note.etag));
                }
            }
        }
        let read = self.ns_read(ns, &cal, previous.as_ref(), &known)?;
        let fetched_hrefs: HashSet<&str> =
            read.fetched.iter().map(|(h, _, _)| h.as_str()).collect();
        let removed: Vec<String> = known
            .iter()
            .filter(|(h, _)| !read.kept.contains(h) && !fetched_hrefs.contains(h.as_str()))
            .filter_map(|(h, _)| by_href.get(h).cloned())
            .collect();
        let mut upserts = Vec::with_capacity(read.fetched.len());
        for (href, etag, journal) in &read.fetched {
            let note = UserNote {
                notebook: nb.id.clone(),
                journal: journal.clone(),
                href: href.clone(),
                etag: etag.clone(),
                waiting: false,
            };
            // Read again under another address: the old row goes.
            if let Some(old) = by_href.get(href)
                && old != journal.uid.as_str()
            {
                self.store.remove_journal_note(&nb.id, old)?;
            }
            upserts.push((
                journal.uid.clone(),
                note.changed(),
                serde_json::to_string(&note)?,
            ));
        }
        {
            let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
            self.store.apply_journal_read(&nb.id, &upserts, &removed)?;
        }
        nb.calendar = Some(caldav::Calendar {
            state: read.state,
            ..cal
        });
        nb.read = true;
        self.save_notebook(&nb)?;
        Ok(self
            .store
            .journal_notes_all(&nb.id)
            .iter()
            .filter(|r| r.state != JournalState::Deleted)
            .count())
    }
    /// Writes a notebook's waiting changes to its server. Returns whether
    /// a note had changed there meanwhile (kept, beside the one written
    /// here as a note of its own).
    fn push_notebook(
        &self,
        ns: &NoteServer,
        cal: &caldav::Calendar,
        notebook: &str,
    ) -> Result<bool> {
        let mut conflicted = false;
        let mut waiting = self.store.journal_waiting(notebook);
        // A copy made for a conflict is written in the same pass, once.
        let mut copies = 0;
        while let Some(row) = waiting.pop() {
            let Some(mut note) = note_of(&row) else {
                self.store.remove_journal_note(notebook, &row.uid)?;
                continue;
            };
            match row.state {
                JournalState::Clean => {}
                JournalState::Deleted => {
                    match self.ns_delete(ns, &cal.href, &note.href, &note.etag) {
                        Ok(()) => {}
                        // Changed there since: the server's stays, and is
                        // read again.
                        Err(e) if e.is::<crate::sync::dav::Changed>() => conflicted = true,
                        Err(e) => return Err(e),
                    }
                    let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
                    if self
                        .store
                        .journal_note(notebook, &row.uid)
                        .is_some_and(|r| r.state == JournalState::Deleted)
                    {
                        self.store.remove_journal_note(notebook, &row.uid)?;
                    }
                }
                JournalState::Dirty => {
                    let saved = self.ns_save(ns, cal, &note.href, &note.etag, &note.journal);
                    match saved {
                        Ok((href, etag, stored)) => {
                            let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
                            match self.store.journal_note(notebook, &row.uid) {
                                // Unchanged since: as the server has it.
                                Some(now_row) if now_row.data == row.data => {
                                    note.href = href;
                                    note.etag = etag;
                                    note.journal.source = stored.source;
                                    note.waiting = false;
                                    self.store.save_journal_note(
                                        notebook,
                                        &row.uid,
                                        note.changed(),
                                        JournalState::Clean,
                                        &serde_json::to_string(&note)?,
                                    )?;
                                }
                                // Changed or deleted meanwhile: written
                                // again (or removed) with what was saved.
                                Some(now_row) => {
                                    if let Some(mut newer) = note_of(&now_row) {
                                        newer.href = href;
                                        newer.etag = etag;
                                        newer.journal.source = stored.source;
                                        self.store.save_journal_note(
                                            notebook,
                                            &row.uid,
                                            newer.changed(),
                                            now_row.state,
                                            &serde_json::to_string(&newer)?,
                                        )?;
                                    }
                                }
                                None => {}
                            }
                        }
                        Err(e) if e.is::<crate::sync::dav::Changed>() && copies < 100 => {
                            conflicted = true;
                            copies += 1;
                            // The change made here, as a note of its own.
                            let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
                            let mut copy = note.clone();
                            copy.journal.uid = format!("{}@picacho", uuid::Uuid::new_v4());
                            copy.journal.source.clear();
                            copy.journal.sequence = 0;
                            copy.href.clear();
                            copy.etag.clear();
                            if !note.href.is_empty() {
                                copy.journal.summary =
                                    t!("manage-journal-conflicted-copy", title = note.title());
                            }
                            let data = serde_json::to_string(&copy)?;
                            self.store.save_journal_note(
                                notebook,
                                copy.uid(),
                                copy.changed(),
                                JournalState::Dirty,
                                &data,
                            )?;
                            if note.href.is_empty() {
                                // New, and its name taken there: the copy
                                // takes its place.
                                self.store.remove_journal_note(notebook, &row.uid)?;
                            } else {
                                // The server's version is read again in its
                                // place.
                                note.etag.clear();
                                self.store.save_journal_note(
                                    notebook,
                                    &row.uid,
                                    note.changed(),
                                    JournalState::Clean,
                                    &serde_json::to_string(&note)?,
                                )?;
                            }
                            waiting.push(JournalRow {
                                notebook: notebook.to_owned(),
                                uid: copy.journal.uid.clone(),
                                state: JournalState::Dirty,
                                data,
                            });
                        }
                        Err(e) => return Err(e),
                    }
                }
            }
        }
        Ok(conflicted)
    }
}

#[cfg(test)]
#[path = "journal_tests.rs"]
mod journal_tests;
