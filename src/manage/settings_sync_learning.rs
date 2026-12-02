//! What Picacho learned here, shared (sealed) by Settings Sync's Local AI
//! and Junk Filter groups, each in a list of its own (they're larger than
//! the settings, and change at other times):
//!
//! - **Local AI** (`AI_LIST`): the inbox category model's learned layer
//!   (`categories::Learned`, in its compact form: the newer one wins
//!   whole), and how each suggested reply was used (`replies::Use`, one
//!   entry per reply, so replies used on two computers both count).
//! - **Junk Filter** (`JUNK_LIST`): the messages taught as junk or not, by
//!   Message-ID (`junk::key`'s `m:`), the newest `MAX_LESSONS`, and those
//!   taught that were taken back. Token counts aren't shared (they're
//!   salted per computer and large): each computer teaches its own filter
//!   from its own copy of each message, as soon as it has one
//!   (`apply_lessons`). A lesson is stamped with when it was taught, so
//!   the later lesson about a message wins.
use super::*;
use crate::manage::local_ai::{self, categories::Learned, replies};

/// The lists as last shared or changed here.
pub(super) const AI_RECORD: &str = "settings_sync_ai_record";
pub(super) const JUNK_RECORD: &str = "settings_sync_junk_record";
/// Where they're kept on servers with METADATA, and their notes' kinds.
const AI_ENTRY: &str = "/private/vendor/tech.pinal.picacho/learning-sealed";
const JUNK_ENTRY: &str = "/private/vendor/tech.pinal.picacho/junk-sealed";
pub(crate) const AI_NOTE: &str = "encrypted-learning";
pub(crate) const JUNK_NOTE: &str = "encrypted-junk-filter";
/// The entries: the learned layer, each reply's use, each lesson.
const LEARNED_KEY: &str = "categories-learned";
const REPLY_PREFIX: &str = "reply:";
const LESSON_PREFIX: &str = "lesson:";
/// The most replies, and the longest reply's name, kept.
const MAX_REPLIES: usize = 256;
const MAX_INTENT: usize = 64;
/// The most lessons shared (the newest), and the most taken back.
pub(super) const MAX_LESSONS: usize = 1000;
/// The most messages looked for at once to teach the filter here.
const APPLY_AT_ONCE: usize = 200;
/// How long a message not found here isn't looked for again.
const MISSED_FOR_MS: i64 = 6 * 3600 * 1000;
/// How often the lists are shared when nothing changed here.
const LEARNING_EVERY: i64 = 3600;

static AI_MERGING: Mutex<()> = Mutex::new(());
static JUNK_MERGING: Mutex<()> = Mutex::new(());
/// Lessons whose message wasn't found here, and when (milliseconds).
static MISSED: std::sync::LazyLock<Mutex<HashMap<String, i64>>> =
    std::sync::LazyLock::new(Default::default);

fn ai_state_key(account: &str) -> String {
    format!("settings_sync_ai_synced:{account}")
}
fn junk_state_key(account: &str) -> String {
    format!("settings_sync_junk_synced:{account}")
}
/// Every state key of the lists, for an account.
pub(super) fn state_keys(account: &str) -> [String; 2] {
    [ai_state_key(account), junk_state_key(account)]
}

/// The group an entry of the Local AI list is in.
pub(super) fn ai_group(key: &str) -> Option<Group> {
    (key == LEARNED_KEY || key.starts_with(REPLY_PREFIX)).then_some(Group::LocalAi)
}

/// Learned sorting and replies' use (`shared`), sealed.
pub(crate) static AI_LIST: ListKind<SyncedSetting> = ListKind {
    note: AI_NOTE,
    entry: AI_ENTRY,
    gone_entry: None,
    state_key: ai_state_key,
    load: load_ai,
    store: store_ai,
    guard: &AI_MERGING,
    always_lock: false,
    codec: Some(&CODEC),
    check: None,
    every: LEARNING_EVERY,
};

/// The junk filter's lessons (`shared`), sealed.
pub(crate) static JUNK_LIST: ListKind<SyncedSetting> = ListKind {
    note: JUNK_NOTE,
    entry: JUNK_ENTRY,
    gone_entry: None,
    state_key: junk_state_key,
    load: load_junk,
    store: store_junk,
    guard: &JUNK_MERGING,
    always_lock: false,
    codec: Some(&CODEC),
    check: None,
    every: LEARNING_EVERY,
};

/// Whether a reply's name may be kept.
fn intent_ok(intent: &str) -> bool {
    !intent.is_empty()
        && intent.len() <= MAX_INTENT
        && intent
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
}

/// A reply's use as shared: `chosen,dismissed`.
fn use_text(u: &replies::Use) -> String {
    format!("{},{}", u.chosen, u.dismissed)
}
fn use_of(text: &str) -> Option<replies::Use> {
    let (chosen, dismissed) = text.split_once(',')?;
    Some(replies::Use {
        chosen: chosen.parse().ok()?,
        dismissed: dismissed.parse().ok()?,
    })
}

/// Local AI's learning here, as shared.
pub(super) fn load_ai(b: &Backend, _account: &str) -> Stamped<SyncedSetting> {
    let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let config = SettingsSync::load(&b.store);
    let joined = ensure_joined(&b.store, &config);
    let stamp = if joined.sealed.contains(&Group::LocalAi) {
        now_ms()
    } else {
        0
    };
    let mut record = read_record(&b.store, AI_RECORD).unwrap_or_default();
    let mut current: Vec<(String, Option<String>)> = Vec::new();
    let learned = local_ai::categories_learned(&b.store);
    current.push((
        LEARNED_KEY.to_owned(),
        (!learned.is_empty()).then(|| learned.to_compact()),
    ));
    let history = local_ai::reply_history(&b.store);
    for (intent, u) in history
        .uses
        .iter()
        .filter(|(i, _)| intent_ok(i))
        .take(MAX_REPLIES)
    {
        current.push((format!("{REPLY_PREFIX}{intent}"), Some(use_text(u))));
    }
    // Replies shared before and no longer here were forgotten here.
    let gone: Vec<String> = record
        .entries
        .iter()
        .filter(|e| e.key.starts_with(REPLY_PREFIX) && e.value.is_some())
        .filter(|e| !current.iter().any(|(k, _)| *k == e.key))
        .map(|e| e.key.clone())
        .collect();
    current.extend(gone.into_iter().map(|k| (k, None)));
    let mut changed = false;
    for (key, value) in current {
        changed |= note_current(&mut record, &key, value, stamp);
    }
    changed |= forget_old_removals(&mut record);
    record.normalize();
    if changed && let Ok(json) = serde_json::to_string(&record) {
        let _ = b.store.set_preference(AI_RECORD, &json);
    }
    record
}

/// Takes the learning merged: the learned layer where it reads, and the
/// replies' use.
pub(super) fn store_ai(b: &Backend, _account: &str, merged: &Stamped<SyncedSetting>) -> Result<()> {
    let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut touched = false;
    if let Some(e) = merged.entries.iter().find(|e| e.key == LEARNED_KEY) {
        match &e.value {
            Some(text) => {
                // One a later version wrote, unreadable here, is left be.
                if let Some(learned) = Learned::from_compact(text)
                    && local_ai::categories_learned(&b.store).to_compact() != *text
                {
                    b.store.set_preference(
                        local_ai::CATEGORIES_LEARNED_PREFERENCE,
                        &serde_json::to_string(&learned)?,
                    )?;
                    touched = true;
                }
            }
            None => {
                if b.store
                    .preference(local_ai::CATEGORIES_LEARNED_PREFERENCE)
                    .is_some()
                {
                    b.store
                        .remove_preference(local_ai::CATEGORIES_LEARNED_PREFERENCE)?;
                    touched = true;
                }
            }
        }
    }
    let mut history = replies::History::default();
    for e in &merged.entries {
        if history.uses.len() >= MAX_REPLIES {
            break;
        }
        if let (Some(intent), Some(value)) = (e.key.strip_prefix(REPLY_PREFIX), &e.value)
            && intent_ok(intent)
            && let Some(u) = use_of(value)
        {
            history.uses.insert(intent.to_owned(), u);
        }
    }
    if history != local_ai::reply_history(&b.store) {
        if history.is_empty() {
            b.store
                .remove_preference(local_ai::REPLY_HISTORY_PREFERENCE)?;
        } else {
            b.store.set_preference(
                local_ai::REPLY_HISTORY_PREFERENCE,
                &serde_json::to_string(&history)?,
            )?;
        }
        touched = true;
    }
    let mut record = merged.clone();
    record.entries.retain(|e| {
        ai_group(&e.key).is_some()
            && e.key.len() <= MAX_KEY
            && e.value.as_ref().is_none_or(|v| v.len() <= MAX_VALUE)
    });
    record.entries.truncate(MAX_REPLIES + 1);
    record.gone.truncate(MAX_ENTRIES);
    b.store
        .set_preference(AI_RECORD, &serde_json::to_string(&record)?)?;
    if touched {
        note_applied(&b.store, &[Group::LocalAi])?;
    }
    Ok(())
}

/// The junk filter's lessons as last shared, kept within bounds: the
/// newest `MAX_LESSONS` taught, the newest `MAX_LESSONS` taken back (for
/// `GONE_FOR_MS`), nothing else. Returns whether anything went.
fn bound_lessons(record: &mut Stamped<SyncedSetting>) -> bool {
    let before = record.entries.len() + record.gone.len();
    let oldest = now_ms() - GONE_FOR_MS;
    record.entries.retain(|e| {
        e.key.starts_with(LESSON_PREFIX)
            && portable_lesson(&e.key[LESSON_PREFIX.len()..])
            && e.key.len() <= MAX_KEY
            && match &e.value {
                Some(v) => v == "1" || v == "0",
                None => e.changed > oldest,
            }
    });
    record.entries.sort_by_key(|e| std::cmp::Reverse(e.changed));
    let (mut taught, mut forgotten) = (0, 0);
    record.entries.retain(|e| {
        let n = if e.value.is_some() {
            &mut taught
        } else {
            &mut forgotten
        };
        *n += 1;
        *n <= MAX_LESSONS
    });
    record.gone.truncate(MAX_LESSONS);
    record.normalize();
    before != record.entries.len() + record.gone.len()
}

/// The lessons here, as shared.
pub(super) fn load_junk(b: &Backend, _account: &str) -> Stamped<SyncedSetting> {
    let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut record = read_record(&b.store, JUNK_RECORD).unwrap_or_default();
    let local = b
        .store
        .junk_portable_lessons(MAX_LESSONS)
        .unwrap_or_default();
    // Only what was taken back after the oldest lesson shared can matter.
    let since = record
        .entries
        .iter()
        .filter(|e| e.value.is_some())
        .map(|e| e.changed)
        .min()
        .unwrap_or(i64::MAX)
        .saturating_sub(1);
    let (forgotten, all_at) = b.store.junk_forgotten(since).unwrap_or_default();
    let index: HashMap<String, usize> = record
        .entries
        .iter()
        .enumerate()
        .map(|(i, e)| (e.key.clone(), i))
        .collect();
    let mut here = std::collections::HashSet::new();
    let mut changed = false;
    for (k, spam, at) in local {
        let key = format!("{LESSON_PREFIX}{k}");
        if key.len() > MAX_KEY {
            continue;
        }
        let value = Some(if spam { "1" } else { "0" }.to_owned());
        let stamp = at.saturating_mul(1000);
        match index.get(&key) {
            // Taught here since: the later lesson. Taught otherwise
            // elsewhere since: that one, still to be taken here.
            Some(&i) => {
                let e = &mut record.entries[i];
                if e.value != value && stamp > e.changed {
                    e.value = value;
                    e.changed = stamp;
                    changed = true;
                }
            }
            None => {
                record.entries.push(SyncedSetting {
                    key: key.clone(),
                    value,
                    changed: stamp,
                });
                changed = true;
            }
        }
        here.insert(key);
    }
    // Shared lessons taken back here since (one by one, or all at once).
    for e in &mut record.entries {
        if e.value.is_none() || here.contains(&e.key) {
            continue;
        }
        let Some(k) = e.key.strip_prefix(LESSON_PREFIX) else {
            continue;
        };
        let at = forgotten.get(k).copied().unwrap_or(0).max(all_at);
        if at > e.changed {
            e.value = None;
            e.changed = at;
            changed = true;
        }
    }
    changed |= bound_lessons(&mut record);
    record.normalize();
    if changed && let Ok(json) = serde_json::to_string(&record) {
        let _ = b.store.set_preference(JUNK_RECORD, &json);
    }
    record
}

/// Takes the lessons merged: kept as shared, then taught here where the
/// messages are (`apply_lessons`).
pub(super) fn store_junk(
    b: &Backend,
    _account: &str,
    merged: &Stamped<SyncedSetting>,
) -> Result<()> {
    let mut record = merged.clone();
    {
        let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        bound_lessons(&mut record);
        b.store
            .set_preference(JUNK_RECORD, &serde_json::to_string(&record)?)?;
    }
    apply_lessons_from(b, &record)
}

/// Teaches the filter here what the shared lessons say and it doesn't
/// know yet: after each sharing, as the messages may have come since.
pub(super) fn apply_lessons(b: &Backend) -> Result<()> {
    let record = {
        let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        read_record(&b.store, JUNK_RECORD)
    };
    match record {
        Some(record) => apply_lessons_from(b, &record),
        None => Ok(()),
    }
}

/// The message here a lesson's key (`m:<Message-ID>`) names.
fn find_message(store: &Store, key: &str) -> Result<Option<Mail>> {
    let Some(id) = key.strip_prefix("m:") else {
        return Ok(None);
    };
    for candidate in [format!("<{id}>"), id.to_owned()] {
        if let Some(m) = store.by_message_id(&candidate)? {
            return Ok(Some(m));
        }
    }
    Ok(None)
}

fn apply_lessons_from(b: &Backend, record: &Stamped<SyncedSetting>) -> Result<()> {
    let store = &b.store;
    // The newest first: those most likely to matter, and to be here.
    let mut wanted: Vec<(&str, Option<bool>, i64)> = record
        .entries
        .iter()
        .filter_map(|e| {
            let k = e.key.strip_prefix(LESSON_PREFIX)?;
            if !portable_lesson(k) {
                return None;
            }
            let want = match e.value.as_deref() {
                Some("1") => Some(true),
                Some("0") => Some(false),
                Some(_) => return None,
                None => None,
            };
            Some((k, want, e.changed))
        })
        .collect();
    wanted.sort_by_key(|w| std::cmp::Reverse(w.2));
    let keys: Vec<String> = wanted.iter().map(|(k, _, _)| (*k).to_owned()).collect();
    let taught = store.junk_taught(&keys)?;
    let now = now_ms();
    let mut missed = MISSED.lock().unwrap_or_else(|e| e.into_inner());
    missed.retain(|_, at| now - *at < MISSED_FOR_MS);
    let mut forget = Vec::new();
    let (mut junk, mut good) = (Vec::new(), Vec::new());
    let mut looked = 0;
    for (k, want, _) in wanted {
        match (want, taught.get(k)) {
            (None, Some(_)) => forget.push(k.to_owned()),
            (None, None) => {}
            (Some(w), Some(t)) if *t == w => {}
            (Some(w), _) => {
                if looked >= APPLY_AT_ONCE || missed.contains_key(k) {
                    continue;
                }
                looked += 1;
                match find_message(store, k)? {
                    Some(m) if w => junk.push(m),
                    Some(m) => good.push(m),
                    None => {
                        if missed.len() < MAX_LESSONS * 2 {
                            missed.insert(k.to_owned(), now);
                        }
                    }
                }
            }
        }
    }
    drop(missed);
    let mut changed = store.junk_forget(&forget)?;
    changed += crate::manage::junk::learn(store, &junk, true)?;
    changed += crate::manage::junk::learn(store, &good, false)?;
    if changed > 0 {
        let _held = RECORD_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        note_applied(store, &[Group::Junk])?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_use_reads_back_and_odd_names_are_refused() {
        let u = replies::Use {
            chosen: 3,
            dismissed: 1,
        };
        assert_eq!(use_of(&use_text(&u)), Some(u));
        assert!(use_of("3").is_none() && use_of("a,b").is_none() && use_of("-1,0").is_none());
        assert!(intent_ok("thanks") && intent_ok("will_do"));
        assert!(!intent_ok("") && !intent_ok("a b") && !intent_ok(&"x".repeat(65)));
    }

    #[test]
    fn lessons_are_kept_within_bounds() {
        let now = now_ms();
        let mut record = Stamped {
            entries: (0..(MAX_LESSONS + 10))
                .map(|i| SyncedSetting {
                    key: format!("{LESSON_PREFIX}m:{i}@x"),
                    value: Some("1".into()),
                    changed: now - i as i64,
                })
                .chain([
                    SyncedSetting {
                        key: format!("{LESSON_PREFIX}m:old@x"),
                        value: None,
                        changed: now - GONE_FOR_MS - 1,
                    },
                    SyncedSetting {
                        key: format!("{LESSON_PREFIX}h:0011"),
                        value: Some("1".into()),
                        changed: now,
                    },
                    SyncedSetting {
                        key: format!("{LESSON_PREFIX}m:odd@x"),
                        value: Some("maybe".into()),
                        changed: now,
                    },
                    SyncedSetting {
                        key: "theme".into(),
                        value: Some("dark".into()),
                        changed: now,
                    },
                ])
                .collect(),
            gone: Vec::new(),
        };
        assert!(bound_lessons(&mut record));
        assert_eq!(record.entries.len(), MAX_LESSONS);
        // The newest kept.
        assert!(record.entries.iter().any(|e| e.key.ends_with("m:0@x")));
        assert!(
            !record
                .entries
                .iter()
                .any(|e| e.key.ends_with(&format!("m:{}@x", MAX_LESSONS + 5)))
        );
        assert!(!bound_lessons(&mut record));
    }
}
