//! Attachments written to files: always a new one, never through or over
//! what is there. The one exception is a file the person agreed to replace
//! in the save dialog, and then only while it's still as it was
//! (`ChosenFile`).
use super::local_folders::FileStamp;
use super::*;
use crate::sys::fs::File;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// A file chosen in a save dialog, and what was there then: the dialog
/// asked before replacing that.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChosenFile {
    path: PathBuf,
    was: Option<FileStamp>,
}

impl ChosenFile {
    /// `path`, just chosen.
    pub fn now(path: PathBuf) -> Self {
        // Of a link, the file it leads to is what was agreed to.
        let path = crate::sys::fs::canonicalize(&path).unwrap_or(path);
        let was = FileStamp::of(&path).ok();
        Self { path, was }
    }
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// How many names are tried in a folder others are saving to as well.
const TRIES: usize = 1_000;

/// A file made here, removed again unless it's kept.
struct Unfinished(Option<PathBuf>);
impl Unfinished {
    fn new(path: &Path) -> std::io::Result<(Self, File)> {
        let file = File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(path)?;
        Ok((Self(Some(path.to_owned())), file))
    }
    fn keep(mut self) {
        self.0 = None;
    }
}
impl Drop for Unfinished {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = crate::sys::fs::remove_file(path);
        }
    }
}

/// What fills a file, and what looks at it once it's on the disk.
pub(crate) trait Contents<T> {
    fn write(&mut self, file: &mut File) -> Result<T>;
    fn check(&self, _: &Path) -> Result<()> {
        Ok(())
    }
}
impl<T, F: FnMut(&mut File) -> Result<T>> Contents<T> for F {
    fn write(&mut self, file: &mut File) -> Result<T> {
        self(file)
    }
}

fn fill<T>(path: &Path, mut file: File, contents: &mut dyn Contents<T>) -> Result<T> {
    let out = contents.write(&mut file)?;
    file.sync_all()?;
    drop(file);
    contents.check(path)?;
    Ok(out)
}

/// Writes `contents` to the file chosen.
pub(crate) fn save_as<T>(to: &ChosenFile, contents: &mut dyn Contents<T>) -> Result<T> {
    let path = &to.path;
    let shown = || path.display().to_string();
    let Some(was) = to.was else {
        let (made, file) = Unfinished::new(path).map_err(|e| match e.kind() {
            ErrorKind::AlreadyExists => {
                anyhow::anyhow!(t!("manage-saving-file-appeared", path = shown()))
            }
            _ => e.into(),
        })?;
        let out = fill(path, file, contents)?;
        made.keep();
        return Ok(out);
    };
    let beside = path.with_file_name(format!(
        ".picacho-{}.partial",
        uuid::Uuid::new_v4().simple()
    ));
    let (made, file) = Unfinished::new(&beside)?;
    let out = fill(&beside, file, contents)?;
    if let Ok(meta) = crate::sys::fs::metadata(path) {
        let _ = crate::sys::fs::set_permissions(&beside, meta.permissions());
    }
    // One at a time, so that two agreed to replace the same file don't
    // both find it as it was.
    static REPLACING: Mutex<()> = Mutex::new(());
    let _one = REPLACING.lock().unwrap_or_else(|e| e.into_inner());
    ensure!(
        FileStamp::of(path).ok() == Some(was),
        t!("manage-saving-file-changed", path = shown())
    );
    crate::sys::fs::rename(&beside, path)?;
    made.keep();
    #[cfg(unix)]
    if let Some(dir) = path.parent()
        && let Ok(dir) = File::open(dir)
    {
        let _ = dir.sync_all();
    }
    Ok(out)
}

/// Writes `contents` to a new file in `dir`, called `name` or numbered
/// apart from what is there ("report (2).pdf"): where it went.
pub(crate) fn save_in<T>(
    dir: &Path,
    name: &str,
    contents: &mut dyn Contents<T>,
) -> Result<(PathBuf, T)> {
    for tried in 0..TRIES {
        let path = crate::manage::attachments::free_name(name, dir, tried + 1);
        match Unfinished::new(&path) {
            Ok((made, file)) => {
                let out = fill(&path, file, contents)?;
                made.keep();
                return Ok((path, out));
            }
            // Taken since it was looked for, or by a link leading nowhere.
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.into()),
        }
    }
    bail!(t!("manage-saving-file-appeared", path = name))
}

#[cfg(test)]
#[path = "saving_tests.rs"]
mod tests;
