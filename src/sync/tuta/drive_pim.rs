//! Tasks kept as files in a Tuta account's Tuta Drive, as Proton's are in
//! Proton Drive (`sync/proton/drive_pim.rs`, whose `PimStore` this is too):
//! each list a folder in `Picacho/Tasks`, each task a file of its own,
//! encrypted on this device by the bridge's Drive client before it leaves.
//!
//! Tuta Drive has no revisions: a file's content is changed by uploading
//! a new file of the same name and trashing the old one, so its id changes
//! with every change. Here a file is named by its folder and its name
//! (`<folder list>.<folder element>.<name>`, stable, as the name is a hash
//! of the task's UID) and its revision is its id: a change is written only
//! over the id read, checked just before writing, and one changed (or
//! removed) elsewhere meanwhile is refused as `dav::Changed`.
use super::{DriveClient, DriveFolder, FolderType, Session, TutaError, block_on, explained};
use crate::sync::proton::drive::pim::{Area, Entry, MAX_FILES, MAX_FOLDERS, MAX_ITEM, PimStore};
use anyhow::{Result, anyhow, ensure};
use safe_email_bridge::drive::files::{DriveFile, DriveItem};
use safe_email_bridge::ids::IdTuple;
use std::collections::HashMap;
use std::sync::Mutex;

const MIME: &str = "text/calendar";

/// Folders' files as listed during one operation, so reading a list's
/// tasks lists it once; anything written lists it again.
#[derive(Default)]
pub struct DriveListing(Mutex<HashMap<String, Vec<DriveFile>>>);

/// A Tuta id as one link part: `list.element` (Tuta's ids never hold a
/// `.`, `/` or `:`).
fn id_text(id: &IdTuple) -> String {
    format!("{}.{}", id.list_id, id.element_id)
}

fn id_part(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 64
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// A folder's id from its link.
pub(super) fn folder_id(link: &str) -> Option<IdTuple> {
    let (list, element) = link.split_once('.')?;
    (id_part(list) && id_part(element)).then(|| IdTuple::new(list, element))
}

/// A file's folder and name from its link.
pub(super) fn file_of(link: &str) -> Option<(IdTuple, &str)> {
    let mut parts = link.splitn(3, '.');
    let (list, element, name) = (parts.next()?, parts.next()?, parts.next()?);
    (id_part(list) && id_part(element) && usable_name(name))
        .then(|| (IdTuple::new(list, element), name))
}

/// A task file's name as Picacho writes them: no path in it.
fn usable_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && name.ends_with(".ics")
        && !name.contains(['/', ':', '\\'])
        && !name.chars().any(char::is_control)
}

/// Each name once (the newest file of a name: one replaced elsewhere may
/// show twice until its old file is trashed), task files alone.
pub(super) fn latest_by_name(files: Vec<DriveFile>) -> Vec<DriveFile> {
    let mut by_name: HashMap<String, DriveFile> = HashMap::new();
    for f in files
        .into_iter()
        .filter(|f| !f.decryption_errors && usable_name(&f.name))
    {
        match by_name.get(&f.name) {
            Some(kept) if kept.created_ms >= f.created_ms => {}
            _ => {
                by_name.insert(f.name.clone(), f);
            }
        }
    }
    let mut out: Vec<DriveFile> = by_name.into_values().collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out.truncate(MAX_FILES);
    out
}

fn changed() -> anyhow::Error {
    anyhow::Error::new(crate::sync::dav::Changed)
}

/// Tuta Drive as a `PimStore`, in `session`, its listings kept in `listed`.
pub struct TutaPim<'a> {
    session: &'a Session,
    listed: &'a DriveListing,
}

impl Session {
    /// The account's Tuta Drive as a place for tasks.
    pub fn pim_store<'a>(&'a self, listed: &'a DriveListing) -> TutaPim<'a> {
        TutaPim {
            session: self,
            listed,
        }
    }
}

impl TutaPim<'_> {
    fn client(&self) -> DriveClient<'_> {
        self.session.drive_client()
    }
    /// `area`'s folder, made where missing.
    async fn area(&self, client: &DriveClient<'_>, area: Area) -> Result<DriveFolder, TutaError> {
        let target = super::DriveTarget::new(area.path().iter().map(|p| (*p).to_owned()).collect());
        self.session.drive_folder(client, &target).await
    }
    /// `area`'s folders, readable and regular, at most `MAX_FOLDERS`.
    async fn area_folders(
        &self,
        client: &DriveClient<'_>,
        area: Area,
    ) -> Result<(DriveFolder, Vec<DriveFolder>), TutaError> {
        let parent = self.area(client, area).await?;
        let mut folders: Vec<DriveFolder> = self
            .session
            .subfolders(client, &parent)
            .await?
            .into_iter()
            .filter(|f| !f.decryption_errors && f.kind == FolderType::Regular)
            .collect();
        folders.truncate(MAX_FOLDERS);
        Ok((parent, folders))
    }
    /// Folder `folder`'s task files: as listed earlier in this operation,
    /// unless `fresh`.
    fn listing(&self, folder: &IdTuple, fresh: bool) -> Result<Vec<DriveFile>> {
        let key = id_text(folder);
        if !fresh && let Some(files) = self.listed.0.lock().unwrap().get(&key) {
            return Ok(files.clone());
        }
        let client = self.client();
        let files = block_on(async {
            let folder = client.folder(folder).await?;
            client.list(&folder).await
        })
        .map_err(explained)?
        .1;
        let files = latest_by_name(files);
        self.listed.0.lock().unwrap().insert(key, files.clone());
        Ok(files)
    }
    /// The file named `name` in `folder` as it is now, if there is one.
    fn current(&self, folder: &IdTuple, name: &str) -> Result<Option<DriveFile>> {
        Ok(self
            .listing(folder, true)?
            .into_iter()
            .find(|f| f.name == name))
    }
    fn forget(&self, folder: &IdTuple) {
        self.listed.0.lock().unwrap().remove(&id_text(folder));
    }
}

fn entry(f: &DriveFolder) -> Entry {
    Entry {
        link: id_text(&f.id),
        name: f.name.clone(),
        revision: String::new(),
    }
}

impl PimStore for TutaPim<'_> {
    fn folders(&self, area: Area) -> Result<Vec<Entry>> {
        let client = self.client();
        let (_, folders) = block_on(self.area_folders(&client, area)).map_err(explained)?;
        Ok(folders.iter().map(entry).collect())
    }
    fn create_folder(&self, area: Area, name: &str) -> Result<Entry> {
        let name = name.trim();
        ensure!(
            !name.is_empty() && !name.chars().any(char::is_control),
            t!("manage-tasks-not-a-task-list")
        );
        let client = self.client();
        block_on(async {
            let (parent, folders) = self.area_folders(&client, area).await?;
            if let Some(f) = folders.iter().find(|f| f.name == name) {
                return Ok(entry(f));
            }
            let id = client.create_folder(&parent.id, name).await?;
            Ok::<_, TutaError>(entry(&client.folder(&id).await?))
        })
        .map_err(explained)
    }
    fn rename_folder(&self, link: &str, name: &str) -> Result<()> {
        let id = folder_id(link).ok_or_else(|| anyhow!(t!("manage-tasks-not-a-task-list")))?;
        let client = self.client();
        block_on(async {
            let folder = client.folder(&id).await?;
            client
                .rename(&DriveItem::Folder(id.clone()), &folder.wire, name.trim())
                .await
        })
        .map_err(explained)
    }
    fn trash_folder(&self, link: &str) -> Result<()> {
        let id = folder_id(link).ok_or_else(|| anyhow!(t!("manage-tasks-not-a-task-list")))?;
        self.forget(&id);
        block_on(self.client().trash(&[DriveItem::Folder(id)])).map_err(explained)
    }
    fn files(&self, folder: &str) -> Result<Vec<Entry>> {
        let id = folder_id(folder).ok_or_else(|| anyhow!(t!("manage-tasks-not-a-task-list")))?;
        Ok(self
            .listing(&id, false)?
            .iter()
            .map(|f| Entry {
                link: format!("{folder}.{}", f.name),
                name: f.name.clone(),
                revision: id_text(&f.id),
            })
            .collect())
    }
    fn read(&self, link: &str) -> Result<Vec<u8>> {
        let (folder, name) = file_of(link)
            .ok_or_else(|| anyhow!(t!("sync-caldav-this-event-has-no-resource-name")))?;
        let file = match self
            .listing(&folder, false)?
            .into_iter()
            .find(|f| f.name == name)
        {
            Some(f) => f,
            None => self.current(&folder, name)?.ok_or_else(changed)?,
        };
        ensure!(
            file.size <= MAX_ITEM as u64,
            t!("manage-calendar-tuta-task-too-large")
        );
        let data = block_on(self.client().download(&file)).map_err(explained)?;
        ensure!(
            data.len() <= MAX_ITEM,
            t!("manage-calendar-tuta-task-too-large")
        );
        Ok(data)
    }
    fn create_file(&self, folder: &str, name: &str, data: &[u8]) -> Result<Entry> {
        let id = folder_id(folder).ok_or_else(|| anyhow!(t!("manage-tasks-not-a-task-list")))?;
        ensure!(
            usable_name(name),
            t!("sync-caldav-this-event-has-no-resource-name")
        );
        if self.current(&id, name)?.is_some() {
            return Err(changed());
        }
        let made = block_on(self.client().upload(&id, name, MIME, data)).map_err(explained)?;
        self.forget(&id);
        Ok(Entry {
            link: format!("{folder}.{name}"),
            name: name.to_owned(),
            revision: id_text(&made),
        })
    }
    fn replace_file(&self, link: &str, revision: &str, data: &[u8]) -> Result<String> {
        let (folder, name) = file_of(link)
            .ok_or_else(|| anyhow!(t!("sync-caldav-this-event-has-no-resource-name")))?;
        let file = self
            .current(&folder, name)?
            .filter(|f| id_text(&f.id) == revision)
            .ok_or_else(changed)?;
        let made = block_on(self.client().replace_content(&file, MIME, data)).map_err(explained)?;
        self.forget(&folder);
        Ok(id_text(&made))
    }
    fn trash_file(&self, link: &str, revision: &str) -> Result<()> {
        let (folder, name) = file_of(link)
            .ok_or_else(|| anyhow!(t!("sync-caldav-this-event-has-no-resource-name")))?;
        let Some(file) = self.current(&folder, name)? else {
            return Ok(());
        };
        if id_text(&file.id) != revision {
            return Err(changed());
        }
        self.forget(&folder);
        block_on(self.client().trash(&[file.item()])).map_err(explained)
    }
}

#[cfg(test)]
#[path = "drive_pim_tests.rs"]
mod tests;
