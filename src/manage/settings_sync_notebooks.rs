//! The Notebooks group: notebooks on this computer and their notes
//! (`journal::share`), shared sealed with the passphrase, in a list of
//! their own. Encrypted only, as notes are the person's own writing.
//!
//! Unlike settings, notebooks aren't joined (`Joined`): a computer joining
//! has its notebooks merged with the others', none taken over.
use super::*;
use crate::manage::backend::journal::{SharedNote, check_shared_notebooks};

/// Where the list is kept on servers with METADATA, and the kind of note
/// it's kept in otherwise.
const ENTRY: &str = "/private/vendor/tech.pinal.picacho/notebooks-sealed";
pub(crate) const NOTE: &str = "encrypted-notebooks";

/// Held while the list here is merged with the server's.
static MERGING: Mutex<()> = Mutex::new(());

pub(super) fn state_key(account: &str) -> String {
    format!("settings_sync_notebooks_synced:{account}")
}

pub(super) fn load(b: &Backend, _account: &str) -> Stamped<SharedNote> {
    b.shared_notebooks()
}
pub(super) fn store(b: &Backend, _account: &str, merged: &Stamped<SharedNote>) -> Result<()> {
    if b.take_shared_notebooks(merged)? {
        note_applied(&b.store, &[Group::Notebooks])?;
    }
    Ok(())
}
fn check(_: &Backend, list: &Stamped<SharedNote>) -> Result<()> {
    check_shared_notebooks(list)
}

/// Notebooks on this computer (`shared`), sealed.
pub(crate) static NOTEBOOKS_LIST: ListKind<SharedNote> = ListKind {
    note: NOTE,
    entry: ENTRY,
    gone_entry: None,
    state_key,
    load,
    store,
    guard: &MERGING,
    always_lock: false,
    codec: Some(&CODEC),
    check: Some(check),
    every: shared::SYNC_EVERY,
};
