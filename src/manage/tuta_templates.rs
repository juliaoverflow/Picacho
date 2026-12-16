//! A Tuta account's email templates and knowledge base
//! (`sync::tuta::templates`): read into the store for the composer, which
//! offers them for mail from that account beside Picacho's own, and
//! changed from Settings → the account → Tuta templates.
//!
//! They're read when Settings asks, after each change made here, and with
//! the inbox's check when a day has passed or Tuta's event channel said
//! they changed (`note_changed`).
use super::*;
use crate::sync::tuta::templates::{self as tt, Group, Template};
use std::collections::{BTreeSet, HashMap};

/// Where an account's templates are kept: `tuta_templates:<account>`.
const PREFIX: &str = "tuta_templates:";
/// How often they're read again with the inbox's check.
const READ_EVERY: i64 = 24 * 60 * 60;
/// How long a failed read waits before the inbox's check tries again.
const RETRY_AFTER: i64 = 60 * 60;

/// An account's templates and knowledge base, as last read.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Kept {
    /// When they were last read (Unix seconds); 0: never.
    pub read: i64,
    pub groups: Vec<Group>,
}

/// Accounts whose templates Tuta's event channel said changed, not read
/// again yet: no more entries than there are accounts.
static PUSHED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// When each account's templates were last tried with the inbox's check.
static TRIED: Mutex<std::collections::BTreeMap<String, i64>> =
    Mutex::new(std::collections::BTreeMap::new());

/// What's kept, parsed, by store and account, with the store's revision
/// and the text's hash it was parsed at (the composer asks as it draws).
type Parsed = HashMap<(std::path::PathBuf, String), (u64, u64, Arc<Kept>)>;
static PARSED: Mutex<Option<Parsed>> = Mutex::new(None);

/// Tuta's event channel said account `account`'s templates changed.
pub(crate) fn note_changed(account: &str) {
    PUSHED
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(account.to_owned());
}

fn key(account: &str) -> String {
    format!("{PREFIX}{account}")
}

/// A template's text in `language` (a code such as `en` or `pt-BR`): that
/// language's, else its base language's, else English, else the first.
pub fn text_in<'a>(t: &'a Template, language: &str) -> Option<&'a str> {
    let language = language.to_ascii_lowercase().replace('_', "-");
    let base = language.split('-').next().unwrap_or_default().to_owned();
    let find = |code: &str| {
        t.contents
            .iter()
            .find(|(c, _)| c.replace('_', "-") == code)
            .map(|(_, text)| text.as_str())
    };
    find(&language)
        .or_else(|| find(&base))
        .or_else(|| {
            t.contents
                .iter()
                .find(|(c, _)| c.split(['-', '_']).next() == Some(base.as_str()))
                .map(|(_, text)| text.as_str())
        })
        .or_else(|| find("en"))
        .or_else(|| t.contents.first().map(|(_, text)| text.as_str()))
}

impl Backend {
    /// Account `account`'s Tuta templates and knowledge base, as last read
    /// (nothing for an account that isn't Tuta's or wasn't read yet).
    pub fn tuta_templates(&self, account: &str) -> Arc<Kept> {
        use std::hash::{Hash, Hasher};
        let at = key(account);
        let revision = self.store.revision_of(&at);
        let cache_key = (self.store.path.clone(), account.to_owned());
        if let Some(Some((seen, _, kept))) = PARSED
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(|p| p.get(&cache_key))
            && *seen == revision
        {
            return kept.clone();
        }
        // Other preferences change the revision too: parsed again only
        // when the text did.
        let text = self.store.preference(&at).unwrap_or_default();
        let mut h = std::collections::hash_map::DefaultHasher::new();
        text.hash(&mut h);
        let hash = h.finish();
        let mut parsed = PARSED.lock().unwrap_or_else(|e| e.into_inner());
        let parsed = parsed.get_or_insert_with(HashMap::new);
        if let Some((seen, saved, kept)) = parsed.get_mut(&cache_key)
            && *saved == hash
        {
            *seen = revision;
            return kept.clone();
        }
        let kept: Arc<Kept> = Arc::new(serde_json::from_str(&text).unwrap_or_default());
        parsed.insert(cache_key, (revision, hash, kept.clone()));
        kept
    }
    /// Reads account `a`'s templates and knowledge base from Tuta, keeps
    /// them, and returns them.
    pub fn read_tuta_templates(&self, a: &Account) -> Result<Arc<Kept>> {
        ensure!(a.tuta(), t!("manage-tuta-not-tuta"));
        let groups = self.with_tuta_locked(a, |s| s.template_groups())?;
        self.keep_tuta_templates(a, groups)
    }
    fn keep_tuta_templates(&self, a: &Account, groups: Vec<Group>) -> Result<Arc<Kept>> {
        let kept = Kept {
            read: chrono::Utc::now().timestamp(),
            groups,
        };
        self.store
            .set_preference(&key(&a.id), &serde_json::to_string(&kept)?)?;
        PUSHED
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&a.id);
        Ok(Arc::new(kept))
    }
    /// Reads account `a`'s templates again where it's time: never read,
    /// read a day ago, or changed at Tuta since. A failure waits for the
    /// next time. The account's lock is held (its sync).
    pub(super) fn refresh_due_tuta_templates(&self, a: &Account) {
        let pushed = PUSHED
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&a.id);
        let read = self.tuta_templates(&a.id).read;
        let now = chrono::Utc::now().timestamp();
        let mut tried = TRIED.lock().unwrap_or_else(|e| e.into_inner());
        let waiting = tried
            .get(&a.id)
            .is_some_and(|t| (0..RETRY_AFTER).contains(&(now - t)));
        if pushed || (!(0..READ_EVERY).contains(&(now - read)) && !waiting) {
            tried.insert(a.id.clone(), now);
            drop(tried);
            let _ = self
                .with_tuta(a, |s| s.template_groups())
                .and_then(|groups| self.keep_tuta_templates(a, groups));
        }
    }
    /// Forgets the templates kept for account `id` (it's being removed).
    pub(super) fn forget_tuta_templates(&self, id: &str) {
        let _ = self.store.remove_preference(&key(id));
        PUSHED.lock().unwrap_or_else(|e| e.into_inner()).remove(id);
    }
    /// Saves a template in group `group`: in place of `id`, else new.
    pub fn tuta_save_template(
        &self,
        a: &Account,
        group: &str,
        id: Option<&str>,
        title: &str,
        tag: &str,
        contents: &[(String, String)],
    ) -> Result<Arc<Kept>> {
        let template = tt::checked_template(title, tag, contents)?;
        self.with_tuta_locked(a, |s| s.save_template(group, id, &template))?;
        self.read_tuta_templates(a)
    }
    pub fn tuta_delete_template(&self, a: &Account, group: &str, id: &str) -> Result<Arc<Kept>> {
        self.with_tuta_locked(a, |s| s.delete_template(group, id))?;
        self.read_tuta_templates(a)
    }
    /// Saves a knowledge base entry in group `group`: in place of `id`,
    /// else new. `keywords` are separated by commas.
    pub fn tuta_save_entry(
        &self,
        a: &Account,
        group: &str,
        id: Option<&str>,
        title: &str,
        description: &str,
        keywords: &str,
    ) -> Result<Arc<Kept>> {
        let words: Vec<String> = keywords.split(',').map(str::to_owned).collect();
        let entry = tt::checked_entry(title, description, &words)?;
        self.with_tuta_locked(a, |s| s.save_entry(group, id, &entry))?;
        self.read_tuta_templates(a)
    }
    pub fn tuta_delete_entry(&self, a: &Account, group: &str, id: &str) -> Result<Arc<Kept>> {
        self.with_tuta_locked(a, |s| s.delete_entry(group, id))?;
        self.read_tuta_templates(a)
    }
    pub fn tuta_create_template_group(&self, a: &Account, name: &str) -> Result<Arc<Kept>> {
        self.with_tuta_locked(a, |s| s.create_template_group(name))?;
        self.read_tuta_templates(a)
    }
    pub fn tuta_rename_template_group(
        &self,
        a: &Account,
        group: &str,
        name: &str,
    ) -> Result<Arc<Kept>> {
        self.with_tuta_locked(a, |s| s.rename_template_group(group, name))?;
        self.read_tuta_templates(a)
    }
    /// Deletes a template group of the account's, or leaves one shared with it.
    pub fn tuta_delete_template_group(&self, a: &Account, group: &str) -> Result<Arc<Kept>> {
        self.with_tuta_locked(a, |s| s.delete_template_group(group))?;
        self.read_tuta_templates(a)
    }
}

#[cfg(test)]
#[path = "tuta_templates_tests.rs"]
mod tests;
