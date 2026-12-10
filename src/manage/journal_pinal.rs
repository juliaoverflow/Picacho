//! Notebooks in a zero-access Pinal account's sealed calendars: a
//! calendar there that takes journal entries (VJOURNAL) is a notebook, and
//! each of its notes an entry sealed here to the calendar's key before it
//! leaves, as its events are (`zero_access.rs`'s `za_dav_put`). Picacho
//! Server keeps them as it keeps the rest: random object names, the UID
//! only as `hash_uid`, the component kind.
//!
//! What `journal.rs` asks of a CalDAV server, the same way: notebooks
//! listed, only what changed since the last sync token read, writes and
//! removals conditional on the ETag read (refused as `dav::Changed`, so a
//! note changed elsewhere is kept beside the one written here), and a
//! calendar made for notes alone (`components` VJOURNAL).
use super::*;
use crate::manage::backend::zero_access::{self as za, ZaSession};
use crate::sync::caldav::{self, Journal, JournalRead};
use crate::sync::dav;
use crate::sync::za::api;

/// The session to the account's sealed calendars, opened once a sync (or
/// a change) first needs it.
#[derive(Default)]
pub(super) struct Session(std::cell::OnceCell<ZaSession>);

/// What a sealed calendar takes, as listed.
fn components(c: &api::Collection) -> Vec<String> {
    c.components
        .split(',')
        .map(|x| x.trim().to_ascii_uppercase())
        .filter(|x| !x.is_empty())
        .collect()
}

/// Whether sealed calendar `c` takes journal entries: it says so, or says
/// nothing of what it takes (as `caldav::journal_notebooks` reads CalDAV).
fn takes_journals(c: &api::Collection) -> bool {
    let kinds = components(c);
    kinds.is_empty() || kinds.iter().any(|k| k == "VJOURNAL")
}

/// A sealed calendar as a notebook's calendar, with its state now.
fn notebook_of(c: &api::Collection) -> caldav::Calendar {
    caldav::Calendar {
        href: format!("za:{}", c.id),
        name: c.name.clone(),
        writable: true,
        color: c.color.chars().take(7).collect(),
        state: dav::State {
            sync_token: c.sync_token.to_string(),
            ctag: String::new(),
        },
        components: components(c),
        ..Default::default()
    }
}

/// A write refused because the object changed there, as CalDAV's.
fn as_changed(e: anyhow::Error) -> anyhow::Error {
    if e.is::<api::Changed>() {
        anyhow::Error::new(dav::Changed)
    } else {
        e
    }
}

impl Backend {
    /// The session of `s`, opened (listing the calendars, and making
    /// their folder keys where the server asks) if it isn't yet.
    fn pinal_session<'s>(&self, a: &Account, s: &'s Session) -> Result<&'s ZaSession> {
        if let Some(session) = s.0.get() {
            return Ok(session);
        }
        let (session, _, _) = self.za_collections(a, "calendar")?;
        Ok(s.0.get_or_init(|| session))
    }
    /// The account's sealed calendars that take journal entries.
    pub(super) fn pinal_notebooks(
        &self,
        a: &Account,
        s: &Session,
    ) -> Result<Vec<caldav::Calendar>> {
        let (session, _, list) = self.za_collections(a, "calendar")?;
        let _ = s.0.set(session);
        Ok(list
            .iter()
            .filter(|c| takes_journals(c))
            .map(notebook_of)
            .collect())
    }
    /// Reads notebook `cal`'s entries: only what changed since `previous`
    /// (its state when last read), nothing where its sync token is the
    /// same; `known` is what was read then, as (href, ETag).
    pub(super) fn pinal_read_journals(
        &self,
        a: &Account,
        s: &Session,
        cal: &caldav::Calendar,
        previous: Option<&dav::State>,
        known: &[(String, String)],
    ) -> Result<JournalRead> {
        let id = za::dav_collection(&cal.href)?.to_owned();
        let since: i64 = previous
            .and_then(|p| p.sync_token.parse().ok())
            .unwrap_or(0);
        let known_hrefs = || known.iter().map(|(h, _)| h.clone());
        if since > 0 && cal.state.sync_token == since.to_string() {
            return Ok(JournalRead {
                fetched: Vec::new(),
                kept: known_hrefs().collect(),
                state: dav::State {
                    sync_token: since.to_string(),
                    ctag: String::new(),
                },
            });
        }
        let session = self.pinal_session(a, s)?;
        let collection = api::Collection {
            id: id.clone(),
            kind: "calendar".to_owned(),
            name: cal.name.clone(),
            color: cal.color.clone(),
            description: String::new(),
            components: cal.components.join(","),
            sync_token: cal.state.sync_token.parse().unwrap_or(0),
            seal_to: None,
        };
        let delta = self.za_dav_changes(session, &collection, since)?;
        let href_of = |name: &str| format!("za:{id}/{name}");
        let touched: HashSet<String> = delta
            .changed
            .iter()
            .map(|(name, _, _)| href_of(name))
            .chain(delta.deleted.iter().map(|name| href_of(name)))
            .collect();
        let mut fetched = Vec::new();
        for (name, etag, text) in &delta.changed {
            // Events and tasks in a calendar that takes every kind aren't
            // notes.
            if let Some(j) = caldav::parse_journal(text) {
                fetched.push((href_of(name), etag.clone(), j));
            }
            if fetched.len() >= caldav::MAX_JOURNAL_ENTRIES {
                break;
            }
        }
        let kept = if delta.whole {
            HashSet::new()
        } else {
            known_hrefs().filter(|h| !touched.contains(h)).collect()
        };
        Ok(JournalRead {
            fetched,
            kept,
            state: dav::State {
                sync_token: delta.token.to_string(),
                ctag: String::new(),
            },
        })
    }
    /// Seals entry `j` and stores it in notebook `cal`: new where `href` is
    /// empty, else in place of the version `etag` (refused with
    /// `dav::Changed` where it changed there). Where it is, its ETag, and
    /// the entry as written.
    pub(super) fn pinal_save_journal(
        &self,
        a: &Account,
        s: &Session,
        cal: &caldav::Calendar,
        href: &str,
        etag: &str,
        j: &Journal,
    ) -> Result<(String, String, Journal)> {
        ensure!(
            !j.uid.trim().is_empty(),
            t!("sync-caldav-the-event-has-no-identifier")
        );
        let collection = za::dav_collection(&cal.href)?.to_owned();
        let name = if href.is_empty() {
            za::new_object_name(".ics")
        } else {
            za::dav_object(href, ".ics")
                .filter(|(c, _)| *c == collection)
                .with_context(|| t!("sync-caldav-this-event-has-no-resource-name"))?
                .1
        };
        let text = caldav::journal_text(j, chrono::Utc::now().timestamp());
        let session = self.pinal_session(a, s)?;
        // An entry read before is replaced only as it was read; a new one
        // only where nothing has its name.
        let if_match = (!href.is_empty()).then_some(etag);
        let new_etag = self
            .za_dav_put(session, &collection, "calendar", &name, &text, if_match)
            .map_err(as_changed)?;
        Ok((
            format!("za:{collection}/{name}"),
            new_etag,
            Journal {
                source: text,
                ..j.clone()
            },
        ))
    }
    /// Removes the entry at `href` from notebook `collection`, if it's still
    /// the version `etag` (gone already is done).
    pub(super) fn pinal_delete_journal(
        &self,
        a: &Account,
        s: &Session,
        collection: &str,
        href: &str,
        etag: &str,
    ) -> Result<()> {
        if href.is_empty() {
            return Ok(());
        }
        let notebook = za::dav_collection(collection)?;
        let (c, name) = za::dav_object(href, ".ics")
            .filter(|(c, _)| c == notebook)
            .with_context(|| t!("sync-caldav-this-event-has-no-resource-name"))?;
        let session = self.pinal_session(a, s)?;
        session
            .api
            .delete_object(&c, &name, Some(etag).filter(|e| !e.is_empty()))
            .map_err(as_changed)
    }
    /// Makes a sealed calendar for notes alone named `name`.
    pub(super) fn pinal_create_notebook(
        &self,
        a: &Account,
        s: &Session,
        name: &str,
    ) -> Result<caldav::Calendar> {
        let name = name.trim();
        ensure!(!name.is_empty(), t!("sync-caldav-give-the-calendar-a-name"));
        let session = self.pinal_session(a, s)?;
        let made = session
            .api
            .create_collection("calendar", name, "", "VJOURNAL")?;
        // Entries are sealed to it from the next sync, which lists it
        // (making its folder key where the server asks for one).
        let mut cal = notebook_of(&made);
        cal.components = vec!["VJOURNAL".to_owned()];
        // Its entries are read whole the first time.
        cal.state = dav::State::default();
        Ok(cal)
    }
    /// Renames sealed notebook `id`.
    pub(super) fn pinal_rename_notebook(
        &self,
        a: &Account,
        s: &Session,
        id: &str,
        name: &str,
    ) -> Result<()> {
        let collection = za::dav_collection(id)?;
        self.pinal_session(a, s)?
            .api
            .update_collection(collection, Some(name), None)
    }
    /// Deletes sealed notebook `id`, with its entries.
    pub(super) fn pinal_delete_notebook(&self, a: &Account, s: &Session, id: &str) -> Result<()> {
        let collection = za::dav_collection(id)?;
        self.pinal_session(a, s)?.api.delete_collection(collection)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn collection(components: &str) -> api::Collection {
        api::Collection {
            id: "c7".into(),
            kind: "calendar".into(),
            name: "Journal".into(),
            color: "#336699ff".into(),
            description: String::new(),
            components: components.into(),
            sync_token: 12,
            seal_to: None,
        }
    }

    #[test]
    fn calendars_taking_journal_entries_are_notebooks() {
        assert!(takes_journals(&collection("VJOURNAL")));
        assert!(takes_journals(&collection("VEVENT, vjournal")));
        assert!(takes_journals(&collection("")));
        assert!(!takes_journals(&collection("VEVENT,VTODO")));
        let cal = notebook_of(&collection("VJOURNAL"));
        assert_eq!(cal.href, "za:c7");
        assert_eq!(cal.color, "#336699");
        assert_eq!(cal.state.sync_token, "12");
        assert_eq!(cal.components, ["VJOURNAL"]);
    }

    #[test]
    fn a_refused_write_reads_as_changed() {
        assert!(as_changed(anyhow::anyhow!(api::Changed)).is::<dav::Changed>());
        assert!(!as_changed(anyhow::anyhow!("other")).is::<dav::Changed>());
    }
}
