//! Notebooks on this computer, shared with the person's other computers:
//! for accounts whose calendars keep no journals (Google, iCloud,
//! Microsoft, Exchange, JMAP), the only way to have the same notes on
//! each. They travel as settings sync's encrypted lists do
//! (`settings_sync`, the Notebooks group): sealed with its passphrase, in
//! a private annotation of the chosen account's inbox, or a note in its
//! Picacho folder (`shared`).
//!
//! Each notebook and each note is an entry (`SharedNote`), with when it
//! last changed: a notebook when it was made or renamed (`Notebook::
//! changed`), a note when it was written (`Journal::modified`). Removing
//! one leaves a note of when (`GONE`), so another computer's older copy
//! doesn't bring it back. Two computers' lists merge entry by entry, the
//! newer change winning (`Stamped::merge`); what's merged is applied here
//! as a change, never as the whole list: a note changed or deleted here
//! meanwhile stays as it is here.
//!
//! Two changes to one note within the same second (its LAST-MODIFIED
//! counts seconds) are told apart the same way on each computer
//! (`Stampable::wins_tie`), so both keep the same one.
//!
//! Only notebooks on this computer are shared (those on CalDAV servers
//! have their server), the newest notes first, as many as fit in
//! `MOST_PACKED` once deflated: older ones past it stay on this computer,
//! and Settings says how many (`shared_notebooks_left_out`).
use super::*;
use crate::manage::backend::shared::{GONE_FOR_MS, Gone, Stampable, Stamped};
use crate::manage::store::MOST_JOURNAL_NOTES;
use std::collections::BTreeMap;

pub(crate) use crate::manage::backend::shared::now_ms;

/// The notebooks and notes removed here lately (JSON: key → when, in
/// milliseconds), shared as removals.
const GONE: &str = "notebooks_shared_gone";
/// The most removals remembered (the newest).
const MOST_GONE: usize = 5_000;
/// The most the list may take deflated, as it's sealed (`seal`): written
/// out (base64, 4/3 of it) it stays inside what every service takes in one
/// request (Microsoft Graph's 4 MB, the note's text going in a JSON body)
/// and the longest list read (`shared::MAX_LIST`).
pub(super) const MOST_PACKED: u64 = 2 * 1024 * 1024;
/// What the deflater may hold back, not yet counted in its output.
const PACKING_SLACK: u64 = 96 * 1024;
/// The most the list may take as JSON: inside the most a sealed list
/// opens to (`seal::MAX_PLAIN`, 16 MB).
const MOST_JSON: usize = 12 * 1024 * 1024;
/// The most entries taken from another computer.
const MOST_ENTRIES: usize = MOST_JOURNAL_NOTES + 1_000;
/// The longest notebook id and note UID shared.
const MAX_ID: usize = 128;
const MAX_UID: usize = 255;
/// The longest link a note keeps (`NoteDraft::check`).
const MAX_URL: usize = 4096;
/// How much later than its removal a notebook kept for the notes left in
/// it is stamped (in milliseconds): later than one made again elsewhere
/// for a note it hadn't (removal + 1), so its name wins, wherever the
/// clocks are.
const REVIVED: i64 = 2;
/// Keys: `nb:<notebook>`, `note:<notebook>/<uid>`.
const NOTEBOOK: &str = "nb:";
const NOTE: &str = "note:";

/// A notebook (its name) or a note (its journal entry), as shared.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SharedNote {
    /// `nb:<notebook>` or `note:<notebook>/<uid>`.
    pub key: String,
    /// When it last changed, on any computer (milliseconds since the epoch).
    #[serde(default)]
    pub changed: i64,
    /// A notebook's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// A note's entry, without what another app's server kept in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub journal: Option<Journal>,
}

impl Stampable for SharedNote {
    fn key(&self) -> &str {
        &self.key
    }
    fn changed(&self) -> i64 {
        self.changed
    }
    /// The greater as JSON: the same on every computer.
    fn wins_tie(&self, other: &Self) -> bool {
        serde_json::to_string(self).unwrap_or_default()
            > serde_json::to_string(other).unwrap_or_default()
    }
}

/// How many of the newest notes fit last time (`notes_that_fit`), for a
/// store and the revision of its notes: (store, revision, notes and
/// removals there were, how many fit).
type Fitted = Option<(std::path::PathBuf, u64, usize, usize, usize)>;
static FITTED: Mutex<Fitted> = Mutex::new(None);

/// How many of `notes` (newest first) fit after `fixed` (the notebooks
/// and removals) in `MOST_PACKED` deflated, and `MOST_JSON` as JSON. The
/// list as written is ordered by key, not age: about as compressible, and
/// the slack covers the difference.
fn notes_that_fit(fixed: &[Vec<u8>], notes: &[Vec<u8>]) -> usize {
    use flate2::{Compression, write::DeflateEncoder};
    use std::io::Write as _;
    let mut json: usize = fixed.iter().map(|f| f.len() + 1).sum();
    // Not even deflated is it too long: all of them fit.
    let whole = json + notes.iter().map(|n| n.len() + 1).sum::<usize>();
    if (whole as u64) + PACKING_SLACK <= MOST_PACKED {
        return notes.len();
    }
    let mut deflate = DeflateEncoder::new(std::io::sink(), Compression::default());
    for f in fixed {
        let _ = deflate.write_all(f);
    }
    for (i, n) in notes.iter().enumerate() {
        json += n.len() + 1;
        let _ = deflate.write_all(n);
        if json > MOST_JSON || deflate.total_out() + PACKING_SLACK > MOST_PACKED {
            return i;
        }
    }
    notes.len()
}

/// What a key names.
#[derive(Debug, PartialEq, Eq)]
enum Key<'a> {
    Notebook(&'a str),
    Note(&'a str, &'a str),
}

fn notebook_key(id: &str) -> String {
    format!("{NOTEBOOK}{id}")
}
fn note_key(notebook: &str, uid: &str) -> String {
    format!("{NOTE}{notebook}/{uid}")
}
/// Whether `id` is a notebook on this computer's that may be shared.
fn local_id(id: &str) -> bool {
    id.len() > LOCAL_PREFIX.len()
        && id.len() <= MAX_ID
        && id.starts_with(LOCAL_PREFIX)
        && !id.contains('/')
        && !id.chars().any(char::is_control)
}
fn uid_ok(uid: &str) -> bool {
    !uid.is_empty() && uid.len() <= MAX_UID && !uid.chars().any(char::is_control)
}
fn parse_key(key: &str) -> Option<Key<'_>> {
    if let Some(id) = key.strip_prefix(NOTEBOOK) {
        local_id(id).then_some(Key::Notebook(id))
    } else {
        let (notebook, uid) = key.strip_prefix(NOTE)?.split_once('/')?;
        (local_id(notebook) && uid_ok(uid)).then_some(Key::Note(notebook, uid))
    }
}

/// When a note last changed, as shared: `UserNote::changed`, in
/// milliseconds.
fn note_stamp(j: &Journal) -> i64 {
    let at = if j.modified > 0 {
        j.modified
    } else {
        j.created
    };
    at.saturating_mul(1000)
}

/// A note's entry as shared: what a server kept of it stays here.
fn shared_journal(j: &Journal) -> Journal {
    Journal {
        source: String::new(),
        ..j.clone()
    }
}

/// Whether an entry from another computer can be kept.
fn journal_sound(j: &Journal) -> bool {
    j.source.is_empty()
        && j.summary.len() <= MAX_TITLE
        && j.description.len() <= MAX_BODY
        && j.categories.len() <= MAX_TAGS
        && j.categories.iter().all(|t| t.len() <= MAX_TAG)
        && j.url.len() <= MAX_URL
        && !j.url.chars().any(char::is_control)
}
fn entry_sound(e: &SharedNote) -> bool {
    match parse_key(&e.key) {
        Some(Key::Notebook(_)) => {
            e.journal.is_none()
                && e.name
                    .as_deref()
                    .is_some_and(|n| notebook_name(n).is_ok_and(|clean| clean == n))
        }
        Some(Key::Note(_, uid)) => {
            e.name.is_none()
                && e.journal
                    .as_ref()
                    .is_some_and(|j| j.uid == uid && journal_sound(j) && note_stamp(j) == e.changed)
        }
        None => false,
    }
}

/// Refuses a list from another computer that's no list of notebooks:
/// nothing of it is taken, nor written over.
pub(crate) fn check_shared_notebooks(list: &Stamped<SharedNote>) -> Result<()> {
    ensure!(
        list.entries.len() <= MOST_ENTRIES
            && list.gone.len() <= MOST_ENTRIES
            && list.entries.iter().all(entry_sound)
            && list.gone.iter().all(|g| parse_key(&g.message_id).is_some()),
        t!("manage-journal-shared-notebooks-cant-be-read")
    );
    Ok(())
}

/// The removals remembered, those older than `GONE_FOR_MS` forgotten.
fn load_gone(store: &Store) -> BTreeMap<String, i64> {
    let mut gone: BTreeMap<String, i64> = store
        .preference(GONE)
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default();
    let since = now_ms() - GONE_FOR_MS;
    gone.retain(|_, at| *at > since);
    gone
}
/// Remembers removals (the later of two for one key), within bounds.
/// Callers hold `EDITS`.
fn record_gone(store: &Store, removed: impl IntoIterator<Item = (String, i64)>) -> Result<()> {
    let mut gone = load_gone(store);
    let before = gone.clone();
    for (key, at) in removed {
        let kept = gone.entry(key).or_insert(at);
        *kept = (*kept).max(at);
    }
    if gone.len() > MOST_GONE {
        let mut ats: Vec<i64> = gone.values().copied().collect();
        ats.sort_unstable_by(|a, b| b.cmp(a));
        let oldest = ats[MOST_GONE - 1];
        gone.retain(|_, at| *at >= oldest);
    }
    if gone == before {
        return Ok(());
    }
    if gone.is_empty() {
        store.remove_preference(GONE)
    } else {
        store.set_preference(GONE, &serde_json::to_string(&gone)?)
    }
}

/// Remembers that note `note` of notebook `notebook` was removed here (a
/// note on this computer deleted, or moved away). Callers hold `EDITS`.
pub(super) fn note_removed(store: &Store, notebook: &str, note: &UserNote) -> Result<()> {
    if !local_id(notebook) || !uid_ok(note.uid()) {
        return Ok(());
    }
    // After its last change, whatever the clock said then.
    let at = now_ms().max(note_stamp(&note.journal) + 1);
    record_gone(store, [(note_key(notebook, note.uid()), at)])
}

/// Remembers that notebook `nb` on this computer was deleted, with its
/// notes. Callers hold `EDITS`.
pub(super) fn notebook_removed(store: &Store, nb: &Notebook) -> Result<()> {
    if !local_id(&nb.id) {
        return Ok(());
    }
    let now = now_ms();
    let mut removed = vec![(notebook_key(&nb.id), now.max(nb.changed + 1))];
    for row in store.journal_notes_all(&nb.id) {
        if let Some(note) = note_of(&row)
            && uid_ok(note.uid())
        {
            let at = now.max(note_stamp(&note.journal) + 1);
            removed.push((note_key(&nb.id, note.uid()), at));
        }
    }
    record_gone(store, removed)
}

impl Backend {
    /// The notebooks on this computer as kept (not "Notes" while it was
    /// never renamed), by id.
    fn kept_local_notebooks(&self) -> BTreeMap<String, Notebook> {
        self.store
            .journal_notebooks()
            .into_iter()
            .filter(|(id, source, _)| source == LOCAL_SOURCE && local_id(id))
            .filter_map(|(id, source, data)| {
                let mut nb: Notebook = serde_json::from_str(&data).ok()?;
                nb.id = id.clone();
                nb.source = source;
                Some((id, nb))
            })
            .collect()
    }

    /// The notebooks on this computer and their notes, as shared: the
    /// newest notes, as many as fit (`notes_that_fit`), and what was
    /// removed.
    pub(crate) fn shared_notebooks(&self) -> Stamped<SharedNote> {
        self.shared_notebooks_counted().0
    }

    /// How many notes in notebooks on this computer are too many to share
    /// (the oldest), staying on this computer alone.
    pub fn shared_notebooks_left_out(&self) -> usize {
        self.shared_notebooks_counted().1
    }

    /// `shared_notebooks`, and how many notes it leaves out.
    fn shared_notebooks_counted(&self) -> (Stamped<SharedNote>, usize) {
        let revision = crate::manage::store::journal_revision();
        let books = self.kept_local_notebooks();
        let entries: Vec<SharedNote> = books
            .values()
            .filter(|nb| notebook_name(&nb.name).is_ok_and(|n| n == nb.name))
            .map(|nb| SharedNote {
                key: notebook_key(&nb.id),
                changed: nb.changed,
                name: Some(nb.name.clone()),
                journal: None,
            })
            .collect();
        let mut ids: Vec<&str> = books.keys().map(String::as_str).collect();
        if !books.contains_key(DEFAULT_LOCAL) {
            ids.push(DEFAULT_LOCAL);
        }
        let mut notes: Vec<SharedNote> = ids
            .into_iter()
            .flat_map(|id| self.store.journal_notes(Some(id)))
            .filter_map(|row| note_of(&row))
            .filter(|n| uid_ok(n.uid()))
            .filter_map(|n| {
                let journal = shared_journal(&n.journal);
                journal_sound(&journal).then(|| SharedNote {
                    key: note_key(&n.notebook, n.uid()),
                    changed: note_stamp(&journal),
                    name: None,
                    journal: Some(journal),
                })
            })
            .collect();
        // Newest first; of those changed at once, as a merge would order them.
        notes.sort_by(|a, b| b.changed.cmp(&a.changed).then_with(|| a.key.cmp(&b.key)));
        let candidates = notes.len();
        notes.truncate(MOST_JOURNAL_NOTES);
        let gone: Vec<Gone> = load_gone(&self.store)
            .into_iter()
            .map(|(message_id, at)| Gone { message_id, at })
            .collect();
        // How many fit: as last time, while nothing changed.
        let key = (self.store.path.clone(), revision, notes.len(), gone.len());
        let known = FITTED
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .filter(|(path, rev, n, g, _)| (path, *rev, *n, *g) == (&key.0, key.1, key.2, key.3))
            .map(|f| f.4);
        let fit = known.unwrap_or_else(|| {
            let fixed: Vec<Vec<u8>> = entries
                .iter()
                .map(|e| serde_json::to_vec(e).unwrap_or_default())
                .chain(
                    gone.iter()
                        .map(|g| serde_json::to_vec(g).unwrap_or_default()),
                )
                .collect();
            let each: Vec<Vec<u8>> = notes
                .iter()
                .map(|n| serde_json::to_vec(n).unwrap_or_default())
                .collect();
            let fit = notes_that_fit(&fixed, &each);
            *FITTED.lock().unwrap_or_else(|e| e.into_inner()) =
                Some((key.0, key.1, key.2, key.3, fit));
            fit
        });
        notes.truncate(fit);
        let list = Stamped {
            entries: entries.into_iter().chain(notes).collect(),
            gone,
        };
        // As a merge leaves it: a removal older than what's here now isn't
        // shared.
        (list.merge(Stamped::default(), now_ms()), candidates - fit)
    }

    /// Takes the notebooks as merged with another computer's
    /// (`shared_notebooks`, `Stamped::merge`), as changes: what changed or
    /// was removed here since the list was read stays. A notebook removed
    /// elsewhere while a note was added to it here (or elsewhere) stays,
    /// with that note. Returns whether anything here changed.
    pub(crate) fn take_shared_notebooks(&self, merged: &Stamped<SharedNote>) -> Result<bool> {
        check_shared_notebooks(merged)?;
        let _held = EDITS.lock().unwrap_or_else(|e| e.into_inner());
        let gone_here = load_gone(&self.store);
        // Removed here since: not brought back.
        let removed_here =
            |key: &str, changed: i64| gone_here.get(key).is_some_and(|at| *at >= changed);
        let mut changed = false;
        // Notes removed elsewhere, unless changed here since.
        for g in &merged.gone {
            if let Some(Key::Note(notebook, uid)) = parse_key(&g.message_id)
                && let Some(row) = self.store.journal_note(notebook, uid)
                && note_of(&row).is_some_and(|n| note_stamp(&n.journal) <= g.at)
            {
                self.store.remove_journal_note(notebook, uid)?;
                changed = true;
            }
        }
        let mut books = self.kept_local_notebooks();
        let mut written: HashSet<String> = HashSet::new();
        for e in &merged.entries {
            if removed_here(&e.key, e.changed) {
                continue;
            }
            match parse_key(&e.key) {
                Some(Key::Notebook(id)) => {
                    let Some(name) = e.name.clone() else {
                        continue;
                    };
                    if books.get(id).is_some_and(|nb| {
                        nb.changed > e.changed || (nb.changed == e.changed && nb.name == name)
                    }) {
                        continue;
                    }
                    let nb = Notebook {
                        id: id.to_owned(),
                        name,
                        source: LOCAL_SOURCE.to_owned(),
                        writable: true,
                        changed: e.changed,
                        ..Default::default()
                    };
                    self.save_notebook(&nb)?;
                    books.insert(nb.id.clone(), nb);
                    changed = true;
                }
                Some(Key::Note(notebook, uid)) => {
                    let Some(journal) = &e.journal else {
                        continue;
                    };
                    let here = self
                        .store
                        .journal_note(notebook, uid)
                        .as_ref()
                        .and_then(note_of);
                    if here.as_ref().is_some_and(|h| {
                        note_stamp(&h.journal) > e.changed || shared_journal(&h.journal) == *journal
                    }) {
                        continue;
                    }
                    let mut journal = journal.clone();
                    if let Some(h) = &here {
                        journal.source = h.journal.source.clone();
                    }
                    let note = UserNote {
                        notebook: notebook.to_owned(),
                        journal,
                        ..Default::default()
                    };
                    self.store.save_journal_note(
                        notebook,
                        uid,
                        note.changed(),
                        JournalState::Clean,
                        &serde_json::to_string(&note)?,
                    )?;
                    written.insert(notebook.to_owned());
                    changed = true;
                }
                None => {}
            }
        }
        // When each notebook was removed, the latest known.
        let removed_at = |key: &str| {
            let elsewhere = merged
                .gone
                .iter()
                .filter(|g| g.message_id == key)
                .map(|g| g.at);
            elsewhere.chain(gone_here.get(key).copied()).max()
        };
        // A note whose notebook isn't here (removed meanwhile): the
        // notebook again, so the note is seen; stamped just after its
        // removal, so the name the computer that kept it has wins
        // (`REVIVED`).
        for id in written {
            if id != DEFAULT_LOCAL && !books.contains_key(&id) {
                let key = notebook_key(&id);
                let name = merged
                    .entries
                    .iter()
                    .find(|e| e.key == key)
                    .and_then(|e| e.name.clone())
                    .unwrap_or_else(|| t!("manage-journal-unnamed-notebook").to_owned());
                let nb = Notebook {
                    id: id.clone(),
                    name,
                    source: LOCAL_SOURCE.to_owned(),
                    writable: true,
                    changed: removed_at(&key).map_or(0, |at| at + 1),
                    ..Default::default()
                };
                self.save_notebook(&nb)?;
                books.insert(id, nb);
            }
        }
        // Notebooks removed elsewhere: gone here too, unless renamed here
        // since; one with notes left (newer than its removal) stays.
        for g in &merged.gone {
            let Some(Key::Notebook(id)) = parse_key(&g.message_id) else {
                continue;
            };
            let Some(nb) = books.get(id) else {
                continue;
            };
            if nb.changed > g.at {
                continue;
            }
            if id == DEFAULT_LOCAL || !self.store.journal_notes_all(id).is_empty() {
                let mut kept = nb.clone();
                kept.changed = g.at + REVIVED;
                self.save_notebook(&kept)?;
            } else {
                self.store.remove_journal_notebook(id)?;
                if self.store.preference(DEFAULT_NOTEBOOK).as_deref() == Some(id) {
                    self.store.remove_preference(DEFAULT_NOTEBOOK)?;
                }
            }
            changed = true;
        }
        // The removals known, so the list here is the one merged.
        record_gone(
            &self.store,
            merged.gone.iter().map(|g| (g.message_id.clone(), g.at)),
        )?;
        Ok(changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_name_notebooks_and_notes_on_this_computer_alone() {
        assert_eq!(parse_key("nb:local:a"), Some(Key::Notebook("local:a")));
        assert_eq!(
            parse_key("note:local:a/x/y@picacho"),
            Some(Key::Note("local:a", "x/y@picacho"))
        );
        assert_eq!(parse_key("nb:local:"), None);
        assert_eq!(parse_key("nb:/calendars/me/notes/"), None);
        assert_eq!(parse_key("note:https://dav/x/uid"), None);
        assert_eq!(parse_key("note:local:a/"), None);
        assert_eq!(parse_key("other"), None);
        let j = Journal {
            uid: "u".into(),
            modified: 5,
            ..Default::default()
        };
        let note = SharedNote {
            key: "note:local:a/u".into(),
            changed: 5000,
            name: None,
            journal: Some(j.clone()),
        };
        assert!(entry_sound(&note));
        assert!(!entry_sound(&SharedNote {
            changed: 4000,
            ..note.clone()
        }));
        assert!(!entry_sound(&SharedNote {
            key: "note:local:a/v".into(),
            ..note.clone()
        }));
        assert!(!entry_sound(&SharedNote {
            journal: Some(Journal {
                description: "x".repeat(MAX_BODY + 1),
                ..j
            }),
            ..note
        }));
        let book = SharedNote {
            key: "nb:local:a".into(),
            changed: 0,
            name: Some("Diary".into()),
            journal: None,
        };
        assert!(entry_sound(&book));
        assert!(!entry_sound(&SharedNote {
            name: Some(" Diary\n".into()),
            ..book
        }));
    }
}
