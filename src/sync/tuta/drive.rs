//! Large attachments shared from a Tuta account's Tuta Drive (§15), over
//! the account's own session: no sign-in of its own. Each file is encrypted
//! on this device with a session key of its own before it is uploaded into
//! a folder of the message's own under the folder set (`Picacho` when
//! none), then given a public share link (§15.3): the share key, or with a
//! link password the share key wrapped with a key derived from it
//! (Argon2id), travels after the `#`, so Tuta's servers never see it. A
//! link can end after a number of days.
//!
//! The bridge's `DriveClient` takes a file's whole content, so files are
//! held in memory while they are encrypted and uploaded: at most
//! `MAX_FILE` (256 MB).
use super::{Explained, Session, TutaError, api_origin, block_on, explain};
use anyhow::{Result, anyhow, ensure};
use safe_email_bridge::drive::files::{DriveClient, DriveFolder, DriveItem, DriveRoot, FolderType};
use safe_email_bridge::ids::IdTuple;
use std::sync::Mutex;
use zeroize::Zeroizing;

/// The largest file uploaded, held in memory with its encrypted copy (on
/// phones too).
pub const MAX_FILE: u64 = 256 * 1024 * 1024;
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
/// The longest share id or access token put in a link.
const MAX_LINK_PART: usize = 512;
/// Drive's file refs (drive#30): their file and folder.
const FILE_REF: u64 = 30;
const REF_FOLDER: u64 = 37;
/// The share record (drive#153) and its access token.
const SHARE: u64 = 153;
const ACCESS_TOKEN: u64 = 160;

/// Where Tuta Drive's share links are opened: the deployment's web app.
pub fn share_base() -> String {
    format!("{}/drive/share", api_origin())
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

/// A share id or access token that can go in a link as it is.
fn link_part(text: &str) -> Option<&str> {
    (!text.is_empty()
        && text.len() <= MAX_LINK_PART
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~')))
    .then_some(text)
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
    explain(e)
}

fn mime_type(name: &str) -> &'static str {
    new_mime_guess::from_path(name)
        .first_raw()
        .unwrap_or("application/octet-stream")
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

    /// The sub-folders of `folder`, without loading its files.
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

    /// The target's folder: each of its names found or made in turn.
    async fn drive_folder(
        &self,
        client: &DriveClient<'_>,
        target: &DriveTarget,
    ) -> Result<DriveFolder, TutaError> {
        let found = target.found.lock().unwrap().clone();
        if let Some(id) = found {
            return client.folder(&id).await;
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
                None => {
                    let id = client.create_folder(&folder.id, name).await?;
                    client.folder(&id).await?
                }
            };
        }
        *target.found.lock().unwrap() = Some(folder.id.clone());
        Ok(folder)
    }

    /// The files in the target's folder that could be read: (id, name).
    async fn drive_files(
        &self,
        client: &DriveClient<'_>,
        target: &DriveTarget,
    ) -> Result<(DriveFolder, Vec<(IdTuple, String)>), TutaError> {
        let folder = self.drive_folder(client, target).await?;
        let (_, files) = client.list(&folder).await?;
        let files = files
            .into_iter()
            .filter(|f| !f.decryption_errors)
            .map(|f| (f.id, f.name))
            .collect();
        Ok((folder, files))
    }

    /// Uploads `data` as `name` into the target's folder, named apart from
    /// a file there already; returns its id.
    async fn drive_upload(
        &self,
        client: &DriveClient<'_>,
        target: &DriveTarget,
        name: &str,
        data: &[u8],
    ) -> Result<IdTuple, TutaError> {
        let (folder, files) = self.drive_files(client, target).await?;
        let taken: Vec<String> = files.into_iter().map(|(_, n)| n).collect();
        let name = available_name(name, &taken);
        client
            .upload(&folder.id, &name, mime_type(&name), data)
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

    /// Uploads `data` as `name` into the target's folder and returns its
    /// public link, made as `link` says.
    pub fn drive_share(
        &self,
        target: &DriveTarget,
        name: &str,
        data: &[u8],
        link: &LinkOptions,
    ) -> Result<String> {
        ensure!(
            data.len() as u64 <= MAX_FILE,
            t!("sync-tuta-drive-too-large")
        );
        let password = link.password.as_deref().map(String::as_str);
        if let Some(p) = password {
            check_link_password(p)?;
        }
        let expires = expiry_ms(chrono::Utc::now().timestamp_millis(), link.expire_days);
        let client = self.drive_client();
        let (secrets, share) = block_on(async {
            let id = self.drive_upload(&client, target, name, data).await?;
            let file = client.file(&id).await?;
            let secrets = client.share(&file, password, expires).await?;
            let share = client.share_of(&id).await?;
            Ok::<_, TutaError>((secrets, share))
        })
        .map_err(explained)?;
        let share = share.ok_or_else(|| anyhow!(t!("manage-outgoing-cloud-no-link")))?;
        let model = self
            .ctx
            .entities
            .models()
            .require("drive", SHARE)
            .explained()?
            .clone();
        let share_id = share.element_id(&model).unwrap_or_default();
        let (Some(share_id), Some(token)) = (
            link_part(&share_id),
            share.str(ACCESS_TOKEN).and_then(link_part),
        ) else {
            return Err(anyhow!(t!("manage-outgoing-cloud-no-link")));
        };
        Ok(safe_email_bridge::drive::share_link(
            &share_base(),
            share_id,
            token,
            &safe_email_bridge::drive::share_fragment(&secrets),
        ))
    }

    /// Uploads `data` as `name` into the target's folder (a backup: no
    /// link is made).
    pub fn drive_put(&self, target: &DriveTarget, name: &str, data: &[u8]) -> Result<()> {
        ensure!(
            data.len() as u64 <= MAX_FILE,
            t!("sync-tuta-drive-too-large")
        );
        let client = self.drive_client();
        block_on(self.drive_upload(&client, target, name, data))
            .map(|_| ())
            .map_err(explained)
    }

    /// The names of the files in the target's folder.
    pub fn drive_list(&self, target: &DriveTarget) -> Result<Vec<String>> {
        let client = self.drive_client();
        let (_, files) = block_on(self.drive_files(&client, target)).map_err(explained)?;
        Ok(files.into_iter().map(|(_, n)| n).collect())
    }

    /// Moves the files named `name` in the target's folder to Drive's
    /// trash (none there is no error).
    pub fn drive_trash(&self, target: &DriveTarget, name: &str) -> Result<()> {
        let client = self.drive_client();
        block_on(async {
            let (_, files) = self.drive_files(&client, target).await?;
            let items: Vec<DriveItem> = files
                .into_iter()
                .filter(|(_, n)| n == name)
                .map(|(id, _)| DriveItem::File(id))
                .collect();
            if items.is_empty() {
                return Ok(());
            }
            client.trash(&items).await
        })
        .map_err(explained)
    }
}

/// Tasks kept as files in Tuta Drive.
#[path = "drive_pim.rs"]
pub mod pim;

#[cfg(test)]
#[path = "drive_tests.rs"]
mod tests;
