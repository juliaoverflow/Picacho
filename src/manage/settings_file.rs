//! Preferences kept in a file rather than the database: the app's settings
//! (`settings.json` in Picacho's settings folder) and how its window was
//! left (`state.json` in its state folder). See `Store::preference`, which
//! sends their keys here, and `SETTINGS` and `STATE` for which keys those
//! are.
//!
//! Only choices are kept here: toggles, names of themes and languages,
//! sizes. Anything that holds what the person wrote, or whom they write
//! to, stays in the database, which can be encrypted.
//!
//! The files are JSON objects. A value that is itself JSON (other than a
//! string) is written as JSON, so `"sidebar_width": 260`; any other as a
//! string. Edits made to a file while Picacho runs are read within a
//! second, and announced like any other change to the preferences.
use anyhow::{Context as _, Result};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;
use web_time::{Instant, SystemTime};

/// Settings: kept in the settings folder, and kept through Start Over.
pub(crate) const SETTINGS: &[&str] = &[
    "theme",
    "accent",
    "custom-theme",
    "language",
    "outgoing-language",
    "reduce_motion",
    "email_contrast",
    "sort",
    "all_mail",
    "clean_links",
    "thread_tree",
    "link_warnings",
    "bimi_auto",
    "sender_pictures_contacts",
    "sender_pictures_directory",
    "sender_pictures_gravatar",
    "sender_pictures_libravatar",
    "sender_pictures_icons",
    "sender_icons_route",
    "sender_icons_service",
    "tray_icon",
    "start_in_background",
    "background",
    // The unread count on the app icon (`display::badge`).
    "app_badge",
    // Instant notifications on iPhones and iPads (`apns_push`), and on
    // Linux through the desktop's UnifiedPush distributor (`unified_push`).
    "instant_notifications",
    "system_search",
    "proxy_blocks_local_network",
    "local_ai",
    "local_ai_categories",
    "local_ai_otp",
    "local_ai_parcel",
    "local_ai_replies",
    // Searching by meaning (`manage::semantic`).
    "local_ai_semantic",
    "local_ai_when",
    // Reading pictures and scans with Tesseract for the index (`manage::ocr`).
    "attachment_ocr",
    // Summaries, a Local AI feature (`manage::summarize`).
    "summarize",
    "summarize_local_first",
    "summarize_arrivals",
    "summarize_digest",
    "summarize_digest_time",
    // Names inboxes by account id only: one removed (or gone with Start
    // Over) is passed over (`summarize::digest::due`).
    "summarize_digest_schedule",
    "summarize_digest_options",
    "print_options",
];

/// How the window was left: which panes are open and how wide.
pub(crate) const STATE: &[&str] = &[
    "sidebar",
    "reader",
    "sidebar_width",
    "reader_width",
    "contact_panel",
    // The Quick Filter bar: shown, pinned, its scopes (`display/quick_filter.rs`).
    "quick_filter",
    "item_editors",
    // Worked out from the theme, for widgets (`widgets::THEME_ACCENT_PREFERENCE`).
    "widget_accent",
];

/// Preferences a version before kept in the database under another name:
/// (old name, name now). Moved over, renamed, as the store opens.
pub(crate) const RENAMED: &[(&str, &str)] = &[("theme-accent", "widget_accent")];

/// The settings file's name.
pub(crate) const SETTINGS_FILE: &str = "settings.json";
/// The state file's name.
pub(crate) const STATE_FILE: &str = "state.json";

/// How often a file is looked at for edits made outside Picacho.
const RECHECK: Duration = Duration::from_secs(1);

/// One preferences file, shared by every store in the process that uses it
/// (a phone's service and its window open the store each).
pub(crate) struct SettingsFile {
    path: PathBuf,
    inner: Mutex<Inner>,
    /// Raised by every change, made here or found in the file.
    changes: AtomicU64,
}

struct Inner {
    values: BTreeMap<String, String>,
    /// When the file was last read or written, as the file system says.
    modified: Option<SystemTime>,
    checked: Instant,
}

static OPEN: LazyLock<Mutex<HashMap<PathBuf, Arc<SettingsFile>>>> = LazyLock::new(Default::default);

impl SettingsFile {
    /// The file at `path`, read if this process hasn't yet.
    pub(crate) fn open(path: PathBuf) -> Arc<Self> {
        let mut open = OPEN.lock().unwrap_or_else(|e| e.into_inner());
        open.entry(path.clone())
            .or_insert_with(|| {
                let (values, modified) = read(&path).unwrap_or_default();
                Arc::new(Self {
                    path,
                    inner: Mutex::new(Inner {
                        values,
                        modified,
                        checked: Instant::now(),
                    }),
                    changes: AtomicU64::new(0),
                })
            })
            .clone()
    }

    #[cfg(test)]
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) fn get(&self, key: &str) -> Option<String> {
        self.inner().values.get(key).cloned()
    }

    pub(crate) fn contains(&self, key: &str) -> bool {
        self.inner().values.contains_key(key)
    }

    /// Sets `key` and writes the file (unless it held that already).
    pub(crate) fn set(&self, key: &str, value: &str) -> Result<()> {
        self.change(|values| {
            if values.get(key).map(String::as_str) == Some(value) {
                return false;
            }
            values.insert(key.to_owned(), value.to_owned());
            true
        })
    }

    /// Sets each of `entries` (all or none), writing the file once.
    pub(crate) fn set_all(&self, entries: &[(String, String)]) -> Result<()> {
        self.change(|values| {
            let mut changed = false;
            for (key, value) in entries {
                changed |= values.insert(key.clone(), value.clone()).as_ref() != Some(value);
            }
            changed
        })
    }

    pub(crate) fn remove(&self, key: &str) -> Result<()> {
        self.change(|values| values.remove(key).is_some())
    }

    /// A number raised by every change, made here or in the file.
    pub(crate) fn revision(&self) -> u64 {
        drop(self.inner());
        self.changes.load(Ordering::Acquire)
    }

    /// Applies `edit` to the values and writes them, when it says it
    /// changed them; on failure the values are as they were.
    fn change(&self, edit: impl FnOnce(&mut BTreeMap<String, String>) -> bool) -> Result<()> {
        let mut inner = self.inner();
        let mut values = inner.values.clone();
        if !edit(&mut values) {
            return Ok(());
        }
        write(&self.path, &values)?;
        inner.values = values;
        inner.modified = modified(&self.path);
        self.changes.fetch_add(1, Ordering::AcqRel);
        Ok(())
    }

    /// The values, read again first when the file was changed outside
    /// Picacho (looked at once a second at most).
    fn inner(&self) -> std::sync::MutexGuard<'_, Inner> {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if inner.checked.elapsed() >= RECHECK {
            inner.checked = Instant::now();
            let now = modified(&self.path);
            if now != inner.modified {
                inner.modified = now;
                // A file that can't be read (mid-edit, or mistyped) leaves
                // the values as they were.
                match read(&self.path) {
                    Some((values, _)) => {
                        if values != inner.values {
                            inner.values = values;
                            self.changes.fetch_add(1, Ordering::AcqRel);
                        }
                    }
                    None if now.is_none() => {
                        if !inner.values.is_empty() {
                            inner.values.clear();
                            self.changes.fetch_add(1, Ordering::AcqRel);
                        }
                    }
                    None => eprintln!(
                        "Picacho: couldn't read {}; its settings are left as they were",
                        self.path.display()
                    ),
                }
            }
        }
        inner
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    crate::sys::fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
}

/// The file's values, and when it was changed; empty when there is no
/// file, `None` when it can't be read.
fn read(path: &Path) -> Option<(BTreeMap<String, String>, Option<SystemTime>)> {
    let text = match crate::sys::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Some(Default::default()),
        Err(_) => return None,
    };
    let modified = modified(path);
    if text.trim().is_empty() {
        return Some((BTreeMap::new(), modified));
    }
    let object: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&text).ok()?;
    let values = object
        .into_iter()
        .map(|(key, value)| (key, from_json(value)))
        .collect();
    Some((values, modified))
}

/// The stored text of a value as the file has it.
fn from_json(value: serde_json::Value) -> String {
    match value {
        serde_json::Value::String(text) => text,
        other => other.to_string(),
    }
}

/// How a preference's text is written in the file: as JSON when it is JSON
/// other than a string, and reads back exactly as it was; else as a string.
fn to_json(text: &str) -> serde_json::Value {
    match serde_json::from_str::<serde_json::Value>(text) {
        // Compared as written (not `value == text`, which compares a JSON
        // string's contents).
        Ok(value)
            if !value.is_string() && serde_json::to_string(&value).is_ok_and(|s| s == text) =>
        {
            value
        }
        _ => serde_json::Value::String(text.to_owned()),
    }
}

/// Writes `values` to `path` whole: to a file beside it, then put in its
/// place, so a crash leaves the old file or the new one.
fn write(path: &Path, values: &BTreeMap<String, String>) -> Result<()> {
    let object: serde_json::Map<String, serde_json::Value> = values
        .iter()
        .map(|(key, value)| (key.clone(), to_json(value)))
        .collect();
    let mut text = serde_json::to_string_pretty(&object)?;
    text.push('\n');
    let dir = path.parent().context("a settings file has a folder")?;
    crate::sys::fs::create_dir_all(dir)?;
    let partial = dir.join(format!(
        ".{}.partial",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("settings")
    ));
    crate::sys::fs::write(&partial, text)
        .and_then(|()| crate::sys::fs::rename(&partial, path))
        .with_context(|| format!("couldn't write {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp() -> PathBuf {
        crate::sys::temp_dir().join(format!("picacho-settings-{}", uuid::Uuid::new_v4()))
    }

    #[test]
    fn values_read_back_as_they_were_written() {
        let dir = temp();
        let file = SettingsFile::open(dir.join(SETTINGS_FILE));
        for value in [
            "dark",
            "true",
            "260",
            "1e3",
            "\"quoted\"",
            "{\"a\":1}",
            "[1, 2]",
            "",
        ] {
            file.set("k", value).unwrap();
            assert_eq!(file.get("k").as_deref(), Some(value));
            let (read, _) = read(file.path()).unwrap();
            assert_eq!(read.get("k").map(String::as_str), Some(value), "{value}");
        }
        file.set("width", "260").unwrap();
        let text = crate::sys::fs::read_to_string(file.path()).unwrap();
        assert!(text.contains("\"width\": 260"), "{text}");
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    #[test]
    fn edits_to_the_file_are_read_and_announced() {
        let dir = temp();
        let file = SettingsFile::open(dir.join(STATE_FILE));
        file.set("sidebar", "expanded").unwrap();
        let before = file.revision();
        crate::sys::thread::sleep(Duration::from_millis(20));
        crate::sys::fs::write(file.path(), "{ \"sidebar\": \"collapsed\" }").unwrap();
        file.inner.lock().unwrap().checked = Instant::now() - RECHECK;
        assert_eq!(file.get("sidebar").as_deref(), Some("collapsed"));
        assert!(file.revision() > before);
        // A file that can't be read leaves the values.
        crate::sys::thread::sleep(Duration::from_millis(20));
        crate::sys::fs::write(file.path(), "{ oops").unwrap();
        file.inner.lock().unwrap().checked = Instant::now() - RECHECK;
        assert_eq!(file.get("sidebar").as_deref(), Some("collapsed"));
        let _ = crate::sys::fs::remove_dir_all(dir);
    }
}
