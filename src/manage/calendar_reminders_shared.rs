//! Reminders dismissed and snoozed, shared with Picacho on the account's
//! other devices through the account's own server (`backend::shared`),
//! for calendars whose format has no room for it: Google's, Proton's,
//! Tuta's, and Microsoft 365's and Exchange's (whose own reminders are
//! dismissed there too, but not read back here).
//!
//! An entry is one occurrence's reminders (`{uid}@{start}`): those going
//! off at or before `acknowledged` are done with, and a snooze goes off at
//! its time. Entries of occurrences long past are let go.
use super::*;
use crate::manage::backend::shared::{GONE_FOR_MS, ListKind, Stampable, Stamped, now_ms};

/// One occurrence's reminders as dismissed or snoozed.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct SharedReminder {
    /// `{uid}@{occurrence start}`.
    pub key: String,
    /// Reminders going off at or before this (Unix seconds) are done
    /// with; 0 for none.
    #[serde(default)]
    pub acknowledged: i64,
    /// Snoozed until (Unix seconds).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snoozed: Option<i64>,
    /// When it last changed (milliseconds).
    pub changed: i64,
}

impl Stampable for SharedReminder {
    fn key(&self) -> &str {
        &self.key
    }
    fn changed(&self) -> i64 {
        self.changed
    }
    fn wins_tie(&self, other: &Self) -> bool {
        (self.acknowledged, self.snoozed) > (other.acknowledged, other.snoozed)
    }
}

/// The most entries kept for an account.
const MOST_ENTRIES: usize = 2_000;
/// How long after an occurrence starts its entry is kept.
const KEPT_FOR: i64 = 30 * 86_400;

/// An entry's key for the occurrence of `uid` starting at `start`.
pub(crate) fn key_of(uid: &str, start: i64) -> String {
    format!("{uid}@{start}")
}

/// What a key names: (uid, start), where it's one `key_of` makes.
fn split_key(key: &str) -> Option<(&str, i64)> {
    let (uid, start) = key.rsplit_once('@')?;
    if uid.is_empty() || uid.len() > super::MOST_UID || uid.chars().any(char::is_control) {
        return None;
    }
    Some((uid, start.parse().ok()?))
}

fn state_key(account: &str) -> String {
    format!("calendar_reminders_sync:{account}")
}
fn list_key(account: &str) -> String {
    format!("calendar_reminders_shared:{account}")
}
fn load_list(b: &Backend, account: &str) -> Stamped<SharedReminder> {
    b.store
        .preference(&list_key(account))
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default()
}
fn store_list(b: &Backend, account: &str, list: &Stamped<SharedReminder>) -> Result<()> {
    let now = chrono::Utc::now().timestamp();
    let mut list = list.clone();
    // Occurrences long past, and removals forgotten, let go.
    list.entries
        .retain(|e| split_key(&e.key).is_some_and(|(_, start)| start > now - KEPT_FOR));
    list.gone.retain(|g| g.at > now_ms() - GONE_FOR_MS);
    if list.entries.len() > MOST_ENTRIES {
        list.entries.sort_by_key(|e| std::cmp::Reverse(e.changed));
        list.entries.truncate(MOST_ENTRIES);
    }
    list.normalize();
    if list.is_empty() {
        b.store.remove_preference(&list_key(account))?;
        return Ok(());
    }
    b.store
        .set_preference(&list_key(account), &serde_json::to_string(&list)?)
}
/// Refuses a list from another device that's no list of reminders.
fn check_list(_: &Backend, list: &Stamped<SharedReminder>) -> Result<()> {
    ensure!(
        list.entries.len() <= MOST_ENTRIES * 2
            && list.gone.len() <= MOST_ENTRIES * 2
            && list.entries.iter().all(|e| split_key(&e.key).is_some()),
        t!("manage-calendar-reminders-unreadable")
    );
    Ok(())
}

static GUARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Reminders dismissed and snoozed, as they're shared (`backend::shared`).
pub(crate) static REMINDERS_LIST: ListKind<SharedReminder> = ListKind {
    note: "calendar-reminders",
    entry: "/private/vendor/tech.pinal.picacho/calendar-reminders",
    gone_entry: None,
    state_key,
    load: load_list,
    store: store_list,
    guard: &GUARD,
    always_lock: false,
    codec: None,
    check: Some(check_list),
    every: crate::manage::backend::shared::SYNC_EVERY,
};

/// An account's dismissed and snoozed reminders, by occurrence.
pub(crate) struct Shared {
    entries: std::collections::HashMap<String, SharedReminder>,
}

impl Shared {
    pub(crate) fn of(b: &Backend, account: &str) -> Shared {
        Shared {
            entries: load_list(b, account)
                .entries
                .into_iter()
                .map(|e| (e.key.clone(), e))
                .collect(),
        }
    }
    /// Whether a reminder of `uid`'s occurrence from `start`, going off at
    /// `at`, was dismissed (or snoozed) since.
    pub(crate) fn done(&self, uid: &str, start: i64, at: i64) -> bool {
        self.entries
            .get(&key_of(uid, start))
            .is_some_and(|e| e.acknowledged >= at)
    }
    /// The snoozes: (uid, occurrence start, until).
    pub(crate) fn snoozes(&self) -> impl Iterator<Item = (&str, i64, i64)> {
        self.entries.values().filter_map(|e| {
            let (uid, start) = split_key(&e.key)?;
            Some((uid, start, e.snoozed?))
        })
    }
}

impl Backend {
    /// The mail account a calendar source's reminders are shared through:
    /// the account its calendars are (Google, Proton, Tuta, Microsoft 365,
    /// Exchange), where it shares lists.
    pub(crate) fn reminders_account(&self, server: &caldav::Server) -> Option<Account> {
        if server.feed {
            return None;
        }
        let id = [
            &server.google_account,
            &server.proton_account,
            &server.tuta_account,
            &server.graph_account,
            &server.ews_account,
        ]
        .into_iter()
        .find(|a| !a.is_empty())?;
        self.store
            .accounts()
            .ok()?
            .into_iter()
            .find(|a| a.id == *id)
            .filter(Self::shares_lists)
    }

    /// Notes a reminder dismissed (`snoozed` none) or snoozed in account
    /// `a`'s shared list, and shares it now (a failure is shared later).
    pub(crate) fn share_acknowledged(
        &self,
        a: &Account,
        r: &ReminderRef,
        now: i64,
        snoozed: Option<i64>,
    ) -> Result<()> {
        {
            let _held = GUARD.lock().unwrap_or_else(|e| e.into_inner());
            let mut list = load_list(self, &a.id);
            let key = key_of(&r.uid, r.start);
            list.entries.retain(|e| e.key != key);
            list.gone.retain(|g| g.message_id != key);
            list.entries.push(SharedReminder {
                key,
                acknowledged: now.max(r.fires),
                snoozed,
                changed: now_ms(),
            });
            store_list(self, &a.id, &list)?;
        }
        if let Err(e) = self.sync_list(a, &REMINDERS_LIST, true) {
            eprintln!("Picacho: a reminder's dismissal will be shared later: {e:#}");
        }
        Ok(())
    }

    /// Shares the reminders dismissed and snoozed of every calendar source
    /// that keeps them through its account, when it's time. Whether any
    /// changed here.
    pub fn share_calendar_reminders(&self) -> bool {
        let mut changed = false;
        for id in self.calendar_source_ids() {
            let account = self.in_calendar_source(&id, || {
                self.calendar_server()
                    .and_then(|s| self.reminders_account(&s))
            });
            if let Some(a) = account {
                let _route = crate::sync::proxy::scope(&a.id);
                changed |= self.sync_list(&a, &REMINDERS_LIST, false).unwrap_or(false);
            }
        }
        changed
    }
}
