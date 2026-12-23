//! A Proton account's Proton Drive files and Proton Pass items (Settings →
//! the account → Proton Drive, Proton Pass): through the account's own
//! session (`sync/proton/drive_browse.rs`, `sync/proton/pass_items.rs`).
//! Pass goes through the Pass session its aliases were connected with,
//! where builds sign in to Pass apart (`forwarding::with_proton_pass`).
use super::*;
pub use crate::sync::proton::drive::browse::{DriveFolder, Place, Signed, movable};
pub use crate::sync::proton::pass_items::{
    Edit, Kind, LOGIN_KEYS, Listed, Opened, Vault, totp_code,
};

impl Backend {
    fn proton_only(a: &Account) -> Result<()> {
        ensure!(
            a.provider == Provider::Proton,
            t!("manage-proton-extras-proton-only")
        );
        Ok(())
    }
    /// A folder (`None`: My files' root).
    pub fn proton_drive_folder(&self, a: &Account, folder: Option<&Place>) -> Result<DriveFolder> {
        Self::proton_only(a)?;
        self.with_proton(a, |s| s.drive_folder(folder))
    }
    /// What others shared with the account.
    pub fn proton_drive_shared(&self, a: &Account) -> Result<DriveFolder> {
        Self::proton_only(a)?;
        self.with_proton(a, |s| s.drive_shared_with_me())
    }
    pub fn proton_drive_make_folder(&self, a: &Account, parent: &Place, name: &str) -> Result<()> {
        Self::proton_only(a)?;
        self.with_proton(a, |s| s.drive_make_folder(parent, name))
    }
    pub fn proton_drive_rename(&self, a: &Account, item: &Place, name: &str) -> Result<()> {
        Self::proton_only(a)?;
        self.with_proton(a, |s| s.drive_rename(item, name))
    }
    pub fn proton_drive_move(&self, a: &Account, items: &[Place], target: &Place) -> Result<()> {
        Self::proton_only(a)?;
        self.with_proton(a, |s| s.drive_move(items, target))
    }
    pub fn proton_drive_trash(&self, a: &Account, items: &[Place]) -> Result<()> {
        Self::proton_only(a)?;
        self.with_proton(a, |s| s.drive_trash(items))
    }
    /// Downloads a file to `to`; what its signature says of its author.
    pub fn proton_drive_download(
        &self,
        a: &Account,
        item: &Place,
        to: &std::path::Path,
    ) -> Result<Signed> {
        Self::proton_only(a)?;
        self.with_proton(a, |s| s.drive_download(item, to))
    }
    /// Uploads local file `from` into folder `parent`.
    pub fn proton_drive_upload(
        &self,
        a: &Account,
        parent: &Place,
        from: &std::path::Path,
    ) -> Result<()> {
        Self::proton_only(a)?;
        self.with_proton(a, |s| s.drive_upload(parent, from))
    }

    /// The account's Pass vaults and their items.
    pub fn proton_pass_items(&self, a: &Account) -> Result<(Vec<Vault>, Vec<Listed>)> {
        Self::proton_only(a)?;
        crate::manage::forwarding::with_proton_pass(self, &a.id, |s| s.pass_items())
    }
    pub fn proton_pass_item(&self, a: &Account, vault: &str, item: &str) -> Result<Opened> {
        Self::proton_only(a)?;
        crate::manage::forwarding::with_proton_pass(self, &a.id, |s| s.pass_item(vault, item))
    }
    /// Makes a login (`login`) or a note.
    pub fn proton_pass_create(
        &self,
        a: &Account,
        vault: &str,
        login: bool,
        edit: &Edit,
    ) -> Result<()> {
        Self::proton_only(a)?;
        crate::manage::forwarding::with_proton_pass(self, &a.id, |s| {
            s.pass_create(vault, login, edit)
        })
    }
    /// Saves a file attached to an item to `to` (written beside it first,
    /// then renamed over it).
    pub fn proton_pass_save_file(
        &self,
        a: &Account,
        vault: &str,
        item: &str,
        file: &str,
        to: &std::path::Path,
    ) -> Result<()> {
        Self::proton_only(a)?;
        let data = crate::manage::forwarding::with_proton_pass(self, &a.id, |s| {
            s.pass_file(vault, item, file)
        })?;
        let partial = to.with_extension("picacho-part");
        crate::sys::fs::write(&partial, &*data)
            .and_then(|()| crate::sys::fs::rename(&partial, to))
            .inspect_err(|_| {
                let _ = crate::sys::fs::remove_file(&partial);
            })?;
        Ok(())
    }
    pub fn proton_pass_update(
        &self,
        a: &Account,
        vault: &str,
        item: &str,
        edit: &Edit,
    ) -> Result<()> {
        Self::proton_only(a)?;
        crate::manage::forwarding::with_proton_pass(self, &a.id, |s| {
            s.pass_update(vault, item, edit)
        })
    }
    pub fn proton_pass_trash(&self, a: &Account, vault: &str, item: &str) -> Result<()> {
        Self::proton_only(a)?;
        crate::manage::forwarding::with_proton_pass(self, &a.id, |s| s.pass_trash(vault, item))
    }
}
