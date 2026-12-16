//! A Tuta account's labels and folders changed from Picacho
//! (`sync::tuta::labels`): a label's colour, name and deletion from
//! Settings, and a folder moved under another (Move Folder To…, as JMAP's
//! are). Messages here labelled with a label renamed or deleted are read
//! again, so they show what Tuta now says; a moved folder's mail keeps its
//! rows, which follow it to its new path.
use super::*;
use crate::sync::tuta::{self, labels::Label};

/// The most messages read again after a label changed.
const MAX_RELABELLED: usize = 20_000;

/// The folders whose paths changed between two listings, by id: (old,
/// new). Labels aren't folders, and stay out.
pub(super) fn moved_folders(
    before: &[tuta::Folder],
    after: &[tuta::Folder],
) -> Vec<(String, String)> {
    before
        .iter()
        .filter(|f| f.exclusive() && !f.path.is_empty())
        .filter_map(|old| {
            let new = after.iter().find(|n| n.id == old.id)?;
            (new.path != old.path).then(|| (old.path.clone(), new.path.clone()))
        })
        .collect()
}

/// The label at `path` among `labels`.
pub(super) fn label_at<'a>(labels: &'a [Label], path: &str) -> Result<&'a Label> {
    labels
        .iter()
        .find(|l| l.path == path)
        .with_context(|| t!("sync-tuta-that-folder-no-longer-exists"))
}

/// A label's path with its last part renamed.
pub(super) fn renamed_path(path: &str, leaf: &str) -> String {
    match path.rsplit_once('/') {
        Some((parent, _)) => format!("{parent}/{leaf}"),
        None => leaf.to_owned(),
    }
}

impl Backend {
    /// Gives a Tuta label a colour, or none.
    pub fn tuta_label_color(&self, a: &Account, path: &str, color: Option<u32>) -> Result<()> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        self.with_tuta_locked(a, |s| {
            let id = label_at(&s.labels(), path)?.id.clone();
            s.update_label(&id, None, Some(color))?;
            s.reload_folders()
        })
    }
    /// Renames a Tuta label; its messages here show the new name. Returns
    /// its path now.
    pub fn tuta_rename_label(&self, a: &Account, path: &str, leaf: &str) -> Result<String> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        let leaf = tuta::labels::label_name(leaf)?;
        let renamed = renamed_path(path, &leaf);
        self.with_tuta_locked(a, |s| {
            let labels = s.labels();
            let id = label_at(&labels, path)?.id.clone();
            ensure!(
                !labels
                    .iter()
                    .any(|l| l.id != id && l.path.eq_ignore_ascii_case(&renamed)),
                t!("sync-tuta-label-exists", name = renamed.clone())
            );
            s.update_label(&id, Some(&leaf), None)?;
            s.reload_folders()
        })?;
        self.relabel_tuta(a, path)?;
        Ok(renamed)
    }
    /// Deletes a Tuta label: its messages lose it, here too.
    pub fn tuta_delete_label(&self, a: &Account, path: &str) -> Result<()> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        self.with_tuta_locked(a, |s| {
            let id = label_at(&s.labels(), path)?.id.clone();
            let folder = s
                .folders()
                .into_iter()
                .find(|f| f.id == id)
                .with_context(|| t!("sync-tuta-that-folder-no-longer-exists"))?;
            s.delete_folder(&folder)?;
            s.reload_folders()
        })?;
        self.relabel_tuta(a, path)
    }
    /// Reads again the messages here labelled `old`.
    fn relabel_tuta(&self, a: &Account, old: &str) -> Result<()> {
        let rows = self.store.ids_labelled(&a.id, old, MAX_RELABELLED)?;
        let prefix = format!("{}:tuta:", a.id);
        let ids: Vec<safe_email_bridge::ids::IdTuple> = rows
            .iter()
            .filter_map(|r| tuta::parse_key(r.strip_prefix(&prefix)?))
            .collect();
        if ids.is_empty() {
            return Ok(());
        }
        let lock = self.account_lock(&a.id);
        let _operation = lock.lock().unwrap();
        // Those Tuta no longer has go with the next check of their folder.
        self.tuta_rows(a, &ids).map(drop)
    }
    /// Moves one of the account's Tuta folders under another of its
    /// mailbox (`parent`), or to that mailbox's top; the rows of its mail
    /// and of the folders inside it follow them. Callers hold the lock.
    pub(super) fn move_folder_tuta(
        &self,
        a: &Account,
        name: &str,
        parent: Option<&str>,
    ) -> Result<FolderChange> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        if let Some(p) = parent {
            ensure!(
                p != name && !p.starts_with(&format!("{name}/")),
                t!("manage-jmap-a-folder-cant-go-inside-itself")
            );
        }
        let change = self.with_tuta(a, |s| {
            let before = s.folders();
            let id = super::tuta::folder_for(&before, &Mailbox::Remote(name.to_owned()))?;
            let parent = parent
                .map(|p| super::tuta::folder_for(&before, &Mailbox::Remote(p.to_owned())))
                .transpose()?;
            s.move_folder(&id, parent.as_ref())?;
            s.reload_folders()?;
            let after = s.folders();
            let folders = super::tuta::remote_folders(&after);
            self.store.save_folders(&a.id, &folders)?;
            Ok(FolderChange {
                moved: moved_folders(&before, &after),
                folders,
            })
        })?;
        self.store.rename_remotes(&a.id, &change.moved)?;
        Ok(change)
    }
}

#[cfg(test)]
#[path = "tuta_labels_tests.rs"]
mod tests;
