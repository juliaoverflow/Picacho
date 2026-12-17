//! Large attachments and backups in a Tuta account's Tuta Drive
//! (`sync/tuta/drive.rs`), over the account's session: each request through
//! `with_tuta`, so what the session learns is saved as other Tuta work's
//! is. Files are read from disk a blob at a time as they're uploaded. A
//! link password, where the storage asks for one, is read from the keychain
//! (`outgoing::CLOUD_LINK_SECRET`) when the sharer is made.
//!
//! Links already sent from the storage set up can be listed, copied again,
//! given another lifetime or password, or ended (Settings → Composing →
//! Large attachments).
use super::*;
use crate::manage::composing::{CloudKind, CloudStorage};
use crate::sync::tuta::drive::{
    DriveTarget, FileSource, LinkChange, LinkOptions, LinkPassword, SharedLink,
};

/// The link password kept for Tuta Drive's links, where `storage` asks
/// for one; a missing one stops sharing rather than making open links.
pub(super) fn link_password(
    storage: &CloudStorage,
    kept: Option<zeroize::Zeroizing<String>>,
) -> Result<Option<zeroize::Zeroizing<String>>> {
    if !storage.link_password {
        return Ok(None);
    }
    let password = kept
        .filter(|p| !p.trim().is_empty())
        .with_context(|| t!("manage-cloud-tuta-link-password-missing"))?;
    crate::sync::tuta::drive::check_link_password(&password)?;
    Ok(Some(password))
}

/// The link password kept in the keychain, where there is one.
fn kept_link_password() -> Option<zeroize::Zeroizing<String>> {
    crate::manage::store::read_secret_text(crate::manage::outgoing::CLOUD_LINK_SECRET)
        .ok()
        .flatten()
        .map(zeroize::Zeroizing::new)
}

/// The file at `local`, to be read as it's uploaded.
fn source(local: &std::path::Path) -> Result<FileSource> {
    Ok(FileSource::new(crate::manage::cloud::Upload::open(local)?))
}

/// How a link sent before is to change, as Settings asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkEdit {
    /// Ends `n` days from now (0: never).
    Expire(u32),
    /// Opens with the link password kept for the storage.
    UsePassword,
    /// Opens without a password.
    NoPassword,
}

/// Shares one message's large attachments from a Tuta account's Tuta
/// Drive, into a folder of the message's own made with the first file.
pub struct TutaDriveSharer<'a> {
    backend: &'a Backend,
    account: Account,
    target: DriveTarget,
    link: LinkOptions,
}

impl TutaDriveSharer<'_> {
    /// Uploads `local` as `name` and returns its public link.
    pub fn share(&self, local: &std::path::Path, name: &str) -> Result<String> {
        let name = crate::manage::backend::opened::safe_file_name(name);
        let mut source = source(local)?;
        self.backend.with_tuta(&self.account, |s| {
            s.drive_share(&self.target, &name, &mut source, &self.link)
        })
    }
    /// Checks Tuta Drive can be reached (and sets it up where it never was).
    pub fn check(&self) -> Result<()> {
        self.backend.with_tuta(&self.account, |s| s.drive_check())
    }
    /// Uploads `local` as `name` in `folder` (a backup: no link is made).
    pub fn put(&self, local: &std::path::Path, folder: &[String], name: &str) -> Result<()> {
        let name = crate::manage::backend::opened::safe_file_name(name);
        let mut source = source(local)?;
        let target = DriveTarget::new(folder.to_vec());
        self.backend
            .with_tuta(&self.account, |s| s.drive_put(&target, &name, &mut source))
    }
    /// The names of the files in `folder`.
    pub fn list(&self, folder: &[String]) -> Result<Vec<String>> {
        let target = DriveTarget::new(folder.to_vec());
        self.backend
            .with_tuta(&self.account, |s| s.drive_list(&target))
    }
    /// Moves the file `name` in `folder` to Tuta Drive's trash.
    pub fn delete(&self, folder: &[String], name: &str) -> Result<()> {
        let target = DriveTarget::new(folder.to_vec());
        self.backend
            .with_tuta(&self.account, |s| s.drive_trash(&target, name))
    }
}

impl Backend {
    /// What shares large attachments from the Tuta Drive of `storage`'s
    /// account, with its links' password and lifetime.
    pub(super) fn tuta_drive_sharer(&self, storage: &CloudStorage) -> Result<TutaDriveSharer<'_>> {
        let account = self.tuta_drive_account(storage)?;
        let kept = if storage.link_password {
            kept_link_password()
        } else {
            None
        };
        Ok(TutaDriveSharer {
            backend: self,
            account,
            target: DriveTarget::new(crate::manage::cloud::message_folder(&storage.folder)),
            link: LinkOptions {
                password: link_password(storage, kept)?,
                expire_days: storage.expire_days,
            },
        })
    }
    /// The Tuta account whose Tuta Drive `storage` is, where it is one
    /// (and the organization allows it).
    fn tuta_drive_account(&self, storage: &CloudStorage) -> Result<Account> {
        ensure!(
            storage.kind == CloudKind::TutaDrive,
            t!("manage-cloud-tuta-links-not-tuta-drive")
        );
        ensure!(
            crate::manage::policy::current().cloud_allowed(storage.kind),
            t!("manage-outgoing-cloud-not-allowed")
        );
        self.store
            .accounts()?
            .into_iter()
            .find(|a| a.id == storage.account && a.tuta())
            .with_context(|| t!("manage-outgoing-cloud-account-gone"))
    }
    /// The links sent from `storage`'s folder, newest first.
    pub fn tuta_drive_links(&self, storage: &CloudStorage) -> Result<Vec<SharedLink>> {
        let a = self.tuta_drive_account(storage)?;
        let target = DriveTarget::new(crate::manage::cloud::storage_folder(&storage.folder));
        self.with_tuta(&a, |s| s.drive_links(&target))
    }
    /// The link of `file` (`list/element`), as it opens now.
    pub fn tuta_drive_link(&self, storage: &CloudStorage, file: &str) -> Result<String> {
        let a = self.tuta_drive_account(storage)?;
        self.with_tuta(&a, |s| s.drive_link(file))
    }
    /// Changes the link of `file` as `edit` says; returns it as it opens
    /// now (a new link where its password changed).
    pub fn tuta_drive_change_link(
        &self,
        storage: &CloudStorage,
        file: &str,
        edit: LinkEdit,
    ) -> Result<String> {
        let a = self.tuta_drive_account(storage)?;
        let change = link_change(edit, kept_link_password())?;
        self.with_tuta(&a, |s| s.drive_change_link(file, &change))
    }
    /// Ends the link of `file`; the file stays in Tuta Drive.
    pub fn tuta_drive_unshare(&self, storage: &CloudStorage, file: &str) -> Result<()> {
        let a = self.tuta_drive_account(storage)?;
        self.with_tuta(&a, |s| s.drive_unshare(file))
    }
}

/// What `edit` asks of the link, `kept` being the link password in the
/// keychain.
pub(super) fn link_change(
    edit: LinkEdit,
    kept: Option<zeroize::Zeroizing<String>>,
) -> Result<LinkChange> {
    Ok(match edit {
        LinkEdit::Expire(days) => LinkChange {
            expire_days: Some(days),
            password: LinkPassword::Keep,
        },
        LinkEdit::UsePassword => {
            let password = kept
                .filter(|p| !p.trim().is_empty())
                .with_context(|| t!("manage-cloud-tuta-link-password-missing"))?;
            crate::sync::tuta::drive::check_link_password(&password)?;
            LinkChange {
                expire_days: None,
                password: LinkPassword::Set(password),
            }
        }
        LinkEdit::NoPassword => LinkChange {
            expire_days: None,
            password: LinkPassword::Remove,
        },
    })
}

#[cfg(test)]
#[path = "tuta_drive_tests.rs"]
mod tests;
