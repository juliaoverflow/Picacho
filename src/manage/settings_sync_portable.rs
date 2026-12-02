//! Settings that name this computer's accounts, as Settings Sync shares
//! them: workspaces, folder cleanup rules and the junk filter's settings
//! name accounts by id, which each computer makes its own, so they're
//! shared naming each account by its address (lowercased) and read back
//! as this computer's account with that address, where exactly one has it.
//!
//! An address no account here has (an account set up on the other
//! computer only) can't be kept here; it's carried over instead: what is
//! shared from here keeps what the server had for it (`recorded`), so this
//! computer never takes it away from the others for not having it.
//!
//! What only makes sense on this computer stays here: the workspace chosen
//! by hand, and the address books a workspace shows (each computer names
//! its address books itself).
use super::*;
use crate::manage::backend::retention::RetentionSettings;
use crate::manage::junk::JunkSettings;
use crate::manage::workspaces::Workspaces;
use std::collections::{BTreeMap, BTreeSet};

/// The longest address taken from another computer.
const MAX_EMAIL: usize = 320;

/// This computer's accounts, by id and by address.
pub(super) struct AccountMap {
    by_id: HashMap<String, String>,
    /// `None` where two accounts have the address.
    by_email: HashMap<String, Option<String>>,
}

impl AccountMap {
    pub(super) fn new(accounts: &[Account]) -> Self {
        let mut by_id = HashMap::new();
        let mut by_email: HashMap<String, Option<String>> = HashMap::new();
        for a in accounts {
            let email = a.email.trim().to_lowercase();
            if email.is_empty() {
                continue;
            }
            by_id.insert(a.id.clone(), email.clone());
            by_email
                .entry(email)
                .and_modify(|id| *id = None)
                .or_insert_with(|| Some(a.id.clone()));
        }
        Self { by_id, by_email }
    }
    pub(super) fn load(store: &Store) -> Self {
        Self::new(&store.accounts().unwrap_or_default())
    }
    /// Account `id`'s address, as shared.
    fn email(&self, id: &str) -> Option<String> {
        self.by_id.get(id).cloned()
    }
    /// The account here with `email`, where exactly one has it.
    fn id(&self, email: &str) -> Option<String> {
        if email.len() > MAX_EMAIL {
            return None;
        }
        self.by_email
            .get(&email.trim().to_lowercase())
            .cloned()
            .flatten()
    }
    /// Whether `email` names an account here.
    fn resolves(&self, email: &str) -> bool {
        self.id(email).is_some()
    }
    /// Ids as addresses (ids no account has are left out).
    fn emails<'a>(&self, ids: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
        ids.into_iter().filter_map(|id| self.email(id)).collect()
    }
    /// Addresses as ids here (addresses none has are left out).
    fn ids<'a>(&self, emails: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
        emails.into_iter().filter_map(|e| self.id(e)).collect()
    }
    /// Those of `emails` no account here has: carried over.
    fn unresolved<'a>(&self, emails: impl IntoIterator<Item = &'a String>) -> BTreeSet<String> {
        emails
            .into_iter()
            .filter(|e| !self.resolves(e))
            .cloned()
            .collect()
    }
}

/// `value` as JSON, or `None` for what can't be written.
fn json<T: Serialize>(value: &T) -> Option<String> {
    serde_json::to_string(value).ok()
}

// --- Workspaces ---

/// The workspaces as shared, from those here (`local`), carrying over the
/// accounts of `recorded` (as last shared) that aren't here.
pub(super) fn workspaces_out(
    local: &Workspaces,
    map: &AccountMap,
    recorded: Option<&Workspaces>,
) -> Workspaces {
    let mut out = local.clone().bounded();
    out.chosen = None;
    out.chosen_at = 0;
    for w in &mut out.list {
        let before = recorded.and_then(|r| r.get(&w.id));
        let carried = before
            .and_then(|b| b.accounts.as_ref())
            .map(|set| map.unresolved(set))
            .unwrap_or_default();
        w.accounts = match &w.accounts {
            Some(ids) => {
                let mut emails = map.emails(ids);
                emails.extend(carried);
                (!emails.is_empty()).then_some(emails)
            }
            // Every account here: every one, unless it shows every one only
            // because none of its accounts is here.
            None => {
                let chosen = before.and_then(|b| b.accounts.as_ref());
                match chosen {
                    Some(set) if !set.is_empty() && set.iter().all(|e| !map.resolves(e)) => {
                        Some(set.clone())
                    }
                    _ => None,
                }
            }
        };
        w.compose_from = match &w.compose_from {
            Some(id) => map.email(id),
            None => before
                .and_then(|b| b.compose_from.clone())
                .filter(|e| !map.resolves(e)),
        };
        // Address books are named by each computer itself.
        w.contacts = None;
    }
    out
}

/// The workspaces shared (`shared`) as this computer keeps them, with what
/// is this computer's own kept from `local`.
pub(super) fn workspaces_in(
    shared: Workspaces,
    map: &AccountMap,
    local: &Workspaces,
) -> Workspaces {
    let mut out = shared.bounded();
    for w in &mut out.list {
        w.accounts = w
            .accounts
            .as_ref()
            .map(|emails| map.ids(emails))
            .filter(|ids| !ids.is_empty());
        w.compose_from = w
            .compose_from
            .as_deref()
            .and_then(|e| map.id(e))
            .filter(|id| w.accounts.as_ref().is_none_or(|set| set.contains(id)));
        w.contacts = local.get(&w.id).and_then(|l| l.contacts.clone());
    }
    out.chosen = local.chosen.clone().filter(|id| out.get(id).is_some());
    out.chosen_at = local.chosen_at;
    out
}

/// The `workspaces` preference here, as shared.
pub(super) fn workspaces_value(
    store: &Store,
    map: &AccountMap,
    recorded: Option<&str>,
) -> Option<String> {
    store.preference(crate::manage::workspaces::PREFERENCE)?;
    let local = Workspaces::load(store);
    let recorded = recorded.and_then(|r| serde_json::from_str::<Workspaces>(r).ok());
    json(&workspaces_out(&local, map, recorded.as_ref()))
}

/// Takes the workspaces shared (`None`: none kept). Returns whether
/// anything here changed.
pub(super) fn take_workspaces(
    store: &Store,
    map: &AccountMap,
    value: Option<&str>,
) -> Result<bool> {
    const KEY: &str = crate::manage::workspaces::PREFERENCE;
    let Some(value) = value else {
        let had = store.preference(KEY).is_some();
        if had {
            store.remove_preference(KEY)?;
        }
        return Ok(had);
    };
    let Ok(shared) = serde_json::from_str::<Workspaces>(value) else {
        // A later version's, unreadable here: left for it.
        return Ok(false);
    };
    let local = Workspaces::load(store);
    let next = workspaces_in(shared, map, &local);
    if store.preference(KEY).is_some() && next == local {
        return Ok(false);
    }
    store.set_preference(KEY, &serde_json::to_string(&next)?)?;
    Ok(true)
}

// --- Folder cleanup rules ---

/// Ids of a map keyed by account as addresses.
fn keys_out<V: Clone>(map: &AccountMap, by_id: &BTreeMap<String, V>) -> BTreeMap<String, V> {
    by_id
        .iter()
        .filter_map(|(id, v)| Some((map.email(id)?, v.clone())))
        .collect()
}

fn keys_in<V: Clone>(map: &AccountMap, by_email: &BTreeMap<String, V>) -> BTreeMap<String, V> {
    by_email
        .iter()
        .filter_map(|(e, v)| Some((map.id(e)?, v.clone())))
        .collect()
}

/// Entries of `recorded` for addresses no account here has.
fn carried<V: Clone>(
    map: &AccountMap,
    recorded: Option<&BTreeMap<String, V>>,
) -> BTreeMap<String, V> {
    recorded
        .map(|r| {
            r.iter()
                .filter(|(e, _)| !map.resolves(e))
                .map(|(e, v)| (e.clone(), v.clone()))
                .collect()
        })
        .unwrap_or_default()
}

/// The cleanup settings as shared, carrying over `recorded`'s for accounts
/// not here. Rules in a set order, so the same rules read the same.
pub(super) fn retention_out(
    local: &RetentionSettings,
    map: &AccountMap,
    recorded: Option<&RetentionSettings>,
) -> RetentionSettings {
    let mut out = local.clone();
    out.policies = local
        .policies
        .iter()
        .filter_map(|p| {
            let mut p = p.clone();
            p.account = map.email(&p.account)?;
            Some(p)
        })
        .chain(
            recorded
                .map(|r| r.policies.as_slice())
                .unwrap_or_default()
                .iter()
                .filter(|p| !map.resolves(&p.account))
                .cloned(),
        )
        .collect();
    out.policies.sort_by_key(|p| p.key());
    out.policies.dedup_by_key(|p| p.key());
    out.archive.off_for = map.emails(&local.archive.off_for);
    if let Some(r) = recorded {
        out.archive
            .off_for
            .extend(map.unresolved(&r.archive.off_for));
    }
    out.empty_on_exit = keys_out(map, &local.empty_on_exit);
    out.empty_on_exit
        .extend(carried(map, recorded.map(|r| &r.empty_on_exit)));
    out.sanitized()
}

/// The cleanup settings shared, as this computer keeps them.
pub(super) fn retention_in(shared: RetentionSettings, map: &AccountMap) -> RetentionSettings {
    let mut out = shared.sanitized();
    out.policies = std::mem::take(&mut out.policies)
        .into_iter()
        .filter_map(|mut p| {
            p.account = map.id(&p.account)?;
            Some(p)
        })
        .collect();
    out.archive.off_for = map.ids(&out.archive.off_for);
    out.empty_on_exit = keys_in(map, &out.empty_on_exit);
    out.sanitized()
}

/// The `retention` preference here, as shared.
pub(super) fn retention_value(
    store: &Store,
    map: &AccountMap,
    recorded: Option<&str>,
) -> Option<String> {
    store.preference(crate::manage::backend::retention::PREFERENCE)?;
    let local = RetentionSettings::load(store);
    let recorded = recorded.and_then(|r| serde_json::from_str::<RetentionSettings>(r).ok());
    json(&retention_out(&local, map, recorded.as_ref()))
}

/// Takes the cleanup settings shared. Returns whether anything changed.
pub(super) fn take_retention(store: &Store, map: &AccountMap, value: Option<&str>) -> Result<bool> {
    const KEY: &str = crate::manage::backend::retention::PREFERENCE;
    let Some(value) = value else {
        let had = store.preference(KEY).is_some();
        if had {
            store.remove_preference(KEY)?;
        }
        return Ok(had);
    };
    let Ok(shared) = serde_json::from_str::<RetentionSettings>(value) else {
        return Ok(false);
    };
    let next = retention_in(shared, map);
    if store.preference(KEY).is_some() && next == RetentionSettings::load(store) {
        return Ok(false);
    }
    next.save(store)?;
    Ok(true)
}

// --- The junk filter's settings ---

/// The junk filter's settings as shared, carrying over `recorded`'s for
/// accounts not here.
pub(super) fn junk_out(
    local: &JunkSettings,
    map: &AccountMap,
    recorded: Option<&JunkSettings>,
) -> JunkSettings {
    let mut out = local.clone();
    out.off_for = map.emails(&local.off_for);
    out.trust = keys_out(map, &local.trust);
    if let Some(r) = recorded {
        out.off_for.extend(map.unresolved(&r.off_for));
        out.trust.extend(carried(map, Some(&r.trust)));
    }
    out.sanitized()
}

/// The junk filter's settings shared, as this computer keeps them.
pub(super) fn junk_in(shared: JunkSettings, map: &AccountMap) -> JunkSettings {
    let mut out = shared.sanitized();
    out.off_for = map.ids(&out.off_for);
    out.trust = keys_in(map, &out.trust);
    out
}

/// The `junk` preference here, as shared.
pub(super) fn junk_value(
    store: &Store,
    map: &AccountMap,
    recorded: Option<&str>,
) -> Option<String> {
    store.preference(crate::manage::junk::PREFERENCE)?;
    let local = JunkSettings::load(store);
    let recorded = recorded.and_then(|r| serde_json::from_str::<JunkSettings>(r).ok());
    json(&junk_out(&local, map, recorded.as_ref()))
}

/// Takes the junk filter's settings shared. Returns whether anything
/// changed.
pub(super) fn take_junk(store: &Store, map: &AccountMap, value: Option<&str>) -> Result<bool> {
    const KEY: &str = crate::manage::junk::PREFERENCE;
    let Some(value) = value else {
        let had = store.preference(KEY).is_some();
        if had {
            store.remove_preference(KEY)?;
        }
        return Ok(had);
    };
    let Ok(shared) = serde_json::from_str::<JunkSettings>(value) else {
        return Ok(false);
    };
    let next = junk_in(shared, map);
    if store.preference(KEY).is_some() && next == JunkSettings::load(store) {
        return Ok(false);
    }
    store.set_preference(KEY, &serde_json::to_string(&next)?)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::backend::retention::Policy;
    use crate::manage::workspaces::{Pick, Workspace};

    fn account(id: &str, email: &str) -> Account {
        let mut a = Account::new(Provider::Imap);
        a.id = id.into();
        a.email = email.into();
        a
    }
    fn set(items: &[&str]) -> Pick {
        Some(items.iter().map(|i| (*i).to_owned()).collect())
    }

    #[test]
    fn workspaces_travel_by_address_and_keep_what_is_here_alone() {
        // Here: work (a1) and home (a2). There: work (b1) and a third
        // account this computer doesn't have.
        let here = AccountMap::new(&[account("a1", "Work@x.com"), account("a2", "home@y.com")]);
        let there = AccountMap::new(&[account("b1", "work@x.com"), account("b3", "other@z.com")]);
        let mut theirs = Workspaces::default();
        let id = theirs.add("Work");
        {
            let w = theirs.get_mut(&id).unwrap();
            w.accounts = set(&["b1", "b3"]);
            w.compose_from = Some("b3".into());
            w.calendars = set(&["/cal/work/"]);
            w.contacts = set(&["s123"]);
        }
        theirs.choose(Some(id.clone()), 5);
        let shared = workspaces_out(&theirs, &there, None);
        let w = shared.get(&id).unwrap();
        assert_eq!(w.accounts, set(&["other@z.com", "work@x.com"]));
        assert_eq!(w.compose_from.as_deref(), Some("other@z.com"));
        // Calendars are named by their servers, alike on every computer.
        assert_eq!(w.calendars, set(&["/cal/work/"]));
        assert!(w.contacts.is_none(), "address books stay on each computer");
        assert!(shared.chosen.is_none(), "the choice stays on each computer");

        // Taken here: the account here with the address; the other left out.
        let mut mine = Workspaces::default();
        mine.list.push(Workspace {
            id: id.clone(),
            contacts: set(&["mine"]),
            ..Workspace::default()
        });
        let taken = workspaces_in(shared.clone(), &here, &mine);
        let w = taken.get(&id).unwrap();
        assert_eq!(w.accounts, set(&["a1"]));
        assert!(w.compose_from.is_none(), "written from an account not here");
        assert_eq!(w.contacts, set(&["mine"]));

        // Shared again from here: the account not here is carried over,
        // so this computer doesn't take it away from the other.
        let again = workspaces_out(&taken, &here, Some(&shared));
        assert_eq!(
            again.get(&id).unwrap().accounts,
            set(&["other@z.com", "work@x.com"])
        );
        assert_eq!(
            again.get(&id).unwrap().compose_from.as_deref(),
            Some("other@z.com")
        );
        assert_eq!(
            serde_json::to_string(&again).unwrap(),
            serde_json::to_string(&shared).unwrap(),
            "unchanged, so not shared again"
        );

        // A workspace of only accounts not here shows every one here, and
        // still keeps them for the others.
        let mut only_there = shared.clone();
        only_there.get_mut(&id).unwrap().accounts = set(&["other@z.com"]);
        let taken = workspaces_in(only_there.clone(), &here, &Workspaces::default());
        assert!(taken.get(&id).unwrap().accounts.is_none());
        let again = workspaces_out(&taken, &here, Some(&only_there));
        assert_eq!(again.get(&id).unwrap().accounts, set(&["other@z.com"]));
    }

    #[test]
    fn two_accounts_with_one_address_are_neither() {
        let map = AccountMap::new(&[account("a1", "me@x.com"), account("a2", "ME@x.com")]);
        assert!(map.id("me@x.com").is_none());
        assert!(map.id(&format!("{}@x.com", "a".repeat(400))).is_none());
    }

    #[test]
    fn cleanup_rules_travel_by_address() {
        let here = AccountMap::new(&[account("a1", "work@x.com")]);
        let there = AccountMap::new(&[account("b1", "work@x.com"), account("b2", "else@z.com")]);
        let mut theirs = RetentionSettings::default();
        for (acct, folder) in [("b2", "Lists"), ("b1", "Newsletters")] {
            let mut p = Policy::new(acct, Mailbox::Remote(folder.into()));
            p.older_than_days = Some(30);
            assert!(theirs.set_policy(p));
        }
        theirs.toggle_exit_empty("b1", Folder::Trash);
        theirs.toggle_archive_account("b2");
        let shared = retention_out(&theirs, &there, None);
        let accounts: Vec<&str> = shared.policies.iter().map(|p| p.account.as_str()).collect();
        assert_eq!(accounts, ["else@z.com", "work@x.com"], "in a set order");
        let taken = retention_in(shared.clone(), &here);
        assert_eq!(taken.policies.len(), 1);
        assert_eq!(taken.policies[0].account, "a1");
        assert!(taken.exit_empty("a1").trash);
        assert!(taken.archive.off_for.is_empty());
        let again = retention_out(&taken, &here, Some(&shared));
        assert_eq!(
            again, shared,
            "what's for the other account is carried over"
        );
    }

    #[test]
    fn junk_settings_travel_by_address() {
        let here = AccountMap::new(&[account("a1", "work@x.com")]);
        let there = AccountMap::new(&[account("b1", "work@x.com"), account("b2", "else@z.com")]);
        let mut theirs = JunkSettings {
            enabled: true,
            ..JunkSettings::default()
        };
        theirs.toggle_trust("b1");
        theirs.toggle_account("b2");
        let shared = junk_out(&theirs, &there, None);
        assert!(shared.trust.contains_key("work@x.com"));
        let taken = junk_in(shared.clone(), &here);
        assert!(taken.enabled && taken.trust.contains_key("a1") && taken.off_for.is_empty());
        assert_eq!(junk_out(&taken, &here, Some(&shared)), shared);
    }
}
