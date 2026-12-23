//! What the macOS Share extension handed Picacho
//! (`packaging/macos/ShareExtension/ShareViewController.swift`).
//!
//! The extension is sandboxed and doesn't send mail itself: it copies what
//! was shared into the App Group container (`group_container`), one folder
//! per share under `Shares/` named by a UUID, holding the files and, written
//! last (atomically), `share.json` with the subject, the text and the files'
//! names. Then it opens Picacho with `picacho://share/<id>` (`is_link`),
//! which `launch` keeps as [`LINK`] for the window; Picacho also looks
//! whenever its window opens or is brought forward (`waiting`), should the
//! extension not have been able to open it.
//!
//! The window takes every finished share (`collect`, off its thread): each
//! file moves into a folder of its own under Picacho's cache (`dest_for`),
//! from where the draft the share starts adopts it among its own files
//! (`Backend::adopt_picked`, `holds`), and the share's folder goes.
//!
//! The container is written by Picacho's own extension, but any program of
//! the same user could write there too, so a share is read as untrusted:
//! names only (never paths), regular files only (never links, nor a file
//! with other names), sizes and counts bounded as the extension bounds them,
//! and the manifest bounded before it is parsed. Nothing is ever sent: a
//! share only starts a message for the person to look at.
use std::path::{Path, PathBuf};
use std::time::Duration;
use web_time::SystemTime;

/// The request the window takes shares for (`launch::request`).
pub const LINK: &str = "picacho://share";
/// The App Group container's folder of shares.
pub const INBOX: &str = "Shares";
/// Each share's manifest, written last.
pub const MANIFEST: &str = "share.json";
/// The folder under Picacho's cache that taken files wait in until a draft
/// adopts them.
pub const SHARED_DIR: &str = "shared";

/// The largest manifest read: a subject, text and twenty names fit many
/// times over.
const MAX_MANIFEST: u64 = 1024 * 1024;
/// The most one share brings, per file and in all: as much as a message may
/// attach, as the extension copies (`maxFile`, `maxTotal`).
pub const MAX_FILE: u64 = 100 * 1024 * 1024;
pub const MAX_TOTAL: u64 = 100 * 1024 * 1024;
/// The most files one share attaches (the extension's activation rule takes
/// at most twenty).
const MAX_FILES: usize = 20;
/// The most shares taken at once; the window takes the rest in turn.
pub const MAX_SHARES: usize = 8;
/// The most entries of a folder looked at, and of those, the most kept: the
/// container is shared, so nothing in it decides how long a look takes.
const MAX_SCANNED: usize = 4096;
const MAX_ENTRIES: usize = 256;
/// The longest subject kept, in characters.
const MAX_SUBJECT: usize = 500;
/// The longest text kept, in bytes.
const MAX_TEXT: usize = 256 * 1024;
/// A share left half-written (the extension ended) goes after a day.
const STALE: Duration = Duration::from_secs(24 * 60 * 60);
/// Taken files no draft adopted (the composer was closed at once) go after
/// a week, as Android's picked files do.
const KEPT: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// One share: a new message's subject and text, and the files it attaches
/// (in Picacho's cache, each in a folder of its own).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Share {
    pub subject: String,
    pub text: String,
    pub files: Vec<PathBuf>,
}

impl Share {
    fn is_empty(&self) -> bool {
        self.subject.is_empty() && self.text.is_empty() && self.files.is_empty()
    }
}

#[derive(serde::Deserialize)]
struct Manifest {
    #[serde(default)]
    subject: String,
    #[serde(default)]
    text: String,
    #[serde(default)]
    files: Vec<String>,
}

/// Whether `link` is the Share extension's: `picacho://share`, perhaps
/// with the share's UUID (`picacho://share/<id>`), nothing else. The
/// bundle ID's scheme is taken too, as on iOS.
pub fn is_link(link: &str) -> bool {
    let Ok(url) = url::Url::parse(link.trim()) else {
        return false;
    };
    matches!(url.scheme(), "picacho" | "tech.pinal.picacho")
        && url
            .host_str()
            .is_some_and(|h| h.eq_ignore_ascii_case("share"))
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
        && match url.path() {
            "" | "/" => true,
            path => path
                .strip_prefix('/')
                .is_some_and(|id| uuid::Uuid::try_parse(id).is_ok()),
        }
}

/// Where taken files wait for the store in `data`.
pub fn dest_for(data: &Path) -> PathBuf {
    crate::manage::paths::cache_dir_for(data).join(SHARED_DIR)
}

/// Whether `holder` (a file's folder's folder) is where the store in `data`
/// keeps taken files: such a file is a share's, for a draft to adopt.
pub fn holds(data: &Path, holder: &Path) -> bool {
    let dest = dest_for(data);
    if holder == dest {
        return true;
    }
    match (
        crate::sys::fs::canonicalize(holder),
        crate::sys::fs::canonicalize(&dest),
    ) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

/// Whether `name` is a share's folder: the extension names them by UUID.
fn share_folder(name: &std::ffi::OsStr) -> bool {
    name.to_str()
        .is_some_and(|n| uuid::Uuid::try_parse(n).is_ok())
}

/// A file's name the manifest gives: one name in the share's folder, as the
/// extension makes them, never a path, a hidden file or the manifest.
fn file_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 255
        && name != MANIFEST
        && !name.starts_with('.')
        && !name.contains(['/', '\\', '\0', ':'])
        && !name.chars().any(char::is_control)
        && Path::new(name).file_name() == Some(std::ffi::OsStr::new(name))
}

/// Whether `inbox` has a finished share waiting: a quick look, for when the
/// window opens or comes forward.
pub fn waiting_in(inbox: &Path) -> bool {
    let Ok(entries) = crate::sys::fs::read_dir(inbox) else {
        return false;
    };
    entries.flatten().take(MAX_SCANNED).any(|e| {
        share_folder(&e.file_name())
            && e.file_type().is_ok_and(|t| t.is_dir())
            && crate::sys::fs::symlink_metadata(e.path().join(MANIFEST)).is_ok_and(|m| m.is_file())
    })
}

/// Takes the finished shares in `inbox`, oldest first (at most
/// `MAX_SHARES`), moving their files into `dest` and removing them from
/// `inbox`; removes shares left half-written for longer than `STALE`, and
/// taken files in `dest` no draft adopted for longer than `KEPT`. `now` is
/// the time to judge those by.
pub fn collect_from(inbox: &Path, dest: &Path, now: SystemTime) -> Vec<Share> {
    prune(dest, now);
    let Ok(entries) = crate::sys::fs::read_dir(inbox) else {
        return Vec::new();
    };
    let mut folders: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .take(MAX_SCANNED)
        .filter(|e| share_folder(&e.file_name()))
        .take(MAX_ENTRIES)
        .filter_map(|e| {
            // Not followed: a link is no share's folder.
            let meta = crate::sys::fs::symlink_metadata(e.path()).ok()?;
            if !meta.is_dir() {
                return None;
            }
            let when = meta.created().or_else(|_| meta.modified()).ok()?;
            Some((when, e.path()))
        })
        .collect();
    folders.sort();
    let mut shares = Vec::new();
    for (when, folder) in folders {
        if shares.len() >= MAX_SHARES {
            break;
        }
        let manifest = folder.join(MANIFEST);
        match crate::sys::fs::symlink_metadata(&manifest) {
            Ok(meta) if meta.is_file() => {}
            Ok(_) => {
                // Not a file the extension wrote.
                let _ = crate::sys::fs::remove_dir_all(&folder);
                continue;
            }
            Err(_) => {
                // Still being written, or left by an extension that ended.
                if now.duration_since(when).is_ok_and(|age| age > STALE) {
                    let _ = crate::sys::fs::remove_dir_all(&folder);
                }
                continue;
            }
        }
        let share = read_manifest(&manifest).map(|m| take(&folder, m, dest));
        // Taken, or not a share Picacho can read: gone either way, so it
        // never comes back.
        let _ = crate::sys::fs::remove_dir_all(&folder);
        if let Some(share) = share.filter(|s| !s.is_empty()) {
            shares.push(share);
        }
    }
    shares
}

/// The manifest at `path`, read within `MAX_MANIFEST` (never following a
/// link to it).
fn read_manifest(path: &Path) -> Option<Manifest> {
    use std::io::Read as _;
    let file = open_regular(path)?;
    if file.metadata().ok()?.len() > MAX_MANIFEST {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(MAX_MANIFEST + 1).read_to_end(&mut bytes).ok()?;
    if bytes.len() as u64 > MAX_MANIFEST {
        return None;
    }
    serde_json::from_slice(&bytes).ok()
}

/// Opens `path` for reading if it is a regular file, never following a
/// link (`O_NOFOLLOW`) and checking what was opened, not the name.
fn open_regular(path: &Path) -> Option<crate::sys::fs::File> {
    let mut options = crate::sys::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path).ok()?;
    file.metadata().ok()?.is_file().then_some(file)
}

/// A share from its folder and manifest: its subject and text cleaned and
/// bounded, its files moved into `dest`.
fn take(folder: &Path, manifest: Manifest, dest: &Path) -> Share {
    let mut files = Vec::new();
    let mut total = 0u64;
    let mut seen = std::collections::HashSet::new();
    for name in manifest.files.iter().take(MAX_FILES) {
        if !file_name(name) || !seen.insert(name.as_str()) {
            continue;
        }
        if let Some((path, size)) = take_file(&folder.join(name), name, dest, MAX_TOTAL - total) {
            total += size;
            files.push(path);
        }
    }
    Share {
        subject: one_line(&manifest.subject),
        text: text(&manifest.text),
        files,
    }
}

/// Moves the file at `from` into a new folder of its own in `dest` as
/// `name`, if it is a regular file with no other names, of at most
/// `MAX_FILE` and `room` bytes. Returns where it went and its size.
fn take_file(from: &Path, name: &str, dest: &Path, room: u64) -> Option<(PathBuf, u64)> {
    let meta = crate::sys::fs::symlink_metadata(from).ok()?;
    let size = meta.len();
    if !meta.is_file() || size > MAX_FILE || size > room || !single_link(&meta) {
        return None;
    }
    let folder = dest.join(uuid::Uuid::new_v4().to_string());
    create_private(&folder).ok()?;
    let to = folder.join(name);
    // A rename (the container and the cache are on the same volume) moves
    // the name: should it have been swapped for a link since the look
    // above, the link is what arrives, which the check below turns away.
    let moved =
        crate::sys::fs::rename(from, &to).is_ok() || copy_regular(from, &to, size).is_some();
    let arrived = moved
        .then(|| crate::sys::fs::symlink_metadata(&to).ok())
        .flatten()
        .filter(|m| m.is_file() && m.len() <= MAX_FILE && m.len() <= room && single_link(m));
    match arrived {
        Some(meta) => Some((to, meta.len())),
        None => {
            let _ = crate::sys::fs::remove_dir_all(&folder);
            None
        }
    }
}

/// Whether the file has no other names: a share's files are the extension's
/// copies, never another file's hard link.
fn single_link(meta: &crate::sys::fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt as _;
        meta.nlink() == 1
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        true
    }
}

/// Copies the regular file at `from` to `to` (a new file, `0600`), at most
/// `expected` bytes, then removes `from`: where a rename can't (another
/// volume).
fn copy_regular(from: &Path, to: &Path, expected: u64) -> Option<()> {
    use std::io::{Read as _, Write as _};
    let source = open_regular(from)?;
    let mut options = crate::sys::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    let mut target = options.open(to).ok()?;
    let copied = std::io::copy(&mut source.take(expected + 1), &mut target).ok()?;
    if copied > expected || target.flush().is_err() {
        let _ = crate::sys::fs::remove_file(to);
        return None;
    }
    let _ = crate::sys::fs::remove_file(from);
    Some(())
}

/// Makes `dir` and its parents, the last readable by this user only.
fn create_private(dir: &Path) -> std::io::Result<()> {
    if let Some(parent) = dir.parent() {
        crate::sys::fs::create_dir_all(parent)?;
    }
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = crate::sys::fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(dir)
}

/// Removes taken files no draft adopted for longer than `KEPT`, and
/// anything in `dest` that isn't a folder (Picacho puts nothing else there).
fn prune(dest: &Path, now: SystemTime) {
    let Ok(entries) = crate::sys::fs::read_dir(dest) else {
        return;
    };
    for entry in entries.flatten().take(MAX_SCANNED) {
        let path = entry.path();
        let Ok(meta) = crate::sys::fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_dir() {
            let _ = crate::sys::fs::remove_file(&path);
            continue;
        }
        let old = meta
            .modified()
            .ok()
            .and_then(|m| now.duration_since(m).ok())
            .is_some_and(|age| age > KEPT);
        let empty = crate::sys::fs::read_dir(&path).is_ok_and(|mut d| d.next().is_none());
        if old || empty {
            let _ = crate::sys::fs::remove_dir_all(&path);
        }
    }
}

/// A subject: one line, without control or bidi-override characters,
/// within `MAX_SUBJECT` characters.
fn one_line(s: &str) -> String {
    let line: String = s
        .chars()
        .map(|c| {
            if c == '\n' || c == '\r' || c == '\t' {
                ' '
            } else {
                c
            }
        })
        .filter(|c| !c.is_control() && !bidi_override(*c))
        .take(MAX_SUBJECT)
        .collect();
    line.trim().to_owned()
}

/// Text: its lines kept (`\n`), other control characters left out,
/// within `MAX_TEXT` bytes (cut at a character).
fn text(s: &str) -> String {
    let mut out = String::with_capacity(s.len().min(MAX_TEXT));
    for c in s.replace("\r\n", "\n").chars() {
        let c = if c == '\r' { '\n' } else { c };
        if (c.is_control() && c != '\n' && c != '\t') || bidi_override(c) {
            continue;
        }
        if out.len() + c.len_utf8() > MAX_TEXT {
            break;
        }
        out.push(c);
    }
    out.trim().to_owned()
}

/// Bidi embeddings, overrides and isolates, which could make a subject read
/// as something else.
fn bidi_override(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// The App Group container's folder of shares, if this build has one.
#[cfg(target_os = "macos")]
fn inbox() -> Option<PathBuf> {
    crate::manage::group_container::path().map(|c| c.join(INBOX))
}

/// Whether the Share extension left a finished share: a quick look.
#[cfg(target_os = "macos")]
pub fn waiting() -> bool {
    inbox().is_some_and(|inbox| waiting_in(&inbox))
}

/// Takes the shares waiting for the store in `data` (`collect_from`). Reads
/// and moves files: call it off the window's thread.
#[cfg(target_os = "macos")]
pub fn collect(data: &Path) -> Vec<Share> {
    let Some(inbox) = inbox() else {
        return Vec::new();
    };
    collect_from(&inbox, &dest_for(data), SystemTime::now())
}

#[cfg(test)]
#[path = "shares_tests.rs"]
mod tests;
