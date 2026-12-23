//! Proton Drive's own files, browsed from Picacho (Settings → the account →
//! Proton Drive): the folders of My files, and what others shared with the
//! account, listed a level at a time; files downloaded to this computer
//! (decrypted here, their signatures checked), files uploaded from it
//! (encrypted here), folders made, things renamed, moved between folders
//! and moved to Drive's trash, all through the same Drive client and
//! session as attachments shared from Drive (`drive.rs`).
//!
//! Every item is named by its place (`Place`: its volume and link id):
//! shared items are in their owners' volumes. Moves stay within a volume,
//! as Drive's own do.
//!
//! Downloads are written as they arrive to a temporary file beside the one
//! chosen and renamed over it once whole, so a failed one leaves nothing
//! behind; uploads are read from the file as they go.
use super::super::{Session, block_on};
use super::explained;
use anyhow::{Context, Result, ensure};
use protected_email_bridge::drive::{Verification, upload::UploadParams};

/// The most entries a folder lists, and items shared with the account.
pub const MAX_LISTED: usize = 5000;
/// The longest name Proton Drive takes, in characters.
const MAX_NAME: usize = 255;
/// The most items moved at once.
pub const MAX_MOVED: usize = 500;

/// Where an item is: its volume and link id.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Place {
    pub volume: String,
    pub link: String,
}

/// One entry of a Drive folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DriveEntry {
    pub place: Place,
    pub name: String,
    pub folder: bool,
    /// Size in bytes (files), where Drive says.
    pub size: Option<u64>,
    /// Last changed (Unix seconds).
    pub modified: i64,
}

/// A folder's entries: folders first, then files, each by name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DriveFolder {
    /// The folder (My files' own root for the root); none for the items
    /// shared with the account, which aren't one folder.
    pub place: Option<Place>,
    pub entries: Vec<DriveEntry>,
    /// Entries whose names couldn't be read (left out).
    pub unreadable: usize,
    /// More entries than `MAX_LISTED` (the rest left out).
    pub truncated: bool,
}

/// What a download found of its author.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Signed {
    /// Signed by who it says, and intact.
    Verified,
    /// Unsigned, or by a key that couldn't be found: intact, author unknown.
    Unverified,
    /// The signature doesn't match: written anyway, said so.
    Invalid,
}

/// A name Drive takes: not empty, without `/`, no longer than Drive's
/// limit, no control characters, not `.` or `..`.
pub fn valid_name(name: &str) -> Option<String> {
    let name = name.trim();
    (!name.is_empty()
        && name.chars().count() <= MAX_NAME
        && !name.contains('/')
        && !name.chars().any(char::is_control)
        && name != "."
        && name != "..")
        .then(|| name.to_owned())
}

/// `entries` in the order listed: folders first, then by name (ignoring
/// case).
pub fn sorted(mut entries: Vec<DriveEntry>) -> Vec<DriveEntry> {
    entries.sort_by(|a, b| {
        b.folder
            .cmp(&a.folder)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.name.cmp(&b.name))
    });
    entries
}

fn checked_id(id: &str) -> Result<&str> {
    ensure!(
        !id.is_empty()
            && id.len() <= 512
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'=')),
        t!("sync-proton-drive-no-such-item")
    );
    Ok(id)
}

/// `place` with both its ids checked before they go in a path.
fn checked(place: &Place) -> Result<(&str, &str)> {
    Ok((checked_id(&place.volume)?, checked_id(&place.link)?))
}

/// Whether `items` may move into `target`: all in its volume, none of them
/// the target itself, at most `MAX_MOVED`.
pub fn movable(items: &[Place], target: &Place) -> bool {
    !items.is_empty()
        && items.len() <= MAX_MOVED
        && items
            .iter()
            .all(|p| p.volume == target.volume && p.link != target.link)
}

fn entry_of(n: &protected_email_bridge::drive::tree::Node) -> Option<DriveEntry> {
    let name = n.name().ok()?;
    Some(DriveEntry {
        place: Place {
            volume: n.volume_id.clone(),
            link: n.link_id().to_owned(),
        },
        name: name.to_owned(),
        folder: n.details.is_folder(),
        size: n
            .xattr
            .as_ref()
            .and_then(|x| x.size)
            .filter(|_| n.details.is_file()),
        modified: n
            .xattr
            .as_ref()
            .and_then(|x| x.modification_time)
            .unwrap_or(n.details.link.modify_time),
    })
}

impl Session {
    /// My files' root.
    fn drive_root(&self) -> Result<Place> {
        let client = self.drive_client()?;
        let root = block_on(client.main_root()).map_err(explained)?;
        Ok(Place {
            volume: root.volume_id.clone(),
            link: root.node.link_id().to_owned(),
        })
    }
    /// A folder (`None`: My files' root).
    pub fn drive_folder(&self, folder: Option<&Place>) -> Result<DriveFolder> {
        let client = self.drive_client()?;
        let place = match folder {
            Some(f) => f.clone(),
            None => self.drive_root()?,
        };
        let (vol, id) = checked(&place)?;
        let children = block_on(client.list_children(vol, id, false)).map_err(explained)?;
        let mut out = DriveFolder {
            place: Some(place.clone()),
            ..Default::default()
        };
        let mut entries = Vec::new();
        for n in children.iter().filter(|n| n.is_listed()) {
            if !(n.details.is_file() || n.details.is_folder()) {
                continue;
            }
            if entries.len() >= MAX_LISTED {
                out.truncated = true;
                break;
            }
            match entry_of(n) {
                Some(e) => entries.push(e),
                None => out.unreadable += 1,
            }
        }
        out.entries = sorted(entries);
        Ok(out)
    }
    /// What others shared with the account: each item at its own place.
    pub fn drive_shared_with_me(&self) -> Result<DriveFolder> {
        let client = self.drive_client()?;
        let shared = block_on(client.shared_with_me()).map_err(explained)?;
        let mut out = DriveFolder::default();
        let mut entries = Vec::new();
        for s in &shared {
            if entries.len() >= MAX_LISTED {
                out.truncated = true;
                break;
            }
            if checked_id(&s.volume_id).is_err() || checked_id(&s.link_id).is_err() {
                out.unreadable += 1;
                continue;
            }
            // One that can't be opened (the share taken back meanwhile, a
            // key not readable) is counted, not listed.
            match block_on(client.node(&s.volume_id, &s.link_id))
                .ok()
                .filter(|n| n.is_listed() && (n.details.is_file() || n.details.is_folder()))
                .and_then(|n| entry_of(&n))
            {
                Some(e) => entries.push(e),
                None => out.unreadable += 1,
            }
        }
        out.entries = sorted(entries);
        Ok(out)
    }
    /// Makes a folder in `parent`.
    pub fn drive_make_folder(&self, parent: &Place, name: &str) -> Result<()> {
        let name = valid_name(name).with_context(|| t!("sync-proton-drive-bad-name"))?;
        let client = self.drive_client()?;
        let (vol, link) = checked(parent)?;
        block_on(client.create_folder(vol, link, &name, None)).map_err(explained)?;
        Ok(())
    }
    /// Renames a file or folder.
    pub fn drive_rename(&self, item: &Place, name: &str) -> Result<()> {
        let name = valid_name(name).with_context(|| t!("sync-proton-drive-bad-name"))?;
        let client = self.drive_client()?;
        let (vol, link) = checked(item)?;
        block_on(client.rename(vol, link, &name, None, false)).map_err(explained)
    }
    /// Moves files or folders into folder `target`, in the same volume.
    pub fn drive_move(&self, items: &[Place], target: &Place) -> Result<()> {
        ensure!(
            movable(items, target),
            t!("sync-proton-drive-cant-move-there")
        );
        let client = self.drive_client()?;
        let (vol, to) = checked(target)?;
        for item in items {
            let (_, link) = checked(item)?;
            block_on(client.move_node(vol, link, to)).map_err(explained)?;
        }
        Ok(())
    }
    /// Moves files or folders to Drive's trash, each volume's at once.
    pub fn drive_trash(&self, items: &[Place]) -> Result<()> {
        let client = self.drive_client()?;
        let mut by_volume: std::collections::BTreeMap<&str, Vec<String>> = Default::default();
        for item in items {
            let (vol, link) = checked(item)?;
            by_volume.entry(vol).or_default().push(link.to_owned());
        }
        for (vol, links) in by_volume {
            block_on(client.trash(vol, &links)).map_err(explained)?;
        }
        Ok(())
    }
    /// Downloads file `item` to `to` (written beside it first, then renamed
    /// over it); what its signature says of its author.
    pub fn drive_download(&self, item: &Place, to: &std::path::Path) -> Result<Signed> {
        let client = self.drive_client()?;
        let (vol, link) = checked(item)?;
        let partial = to.with_extension(format!(
            "{}picacho-part",
            to.extension()
                .map(|e| format!("{}.", e.to_string_lossy()))
                .unwrap_or_default()
        ));
        let report = block_on(async {
            let mut file = tokio::fs::File::create(&partial).await?;
            let report = client
                .download_to(vol, link, None, &mut file)
                .await
                .map_err(explained)?;
            tokio::io::AsyncWriteExt::flush(&mut file).await?;
            file.sync_all().await?;
            Ok::<_, anyhow::Error>(report)
        });
        let report = match report {
            Ok(r) => r,
            Err(e) => {
                let _ = crate::sys::fs::remove_file(&partial);
                return Err(e).context(t!("sync-proton-drive-download-failed"));
            }
        };
        if report.sha1_matches == Some(false) {
            let _ = crate::sys::fs::remove_file(&partial);
            anyhow::bail!(t!("sync-proton-drive-damaged"));
        }
        crate::sys::fs::rename(&partial, to).inspect_err(|_| {
            let _ = crate::sys::fs::remove_file(&partial);
        })?;
        Ok(match report.manifest {
            Verification::Valid => Signed::Verified,
            Verification::Invalid => Signed::Invalid,
            Verification::Unsigned | Verification::KeysUnavailable => Signed::Unverified,
        })
    }
    /// Uploads local file `from` into folder `parent`, named apart from a
    /// file there already.
    pub fn drive_upload(&self, parent: &Place, from: &std::path::Path) -> Result<()> {
        let client = self.drive_client()?;
        let (vol, parent) = checked(parent)?;
        let name = from
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .and_then(|n| valid_name(&n))
            .with_context(|| t!("sync-proton-drive-bad-name"))?;
        let meta = crate::sys::fs::metadata(from)?;
        ensure!(meta.is_file(), t!("sync-proton-drive-not-a-file"));
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(web_time::UNIX_EPOCH).ok())
            .and_then(|d| i64::try_from(d.as_secs()).ok());
        block_on(async {
            let name = client
                .find_available_name(vol, parent, &name, false)
                .await
                .map_err(explained)?;
            let file = tokio::fs::File::open(from).await?;
            let params = UploadParams {
                media_type: Some(crate::manage::cloud::content_type(&name)),
                name,
                size: Some(meta.len()),
                modification_time: modified,
                ..Default::default()
            };
            client
                .upload_file(vol, parent, &params, file)
                .await
                .map_err(explained)?;
            Ok::<_, anyhow::Error>(())
        })
        .context(t!("manage-cloud-proton-drive-upload-failed"))
    }
}

#[cfg(test)]
#[path = "drive_browse_tests.rs"]
mod tests;
