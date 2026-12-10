//! Tasks and notes kept as files in a Proton account's Proton Drive,
//! end-to-end encrypted to the account's keys as everything in Drive is:
//! names, contents and revisions encrypted on this device by the bridge's
//! Drive client before they leave.
//!
//! Each task list and each notebook is a folder (`Picacho/Tasks/<list>`,
//! `Picacho/Notes/<notebook>`, `Area::path`), and each task or note a file
//! of its own in it: one iCalendar object (`.ics`). A file's active
//! revision is its version: a change is written as a new revision only
//! over the one read, and one changed (or removed) elsewhere meanwhile is
//! refused as `dav::Changed`, as a CalDAV server refuses it.
//!
//! What manage asks of it is `PimStore`, so it can be tried against an
//! in-memory one; `DriveItems` is Proton Drive's.
use super::{DriveClient, Session, block_on, explained};
use anyhow::{Result, anyhow, ensure};
use protected_email_bridge::Error as ProtonError;
use protected_email_bridge::drive::{self, ConflictDetails, upload::UploadParams};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The largest task or note read, in octets.
pub const MAX_ITEM: usize = 1024 * 1024;
/// The most folders (lists, notebooks) and files of one folder read.
pub const MAX_FOLDERS: usize = 200;
pub const MAX_FILES: usize = 10_000;

/// What Picacho keeps in Proton Drive.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Area {
    Tasks,
    Notes,
}

impl Area {
    /// Its folder's path from Drive's root.
    pub fn path(self) -> [&'static str; 2] {
        [
            "Picacho",
            match self {
                Area::Tasks => "Tasks",
                Area::Notes => "Notes",
            },
        ]
    }
}

/// A folder or file: its link id, its name, and (a file's) active revision.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    pub link: String,
    pub name: String,
    pub revision: String,
}

/// Folders of files kept for Picacho: Proton Drive's (`DriveItems`), or
/// one in memory in tests.
pub trait PimStore {
    /// The folders in `area`'s folder (made where missing).
    fn folders(&self, area: Area) -> Result<Vec<Entry>>;
    /// Makes folder `name` in `area`'s folder; one there already of that
    /// name is the one given.
    fn create_folder(&self, area: Area, name: &str) -> Result<Entry>;
    fn rename_folder(&self, link: &str, name: &str) -> Result<()>;
    /// Moves a folder, with its files, to Drive's trash.
    fn trash_folder(&self, link: &str) -> Result<()>;
    /// The files in folder `folder`, each with its active revision.
    fn files(&self, folder: &str) -> Result<Vec<Entry>>;
    /// A file's content (at most `MAX_ITEM` octets).
    fn read(&self, link: &str) -> Result<Vec<u8>>;
    /// Makes file `name` in `folder`: refused with `dav::Changed` where
    /// one of that name is there already.
    fn create_file(&self, folder: &str, name: &str, data: &[u8]) -> Result<Entry>;
    /// Writes a new revision of `link` over `revision`, the one read: its
    /// new revision; refused with `dav::Changed` where it changed or went.
    fn replace_file(&self, link: &str, revision: &str, data: &[u8]) -> Result<String>;
    /// Moves file `link` to Drive's trash if it's still at `revision`
    /// (gone already is done); refused with `dav::Changed` where it changed.
    fn trash_file(&self, link: &str, revision: &str) -> Result<()>;
}

/// Refused because it changed (or went) since it was read: as CalDAV's.
fn changed() -> anyhow::Error {
    anyhow::Error::new(crate::sync::dav::Changed)
}

/// A failure, `dav::Changed` where it says another version is there: a
/// name taken (2500), a revision no longer current (2000), or gone (2501).
fn refused(e: ProtonError) -> anyhow::Error {
    if drive::is_conflict(&e)
        || drive::is_gone(&e)
        || drive::code(&e) == Some(drive::codes::INVALID_REQUIREMENTS)
    {
        changed()
    } else {
        explained(e)
    }
}

/// Where each area's folder is, once found: (volume, link).
pub(in crate::sync::proton) type Areas = Arc<Mutex<HashMap<Area, (String, String)>>>;

/// Proton Drive's folders for Picacho, through the account's Drive client.
pub struct DriveItems {
    client: Arc<DriveClient>,
    areas: Areas,
}

impl Session {
    /// The account's folders for tasks and notes in Proton Drive.
    pub fn drive_items(&self) -> Result<DriveItems> {
        Ok(DriveItems {
            client: self.drive_client()?,
            areas: self.drive_areas.clone(),
        })
    }
}

impl DriveItems {
    /// The volume everything is in: the main one's.
    async fn volume(&self) -> Result<String> {
        Ok(self
            .client
            .main_root()
            .await
            .map_err(explained)?
            .volume_id
            .clone())
    }
    /// `area`'s folder, found or made under the root: (volume, link).
    async fn area(&self, area: Area) -> Result<(String, String)> {
        if let Some(found) = self.areas.lock().unwrap().get(&area).cloned() {
            return Ok(found);
        }
        let root = self.client.main_root().await.map_err(explained)?;
        let vol = root.volume_id.clone();
        let mut parent = root.node.link_id().to_owned();
        for name in area.path() {
            parent = self.folder_in(&vol, &parent, name).await?;
        }
        let found = (vol, parent);
        self.areas.lock().unwrap().insert(area, found.clone());
        Ok(found)
    }
    /// Folder `name` in `parent`, made where it isn't there.
    async fn folder_in(&self, vol: &str, parent: &str, name: &str) -> Result<String> {
        match self.client.create_folder(vol, parent, name, None).await {
            Ok(id) => Ok(id),
            Err(e) => match ConflictDetails::of(&e).and_then(|c| c.conflict_link_id) {
                Some(existing) => Ok(existing),
                None => Err(explained(e)),
            },
        }
    }
    /// The active revision of file `link` now; None where it's gone.
    async fn current(&self, vol: &str, link: &str) -> Result<Option<String>> {
        match self.client.refresh_node(vol, link).await {
            Ok(n) if n.is_listed() => {
                Ok(n.details.active_revision().map(|r| r.revision_id.clone()))
            }
            Ok(_) => Ok(None),
            Err(e) if drive::is_gone(&e) || matches!(e, ProtonError::NotFound(_)) => Ok(None),
            Err(e) => Err(explained(e)),
        }
    }
    fn params(name: &str, data: &[u8]) -> UploadParams {
        UploadParams {
            media_type: Some("text/calendar".into()),
            name: name.to_owned(),
            size: Some(data.len() as u64),
            ..Default::default()
        }
    }
}

impl PimStore for DriveItems {
    fn folders(&self, area: Area) -> Result<Vec<Entry>> {
        block_on(async {
            let (vol, folder) = self.area(area).await?;
            let children = self
                .client
                .list_children(&vol, &folder, true)
                .await
                .map_err(explained)?;
            Ok(children
                .iter()
                .filter(|n| n.is_listed() && n.details.is_folder())
                .filter_map(|n| {
                    Some(Entry {
                        link: n.link_id().to_owned(),
                        name: n.name().ok()?.to_owned(),
                        revision: String::new(),
                    })
                })
                .take(MAX_FOLDERS)
                .collect())
        })
    }
    fn create_folder(&self, area: Area, name: &str) -> Result<Entry> {
        block_on(async {
            let (vol, parent) = self.area(area).await?;
            let link = self.folder_in(&vol, &parent, name).await?;
            Ok(Entry {
                link,
                name: name.to_owned(),
                revision: String::new(),
            })
        })
    }
    fn rename_folder(&self, link: &str, name: &str) -> Result<()> {
        block_on(async {
            let vol = self.volume().await?;
            self.client
                .rename(&vol, link, name, None, false)
                .await
                .map_err(explained)
        })
    }
    fn trash_folder(&self, link: &str) -> Result<()> {
        block_on(async {
            let vol = self.volume().await?;
            match self.client.trash(&vol, &[link.to_owned()]).await {
                Ok(_) => Ok(()),
                Err(e) if drive::is_gone(&e) => Ok(()),
                Err(e) => Err(explained(e)),
            }
        })
    }
    fn files(&self, folder: &str) -> Result<Vec<Entry>> {
        block_on(async {
            let vol = self.volume().await?;
            let children = self
                .client
                .list_children(&vol, folder, false)
                .await
                .map_err(explained)?;
            Ok(children
                .iter()
                .filter(|n| n.is_listed() && n.details.is_file())
                .filter_map(|n| {
                    Some(Entry {
                        link: n.link_id().to_owned(),
                        name: n.name().ok()?.to_owned(),
                        revision: n.details.active_revision()?.revision_id.clone(),
                    })
                })
                .take(MAX_FILES)
                .collect())
        })
    }
    fn read(&self, link: &str) -> Result<Vec<u8>> {
        block_on(async {
            let vol = self.volume().await?;
            let (data, _) = self
                .client
                .download(&vol, link, None)
                .await
                .map_err(explained)?;
            ensure!(data.len() <= MAX_ITEM, anyhow!("{link}: too large"));
            Ok(data)
        })
    }
    fn create_file(&self, folder: &str, name: &str, data: &[u8]) -> Result<Entry> {
        block_on(async {
            let vol = self.volume().await?;
            let uploaded = self
                .client
                .upload_file(&vol, folder, &Self::params(name, data), data)
                .await
                .map_err(refused)?;
            Ok(Entry {
                link: uploaded.link_id,
                name: name.to_owned(),
                revision: uploaded.revision_id,
            })
        })
    }
    fn replace_file(&self, link: &str, revision: &str, data: &[u8]) -> Result<String> {
        block_on(async {
            let vol = self.volume().await?;
            // Only over the version read; what Drive has now is current in
            // the client's copy for the upload, which names it.
            if self.current(&vol, link).await?.as_deref() != Some(revision) {
                return Err(changed());
            }
            let uploaded = self
                .client
                .upload_revision(&vol, link, &Self::params("", data), data)
                .await
                .map_err(refused)?;
            Ok(uploaded.revision_id)
        })
    }
    fn trash_file(&self, link: &str, revision: &str) -> Result<()> {
        block_on(async {
            let vol = self.volume().await?;
            match self.current(&vol, link).await? {
                None => return Ok(()),
                Some(now) if !revision.is_empty() && now != revision => return Err(changed()),
                Some(_) => {}
            }
            match self.client.trash(&vol, &[link.to_owned()]).await {
                Ok(_) => Ok(()),
                Err(e) if drive::is_gone(&e) => Ok(()),
                Err(e) => Err(explained(e)),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tasks_and_notes_have_folders_of_their_own() {
        assert_eq!(Area::Tasks.path(), ["Picacho", "Tasks"]);
        assert_eq!(Area::Notes.path(), ["Picacho", "Notes"]);
    }
}
