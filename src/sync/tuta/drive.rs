//! Large attachments shared from a Tuta account's Tuta Drive (§15), over
//! the account's own session: no sign-in of its own. Each file is encrypted
//! on this device a blob (10 MiB) at a time as it is read and uploaded into
//! a folder of the message's own under the folder set (`Picacho` when
//! none), so a file is never held whole. It is then given a public share
//! link (§15.3), written as Tuta's web app writes it: the share key, or
//! with a link password the share key wrapped with a key derived from it
//! (Argon2id), travels after the `#`, so Tuta's servers never see it. A
//! link can end after a number of days.
//!
//! Links already sent can be listed (`drive_links`), copied again, given
//! another lifetime or password, or ended. A new password makes a new link:
//! the old one no longer opens.
use super::{Session, TutaError, api_origin, block_on, explain, mail_key, parse_key};
use anyhow::{Result, anyhow, ensure};
use safe_email_bridge::blob::UploadSource;
use safe_email_bridge::drive::files::{
    DriveClient, DriveFile, DriveFolder, DriveItem, DriveRoot, FolderType, MAX_NAME_BYTES,
};
use safe_email_bridge::ids::IdTuple;
use std::sync::Mutex;
use zeroize::Zeroizing;

/// The longest link password taken (Argon2id reads all of it).
pub const MAX_LINK_PASSWORD: usize = 256;
/// The longest a link is set to work for.
pub const MAX_LINK_DAYS: u32 = 365;
/// The most sub-folders of one folder looked through for a name.
const MAX_SUBFOLDERS: usize = 1000;
/// Up to this many sub-folders are loaded one by one, leaving the
/// folder's files unread; more are listed with its files in batches.
const LOADED_APART: usize = 16;
/// The most "name (n)" tried for a file whose name is taken.
const MAX_NAME_TRIES: usize = 1000;
/// The most messages' folders (newest first), and links, listed.
const MAX_LINK_FOLDERS: usize = 100;
pub const MAX_LINKS_LISTED: usize = 200;
/// Drive's file refs (drive#30): their folder.
const FILE_REF: u64 = 30;
const REF_FOLDER: u64 = 37;

/// Where Tuta Drive's share links are opened: the deployment's web app, as
/// Tuta's own apps write them (its `driveFileShareBaseUrl`).
pub fn share_base() -> String {
    format!("{}/drivefile", api_origin())
}

/// The folder files go in, as names from Drive's root; found or made on
/// first use and then kept.
pub struct DriveTarget {
    folder: Vec<String>,
    found: Mutex<Option<IdTuple>>,
}

impl DriveTarget {
    pub fn new(folder: Vec<String>) -> Self {
        Self {
            folder,
            found: Mutex::new(None),
        }
    }
}

/// How a file's link is made: its password, and how many days it works
/// (0: no end).
#[derive(Default)]
pub struct LinkOptions {
    pub password: Option<Zeroizing<String>>,
    pub expire_days: u32,
}

/// A link sent before, as listed: its file (`list/element`), the file's
/// name and size, the folder of the message it went with, and its share.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedLink {
    pub file: String,
    pub name: String,
    pub size: u64,
    pub folder: String,
    pub created_ms: i64,
    /// When it stops working, where it does.
    pub expires_ms: Option<i64>,
    pub protected: bool,
}

/// What a link's password becomes.
#[derive(Clone, Debug, Default)]
pub enum LinkPassword {
    #[default]
    Keep,
    Set(Zeroizing<String>),
    Remove,
}

/// A change to a link sent before: when it ends (`Some(0)`: never; `None`:
/// as it is), and its password.
#[derive(Clone, Debug, Default)]
pub struct LinkChange {
    pub expire_days: Option<u32>,
    pub password: LinkPassword,
}

/// Whether `password` can protect a link: not blank, without control
/// characters, and at most `MAX_LINK_PASSWORD` bytes.
pub fn check_link_password(password: &str) -> Result<()> {
    ensure!(
        !password.trim().is_empty(),
        t!("sync-tuta-drive-link-password-empty")
    );
    ensure!(
        password.len() <= MAX_LINK_PASSWORD && !password.chars().any(char::is_control),
        t!("sync-tuta-drive-link-password-invalid")
    );
    Ok(())
}

/// When a link made at `now_ms` ends, `days` (at most `MAX_LINK_DAYS`)
/// later; `None` for no end.
pub fn expiry_ms(now_ms: i64, days: u32) -> Option<i64> {
    (days > 0).then(|| now_ms + i64::from(days.min(MAX_LINK_DAYS)) * 86_400_000)
}

/// Whether a folder in the storage's folder is a message's, as
/// `cloud::message_folder` names them (`YYYY-MM-DD-` and 8 hex digits),
/// not the backups', tasks' or notes'.
pub fn is_message_folder(name: &str) -> bool {
    let b = name.as_bytes();
    b.len() == 19
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 | 10 => *c == b'-',
            0..=9 => c.is_ascii_digit(),
            _ => c.is_ascii_hexdigit(),
        })
}

/// `name`, or `name (2)`, `name (3)`… (before its extension) where taken.
pub fn available_name(name: &str, taken: &[String]) -> String {
    let free = |n: &str| !taken.iter().any(|t| t == n);
    if free(name) {
        return name.to_owned();
    }
    let (stem, ext) = match name.rfind('.') {
        Some(i) if i > 0 => name.split_at(i),
        _ => (name, ""),
    };
    (2..MAX_NAME_TRIES + 2)
        .map(|n| format!("{stem} ({n}){ext}"))
        .find(|n| free(n))
        .unwrap_or_else(|| format!("{stem} ({}){ext}", uuid::Uuid::new_v4().simple()))
}

/// `name` cut to what Tuta takes (`MAX_NAME_BYTES`, room left for a
/// " (n)"), at a character, keeping its extension where it's short.
pub fn fitting_name(name: &str) -> String {
    const ROOM: usize = MAX_NAME_BYTES - 64;
    if name.len() <= ROOM {
        return name.to_owned();
    }
    let ext = name
        .rfind('.')
        .map(|i| &name[i..])
        .filter(|e| e.len() <= 32)
        .unwrap_or("");
    let mut end = ROOM - ext.len();
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    format!("{}{ext}", &name[..end])
}

/// A file being uploaded, read a blob at a time off the runtime's threads.
pub struct FileSource {
    upload: Option<crate::manage::cloud::Upload>,
    len: u64,
}

impl FileSource {
    pub fn new(upload: crate::manage::cloud::Upload) -> Self {
        Self {
            len: upload.len,
            upload: Some(upload),
        }
    }
}

impl UploadSource for FileSource {
    fn len(&self) -> u64 {
        self.len
    }
    fn next_chunk(
        &mut self,
        max: usize,
    ) -> futures::future::BoxFuture<'_, std::io::Result<Vec<u8>>> {
        Box::pin(async move {
            let mut upload = self
                .upload
                .take()
                .ok_or_else(|| std::io::Error::other("the file couldn't be read"))?;
            let (upload, chunk) = tokio::task::spawn_blocking(move || {
                let chunk = upload.chunk(max);
                (upload, chunk)
            })
            .await
            .map_err(std::io::Error::other)?;
            self.upload = Some(upload);
            chunk
        })
    }
}

/// A Drive failure, said as people read it.
fn explained(e: TutaError) -> anyhow::Error {
    use safe_email_bridge::StatusKind;
    if matches!(
        e.status_kind(),
        Some(StatusKind::InsufficientStorage | StatusKind::LimitReached)
    ) {
        return anyhow!(t!("manage-outgoing-cloud-full"));
    }
    if matches!(e, TutaError::MissingKey(_)) {
        return anyhow!(t!("sync-tuta-drive-none"));
    }
    if matches!(e.status(), Some(404 | 410)) {
        return anyhow!(t!("sync-tuta-drive-link-gone"));
    }
    explain(e)
}

fn mime_type(name: &str) -> &'static str {
    new_mime_guess::from_path(name)
        .first_raw()
        .unwrap_or("application/octet-stream")
}

fn file_id(key: &str) -> Result<IdTuple> {
    parse_key(key).ok_or_else(|| anyhow!(t!("sync-tuta-drive-link-gone")))
}

impl Session {
    fn drive_client(&self) -> DriveClient<'_> {
        DriveClient::new(&self.ctx.entities, &self.ctx.blobs)
    }

    /// Drive's root, set up first where the account never used Drive.
    async fn drive_root(&self, client: &DriveClient<'_>) -> Result<DriveRoot, TutaError> {
        let group = client.file_group()?;
        match client.root(&group).await {
            Err(e) if e.status() == Some(404) => {
                client.initialise(&group).await?;
                client.root(&group).await
            }
            r => r,
        }
    }

    /// The sub-folders of `folder`, without loading its files where they're few.
    async fn subfolders(
        &self,
        client: &DriveClient<'_>,
        folder: &DriveFolder,
    ) -> Result<Vec<DriveFolder>, TutaError> {
        let rest = self.ctx.entities.rest();
        let model = self
            .ctx
            .entities
            .models()
            .require("drive", FILE_REF)?
            .clone();
        let ids: Vec<IdTuple> = rest
            .load_all(&model, &folder.files)
            .await?
            .iter()
            .filter_map(|r| r.single_ref_tuple(REF_FOLDER))
            .take(MAX_SUBFOLDERS)
            .collect();
        if ids.len() > LOADED_APART {
            let (mut folders, _) = client.list(folder).await?;
            folders.truncate(MAX_SUBFOLDERS);
            return Ok(folders);
        }
        let mut out = Vec::with_capacity(ids.len());
        for id in &ids {
            out.push(client.folder(id).await?);
        }
        Ok(out)
    }

    /// The target's folder: each of its names found, or made where missing.
    async fn drive_folder(
        &self,
        client: &DriveClient<'_>,
        target: &DriveTarget,
    ) -> Result<DriveFolder, TutaError> {
        Ok(self
            .find_folder(client, target, true)
            .await?
            .expect("made where missing"))
    }

    /// The target's folder: each of its names found, or made where `make`.
    async fn find_folder(
        &self,
        client: &DriveClient<'_>,
        target: &DriveTarget,
        make: bool,
    ) -> Result<Option<DriveFolder>, TutaError> {
        let found = target.found.lock().unwrap().clone();
        if let Some(id) = found {
            return client.folder(&id).await.map(Some);
        }
        let root = self.drive_root(client).await?;
        let mut folder = client.folder(&root.root).await?;
        for name in &target.folder {
            let existing = self
                .subfolders(client, &folder)
                .await?
                .into_iter()
                .find(|f| !f.decryption_errors && f.kind == FolderType::Regular && f.name == *name);
            folder = match existing {
                Some(f) => f,
                None if make => {
                    let id = client.create_folder(&folder.id, name).await?;
                    client.folder(&id).await?
                }
                None => return Ok(None),
            };
        }
        *target.found.lock().unwrap() = Some(folder.id.clone());
        Ok(Some(folder))
    }

    /// The files in the target's folder that could be read.
    async fn drive_files(
        &self,
        client: &DriveClient<'_>,
        target: &DriveTarget,
    ) -> Result<(DriveFolder, Vec<DriveFile>), TutaError> {
        let folder = self.drive_folder(client, target).await?;
        let (_, files) = client.list(&folder).await?;
        let files = files.into_iter().filter(|f| !f.decryption_errors).collect();
        Ok((folder, files))
    }

    /// Uploads `source` as `name` into the target's folder, named apart
    /// from a file there already; returns its id.
    async fn drive_upload(
        &self,
        client: &DriveClient<'_>,
        target: &DriveTarget,
        name: &str,
        source: &mut dyn UploadSource,
    ) -> Result<IdTuple, TutaError> {
        let (folder, files) = self.drive_files(client, target).await?;
        let taken: Vec<String> = files.into_iter().map(|f| f.name).collect();
        let name = available_name(&fitting_name(name), &taken);
        client
            .upload_from(&folder.id, &name, mime_type(&name), source)
            .await
    }

    /// Whether the account's Tuta Drive can be reached (set up where it
    /// never was).
    pub fn drive_check(&self) -> Result<()> {
        let client = self.drive_client();
        let root = block_on(async {
            let root = self.drive_root(&client).await?;
            client.folder(&root.root).await
        })
        .map_err(explained)?;
        ensure!(!root.decryption_errors, t!("sync-tuta-drive-unreadable"));
        Ok(())
    }

    /// Uploads `source` as `name` into the target's folder and returns its
    /// public link, made as `link` says.
    pub fn drive_share(
        &self,
        target: &DriveTarget,
        name: &str,
        source: &mut dyn UploadSource,
        link: &LinkOptions,
    ) -> Result<String> {
        let password = link.password.as_deref().map(String::as_str);
        if let Some(p) = password {
            check_link_password(p)?;
        }
        let expires = expiry_ms(chrono::Utc::now().timestamp_millis(), link.expire_days);
        let client = self.drive_client();
        let info = block_on(async {
            let id = self.drive_upload(&client, target, name, source).await?;
            let file = client.file(&id).await?;
            client.share(&file, password, expires).await?;
            client.share_info(&share_base(), &id).await
        })
        .map_err(explained)?;
        info.map(|i| i.link)
            .ok_or_else(|| anyhow!(t!("manage-outgoing-cloud-no-link")))
    }

    /// Uploads `source` as `name` into the target's folder (a backup: no
    /// link is made).
    pub fn drive_put(
        &self,
        target: &DriveTarget,
        name: &str,
        source: &mut dyn UploadSource,
    ) -> Result<()> {
        let client = self.drive_client();
        block_on(self.drive_upload(&client, target, name, source))
            .map(|_| ())
            .map_err(explained)
    }

    /// The names of the files in the target's folder.
    pub fn drive_list(&self, target: &DriveTarget) -> Result<Vec<String>> {
        let client = self.drive_client();
        let (_, files) = block_on(self.drive_files(&client, target)).map_err(explained)?;
        Ok(files.into_iter().map(|f| f.name).collect())
    }

    /// Moves the files named `name` in the target's folder to Drive's
    /// trash (none there is no error).
    pub fn drive_trash(&self, target: &DriveTarget, name: &str) -> Result<()> {
        let client = self.drive_client();
        block_on(async {
            let (_, files) = self.drive_files(&client, target).await?;
            let items: Vec<DriveItem> = files
                .into_iter()
                .filter(|f| f.name == name)
                .map(|f| f.item())
                .collect();
            if items.is_empty() {
                return Ok(());
            }
            client.trash(&items).await
        })
        .map_err(explained)
    }

    /// The links sent from the target's folder (the storage's: each
    /// message's files are in a folder of their own in it), newest first;
    /// at most `MAX_LINKS_LISTED`. None where the folder was never made.
    pub fn drive_links(&self, target: &DriveTarget) -> Result<Vec<SharedLink>> {
        let client = self.drive_client();
        block_on(async {
            let Some(folder) = self.find_folder(&client, target, false).await? else {
                return Ok(Vec::new());
            };
            let (mut messages, _) = client.list(&folder).await?;
            messages.retain(|f| !f.decryption_errors && is_message_folder(&f.name));
            // Named by date first: newest last in name order.
            messages.sort_by(|a, b| b.name.cmp(&a.name));
            messages.truncate(MAX_LINK_FOLDERS);
            let mut out = Vec::new();
            'folders: for message in &messages {
                let (_, files) = client.list(message).await?;
                for file in files
                    .into_iter()
                    .filter(|f| !f.decryption_errors && f.share.is_some())
                {
                    let Some(share) = client.share_of(&file.id).await? else {
                        continue;
                    };
                    out.push(SharedLink {
                        file: mail_key(&file.id),
                        name: file.name,
                        size: file.size,
                        folder: message.name.clone(),
                        created_ms: file.created_ms,
                        expires_ms: share.str(162).and_then(|t| t.parse().ok()),
                        protected: share
                            .bytes(164)
                            .ok()
                            .flatten()
                            .is_some_and(|b| !b.is_empty()),
                    });
                    if out.len() == MAX_LINKS_LISTED {
                        break 'folders;
                    }
                }
            }
            out.sort_by_key(|l| std::cmp::Reverse(l.created_ms));
            Ok::<_, TutaError>(out)
        })
        .map_err(explained)
    }

    /// The link of the file `file` (`list/element`), as it opens now.
    pub fn drive_link(&self, file: &str) -> Result<String> {
        let id = file_id(file)?;
        let client = self.drive_client();
        block_on(client.share_info(&share_base(), &id))
            .map_err(explained)?
            .map(|i| i.link)
            .ok_or_else(|| anyhow!(t!("sync-tuta-drive-link-gone")))
    }

    /// Changes the link of `file` as `change` says, and returns it as it
    /// opens now: the same link unless its password changed.
    pub fn drive_change_link(&self, file: &str, change: &LinkChange) -> Result<String> {
        if let LinkPassword::Set(p) = &change.password {
            check_link_password(p)?;
        }
        let id = file_id(file)?;
        let now = chrono::Utc::now().timestamp_millis();
        let client = self.drive_client();
        block_on(async {
            let info = client
                .share_info(&share_base(), &id)
                .await?
                .ok_or_else(|| TutaError::Status(safe_email_bridge::StatusError::new(404)))?;
            let expires = match change.expire_days {
                Some(days) => expiry_ms(now, days),
                None => info.expires_ms,
            };
            match &change.password {
                // Tuta keeps a password until the share is made again.
                LinkPassword::Remove if info.password.is_some() => {
                    client.delete_share(&id).await?;
                    let file = client.file(&id).await?;
                    client.share(&file, None, expires).await?;
                }
                LinkPassword::Set(p) => {
                    client
                        .update_share(&info.share, Some(p.as_str()), expires)
                        .await?;
                }
                LinkPassword::Keep | LinkPassword::Remove => {
                    client.update_share(&info.share, None, expires).await?;
                }
            }
            client.share_info(&share_base(), &id).await
        })
        .map_err(explained)?
        .map(|i| i.link)
        .ok_or_else(|| anyhow!(t!("sync-tuta-drive-link-gone")))
    }

    /// Ends the link of `file`; the file stays in Drive.
    pub fn drive_unshare(&self, file: &str) -> Result<()> {
        let id = file_id(file)?;
        block_on(self.drive_client().delete_share(&id)).map_err(explained)
    }
}

/// Tasks kept as files in Tuta Drive.
#[path = "drive_pim.rs"]
pub mod pim;

#[cfg(test)]
#[path = "drive_tests.rs"]
mod tests;
