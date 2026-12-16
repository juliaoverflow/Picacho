//! Large attachments and backups in a Tuta account's Tuta Drive
//! (`sync/tuta/drive.rs`), over the account's session: each request through
//! `with_tuta`, so what the session learns is saved as other Tuta work's
//! is. A link password, where the storage asks for one, is read from the
//! keychain (`outgoing::CLOUD_LINK_SECRET`) when the sharer is made.
use super::*;
use crate::sync::tuta::drive::{DriveTarget, LinkOptions, MAX_FILE};

/// The link password kept for Tuta Drive's links, where `storage` asks
/// for one; a missing one stops sharing rather than making open links.
pub(super) fn link_password(
    storage: &crate::manage::composing::CloudStorage,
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

/// What a file at `len` bytes is refused for, if it is: Tuta Drive's
/// uploads are held in memory whole.
pub(super) fn check_size(len: u64) -> Result<()> {
    ensure!(len <= MAX_FILE, t!("sync-tuta-drive-too-large"));
    Ok(())
}

/// Reads the file at `local` whole, for an upload.
fn read_upload(local: &std::path::Path) -> Result<Vec<u8>> {
    let upload = crate::manage::cloud::Upload::open(local)?;
    check_size(upload.len)?;
    let len = usize::try_from(upload.len).context("file too large")?;
    Ok(upload.into_bytes(len)?)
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
        let data = read_upload(local)?;
        self.backend.with_tuta(&self.account, |s| {
            s.drive_share(&self.target, &name, &data, &self.link)
        })
    }
    /// Checks Tuta Drive can be reached (and sets it up where it never was).
    pub fn check(&self) -> Result<()> {
        self.backend.with_tuta(&self.account, |s| s.drive_check())
    }
    /// Uploads `local` as `name` in `folder` (a backup: no link is made).
    pub fn put(&self, local: &std::path::Path, folder: &[String], name: &str) -> Result<()> {
        let name = crate::manage::backend::opened::safe_file_name(name);
        let data = read_upload(local)?;
        let target = DriveTarget::new(folder.to_vec());
        self.backend
            .with_tuta(&self.account, |s| s.drive_put(&target, &name, &data))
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
    pub(super) fn tuta_drive_sharer(
        &self,
        storage: &crate::manage::composing::CloudStorage,
    ) -> Result<TutaDriveSharer<'_>> {
        let account = self
            .store
            .accounts()?
            .into_iter()
            .find(|a| a.id == storage.account && a.tuta())
            .with_context(|| t!("manage-outgoing-cloud-account-gone"))?;
        let kept = if storage.link_password {
            crate::manage::store::read_secret_text(crate::manage::outgoing::CLOUD_LINK_SECRET)
                .ok()
                .flatten()
                .map(zeroize::Zeroizing::new)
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
}

#[cfg(test)]
#[path = "tuta_drive_tests.rs"]
mod tests;
