//! Where an export is saved: asked first, as a save dialog does, then
//! written, for every flow that saves files (attachments, detached ones,
//! PDF, HTML and text, mbox, `.eml`, ICS, vCard, OpenPGP keys and WKD,
//! backups and Local Folders).
//!
//! On desktops GPUI's save dialog (or folder prompt) gives a path, and the
//! export is written there directly. GPUI has no save dialog on Android:
//! the system's document picker asks for a new document (or a folder)
//! instead, the export is written as anywhere else, to a private staging
//! folder in the app's cache (so the same code writes it, whatever it
//! needs of a real path: temporary files beside it, renames, a check of
//! its size), and `SaveTarget::commit` (`FolderTarget::publish`) copies it
//! where the person chose, before anything that must follow a save (taking
//! detached attachments out of their message) is done. A save that fails
//! or is dropped removes its staging and, on Android, the empty document
//! the picker made.
use super::*;
use crate::manage::backend::ChosenFile;
#[cfg(any(target_os = "android", test))]
use std::path::Component;
use std::path::{Path, PathBuf};

/// The longest staged file name, in bytes (file systems allow 255).
#[cfg(any(target_os = "android", test))]
const NAME_BYTES: usize = 200;
/// Staging folders older than this are removed: left by a save the app was
/// closed during (it never came back to remove them). No picker or export
/// takes that long.
#[cfg(any(target_os = "android", all(unix, test)))]
const STAGED_FOR: std::time::Duration = std::time::Duration::from_secs(86_400);
/// The most files one staging folder publishes, and how deep: an export
/// writes a few (WKD's tree is four deep), so more is a mistake, not work
/// to do.
#[cfg(any(target_os = "android", all(unix, test)))]
const MOST_FILES: usize = 10_000;
#[cfg(any(target_os = "android", test))]
const MOST_DEPTH: usize = 16;

/// `name` as one safe file name in a staging folder: no separators,
/// control characters or leading dots (nothing hidden, nothing above),
/// and at most `NAME_BYTES`, its extension kept (some exports read their
/// format from it).
#[cfg(any(target_os = "android", test))]
pub(super) fn staged_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | '\0') {
                '_'
            } else {
                c
            }
        })
        .collect();
    let clean = clean.trim().trim_start_matches('.').trim();
    if clean.is_empty() {
        return "file".to_owned();
    }
    if clean.len() <= NAME_BYTES {
        return clean.to_owned();
    }
    // Too long: the stem cut (on a character), the extension kept where
    // it is short enough to be one.
    let (stem, extension) = match clean.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && ext.len() <= 16 => (stem, Some(ext)),
        _ => (clean, None),
    };
    let room = NAME_BYTES - extension.map_or(0, |e| e.len() + 1);
    let mut end = room.min(stem.len());
    while !stem.is_char_boundary(end) {
        end -= 1;
    }
    let stem = stem[..end].trim_end();
    match extension {
        Some(ext) => format!("{stem}.{ext}"),
        None => stem.to_owned(),
    }
}

/// `file`'s place below `root` as names, or `None` where it isn't plainly
/// below it (`..`, an absolute part, a name that isn't text).
#[cfg(any(target_os = "android", test))]
pub(super) fn relative_names(root: &Path, file: &Path) -> Option<Vec<String>> {
    let rest = file.strip_prefix(root).ok()?;
    let mut names = Vec::new();
    for part in rest.components() {
        match part {
            Component::Normal(name) => names.push(name.to_str()?.to_owned()),
            _ => return None,
        }
    }
    (!names.is_empty() && names.len() <= MOST_DEPTH).then_some(names)
}

/// The files below `root` (symbolic links left out), in order, at most
/// `MOST_FILES` of them at most `MOST_DEPTH` deep.
#[cfg(any(target_os = "android", all(unix, test)))]
pub(super) fn files_below(root: &Path) -> anyhow::Result<Vec<PathBuf>> {
    fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) -> anyhow::Result<()> {
        anyhow::ensure!(depth <= MOST_DEPTH, t!("android-couldnt-save-the-file"));
        let mut entries: Vec<_> = crate::sys::fs::read_dir(dir)?.collect::<Result<_, _>>()?;
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let kind = entry.file_type()?;
            if kind.is_dir() {
                walk(&entry.path(), depth + 1, out)?;
            } else if kind.is_file() {
                anyhow::ensure!(out.len() < MOST_FILES, t!("android-couldnt-save-the-file"));
                out.push(entry.path());
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(root, 1, &mut out)?;
    Ok(out)
}

/// Removes what is in `parent` older than `STAGED_FOR` (by when it last
/// changed): staging left by saves the app was closed during.
#[cfg(any(target_os = "android", all(unix, test)))]
pub(super) fn prune_staged(parent: &Path) {
    let Ok(entries) = crate::sys::fs::read_dir(parent) else {
        return;
    };
    for entry in entries.flatten() {
        let old = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > STAGED_FOR);
        if !old {
            continue;
        }
        let path = entry.path();
        // Not followed: a link is removed itself, never what it names.
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => {
                let _ = crate::sys::fs::remove_dir_all(&path);
            }
            _ => {
                let _ = crate::sys::fs::remove_file(&path);
            }
        }
    }
}

/// A new staging folder in `parent` (made if it isn't there), readable by
/// the app alone; staging older than a day is removed first.
#[cfg(all(unix, any(target_os = "android", test)))]
pub(super) fn new_staging(parent: &Path) -> anyhow::Result<PathBuf> {
    use std::os::unix::fs::DirBuilderExt as _;
    crate::sys::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(parent)?;
    prune_staged(parent);
    loop {
        let dir = parent.join(uuid::Uuid::new_v4().simple().to_string());
        // Made here, never one already there.
        match crate::sys::fs::DirBuilder::new().mode(0o700).create(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
}

/// Where Android's staging folders are kept.
#[cfg(target_os = "android")]
fn staging_parent() -> anyhow::Result<PathBuf> {
    Ok(crate::android::cache_dir()?.join("picacho-save"))
}

/// Removes a staging folder, off the thread dropping it (which may be the
/// window's).
#[cfg(target_os = "android")]
fn remove_staging(dir: PathBuf, then: impl FnOnce() + Send + 'static) {
    let spawned = crate::sys::thread::Builder::new()
        .name("picacho-save-cleanup".into())
        .spawn({
            let dir = dir.clone();
            move || {
                let _ = crate::sys::fs::remove_dir_all(&dir);
                then();
            }
        });
    if spawned.is_err() {
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }
}

/// A file to save an export to: written at `path()`, then `commit`ted.
pub(super) struct SaveTarget {
    path: PathBuf,
    /// The file chosen, and what was there then.
    #[cfg(not(target_os = "android"))]
    chosen: ChosenFile,
    /// The document picked and the folder staging it, until committed.
    #[cfg(target_os = "android")]
    staged: Option<(PathBuf, crate::android::SaveDocument)>,
    /// The name it is saved as.
    #[cfg(target_os = "android")]
    shown: String,
}

impl SaveTarget {
    #[cfg(not(target_os = "android"))]
    fn file(path: PathBuf) -> Self {
        Self {
            chosen: ChosenFile::now(path.clone()),
            path,
        }
    }

    /// Asks where (the system's document picker), and stages it. Blocks
    /// until the person answers.
    #[cfg(target_os = "android")]
    fn pick(name: &str) -> anyhow::Result<Option<Self>> {
        // Asked first, so a picker isn't shown when nothing can be saved.
        let parent = staging_parent()?;
        let Some(document) = crate::android::pick_save_document(name)? else {
            return Ok(None);
        };
        match new_staging(&parent) {
            Ok(dir) => Ok(Some(Self {
                path: dir.join(staged_name(name)),
                staged: Some((dir, document)),
                shown: name.to_owned(),
            })),
            Err(e) => {
                document.discard();
                Err(e)
            }
        }
    }

    /// Where to write it.
    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    /// `path`, as an attachment is saved to it: never over a file but the
    /// one the person agreed to replace.
    pub(super) fn chosen(&self) -> ChosenFile {
        #[cfg(target_os = "android")]
        return ChosenFile::now(self.path.clone());
        #[cfg(not(target_os = "android"))]
        self.chosen.clone()
    }

    /// Once written: puts it where the person chose (on Android, copied
    /// into the document picked, all of it, and the staging removed).
    /// Blocks: off the window's thread. Committing again does nothing.
    pub(super) fn commit(&mut self) -> anyhow::Result<()> {
        self.commit_with(false)
    }

    /// `commit`; `read_back`: on Android the document is read again and
    /// must hold what was saved, as nothing else will once this returns.
    fn commit_with(&mut self, read_back: bool) -> anyhow::Result<()> {
        #[cfg(not(target_os = "android"))]
        let _ = read_back;
        #[cfg(target_os = "android")]
        {
            let Some((_, document)) = &self.staged else {
                return Ok(());
            };
            document.write_from(&self.path)?;
            if read_back {
                document.holds(&self.path)?;
            }
            if let Some(name) = document.name() {
                self.shown = name;
            }
            if let Some((dir, _)) = self.staged.take() {
                let _ = crate::sys::fs::remove_dir_all(dir);
            }
        }
        Ok(())
    }

    /// Where it was saved, as the person knows it: its path, or on
    /// Android the document's name.
    pub(super) fn shown(&self) -> String {
        #[cfg(target_os = "android")]
        return self.shown.clone();
        #[cfg(not(target_os = "android"))]
        self.path.display().to_string()
    }

    /// Its path where the file stays there once saved (remembered, shown
    /// in a folder); `None` on Android, where it is only staged there.
    pub(super) fn lasting(&self) -> Option<&Path> {
        #[cfg(target_os = "android")]
        return None;
        #[cfg(not(target_os = "android"))]
        Some(&self.path)
    }
}

#[cfg(target_os = "android")]
impl Drop for SaveTarget {
    fn drop(&mut self) {
        // Not committed: the save failed (or was abandoned), so the empty
        // document the picker made goes too.
        if let Some((dir, document)) = self.staged.take() {
            remove_staging(dir, move || document.discard());
        }
    }
}

/// A folder to save several files into: written below `dir()`, then
/// `publish`ed.
pub(super) struct FolderTarget {
    dir: PathBuf,
    /// The folder picked, whose staging `dir` is.
    #[cfg(target_os = "android")]
    folder: crate::android::SaveFolder,
    /// Its name.
    #[cfg(target_os = "android")]
    shown: String,
}

impl FolderTarget {
    #[cfg(not(target_os = "android"))]
    fn folder(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// Asks for a folder (the system's document picker), and stages it.
    /// Blocks until the person answers.
    #[cfg(target_os = "android")]
    fn pick() -> anyhow::Result<Option<Self>> {
        let parent = staging_parent()?;
        let Some(folder) = crate::android::pick_save_folder()? else {
            return Ok(None);
        };
        let shown = folder
            .name()
            .unwrap_or_else(|| t!("ui-the-folder-you-chose").to_owned());
        Ok(Some(Self {
            dir: new_staging(&parent)?,
            folder,
            shown,
        }))
    }

    /// Where to write the files.
    pub(super) fn dir(&self) -> &Path {
        &self.dir
    }

    /// Once written: puts `files` (below `dir()`) where the person chose.
    /// On Android each is copied into the folder picked, at the same place
    /// below it (folders found there or made); with `replace` a file there
    /// by its name is written over (but never by an empty one: WKD's
    /// `policy` is kept as on desktops), else the new one is named apart
    /// from it. Each one's place, as the person knows it. Blocks: off the
    /// window's thread.
    pub(super) fn publish(
        &mut self,
        files: &[PathBuf],
        replace: bool,
    ) -> anyhow::Result<Vec<String>> {
        self.publish_with(files, replace, false)
    }

    /// `publish`, reading each document back as `SaveTarget::commit_with`
    /// does.
    fn publish_with(
        &mut self,
        files: &[PathBuf],
        replace: bool,
        read_back: bool,
    ) -> anyhow::Result<Vec<String>> {
        #[cfg(target_os = "android")]
        {
            self.publish_android(files, replace, read_back)
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = (replace, read_back);
            Ok(files.iter().map(|f| f.display().to_string()).collect())
        }
    }

    /// `publish` for every file written below `dir()`: how many.
    pub(super) fn publish_all(&mut self, replace: bool) -> anyhow::Result<usize> {
        #[cfg(target_os = "android")]
        {
            let files = files_below(&self.dir)?;
            Ok(self.publish(&files, replace)?.len())
        }
        #[cfg(not(target_os = "android"))]
        {
            let _ = replace;
            Ok(0)
        }
    }

    #[cfg(target_os = "android")]
    fn publish_android(
        &mut self,
        files: &[PathBuf],
        replace: bool,
        read_back: bool,
    ) -> anyhow::Result<Vec<String>> {
        use crate::android::SaveFolder;
        use anyhow::Context as _;
        use std::collections::HashMap;
        // Folders below the one picked, found or made once each.
        let mut made: HashMap<Vec<String>, SaveFolder> = HashMap::new();
        let mut places = Vec::with_capacity(files.len());
        for file in files {
            let names = relative_names(&self.dir, file)
                .with_context(|| t!("android-couldnt-save-the-file"))?;
            let Some((leaf, parents)) = names.split_last() else {
                continue;
            };
            for depth in 0..parents.len() {
                if made.contains_key(&parents[..=depth]) {
                    continue;
                }
                let above = if depth == 0 {
                    &self.folder
                } else {
                    &made[&parents[..depth]]
                };
                let below = above.subfolder(&parents[depth])?;
                made.insert(parents[..=depth].to_vec(), below);
            }
            let at = if parents.is_empty() {
                &self.folder
            } else {
                &made[parents]
            };
            let existing = replace.then(|| at.existing_file(leaf)).flatten();
            let empty = crate::sys::fs::metadata(file)?.len() == 0;
            let name = match existing {
                Some(_) if empty => leaf.clone(),
                Some(document) => {
                    document.write_from(file)?;
                    leaf.clone()
                }
                None => {
                    let document = at.new_file(leaf)?;
                    let written = document.write_from(file).and_then(|()| match read_back {
                        true => document.holds(file),
                        false => Ok(()),
                    });
                    if let Err(e) = written {
                        document.discard();
                        return Err(e);
                    }
                    document.name().unwrap_or_else(|| leaf.clone())
                }
            };
            let mut place = vec![self.shown.as_str()];
            place.extend(parents.iter().map(String::as_str));
            place.push(&name);
            places.push(place.join("/"));
        }
        Ok(places)
    }

    /// The folder, as the person knows it: its path, or on Android its
    /// name.
    pub(super) fn shown(&self) -> String {
        #[cfg(target_os = "android")]
        return self.shown.clone();
        #[cfg(not(target_os = "android"))]
        self.dir.display().to_string()
    }

    /// Its path where the files stay there once saved; `None` on Android,
    /// where they are only staged there.
    pub(super) fn lasting(&self) -> Option<&Path> {
        #[cfg(target_os = "android")]
        return None;
        #[cfg(not(target_os = "android"))]
        Some(&self.dir)
    }
}

#[cfg(target_os = "android")]
impl Drop for FolderTarget {
    fn drop(&mut self) {
        remove_staging(std::mem::take(&mut self.dir), || {});
    }
}

/// Where detached attachments go: a file for one, a folder for several.
pub(super) enum DetachDest {
    File(SaveTarget),
    Folder(FolderTarget),
}

impl DetachDest {
    /// Where the backend writes them.
    pub(super) fn to(&self) -> crate::manage::backend::DetachTo {
        use crate::manage::backend::DetachTo;
        match self {
            Self::File(target) => DetachTo::File(target.chosen()),
            Self::Folder(folder) => DetachTo::Folder(folder.dir().to_path_buf()),
        }
    }

    /// Once all are written, before any is taken out: puts them where the
    /// person chose. Each one's place, for the note left in its stead.
    pub(super) fn publish(&mut self, saved: &[PathBuf]) -> anyhow::Result<Vec<String>> {
        match self {
            Self::File(target) => {
                target.commit_with(true)?;
                Ok(vec![target.shown()])
            }
            Self::Folder(folder) => folder.publish_with(saved, false, true),
        }
    }

    /// Where they were saved, for the notice: the folder.
    pub(super) fn place(&self) -> String {
        match self {
            Self::File(target) => match target.lasting() {
                Some(path) => path
                    .parent()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default(),
                None => target.shown(),
            },
            Self::Folder(folder) => folder.shown(),
        }
    }
}

impl MailApp {
    /// Asks where to save a file named `name` (a desktop's save dialog
    /// starting in `start`; Android's document picker), then calls `then`
    /// with where to write it. Nothing happens when the person cancels; a
    /// prompt that fails says so.
    #[allow(
        clippy::disallowed_methods,
        reason = "the desktop picker behind ask_save_file"
    )]
    pub(super) fn ask_save_file(
        &mut self,
        start: PathBuf,
        name: &str,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, SaveTarget, &mut Context<Self>) + 'static,
    ) {
        #[cfg(target_os = "android")]
        {
            let _ = start;
            let name = name.to_owned();
            self.ask_android(cx, move || SaveTarget::pick(&name), then);
        }
        #[cfg(not(target_os = "android"))]
        {
            let picker = cx.prompt_for_new_path(&start, Some(name));
            cx.spawn(async move |this, cx| match picker.await {
                Ok(Ok(Some(path))) => {
                    let _ = this.update(cx, |this, cx| then(this, SaveTarget::file(path), cx));
                }
                Ok(Err(e)) => {
                    let _ = this.update(cx, |this, cx| this.notice(format!("{e:#}"), true, cx));
                }
                Ok(Ok(None)) | Err(_) => {}
            })
            .detach();
        }
    }

    /// Asks for a folder to save several files into (`prompt` names what
    /// for, where the system shows it), then calls `then` with where to
    /// write them.
    pub(super) fn ask_save_folder(
        &mut self,
        prompt: SharedString,
        cx: &mut Context<Self>,
        then: impl FnOnce(&mut Self, FolderTarget, &mut Context<Self>) + 'static,
    ) {
        #[cfg(target_os = "android")]
        {
            // The system's picker says what it asks for itself.
            let _ = prompt;
            self.ask_android(cx, FolderTarget::pick, then);
        }
        #[cfg(not(target_os = "android"))]
        {
            let picker = cx.prompt_for_paths(PathPromptOptions {
                files: false,
                directories: true,
                multiple: false,
                prompt: Some(prompt),
            });
            cx.spawn(async move |this, cx| match picker.await {
                Ok(Ok(Some(mut dirs))) => {
                    if let Some(dir) = dirs.pop() {
                        let _ =
                            this.update(cx, |this, cx| then(this, FolderTarget::folder(dir), cx));
                    }
                }
                Ok(Err(e)) => {
                    let _ = this.update(cx, |this, cx| this.notice(format!("{e:#}"), true, cx));
                }
                Ok(Ok(None)) | Err(_) => {}
            })
            .detach();
        }
    }

    /// Runs Android's `pick` (which waits for the person) on a thread of
    /// its own, not the background executor's few, then `then` with what
    /// was picked.
    #[cfg(target_os = "android")]
    fn ask_android<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        pick: impl FnOnce() -> anyhow::Result<Option<T>> + Send + 'static,
        then: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let (tx, rx) = futures::channel::oneshot::channel();
        let spawned = crate::sys::thread::Builder::new()
            .name("picacho-save".into())
            .spawn(move || {
                let _ = tx.send(pick());
            });
        if let Err(e) = spawned {
            self.notice(format!("{e:#}"), true, cx);
            return;
        }
        cx.spawn(async move |this, cx| match rx.await {
            Ok(Ok(Some(picked))) => {
                let _ = this.update(cx, |this, cx| then(this, picked, cx));
            }
            Ok(Err(e)) => {
                let _ = this.update(cx, |this, cx| this.notice(format!("{e:#}"), true, cx));
            }
            Ok(Ok(None)) | Err(_) => {}
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn staged_names_are_one_plain_file_name() {
        assert_eq!(staged_name("Report.pdf"), "Report.pdf");
        assert_eq!(staged_name("../../etc/passwd"), "_.._etc_passwd");
        assert_eq!(staged_name("a\\b/c\0d\ne"), "a_b_c_d_e");
        assert_eq!(staged_name("...hidden"), "hidden");
        assert_eq!(staged_name("  "), "file");
        assert_eq!(staged_name(".."), "file");
    }

    #[test]
    fn long_staged_names_keep_their_extension() {
        let long = format!("{}.mbox", "é".repeat(300));
        let staged = staged_name(&long);
        assert!(staged.len() <= NAME_BYTES, "{}", staged.len());
        assert!(staged.ends_with(".mbox"));
        let no_extension = "x".repeat(400);
        assert_eq!(staged_name(&no_extension).len(), NAME_BYTES);
        // An "extension" too long to be one is cut with the rest.
        let odd = format!("a.{}", "b".repeat(300));
        assert_eq!(staged_name(&odd).len(), NAME_BYTES);
    }

    #[test]
    fn relative_names_stay_below_their_root() {
        let root = Path::new("/cache/picacho-save/abc");
        assert_eq!(
            relative_names(root, &root.join("example.org/.well-known/policy")),
            Some(vec![
                "example.org".to_owned(),
                ".well-known".to_owned(),
                "policy".to_owned()
            ])
        );
        assert_eq!(relative_names(root, root), None);
        assert_eq!(relative_names(root, Path::new("/elsewhere/file")), None);
        assert_eq!(relative_names(root, &root.join("a/../../b")), None);
        let deep: PathBuf = (0..=MOST_DEPTH).map(|_| "d").collect();
        assert_eq!(relative_names(root, &root.join(deep)), None);
    }

    #[cfg(unix)]
    #[test]
    fn staging_is_private_listed_in_order_and_pruned() {
        use std::os::unix::fs::PermissionsExt as _;
        let parent =
            crate::sys::temp_dir().join(format!("picacho-save-test-{}", uuid::Uuid::new_v4()));
        let dir = new_staging(&parent).unwrap();
        let mode = crate::sys::fs::metadata(&dir).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700);
        crate::sys::fs::create_dir_all(dir.join("b/c")).unwrap();
        crate::sys::fs::write(dir.join("b/c/two"), b"2").unwrap();
        crate::sys::fs::write(dir.join("a"), b"1").unwrap();
        std::os::unix::fs::symlink("/etc/passwd", dir.join("link")).unwrap();
        assert_eq!(
            files_below(&dir).unwrap(),
            vec![dir.join("a"), dir.join("b/c/two")]
        );
        // Recent staging stays; old staging goes.
        prune_staged(&parent);
        assert!(dir.exists());
        let old = web_time::SystemTime::now() - STAGED_FOR - std::time::Duration::from_secs(60);
        crate::sys::fs::File::open(&dir)
            .unwrap()
            .set_modified(old)
            .unwrap();
        prune_staged(&parent);
        assert!(!dir.exists());
        // Never through a link: what it names is untouched.
        assert!(Path::new("/etc/passwd").exists());
        let _ = crate::sys::fs::remove_dir_all(&parent);
    }
}
