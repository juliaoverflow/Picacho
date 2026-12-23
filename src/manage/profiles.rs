//! Profiles: separate sets of accounts, settings and cached mail on one
//! computer, each a data directory of its own (work and home, or a test
//! profile beside the real one).
//!
//! The default profile is Picacho's own data directory (`paths::data_dir`),
//! always there and never removed. Others are listed in `profiles.json` in
//! Picacho's settings folder, which also says which profile starts when
//! none is named and whether Picacho asks at startup (the Profile Manager,
//! `display/profiles.rs`). New profiles' folders are made in
//! `paths::profiles_dir`; a folder elsewhere may be added as it is (a copy
//! kept on another disk, or one made with `--data-dir`).
//!
//! A profile is opened with `--profile <name>` (or `PICACHO_PROFILE`),
//! from the Profile Manager, or from Settings → Backup & Sync, which starts
//! another Picacho on it. Each profile runs as its own process with its own
//! instance lock (`display::instance`), so two may be open at once.
//! `--data-dir` and `PICACHO_DATA_DIR` still name a folder directly, and
//! leave profiles out of it.
use anyhow::{Context as _, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The registry's file, in Picacho's settings folder.
pub const REGISTRY_FILE: &str = "profiles.json";
/// The default profile's id.
pub const DEFAULT_ID: &str = "default";
/// Names a profile on the command line.
pub const PROFILE_FLAG: &str = "--profile";
/// Opens the Profile Manager before Picacho starts.
pub const MANAGER_FLAG: &str = "--profile-manager";
/// Names a profile in the environment, as `--profile` does.
pub const PROFILE_ENV: &str = "PICACHO_PROFILE";
/// The longest a profile's name may be, in characters.
pub const MAX_NAME: usize = 64;
/// The most profiles the registry keeps (a file edited by hand may list
/// more; the rest are left out).
const MAX_PROFILES: usize = 256;
/// The largest registry file read.
const MAX_FILE: u64 = 1024 * 1024;

/// A profile: a name, and the data directory it keeps everything in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    /// When it was made (seconds since the epoch); 0 for the default one.
    #[serde(default)]
    pub created: i64,
    /// When it was last opened (seconds since the epoch), 0 if never.
    #[serde(default)]
    pub last_used: i64,
}

impl Profile {
    pub fn is_default(&self) -> bool {
        self.id == DEFAULT_ID
    }
}

/// The profiles and the choices about them, as `profiles.json` keeps them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Registry {
    /// The profiles besides the default one.
    #[serde(default)]
    profiles: Vec<Profile>,
    /// The default profile's name, when it was renamed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    default_name: Option<String>,
    /// When the default profile was last opened.
    #[serde(default)]
    default_last_used: i64,
    /// The profile that starts when none is named; the default one if
    /// unset or gone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    start_with: Option<String>,
    /// Whether Picacho shows the Profile Manager as it starts.
    #[serde(default)]
    pub ask_at_start: bool,
    /// Where it is read from and written to; `None` for one kept only in
    /// memory (phones, tests).
    #[serde(skip)]
    file: Option<PathBuf>,
    /// The default profile's folder.
    #[serde(skip)]
    default_path: PathBuf,
    /// Where new profiles' folders are made.
    #[serde(skip)]
    root: Option<PathBuf>,
}

impl Registry {
    /// This computer's profiles: `profiles.json` in Picacho's settings
    /// folder, with the default data directory. `None` where Picacho has
    /// no folders of its own (phones keep one profile).
    pub fn load() -> Option<Self> {
        let config = super::paths::config_dir()?;
        let default = super::paths::default_data_dir()?;
        Some(Self::load_from(
            &config.join(REGISTRY_FILE),
            default,
            super::paths::profiles_dir(),
        ))
    }

    /// The registry in `file` (an empty one when there's none or it can't
    /// be read: profiles' folders are never touched by reading it).
    pub fn load_from(file: &Path, default_path: PathBuf, root: Option<PathBuf>) -> Self {
        let mut registry = match read_file(file) {
            Ok(Some(registry)) => registry,
            Ok(None) => Self::default(),
            Err(e) => {
                eprintln!("Picacho: couldn't read {}: {e:#}", file.display());
                Self::default()
            }
        };
        registry.file = Some(file.to_owned());
        registry.default_path = default_path;
        registry.root = root;
        registry.tidy();
        registry
    }

    /// Reads the registry again from its file (another Picacho, or the
    /// Profile Manager, may have changed it).
    pub fn reload(&mut self) {
        if let Some(file) = self.file.clone() {
            *self = Self::load_from(&file, self.default_path.clone(), self.root.clone());
        }
    }

    /// What a file edited by hand may have got wrong: names that aren't
    /// names, ids twice, the default one listed, too many.
    fn tidy(&mut self) {
        let mut seen = std::collections::HashSet::new();
        seen.insert(DEFAULT_ID.to_owned());
        self.profiles.retain(|p| {
            check_name(&p.name).is_ok()
                && valid_id(&p.id)
                && !p.path.as_os_str().is_empty()
                && seen.insert(p.id.clone())
        });
        self.profiles.truncate(MAX_PROFILES);
        if self
            .default_name
            .as_deref()
            .is_some_and(|n| check_name(n).is_err())
        {
            self.default_name = None;
        }
        if let Some(start) = &self.start_with
            && start != DEFAULT_ID
            && !self.profiles.iter().any(|p| &p.id == start)
        {
            self.start_with = None;
        }
    }

    /// Every profile, the default one first, then the others by name.
    pub fn list(&self) -> Vec<Profile> {
        let mut others = self.profiles.clone();
        others.sort_by_key(|p| p.name.to_lowercase());
        std::iter::once(self.default_profile())
            .chain(others)
            .collect()
    }

    pub fn default_profile(&self) -> Profile {
        Profile {
            id: DEFAULT_ID.into(),
            name: self
                .default_name
                .clone()
                .unwrap_or_else(|| t!("manage-profiles-default-name").to_owned()),
            path: self.default_path.clone(),
            created: 0,
            last_used: self.default_last_used,
        }
    }

    /// The profile with this id.
    pub fn get(&self, id: &str) -> Option<Profile> {
        if id == DEFAULT_ID {
            return Some(self.default_profile());
        }
        self.profiles.iter().find(|p| p.id == id).cloned()
    }

    /// The profile named (case aside) or with the id `name`, as typed after
    /// `--profile`.
    pub fn find(&self, name: &str) -> Option<Profile> {
        let name = name.trim();
        self.list()
            .into_iter()
            .find(|p| p.id == name || p.name.eq_ignore_ascii_case(name))
    }

    /// The profile whose folder is `path`, if any.
    pub fn of_path(&self, path: &Path) -> Option<Profile> {
        self.list().into_iter().find(|p| same_path(&p.path, path))
    }

    /// The profile that starts when none is named.
    pub fn start_profile(&self) -> Profile {
        self.start_with
            .as_deref()
            .and_then(|id| self.get(id))
            .unwrap_or_else(|| self.default_profile())
    }

    pub fn start_with(&self) -> String {
        self.start_profile().id
    }

    /// Makes a profile called `name` with a new folder of its own.
    pub fn create(&mut self, name: &str) -> Result<Profile> {
        let name = check_name(name)?;
        self.check_unique(&name, None)?;
        ensure!(
            self.profiles.len() < MAX_PROFILES,
            t!("manage-profiles-too-many")
        );
        let root = self
            .root
            .clone()
            .context(t!("manage-profiles-no-folder-for-profiles"))?;
        let id = new_id(&name);
        let path = root.join(&id);
        ensure!(
            !path.exists(),
            t!("manage-profiles-folder-exists", path = path.display())
        );
        super::paths::create_private(&path)
            .with_context(|| t!("manage-profiles-couldnt-make-folder", path = path.display()))?;
        let profile = Profile {
            id,
            name,
            path,
            created: chrono::Utc::now().timestamp(),
            last_used: 0,
        };
        self.profiles.push(profile.clone());
        if let Err(e) = self.save() {
            // Not listed after all: the empty folder goes too.
            self.profiles.retain(|p| p.id != profile.id);
            let _ = crate::sys::fs::remove_dir(&profile.path);
            return Err(e);
        }
        Ok(profile)
    }

    /// Lists an existing folder as a profile called `name`: one made with
    /// `--data-dir`, or a copy of a data directory kept elsewhere.
    pub fn add_existing(&mut self, name: &str, path: &Path) -> Result<Profile> {
        let name = check_name(name)?;
        self.check_unique(&name, None)?;
        ensure!(
            self.profiles.len() < MAX_PROFILES,
            t!("manage-profiles-too-many")
        );
        ensure!(
            path.is_absolute() && path.is_dir(),
            t!("manage-profiles-not-a-folder", path = path.display())
        );
        if let Some(other) = self.of_path(path) {
            bail!(t!(
                "manage-profiles-folder-already-listed",
                name = other.name
            ));
        }
        let profile = Profile {
            id: new_id(&name),
            name,
            path: crate::sys::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned()),
            created: chrono::Utc::now().timestamp(),
            last_used: 0,
        };
        self.profiles.push(profile.clone());
        if let Err(e) = self.save() {
            self.profiles.retain(|p| p.id != profile.id);
            return Err(e);
        }
        Ok(profile)
    }

    pub fn rename(&mut self, id: &str, name: &str) -> Result<()> {
        let name = check_name(name)?;
        self.check_unique(&name, Some(id))?;
        let before = self.clone();
        if id == DEFAULT_ID {
            self.default_name = Some(name);
        } else {
            let profile = self
                .profiles
                .iter_mut()
                .find(|p| p.id == id)
                .context(t!("manage-profiles-no-such-profile"))?;
            profile.name = name;
        }
        self.save().inspect_err(|_| *self = before)
    }

    /// Takes a profile off the list; with `delete_files`, its folder goes
    /// too (only a folder that holds a Picacho data directory, or nothing).
    /// The default profile stays, and so does one open (`running` says
    /// which are), whose files are in use.
    pub fn remove(
        &mut self,
        id: &str,
        delete_files: bool,
        running: impl Fn(&Path) -> bool,
    ) -> Result<()> {
        ensure!(id != DEFAULT_ID, t!("manage-profiles-default-stays"));
        let profile = self
            .profiles
            .iter()
            .find(|p| p.id == id)
            .cloned()
            .context(t!("manage-profiles-no-such-profile"))?;
        ensure!(
            !running(&profile.path),
            t!("manage-profiles-is-open", name = profile.name)
        );
        if delete_files && profile.path.exists() {
            delete_profile_folder(&profile.path, &self.default_path)?;
        }
        let before = self.clone();
        self.profiles.retain(|p| p.id != id);
        if self.start_with.as_deref() == Some(id) {
            self.start_with = None;
        }
        self.save().inspect_err(|_| *self = before)
    }

    /// The profile that starts when none is named.
    pub fn set_start_with(&mut self, id: &str) -> Result<()> {
        ensure!(
            self.get(id).is_some(),
            t!("manage-profiles-no-such-profile")
        );
        let before = self.clone();
        self.start_with = (id != DEFAULT_ID).then(|| id.to_owned());
        self.save().inspect_err(|_| *self = before)
    }

    pub fn set_ask_at_start(&mut self, ask: bool) -> Result<()> {
        let before = self.clone();
        self.ask_at_start = ask;
        self.save().inspect_err(|_| *self = before)
    }

    /// Notes that the profile in `path` was opened now. Best effort.
    pub fn touch(&mut self, path: &Path) {
        let now = chrono::Utc::now().timestamp();
        if same_path(path, &self.default_path) {
            self.default_last_used = now;
        } else if let Some(p) = self.profiles.iter_mut().find(|p| same_path(&p.path, path)) {
            p.last_used = now;
        } else {
            return;
        }
        // Nothing written for someone who never made a profile.
        let kept = self.file.as_ref().is_some_and(|f| f.exists());
        if !kept && self.profiles.is_empty() {
            return;
        }
        if let Err(e) = self.save() {
            eprintln!("Picacho: couldn't note the profile opened: {e:#}");
        }
    }

    fn check_unique(&self, name: &str, except: Option<&str>) -> Result<()> {
        if self
            .list()
            .iter()
            .any(|p| Some(p.id.as_str()) != except && p.name.eq_ignore_ascii_case(name))
        {
            bail!(t!("manage-profiles-name-taken", name = name));
        }
        Ok(())
    }

    /// Writes the registry whole, readable by this user alone.
    fn save(&self) -> Result<()> {
        let Some(file) = &self.file else {
            return Ok(());
        };
        let mut text = serde_json::to_string_pretty(self)?;
        text.push('\n');
        write_private(file, text.as_bytes())
    }
}

/// Reads a registry file: `None` when there is none.
fn read_file(file: &Path) -> Result<Option<Registry>> {
    let meta = match crate::sys::fs::metadata(file) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    ensure!(meta.len() <= MAX_FILE, "{} is too large", file.display());
    let text = crate::sys::fs::read_to_string(file)?;
    if text.trim().is_empty() {
        return Ok(None);
    }
    Ok(Some(serde_json::from_str(&text)?))
}

/// A profile's name as kept: trimmed, one line, `MAX_NAME` characters at
/// most.
pub fn check_name(name: &str) -> Result<String> {
    let name = name.trim();
    ensure!(!name.is_empty(), t!("manage-profiles-name-needed"));
    ensure!(
        name.chars().count() <= MAX_NAME,
        t!("manage-profiles-name-too-long", max = MAX_NAME)
    );
    ensure!(
        !name.chars().any(char::is_control),
        t!("manage-profiles-name-control")
    );
    Ok(name.to_owned())
}

/// Ids are folder names: ASCII letters, digits and `-`.
fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 96
        && id != DEFAULT_ID
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// A new profile's id (and folder name): its name in plain letters, and a
/// few random ones so two never meet.
fn new_id(name: &str) -> String {
    let mut slug = String::new();
    for ch in name.chars().flat_map(char::to_lowercase) {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
        } else if !slug.ends_with('-') && !slug.is_empty() {
            slug.push('-');
        }
        if slug.len() >= 40 {
            break;
        }
    }
    let slug = slug.trim_end_matches('-');
    let suffix = &uuid::Uuid::new_v4().simple().to_string()[..8];
    if slug.is_empty() {
        format!("profile-{suffix}")
    } else {
        format!("{slug}-{suffix}")
    }
}

/// Deletes a profile's folder: only one that holds a Picacho data
/// directory (its database) or nothing at all, never the default profile's
/// folder, nor a link (whose target may be anything).
fn delete_profile_folder(path: &Path, default_path: &Path) -> Result<()> {
    ensure!(
        !same_path(path, default_path),
        t!("manage-profiles-default-stays")
    );
    let meta = crate::sys::fs::symlink_metadata(path)?;
    ensure!(
        meta.is_dir() && !meta.file_type().is_symlink(),
        t!("manage-profiles-not-a-folder", path = path.display())
    );
    let empty = crate::sys::fs::read_dir(path)?.next().is_none();
    let picacho = path.join(super::vault::DATABASE_FILE).is_file();
    ensure!(
        empty || picacho,
        t!("manage-profiles-not-picachos", path = path.display())
    );
    crate::sys::fs::remove_dir_all(path)
        .with_context(|| t!("manage-profiles-couldnt-delete", path = path.display()))
}

/// Writes `bytes` to `path` whole (beside it first, then in its place),
/// readable by this user alone.
pub(crate) fn write_private(path: &Path, bytes: &[u8]) -> Result<()> {
    write_private_with(path, |out| Ok(out.write_all(bytes)?))
}

/// `write_private`, the contents written by `write` as they're made (into
/// a buffered file), so they're never held whole. Nothing is left at
/// `path`, nor beside it, if `write` fails.
pub(crate) fn write_private_with(
    path: &Path,
    write: impl FnOnce(&mut dyn std::io::Write) -> Result<()>,
) -> Result<()> {
    use std::io::Write as _;
    let dir = path.parent().context("a file has a folder")?;
    super::paths::create_private(dir)?;
    let partial = dir.join(format!(
        ".{}.{}.partial",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("file"),
        uuid::Uuid::new_v4().simple()
    ));
    let mut options = crate::sys::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let written = (|| -> Result<()> {
        let mut out = std::io::BufWriter::new(options.open(&partial)?);
        write(&mut out)?;
        out.flush()?;
        let file = out.into_inner().map_err(|e| e.into_error())?;
        file.sync_all()?;
        crate::sys::fs::rename(&partial, path)?;
        Ok(())
    })();
    if let Err(e) = written {
        let _ = crate::sys::fs::remove_file(&partial);
        return Err(e).with_context(|| format!("couldn't write {}", path.display()));
    }
    Ok(())
}

pub(crate) fn same_path(a: &Path, b: &Path) -> bool {
    a == b
        || matches!(
            (crate::sys::fs::canonicalize(a), crate::sys::fs::canonicalize(b)),
            (Ok(a), Ok(b)) if a == b
        )
}

/// What the command line and environment ask for: a profile by name, or
/// the Profile Manager.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asked {
    pub profile: Option<String>,
    pub manager: bool,
}

impl Asked {
    /// From the environment, for what the command line didn't say.
    pub fn with_environment(mut self) -> Self {
        if self.profile.is_none() {
            self.profile = std::env::var(PROFILE_ENV)
                .ok()
                .map(|p| p.trim().to_owned())
                .filter(|p| !p.is_empty());
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> PathBuf {
        crate::sys::temp_dir().join(format!("picacho-profiles-{}", uuid::Uuid::new_v4()))
    }

    #[test]
    fn profiles_are_made_renamed_and_removed() -> Result<()> {
        let dir = temp();
        let file = dir.join("config").join(REGISTRY_FILE);
        let default = dir.join("data");
        crate::sys::fs::create_dir_all(&default)?;
        let mut reg = Registry::load_from(&file, default.clone(), Some(dir.join("profiles")));
        assert_eq!(reg.list().len(), 1);
        assert!(reg.list()[0].is_default());

        let work = reg.create("Work  ")?;
        assert_eq!(work.name, "Work");
        assert!(work.path.is_dir());
        assert!(work.path.starts_with(dir.join("profiles")));
        assert!(reg.create("work").is_err(), "names are unique, case aside");
        assert!(reg.create("").is_err());
        assert!(reg.create(&"x".repeat(MAX_NAME + 1)).is_err());
        assert!(reg.create("a\nb").is_err());

        // Kept in the file, and read back.
        reg.set_start_with(&work.id)?;
        reg.set_ask_at_start(true)?;
        let again = Registry::load_from(&file, default.clone(), Some(dir.join("profiles")));
        assert_eq!(again.start_profile().id, work.id);
        assert!(again.ask_at_start);
        assert_eq!(again.find("WORK").map(|p| p.id), Some(work.id.clone()));
        assert_eq!(
            again.of_path(&work.path).map(|p| p.id),
            Some(work.id.clone())
        );

        reg.rename(DEFAULT_ID, "Home")?;
        assert_eq!(reg.default_profile().name, "Home");
        assert!(reg.rename(&work.id, "home").is_err());

        // The default profile stays; an open one stays; a folder that isn't
        // Picacho's isn't deleted.
        assert!(reg.remove(DEFAULT_ID, true, |_| false).is_err());
        assert!(reg.remove(&work.id, true, |_| true).is_err());
        crate::sys::fs::write(work.path.join("notes.txt"), "mine")?;
        assert!(reg.remove(&work.id, true, |_| false).is_err());
        assert!(work.path.join("notes.txt").exists());
        crate::sys::fs::write(work.path.join(crate::manage::vault::DATABASE_FILE), "")?;
        reg.remove(&work.id, true, |_| false)?;
        assert!(!work.path.exists());
        assert_eq!(reg.start_profile().id, DEFAULT_ID);

        // An existing folder, kept where it is.
        let elsewhere = dir.join("elsewhere");
        crate::sys::fs::create_dir_all(&elsewhere)?;
        let added = reg.add_existing("Old", &elsewhere)?;
        assert!(same_path(&added.path, &elsewhere));
        assert!(reg.add_existing("Again", &elsewhere).is_err());
        reg.remove(&added.id, false, |_| false)?;
        assert!(elsewhere.exists(), "only listed, so only unlisted");

        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    #[test]
    fn a_hand_edited_file_is_tidied() {
        let dir = temp();
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(REGISTRY_FILE);
        crate::sys::fs::write(
            &file,
            r#"{"profiles":[
                {"id":"a-1","name":"A","path":"/tmp/a"},
                {"id":"a-1","name":"Again","path":"/tmp/b"},
                {"id":"../up","name":"Up","path":"/tmp/c"},
                {"id":"default","name":"D","path":"/tmp/d"},
                {"id":"e-1","name":"","path":"/tmp/e"}
            ],"start_with":"gone"}"#,
        )
        .unwrap();
        let reg = Registry::load_from(&file, dir.join("data"), None);
        let ids: Vec<String> = reg.list().into_iter().map(|p| p.id).collect();
        assert_eq!(ids, [DEFAULT_ID, "a-1"]);
        assert_eq!(reg.start_profile().id, DEFAULT_ID);
        // Unreadable: nothing, rather than a failure.
        crate::sys::fs::write(&file, "{ not json").unwrap();
        assert_eq!(
            Registry::load_from(&file, dir.join("data"), None)
                .list()
                .len(),
            1
        );
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn ids_are_folder_names() {
        let id = new_id("Ünïcode / Work ✓");
        assert!(valid_id(&id), "{id}");
        assert!(
            id.starts_with("n-code-work-") || id.contains("work"),
            "{id}"
        );
        assert!(valid_id(&new_id("✓✓")));
    }
}
