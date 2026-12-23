//! Large attachments in iCloud Drive: each file is put in Picacho's folder
//! there and, once iCloud has uploaded it, iCloud makes a link anyone can
//! download a copy from (`NSFileManager`'s
//! `URLForPublishingUbiquitousItemAtURL`), which iCloud ends after the
//! time it chooses.
//!
//! The folder is the `Documents` of Picacho's own iCloud container, which
//! iCloud Drive shows as "Picacho" (`NSUbiquitousContainers`), where the
//! app is signed with it: the build names it in Info.plist
//! (`PicachoICloudContainer`; `scripts/bundle.sh` with a provisioning
//! profile, `scripts/bundle-ios.sh`). A Mac build without it uses the
//! iCloud Drive folder itself (`~/Library/Mobile Documents/
//! com~apple~CloudDocs`); an iPhone or iPad build has no other way in.
//! iCloud Drive has no API elsewhere: other systems can't use it, and
//! Settings offers it only on Apple's.
use super::{Upload, message_folder};
use anyhow::{Context, Result, ensure};
use std::cell::RefCell;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The iCloud Drive folder under `home`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn drive_folder(home: &Path) -> PathBuf {
    home.join("Library")
        .join("Mobile Documents")
        .join("com~apple~CloudDocs")
}

/// How long to wait for iCloud to upload a file of `len` bytes before
/// giving up: two minutes, and a second for each 256 KiB, at most an hour.
pub fn upload_wait(len: u64) -> Duration {
    Duration::from_secs((120 + len / (256 * 1024)).min(3600))
}

/// A name for `name` in `folder` no file has yet ("a.pdf", "a 2.pdf"…).
fn free_name(folder: &Path, name: &str) -> PathBuf {
    let candidate = folder.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((s, e)) if !s.is_empty() => (s, format!(".{e}")),
        _ => (name, String::new()),
    };
    (2..10_000)
        .map(|n| folder.join(format!("{stem} {n}{ext}")))
        .find(|p| !p.exists())
        .unwrap_or_else(|| folder.join(format!("{}-{stem}{ext}", uuid::Uuid::new_v4().simple())))
}

/// Writes `upload` to `folder` as `name` (or a free name like it): first
/// as `.nosync`, which iCloud leaves alone, then renamed, so iCloud only
/// ever uploads the whole file. Returns where it is.
pub(crate) fn place(folder: &Path, name: &str, mut upload: Upload) -> Result<PathBuf> {
    crate::sys::fs::create_dir_all(folder)?;
    let target = free_name(folder, name);
    let partial = target.with_file_name(format!(
        "{}.{}.nosync",
        target
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default(),
        &uuid::Uuid::new_v4().simple().to_string()[..8]
    ));
    let written = (|| -> Result<()> {
        let mut file = crate::sys::fs::File::create_new(&partial)?;
        loop {
            let piece = upload.chunk(1024 * 1024)?;
            if piece.is_empty() {
                break;
            }
            file.write_all(&piece)?;
        }
        file.sync_all()?;
        crate::sys::fs::rename(&partial, &target)?;
        Ok(())
    })();
    if written.is_err() {
        let _ = crate::sys::fs::remove_file(&partial);
    }
    written.map(|()| target)
}

/// Shares files from this Mac's iCloud Drive.
pub struct ICloud {
    root: PathBuf,
    folder_setting: String,
    /// This message's folder, made with its first file.
    folder: RefCell<Option<PathBuf>>,
}

impl ICloud {
    /// The iCloud Drive of the user Picacho runs as; an error where there
    /// is none (signed out of iCloud, iCloud Drive off, a build without
    /// its container on an iPhone, not Apple's).
    pub fn new(storage: &crate::manage::composing::CloudStorage) -> Result<Self> {
        ensure!(
            cfg!(any(target_os = "macos", target_os = "ios")),
            t!("manage-cloud-icloud-only-on-apple")
        );
        Self::at(root()?, storage)
    }

    fn at(root: PathBuf, storage: &crate::manage::composing::CloudStorage) -> Result<Self> {
        // The container's Documents may not be made yet.
        if root.file_name().is_some_and(|n| n == "Documents")
            && root.parent().is_some_and(Path::is_dir)
        {
            let _ = crate::sys::fs::create_dir_all(&root);
        }
        ensure!(root.is_dir(), not_available());
        Ok(Self {
            root,
            folder_setting: storage.folder.clone(),
            folder: RefCell::new(None),
        })
    }

    /// Checks iCloud Drive is there and its folder can be written to.
    pub fn check(&self) -> Result<()> {
        let mut folder = self.root.clone();
        let parts = message_folder(&self.folder_setting);
        // Not the message's own folder: only the storage's.
        for part in &parts[..parts.len() - 1] {
            folder.push(part);
        }
        crate::sys::fs::create_dir_all(&folder).with_context(not_available)?;
        Ok(())
    }

    fn folder(&self) -> PathBuf {
        self.folder
            .borrow_mut()
            .get_or_insert_with(|| {
                let mut f = self.root.clone();
                for part in message_folder(&self.folder_setting) {
                    f.push(part);
                }
                f
            })
            .clone()
    }

    /// The folder `parts` inside iCloud Drive's.
    fn folder_at(&self, parts: &[String]) -> PathBuf {
        let mut f = self.root.clone();
        for part in parts {
            f.push(part);
        }
        f
    }

    /// Puts `local` in iCloud Drive's `folder` as `name` (a backup: no
    /// link is made, nor waited for); iCloud uploads it in its own time.
    pub fn put(&self, local: &Path, folder: &[String], name: &str) -> Result<()> {
        let name = crate::manage::backend::opened::safe_file_name(name);
        place(&self.folder_at(folder), &name, Upload::open(local)?).map(drop)
    }

    /// The names of the files directly in `folder`.
    pub fn list(&self, folder: &[String]) -> Result<Vec<String>> {
        let Ok(entries) = crate::sys::fs::read_dir(self.folder_at(folder)) else {
            return Ok(Vec::new());
        };
        Ok(entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter_map(|e| e.file_name().into_string().ok())
            .collect())
    }

    /// Deletes the file `name` in `folder` (one already gone is no error).
    pub fn delete(&self, folder: &[String], name: &str) -> Result<()> {
        match crate::sys::fs::remove_file(self.folder_at(folder).join(name)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.into()),
            _ => Ok(()),
        }
    }

    /// Puts `local` in iCloud Drive as `name`, waits for iCloud to upload
    /// it, and returns the link iCloud makes.
    pub fn share(&self, local: &Path, name: &str) -> Result<String> {
        let upload = Upload::open(local)?;
        let wait = upload_wait(upload.len);
        let name = crate::manage::backend::opened::safe_file_name(name);
        let placed = place(&self.folder(), &name, upload)?;
        publish(&placed, wait)
    }
}

/// Why iCloud Drive can't be used, in the words of this system's settings.
fn not_available() -> String {
    if cfg!(target_os = "ios") {
        t!("manage-cloud-icloud-not-available-ios").to_owned()
    } else {
        t!("manage-cloud-icloud-not-available").to_owned()
    }
}

/// The iCloud container Info.plist names, unless the build left it out
/// (an unexpanded build setting is none).
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn container_id() -> Option<String> {
    use objc2_foundation::{NSBundle, NSString};
    NSBundle::mainBundle()
        .objectForInfoDictionaryKey(&NSString::from_str("PicachoICloudContainer"))
        .and_then(|value| value.downcast::<NSString>().ok())
        .map(|value| value.to_string().trim().to_owned())
        .filter(|value| value.starts_with("iCloud.") && !value.contains("$("))
}

/// Where files go: the `Documents` of Picacho's iCloud container, else (a
/// Mac build without it) the iCloud Drive folder. May wait on iCloud the
/// first time: never on the main thread.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn root() -> Result<PathBuf> {
    use objc2_foundation::{NSFileManager, NSString};
    let manager = NSFileManager::defaultManager();
    // Signed out of iCloud, or iCloud Drive off.
    ensure!(manager.ubiquityIdentityToken().is_some(), not_available());
    if let Some(id) = container_id()
        && let Some(path) = manager
            .URLForUbiquityContainerIdentifier(Some(&NSString::from_str(&id)))
            .and_then(|url| url.path())
    {
        return Ok(PathBuf::from(path.to_string()).join("Documents"));
    }
    ensure!(
        cfg!(target_os = "macos"),
        t!("manage-cloud-icloud-not-entitled")
    );
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|h| h.is_absolute())
        .with_context(not_available)?;
    Ok(drive_folder(&home))
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
fn root() -> Result<PathBuf> {
    anyhow::bail!(t!("manage-cloud-icloud-only-on-apple"))
}

/// Waits for iCloud to upload the file at `path` (at most `wait`), then
/// asks it for a link.
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn publish(path: &Path, wait: Duration) -> Result<String> {
    use objc2::rc::Retained;
    use objc2_foundation::{
        NSError, NSFileManager, NSNumber, NSString, NSURL, NSURLUbiquitousItemIsUploadedKey,
        NSURLUbiquitousItemUploadingErrorKey,
    };
    use web_time::Instant;
    let described = |e: &NSError| e.localizedDescription().to_string();
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    let manager = NSFileManager::defaultManager();
    ensure!(manager.isUbiquitousItemAtURL(&url), not_available());
    let start = Instant::now();
    loop {
        url.removeAllCachedResourceValues();
        let mut value: Option<Retained<objc2::runtime::AnyObject>> = None;
        // SAFETY: the key's value is an NSError (or nil).
        if unsafe {
            url.getResourceValue_forKey_error(&mut value, NSURLUbiquitousItemUploadingErrorKey)
        }
        .is_ok()
            && let Some(error) = value.take().and_then(|v| v.downcast::<NSError>().ok())
        {
            anyhow::bail!(t!(
                "manage-cloud-icloud-upload-failed",
                reason = described(&error)
            ));
        }
        // SAFETY: the key's value is a boolean NSNumber.
        let uploaded = unsafe {
            url.getResourceValue_forKey_error(&mut value, NSURLUbiquitousItemIsUploadedKey)
        }
        .is_ok()
            && value
                .take()
                .and_then(|v| v.downcast::<NSNumber>().ok())
                .is_some_and(|n| n.boolValue());
        if uploaded {
            break;
        }
        ensure!(
            start.elapsed() < wait,
            t!("manage-cloud-icloud-upload-slow")
        );
        crate::sys::thread::sleep(Duration::from_secs(1));
    }
    let mut until = None;
    let link = manager
        .URLForPublishingUbiquitousItemAtURL_expirationDate_error(&url, Some(&mut until))
        .map_err(|e| anyhow::anyhow!(t!("manage-cloud-icloud-no-link", reason = described(&e))))?;
    let text = link
        .absoluteString()
        .map(|s| s.to_string())
        .filter(|s| s.starts_with("https://"))
        .context(t!("manage-outgoing-cloud-no-link"))?;
    Ok(text)
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
fn publish(_: &Path, _: Duration) -> Result<String> {
    anyhow::bail!(t!("manage-cloud-icloud-only-on-apple"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_placed_whole_under_free_names() {
        let dir = crate::sys::temp_dir()
            .join(format!("picacho-icloud-{}", uuid::Uuid::new_v4().simple()));
        let folder = dir.join("Picacho").join("x");
        let first = place(&folder, "a.pdf", Upload::from_bytes(vec![1u8; 3_000_000])).unwrap();
        assert_eq!(first, folder.join("a.pdf"));
        assert_eq!(crate::sys::fs::read(&first).unwrap().len(), 3_000_000);
        let second = place(&folder, "a.pdf", Upload::from_bytes(b"b".to_vec())).unwrap();
        assert_eq!(second, folder.join("a 2.pdf"));
        assert_eq!(free_name(&folder, "README"), folder.join("README"));
        // Nothing half-written is left.
        let names: Vec<_> = crate::sys::fs::read_dir(&folder)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.iter().all(|n| !n.ends_with(".nosync")), "{names:?}");
        assert_eq!(names.len(), 2);
        assert_eq!(upload_wait(0), Duration::from_secs(120));
        assert_eq!(
            drive_folder(Path::new("/Users/sam")),
            Path::new("/Users/sam/Library/Mobile Documents/com~apple~CloudDocs")
        );
        assert_eq!(upload_wait(u64::MAX), Duration::from_secs(3600));
        // Without iCloud Drive: said so, before anything is written.
        let storage = crate::manage::composing::CloudStorage::default();
        assert!(ICloud::at(dir.join("missing"), &storage).is_err());
        // A container's Documents is made where the container is.
        let documents = dir.join("container").join("Documents");
        crate::sys::fs::create_dir_all(documents.parent().unwrap()).unwrap();
        assert!(ICloud::at(documents.clone(), &storage).is_ok());
        assert!(documents.is_dir());
        assert!(ICloud::at(dir.join("nowhere").join("Documents"), &storage).is_err());
        if !cfg!(any(target_os = "macos", target_os = "ios")) {
            assert!(ICloud::new(&storage).is_err(), "not Apple's");
        }
        let cloud = ICloud::at(dir.clone(), &storage).unwrap();
        cloud.check().unwrap();
        assert!(dir.join("Picacho").is_dir());
        assert_eq!(cloud.folder(), cloud.folder(), "one folder a message");
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }
}
