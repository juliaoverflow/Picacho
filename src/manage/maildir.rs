//! Maildir storage: downloaded messages kept as files, one per message, in
//! a Maildir tree inside the data directory, rather than inside the
//! database (Settings → Backup & Sync → Storage).
//!
//! The tree is `Maildir/<account>/` for each account (its address), a
//! Maildir++ folder each (`cur`, `new`, `tmp`): the inbox at the top,
//! other folders as `.Sent`, `.Archive`, `.Work.Clients`. File names are
//! Maildir's (`<time>.<unique>.picacho:2,<flags>`, `!2,` on Windows), the
//! flags kept as the message's marks change: S read, F starred, R
//! answered, D a draft. So mutt, notmuch, grep or a backup tool read them
//! as any Maildir, and the database stays small.
//!
//! The database still keeps every message's row and its index (search,
//! lists, threads); a row's saved source names its file instead of holding
//! it (`REF`, then the file's path). Everything that reads a saved source
//! goes through `store::read_source`, which follows the name. Files are
//! written before the row naming them, through `tmp` then renamed into
//! `cur` (Maildir's delivery), so a crash leaves at most a file nothing
//! names, which `Store::maildir_sweep` removes. A message removed, moved
//! or with new marks is noted by triggers (`maildir_gone`,
//! `maildir_dirty`) and its file removed, moved or renamed afterwards
//! (`Store::maildir_housekeeping`), never inside the write that changed it.
//!
//! The files are as readable as any Maildir: Maildir storage isn't offered
//! while the database is encrypted, and encrypting it brings the sources
//! back inside first.
use crate::manage::model::{Folder, Mail};
use anyhow::{Context as _, Result, ensure};
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;

/// The tree's folder, inside the data directory.
pub const DIR: &str = "Maildir";
/// The preference that turns Maildir storage on (`"on"`).
pub const PREFERENCE: &str = "maildir";
/// The tree's folder as last opened (`rebase` when it moved).
pub const ROOT_PREFERENCE: &str = "maildir_root";
/// What a saved source naming its file starts with; the file's path, as
/// UTF-8, follows. No compressed source (deflate) nor message starts so.
pub const REF: &[u8] = b"\0MDR1:";
/// `REF` as SQL, for the triggers' and the index's conditions.
pub const REF_SQL: &str = "X'004D4452313A'";
/// How long a file nothing names is left before `Store::maildir_sweep`
/// removes it: one being written (its row not yet committed) is newer.
pub const ORPHAN_AGE: std::time::Duration = std::time::Duration::from_secs(60 * 60);

/// The trees of the stores open in this process: a source may only name a
/// file inside one (a database edited by hand mustn't have Picacho read
/// whatever file it names).
static ROOTS: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// The tree for the data directory `data`.
pub fn root_for(data: &Path) -> PathBuf {
    data.join(DIR)
}

/// Notes a store's tree as one sources may name files in.
pub fn register_root(root: &Path) {
    let mut roots = ROOTS.lock().unwrap_or_else(|e| e.into_inner());
    if !roots.iter().any(|r| r == root) {
        roots.push(root.to_owned());
    }
}

/// Whether a saved source names a file.
pub fn is_ref(source: &[u8]) -> bool {
    source.starts_with(REF)
}

/// A saved source naming the file at `path`.
pub fn make_ref(path: &Path) -> Vec<u8> {
    let mut out = REF.to_vec();
    out.extend_from_slice(path.to_string_lossy().as_bytes());
    out
}

/// The file a saved source names, if it names one Picacho may read: in an
/// open store's tree, in a `cur` or `new` folder, without `..` or links
/// in the way.
pub fn ref_path(source: &[u8]) -> Option<PathBuf> {
    let path = PathBuf::from(std::str::from_utf8(source.strip_prefix(REF)?).ok()?);
    if !path.is_absolute()
        || path
            .components()
            .any(|c| matches!(c, Component::ParentDir | Component::CurDir))
    {
        return None;
    }
    let parent = path.parent()?.file_name()?;
    if parent != "cur" && parent != "new" {
        return None;
    }
    let roots = ROOTS.lock().unwrap_or_else(|e| e.into_inner());
    roots.iter().any(|r| path.starts_with(r)).then_some(path)
}

/// Reads the file a saved source names: whole (an error past `limit`
/// bytes), or its first `limit` bytes.
pub fn read(source: &[u8], limit: u64, whole: bool) -> Result<Vec<u8>> {
    use std::io::Read as _;
    let path = ref_path(source).context(t!("manage-maildir-bad-reference"))?;
    let file = match crate::sys::fs::File::open(&path) {
        Ok(file) => file,
        // Renamed for new flags just as it was asked for: the same unique
        // name in its folder.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => renamed(&path)
            .and_then(|p| crate::sys::fs::File::open(p).ok())
            .with_context(|| t!("manage-maildir-file-missing", path = path.display()))?,
        Err(e) => {
            return Err(e)
                .with_context(|| t!("manage-maildir-file-missing", path = path.display()));
        }
    };
    let mut raw = Vec::new();
    file.take(limit.saturating_add(u64::from(whole)))
        .read_to_end(&mut raw)?;
    ensure!(
        !whole || raw.len() as u64 <= limit,
        t!(
            "manage-store-a-saved-message-source-is-damaged-2",
            limit = limit
        )
    );
    Ok(raw)
}

/// The file `path` named, renamed since with other flags (in `cur`, or
/// moved there from `new`), if it is still in its folder.
fn renamed(path: &Path) -> Option<PathBuf> {
    let unique = unique_part(path.file_name()?.to_str()?).to_owned();
    let folder = path.parent()?.parent()?;
    ["cur", "new"].iter().find_map(|sub| {
        crate::sys::fs::read_dir(folder.join(sub))
            .ok()?
            .flatten()
            .find_map(|e| {
                let name = e.file_name();
                let name = name.to_str()?;
                (unique_part(name) == unique).then(|| e.path())
            })
    })
}

/// Where a message's file goes, and with what flags.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The Maildir++ folder: empty for the inbox, `.Name` otherwise.
    pub folder: String,
    /// Maildir's flags, in ASCII order.
    pub flags: String,
}

impl Place {
    pub fn of(m: &Mail) -> Self {
        Self {
            folder: folder_dir(m.folder, &m.remote_folder),
            flags: flags(!m.unread, m.starred, m.answered, m.folder == Folder::Drafts),
        }
    }
}

/// Maildir's flags for a message's marks, in the order Maildir wants them
/// (ASCII): D draft, F flagged, R replied, S seen.
pub fn flags(read: bool, starred: bool, answered: bool, draft: bool) -> String {
    let mut out = String::new();
    for (on, flag) in [(draft, 'D'), (starred, 'F'), (answered, 'R'), (read, 'S')] {
        if on {
            out.push(flag);
        }
    }
    out
}

/// One part of a folder's or account's name, safe as a file name: no
/// separators, dots (Maildir++'s), controls or characters Windows refuses.
pub fn safe_component(name: &str) -> String {
    let out: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|.".contains(c) {
                '_'
            } else {
                c
            }
        })
        .take(100)
        .collect();
    let out = out.trim().to_owned();
    if out.is_empty() { "_".into() } else { out }
}

/// An account's folder in the tree: its address.
pub fn account_dir(email: &str, id: &str) -> String {
    let name = if email.trim().is_empty() { id } else { email };
    // An address keeps its dot; only separators and the like go.
    let out: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "/\\:*?\"<>|".contains(c) {
                '_'
            } else {
                c
            }
        })
        .take(200)
        .collect();
    let out = out.trim().trim_start_matches('.').to_owned();
    if out.is_empty() { "_".into() } else { out }
}

/// The Maildir++ folder for a message in `folder` (`remote` naming a
/// server folder outside the standard ones).
pub fn folder_dir(folder: Folder, remote: &str) -> String {
    match folder {
        Folder::Inbox => String::new(),
        Folder::Sent => ".Sent".into(),
        Folder::Drafts => ".Drafts".into(),
        Folder::Archive => ".Archive".into(),
        Folder::Junk => ".Junk".into(),
        Folder::Trash => ".Trash".into(),
        Folder::Other | Folder::Starred | Folder::All => {
            let decoded = crate::sync::transport::decode_name(remote);
            let parts: Vec<String> = decoded
                .split('/')
                .filter(|p| !p.trim().is_empty())
                .map(safe_component)
                .collect();
            if parts.is_empty() || (parts.len() == 1 && parts[0].eq_ignore_ascii_case("INBOX")) {
                String::new()
            } else {
                format!(".{}", parts.join("."))
            }
        }
    }
}

/// What separates a file's unique name from its flags: `:` (Maildir's),
/// `!` on Windows, whose file systems refuse `:`.
pub(crate) const INFO: &str = if cfg!(windows) { "!2," } else { ":2," };

/// The folder a message's file goes in.
pub fn dir_for(root: &Path, account: &str, place: &Place) -> PathBuf {
    let mut dir = root.join(account);
    if !place.folder.is_empty() {
        dir = dir.join(&place.folder);
    }
    dir
}

/// Makes a Maildir folder's `cur`, `new` and `tmp`, readable by this user
/// alone.
fn make_maildir(dir: &Path) -> Result<()> {
    for sub in ["cur", "new", "tmp"] {
        crate::manage::paths::create_private(&dir.join(sub))?;
    }
    Ok(())
}

/// A file name's unique part (before its flags).
pub(crate) fn unique_part(name: &str) -> &str {
    name.rsplit_once(":2,")
        .or_else(|| name.rsplit_once("!2,"))
        .map(|(u, _)| u)
        .unwrap_or(name)
}

/// Writes `raw` into `dir` as Maildir delivers: into `tmp` under a new
/// unique name, then renamed into `cur` with `flags`. Returns its path.
pub fn deliver(dir: &Path, raw: &[u8], flags: &str) -> Result<PathBuf> {
    use std::io::Write as _;
    make_maildir(dir)?;
    let unique = format!(
        "{}.{}.picacho",
        chrono::Utc::now().timestamp(),
        uuid::Uuid::new_v4().simple()
    );
    let tmp = dir.join("tmp").join(&unique);
    let cur = dir.join("cur").join(format!("{unique}{INFO}{flags}"));
    let mut options = crate::sys::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = (|| -> std::io::Result<()> {
        let mut file = options.open(&tmp)?;
        file.write_all(raw)?;
        file.sync_all()?;
        crate::sys::fs::rename(&tmp, &cur)
    })();
    if let Err(e) = written {
        let _ = crate::sys::fs::remove_file(&tmp);
        return Err(e).with_context(|| t!("manage-maildir-couldnt-write", path = dir.display()));
    }
    Ok(cur)
}

/// Where the file at `path` goes for `dir` and `flags`: the same unique
/// name in `dir`'s `cur`. `None` when it is there already.
pub fn moved_path(path: &Path, dir: &Path, flags: &str) -> Option<PathBuf> {
    let name = path.file_name()?.to_str()?;
    let wanted = dir
        .join("cur")
        .join(format!("{}{INFO}{flags}", unique_part(name)));
    (wanted != path).then_some(wanted)
}

/// Moves (or, with `keep`, copies: another message names the file too) the
/// file at `from` to `to`, making `to`'s folders.
pub fn relocate(from: &Path, to: &Path, keep: bool) -> Result<()> {
    if let Some(dir) = to.parent().and_then(Path::parent) {
        make_maildir(dir)?;
    }
    if keep {
        if crate::sys::fs::hard_link(from, to).is_err() {
            crate::sys::fs::copy(from, to)?;
        }
    } else if crate::sys::fs::rename(from, to).is_err() {
        // Across disks (a tree moved by hand): copied, then removed.
        crate::sys::fs::copy(from, to)?;
        // On the disk before the only other copy goes.
        crate::sys::fs::File::options()
            .write(true)
            .open(to)?
            .sync_all()?;
        crate::sys::fs::remove_file(from)?;
    }
    Ok(())
}

/// Removes the file a saved source named, once nothing names it; one gone
/// already is removed.
pub fn remove(source: &[u8]) -> Result<()> {
    let Some(path) = ref_path(source) else {
        return Ok(());
    };
    match crate::sys::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// Every message file in the tree at `root` (`cur` and `new` of each
/// folder), with when it was last changed, at most `limit`.
pub fn files(root: &Path, limit: usize) -> Vec<(PathBuf, web_time::SystemTime)> {
    let mut out = Vec::new();
    let Ok(accounts) = crate::sys::fs::read_dir(root) else {
        return out;
    };
    for account in accounts.flatten() {
        let account = account.path();
        if !account.is_dir() {
            continue;
        }
        let mut folders = vec![account.clone()];
        if let Ok(entries) = crate::sys::fs::read_dir(&account) {
            for e in entries.flatten() {
                if e.file_name().to_string_lossy().starts_with('.') && e.path().is_dir() {
                    folders.push(e.path());
                }
            }
        }
        for folder in folders {
            for sub in ["cur", "new"] {
                let Ok(entries) = crate::sys::fs::read_dir(folder.join(sub)) else {
                    continue;
                };
                for e in entries.flatten() {
                    if out.len() >= limit {
                        return out;
                    }
                    if let Ok(meta) = e.metadata()
                        && meta.is_file()
                    {
                        out.push((e.path(), meta.modified().unwrap_or(web_time::UNIX_EPOCH)));
                    }
                }
            }
        }
    }
    out
}

/// Removes files left in the tree's `tmp` folders (deliveries cut short)
/// older than `age`, as Maildir asks.
pub fn clean_tmp(root: &Path, age: std::time::Duration) {
    let now = web_time::SystemTime::now();
    let Ok(accounts) = crate::sys::fs::read_dir(root) else {
        return;
    };
    for account in accounts.flatten() {
        let account = account.path();
        let mut folders = vec![account.clone()];
        if let Ok(entries) = crate::sys::fs::read_dir(&account) {
            folders.extend(
                entries
                    .flatten()
                    .filter(|e| e.file_name().to_string_lossy().starts_with('.'))
                    .map(|e| e.path()),
            );
        }
        for folder in folders {
            let Ok(entries) = crate::sys::fs::read_dir(folder.join("tmp")) else {
                continue;
            };
            for e in entries.flatten() {
                let old = e
                    .metadata()
                    .and_then(|m| m.modified())
                    .is_ok_and(|t| now.duration_since(t).unwrap_or_default() > age);
                if old {
                    let _ = crate::sys::fs::remove_file(e.path());
                }
            }
        }
    }
}

/// Removes the Maildir folders under `root` left empty (an account
/// removed, a folder emptied), and `root` itself if it's empty.
pub fn prune(root: &Path) {
    let Ok(accounts) = crate::sys::fs::read_dir(root) else {
        return;
    };
    for account in accounts.flatten() {
        let account = account.path();
        if !account.is_dir() {
            continue;
        }
        let mut folders = Vec::new();
        if let Ok(entries) = crate::sys::fs::read_dir(&account) {
            for e in entries.flatten() {
                if e.file_name().to_string_lossy().starts_with('.') && e.path().is_dir() {
                    folders.push(e.path());
                }
            }
        }
        folders.push(account.clone());
        for folder in folders {
            let empty = ["cur", "new", "tmp"].iter().all(|s| {
                crate::sys::fs::read_dir(folder.join(s)).map_or(true, |mut e| e.next().is_none())
            });
            if empty {
                for s in ["cur", "new", "tmp"] {
                    let _ = crate::sys::fs::remove_dir(folder.join(s));
                }
                let _ = crate::sys::fs::remove_dir(&folder);
            }
        }
    }
    let _ = crate::sys::fs::remove_dir(root);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_places() {
        assert_eq!(flags(true, true, true, true), "DFRS");
        assert_eq!(flags(true, false, false, false), "S");
        assert_eq!(folder_dir(Folder::Inbox, "INBOX"), "");
        assert_eq!(folder_dir(Folder::Sent, "Sent Items"), ".Sent");
        assert_eq!(folder_dir(Folder::Other, "Work/Clients"), ".Work.Clients");
        assert_eq!(folder_dir(Folder::Other, "v1.2/a:b"), ".v1_2.a_b");
        assert_eq!(folder_dir(Folder::Other, "INBOX"), "");
        assert_eq!(account_dir("ana@example.com", "x"), "ana@example.com");
        assert_eq!(account_dir("", "id/1"), "id_1");
        assert_eq!(account_dir("../x", "y"), "_x");
    }

    #[test]
    fn files_are_delivered_read_moved_and_removed() -> Result<()> {
        let data = crate::sys::temp_dir().join(format!("picacho-md-{}", uuid::Uuid::new_v4()));
        let root = root_for(&data);
        register_root(&root);
        let place = Place {
            folder: ".Work".into(),
            flags: "S".into(),
        };
        let dir = dir_for(&root, "ana@example.com", &place);
        let path = deliver(&dir, b"Subject: hi\r\n\r\nhello\r\n", &place.flags)?;
        assert!(path.starts_with(dir.join("cur")));
        assert!(path.to_string_lossy().ends_with(&format!("{INFO}S")));
        assert!(dir.join("tmp").read_dir()?.next().is_none());
        let source = make_ref(&path);
        assert!(is_ref(&source));
        assert_eq!(
            read(&source, 1 << 20, true)?,
            b"Subject: hi\r\n\r\nhello\r\n"
        );
        assert_eq!(read(&source, 7, false)?, b"Subject");
        assert!(read(&source, 7, true).is_err(), "larger than allowed");

        // New flags and another folder: the same unique name there.
        let inbox = dir_for(
            &root,
            "ana@example.com",
            &Place {
                folder: String::new(),
                flags: "FS".into(),
            },
        );
        let to = moved_path(&path, &inbox, "FS").unwrap();
        assert!(moved_path(&path, &dir, "S").is_none());
        relocate(&path, &to, false)?;
        assert!(!path.exists() && to.exists());
        // Read by its old name too, while still in its folder.
        let renamed_here = dir.join("cur").join(format!(
            "{}{INFO}FS",
            unique_part(path.file_name().unwrap().to_str().unwrap())
        ));
        relocate(&to, &renamed_here, false)?;
        assert_eq!(
            read(&source, 1 << 20, true)?,
            b"Subject: hi\r\n\r\nhello\r\n"
        );
        relocate(&renamed_here, &to, false)?;
        assert_eq!(files(&root, 100).len(), 1);
        remove(&make_ref(&to))?;
        remove(&make_ref(&to))?;
        assert!(files(&root, 100).is_empty());
        prune(&root);
        assert!(!root.exists());

        // Names outside the tree, or in other folders, aren't followed.
        for bad in ["/etc/passwd", "relative/cur/x"] {
            assert!(ref_path(&make_ref(Path::new(bad))).is_none(), "{bad}");
        }
        let sneaky = root.join("a/cur/../../../../etc/passwd");
        assert!(ref_path(&make_ref(&sneaky)).is_none());
        assert!(ref_path(&make_ref(&root.join("a/tmp/x"))).is_none());
        let _ = crate::sys::fs::remove_dir_all(data);
        Ok(())
    }
}
