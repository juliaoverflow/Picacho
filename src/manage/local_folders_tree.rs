//! Local Folders' layouts: how a folder's place (`FolderPath`) becomes a
//! directory, so the tree can be one another app keeps in sync.
//!
//! - `Layout::Nested` (Dovecot's `fs`, mbsync's `SubFolders Verbatim`,
//!   offlineimap's `sep = /`): each folder a directory, its subfolders
//!   directories inside it. Picacho's own tree, and the only layout of the
//!   data directory's.
//! - `Layout::MaildirPlus` (Courier's and Dovecot's Maildir++, mbsync's
//!   `SubFolders Maildir++`): the root is the inbox (`INBOX`), every other
//!   folder a hidden directory beside its `cur`, `new` and `tmp`, named by
//!   its place with dots: `.Archive`, `.Archive.2026`.
//! - `Layout::Flat` (offlineimap's default `sep = .`, mbsync's
//!   `SubFolders Legacy`-like trees): every folder a directory at the top,
//!   named by its place with dots: `INBOX`, `Archive.2026`.
//!
//! In both flat layouts names are IMAP's modified UTF-7 (`Caf&AOk-`), as
//! these tools write them, a name holds no dot (it separates places), and
//! a folder's parent needn't have a directory of its own: such a folder is
//! listed (empty) for the folders inside it, and made when mail is first
//! written into it. Every scan is bounded (`MAX_FOLDERS`, `MAX_DEPTH`) and
//! never follows links.
use super::*;

/// The preference naming a chosen location's layout (`Layout::key`).
pub const LAYOUT_PREFERENCE: &str = "local_folders_layout";
/// The inbox's name in a Maildir++ tree, whose root it is.
pub const INBOX: &str = "INBOX";

/// How folders are laid out as directories.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Layout {
    #[default]
    Nested,
    MaildirPlus,
    Flat,
}

impl Layout {
    pub const ALL: [Self; 3] = [Self::Nested, Self::MaildirPlus, Self::Flat];
    /// How it's kept in `LAYOUT_PREFERENCE`.
    pub fn key(self) -> &'static str {
        match self {
            Self::Nested => "nested",
            Self::MaildirPlus => "maildir++",
            Self::Flat => "flat",
        }
    }
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.key() == key)
    }
    /// Whether folders are named by their places with dots.
    pub fn is_flat(self) -> bool {
        self != Self::Nested
    }
}

/// The layout the tree at `root` has: Maildir++ where the root is itself
/// a Maildir (its inbox); nested where a folder has a folder inside it;
/// flat where folders' names hold dots and another app keeps the tree in
/// sync (a Picacho tree's names may hold dots too, so dots alone don't
/// tell); otherwise nested.
pub fn detect(root: &Path) -> Layout {
    if super::super::mail_files::is_maildir(root) {
        return Layout::MaildirPlus;
    }
    let top = children(root);
    if top.iter().any(|(_, dir)| !children(dir).is_empty()) {
        return Layout::Nested;
    }
    if top.iter().any(|(name, _)| name.contains('.')) && sync_tool_tree(root) {
        return Layout::Flat;
    }
    Layout::Nested
}

/// A folder tree on disk: its root and layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tree {
    root: PathBuf,
    layout: Layout,
}

/// A folder found by a scan: its place, and its directory if it has one
/// (a flat tree's parent may not).
type Scanned = (FolderPath, Option<PathBuf>);

impl Tree {
    pub fn new(root: PathBuf, layout: Layout) -> Self {
        Self { root, layout }
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn layout(&self) -> Layout {
        self.layout
    }

    /// A name as its directory's name holds it.
    fn part_dir(&self, part: &str) -> String {
        match self.layout {
            Layout::Nested => part.to_owned(),
            _ => crate::sync::transport::encode_name(part),
        }
    }

    /// The name a directory's name part stands for, if a folder may have
    /// it (and, in a flat tree, it reads back as written).
    fn part_from(&self, written: &str) -> Option<String> {
        let name = match self.layout {
            Layout::Nested => written.to_owned(),
            _ => {
                let decoded = crate::sync::transport::decode_name(written);
                (crate::sync::transport::encode_name(&decoded) == written).then_some(decoded)?
            }
        };
        (check_name(&name).ok()? == name).then_some(name)
    }

    /// Whether `path` may be a folder here: in a flat tree no name holds a
    /// dot; in a Maildir++ tree the inbox (the root) has no folders inside
    /// it and no other folder at the top is called INBOX.
    pub fn check(&self, path: &FolderPath) -> Result<()> {
        if self.layout.is_flat() {
            ensure!(
                !path.parts().iter().any(|p| p.contains('.')),
                t!("local-folders-name-dots-flat")
            );
        }
        if self.layout == Layout::MaildirPlus {
            let first = &path.parts()[0];
            ensure!(
                !first.eq_ignore_ascii_case(INBOX) || (first == INBOX && path.parts().len() == 1),
                t!("local-folders-inbox-is-the-root")
            );
        }
        Ok(())
    }

    /// The directory of `path` (whether or not it's there).
    pub fn dir(&self, path: &FolderPath) -> PathBuf {
        let joined = || {
            path.parts()
                .iter()
                .map(|p| self.part_dir(p))
                .collect::<Vec<_>>()
                .join(".")
        };
        match self.layout {
            Layout::Nested => path.dir(&self.root),
            Layout::MaildirPlus if path.parts() == [INBOX] => self.root.clone(),
            Layout::MaildirPlus => self.root.join(format!(".{}", joined())),
            Layout::Flat => self.root.join(joined()),
        }
    }

    /// Every folder of a flat tree, each before those inside it, with its
    /// directory where it has one: one reading of the root.
    fn scan(&self) -> Vec<Scanned> {
        let mut found: Vec<FolderPath> = Vec::new();
        if self.layout == Layout::MaildirPlus {
            found.push(FolderPath(vec![INBOX.to_owned()]));
        }
        if let Ok(entries) = crate::sys::fs::read_dir(&self.root) {
            for e in entries.flatten() {
                if found.len() >= MAX_FOLDERS {
                    break;
                }
                if !e.file_type().is_ok_and(|t| t.is_dir()) {
                    continue;
                }
                let Ok(name) = e.file_name().into_string() else {
                    continue;
                };
                // A folder's directory is a Maildir (`.notmuch` and other
                // apps' directories aren't).
                if !super::super::mail_files::is_maildir(&e.path()) {
                    continue;
                }
                let written = match (self.layout, name.strip_prefix('.')) {
                    (Layout::MaildirPlus, Some(rest)) => rest.to_owned(),
                    (Layout::Flat, None) => name,
                    _ => continue,
                };
                let parts: Option<Vec<String>> =
                    written.split('.').map(|p| self.part_from(p)).collect();
                let Some(parts) = parts.filter(|p| !p.is_empty() && p.len() <= MAX_DEPTH) else {
                    continue;
                };
                let path = FolderPath(parts);
                if self.check(&path).is_err() && self.layout == Layout::MaildirPlus {
                    continue;
                }
                found.push(path);
            }
        }
        // Parents without a directory of their own.
        let mut all: HashSet<FolderPath> = found.iter().cloned().collect();
        for path in &found {
            let mut p = path.parent();
            while let Some(parent) = p {
                p = parent.parent();
                all.insert(parent);
            }
        }
        let mut out: Vec<FolderPath> = all.into_iter().collect();
        out.sort_by(|a, b| {
            let key = |p: &FolderPath| -> Vec<(String, String)> {
                p.parts()
                    .iter()
                    .map(|s| (s.to_lowercase(), s.clone()))
                    .collect()
            };
            key(a).cmp(&key(b))
        });
        out.truncate(MAX_FOLDERS);
        out.into_iter()
            .map(|p| {
                let dir = self.dir(&p);
                let real = real_dir(&dir).then_some(dir);
                (p, real)
            })
            .collect()
    }

    /// Every folder, each before the folders inside it, names in
    /// alphabetical order (case aside), with its directory; at most
    /// `MAX_FOLDERS`, `MAX_DEPTH` deep.
    pub fn folders(&self) -> Vec<(FolderPath, PathBuf)> {
        if self.layout.is_flat() {
            return self
                .scan()
                .into_iter()
                .map(|(p, dir)| {
                    let dir = dir.unwrap_or_else(|| self.dir(&p));
                    (p, dir)
                })
                .collect();
        }
        let mut out = Vec::new();
        // Depth first, children in name order: a stack, pushed in reverse.
        let mut stack: Vec<(FolderPath, PathBuf)> = children(&self.root)
            .into_iter()
            .rev()
            .filter_map(|(name, dir)| Some((FolderPath::new(&[name]).ok()?, dir)))
            .collect();
        while let Some((path, dir)) = stack.pop() {
            if out.len() >= MAX_FOLDERS {
                break;
            }
            if path.parts().len() < MAX_DEPTH {
                for (name, child) in children(&dir).into_iter().rev() {
                    if let Ok(p) = path.child(&name) {
                        stack.push((p, child));
                    }
                }
            }
            out.push((path, dir));
        }
        out
    }

    /// The directories of every folder that has one.
    pub fn real_dirs(&self) -> Vec<PathBuf> {
        self.folders()
            .into_iter()
            .map(|(_, dir)| dir)
            .filter(|d| real_dir(d))
            .collect()
    }

    /// The folders directly inside `parent` (at the top for `None`): their
    /// names and directories.
    pub fn children(&self, parent: Option<&FolderPath>) -> Vec<(String, PathBuf)> {
        if !self.layout.is_flat() {
            let dir = parent.map_or_else(|| self.root.clone(), |p| self.dir(p));
            return children(&dir);
        }
        let depth = parent.map_or(0, |p| p.parts().len());
        self.scan()
            .into_iter()
            .filter(|(p, _)| p.parts().len() == depth + 1 && p.parent().as_ref() == parent)
            .map(|(p, dir)| {
                let dir = dir.unwrap_or_else(|| self.dir(&p));
                (p.name().to_owned(), dir)
            })
            .collect()
    }

    /// Whether `path` is a folder here: a directory with no link on the
    /// way, or (in a flat tree) a parent of one.
    pub fn exists(&self, path: &FolderPath) -> bool {
        match self.layout {
            Layout::Nested => real_tree_dir(&self.root, path),
            _ => {
                real_dir(&self.dir(path))
                    || self
                        .scan()
                        .iter()
                        .any(|(p, d)| d.is_some() && p.is_within(path))
            }
        }
    }

    /// The directories holding `path` and the folders inside it: its own
    /// in a nested tree (those inside are in it), each one's in a flat
    /// tree. With their places.
    pub fn subtree(&self, path: &FolderPath) -> Vec<(FolderPath, PathBuf)> {
        if !self.layout.is_flat() {
            let dir = self.dir(path);
            return if real_dir(&dir) {
                vec![(path.clone(), dir)]
            } else {
                Vec::new()
            };
        }
        self.scan()
            .into_iter()
            .filter(|(p, _)| p.is_within(path))
            .filter_map(|(p, d)| Some((p, d?)))
            .collect()
    }

    /// How many messages `path` and its folders hold.
    pub fn count_below(&self, path: &FolderPath) -> usize {
        match self.layout {
            Layout::Nested => count_below(&self.dir(path)),
            // The inbox's directory is the root, which holds every folder
            // but isn't their parent.
            _ => self.subtree(path).iter().map(|(_, d)| files(d).len()).sum(),
        }
    }

    /// How many levels of folders lie below `path`.
    pub fn depth_below(&self, path: &FolderPath) -> usize {
        match self.layout {
            Layout::Nested => depth_below(&self.dir(path), MAX_DEPTH),
            _ => self
                .scan()
                .iter()
                .filter(|(p, _)| p.is_within(path))
                .map(|(p, _)| p.parts().len() - path.parts().len())
                .max()
                .unwrap_or(0),
        }
    }

    /// Whether a folder named as `path` is there already, or one beside it
    /// of its name but for case (the same folder where the file system
    /// ignores case), or anything else at its directory.
    pub fn taken(&self, path: &FolderPath) -> bool {
        let name = path.name().to_lowercase();
        crate::sys::fs::symlink_metadata(self.dir(path)).is_ok()
            || self
                .children(path.parent().as_ref())
                .iter()
                .any(|(other, _)| other.to_lowercase() == name)
    }

    /// The Trash's place: the folder at the top called `Trash` (case
    /// aside), whether or not it's there yet.
    pub fn trash(&self) -> FolderPath {
        let name = self
            .children(None)
            .into_iter()
            .map(|(name, _)| name)
            .find(|name| name.eq_ignore_ascii_case(TRASH))
            .unwrap_or_else(|| TRASH.to_owned());
        FolderPath(vec![name])
    }
}
