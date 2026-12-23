//! The phone's own apps, both ways (Android): calendars in the system's
//! Calendar (`CalendarContract`), address books in Contacts
//! (`ContactsContract`), task lists in OpenTasks, Tasks.org or jtx Board,
//! notebooks in jtx Board, as DAVx⁵ puts a CalDAV server's there. Off by
//! default; each collection chosen on its own (`BridgeSettings::chosen`),
//! with the app it goes to (`Target`).
//!
//! Android's side (`android/…/bridge/`) is a sync adapter per provider, an
//! account per source, a row per item. It asks here (`bridge_call`, JSON
//! in and out, through `Native.bridgeCall`) what to show and hands back
//! what the phone's apps changed:
//!
//! - `plan`: the accounts and their collections;
//! - `items`: a collection's items, each its name, ETag and the fields the
//!   provider's columns hold (`rows`);
//! - `put`: fields a phone's app changed, merged onto the item as Picacho
//!   keeps it (so what the phone can't hold stays) and written the way
//!   the window writes (`dav_server`'s repository); an item changed in
//!   Picacho meanwhile (its ETag not the one the row has) keeps Picacho's
//!   version, and the phone's change becomes an item of its own beside it;
//! - `delete`: an item removed on the phone, if it's still the version
//!   the phone had.
//!
//! What the phone keeps isn't end to end encrypted: the settings say so for
//! Pinal and Proton collections.
// The bridge is called by Android's side alone.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]
use super::dav_server::{Holds, Offered};
use super::*;
use crate::sync::dav_server::{Condition, Kind, Repository};
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[path = "android_rows.rs"]
pub mod rows;

/// The bridge's settings, JSON (this device's: not backed up or shared).
pub const PREFERENCE: &str = "android_bridge";

/// Where a collection goes on the phone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    /// The system's calendars.
    Calendar,
    /// The system's contacts.
    Contacts,
    /// OpenTasks (`org.dmfs.tasks`).
    OpenTasks,
    /// Tasks.org (`org.tasks.opentasks`, OpenTasks' contract).
    TasksOrg,
    /// jtx Board (`at.techbee.jtx.provider`): tasks and notes.
    Jtx,
}

impl Target {
    /// Whether it can hold what collection kind `holds` holds.
    pub fn fits(self, holds: Holds) -> bool {
        match holds {
            Holds::Calendar => self == Target::Calendar,
            Holds::Contacts => self == Target::Contacts,
            Holds::Tasks => matches!(self, Target::OpenTasks | Target::TasksOrg | Target::Jtx),
            Holds::Notes => self == Target::Jtx,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Target::Calendar => "calendar",
            Target::Contacts => "contacts",
            Target::OpenTasks => "open_tasks",
            Target::TasksOrg => "tasks_org",
            Target::Jtx => "jtx",
        }
    }
    /// The task apps, in the order the first installed is chosen.
    pub const TASK_APPS: [Target; 3] = [Target::OpenTasks, Target::TasksOrg, Target::Jtx];
    /// The target `name` names (`name`'s), if one does.
    pub fn from_name(name: &str) -> Option<Self> {
        [
            Target::Calendar,
            Target::Contacts,
            Target::OpenTasks,
            Target::TasksOrg,
            Target::Jtx,
        ]
        .into_iter()
        .find(|t| t.name() == name)
    }
}

/// The bridge's settings.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BridgeSettings {
    #[serde(default)]
    pub enabled: bool,
    /// Each collection shown on the phone (`Offered::id`), and where.
    #[serde(default)]
    pub chosen: BTreeMap<String, Target>,
}

impl BridgeSettings {
    pub fn load(store: &Store) -> Self {
        store
            .preference(PREFERENCE)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }
    fn save(&self, store: &Store) -> Result<()> {
        store.set_preference(PREFERENCE, &serde_json::to_string(self)?)
    }
}

/// What the platform is told when the bridge's settings change (Android:
/// accounts made or removed, a sync asked for).
static PLATFORM: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

/// Sets what the platform is told (`android.rs`).
pub fn set_platform(told: fn()) {
    let _ = PLATFORM.set(told);
}

fn tell_platform() {
    if let Some(told) = PLATFORM.get() {
        told();
    }
}

/// Whether this build has the bridge: Android's.
pub const AVAILABLE: bool = cfg!(target_os = "android");

/// A failure said back to Android's side.
fn failed(e: impl std::fmt::Display) -> String {
    json!({ "error": e.to_string() }).to_string()
}

impl Backend {
    /// The bridge's settings, off while the organization's policy forbids
    /// it (`DisableSystemBridges`) or the database opens only with a
    /// security key (`store_on_security_keys`): then the phone is told of
    /// no accounts, and removes them, whatever was chosen before.
    pub fn android_bridge(&self) -> BridgeSettings {
        if crate::manage::policy::current().disable_system_bridges || self.store_on_security_keys()
        {
            return BridgeSettings::default();
        }
        BridgeSettings::load(&self.store)
    }
    /// Turns the bridge on or off. Off, every collection leaves the phone
    /// (its accounts are removed there), Picacho's left as they are.
    pub fn set_android_bridge(&self, on: bool) -> Result<()> {
        ensure!(
            !on || !crate::manage::policy::current().disable_system_bridges,
            t!("manage-android-bridge-policy")
        );
        ensure!(
            !on || !self.store_on_security_keys(),
            t!("manage-dav-server-security-keys")
        );
        let mut s = self.android_bridge();
        s.enabled = on;
        if !on {
            s.chosen.clear();
        }
        s.save(&self.store)?;
        tell_platform();
        Ok(())
    }
    /// Shows collection `id` in `target` on the phone, or (None) no longer.
    pub fn set_android_bridge_collection(&self, id: &str, target: Option<Target>) -> Result<()> {
        let mut s = self.android_bridge();
        ensure!(s.enabled, t!("manage-android-bridge-off"));
        match target {
            Some(t) => {
                let o = self
                    .dav_offered()
                    .into_iter()
                    .find(|o| o.id == id)
                    .with_context(|| t!("manage-dav-server-no-such-collection"))?;
                ensure!(t.fits(o.holds), t!("manage-android-bridge-wrong-app"));
                s.chosen.insert(id.to_owned(), t);
            }
            None => {
                s.chosen.remove(id);
            }
        }
        s.save(&self.store)?;
        tell_platform();
        Ok(())
    }

    /// Answers a request of Android's side (JSON), with JSON.
    pub fn bridge_call(self: &Arc<Self>, request: &str) -> String {
        let Ok(asked) = serde_json::from_str::<Value>(request) else {
            return failed("not JSON");
        };
        let settings = self.android_bridge();
        let op = asked["op"].as_str().unwrap_or_default();
        if op == "plan" {
            return self.bridge_plan(&settings).to_string();
        }
        if !settings.enabled {
            return failed(t!("manage-android-bridge-off"));
        }
        let collection = asked["collection"].as_str().unwrap_or_default();
        let Some(offered) = self
            .dav_offered()
            .into_iter()
            .find(|o| o.id == collection && settings.chosen.contains_key(&o.id))
        else {
            return failed(t!("manage-dav-server-no-such-collection"));
        };
        let repo = super::dav_server::bridge_repo(
            self.clone(),
            "Android",
            settings.chosen.keys().cloned().collect(),
        );
        let answer = match op {
            "items" => self.bridge_items(&*repo, &offered),
            "put" => self.bridge_put(&*repo, &offered, &asked),
            "delete" => self.bridge_delete(&*repo, &offered, &asked),
            _ => Err(anyhow::anyhow!("unknown op {op}")),
        };
        match answer {
            Ok(v) => v.to_string(),
            Err(e) => failed(format!("{e:#}")),
        }
    }

    /// The accounts the phone keeps, one per source, with their
    /// collections chosen.
    fn bridge_plan(&self, s: &BridgeSettings) -> Value {
        let mut accounts: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        if s.enabled {
            for o in self.dav_offered() {
                let Some(target) = s.chosen.get(&o.id) else {
                    continue;
                };
                let holds = match o.holds {
                    Holds::Calendar => "calendar",
                    Holds::Tasks => "tasks",
                    Holds::Notes => "notes",
                    Holds::Contacts => "contacts",
                };
                // The phone's own account list names it: what's on this
                // computer is on this phone there.
                let account = if o.on_this_computer() {
                    t!("manage-android-bridge-on-this-phone").to_owned()
                } else if o.place.trim().is_empty() {
                    "Picacho".to_owned()
                } else {
                    o.place.chars().take(64).collect()
                };
                accounts.entry(account).or_default().push(json!({
                    "id": o.id,
                    "holds": holds,
                    "target": target.name(),
                    "name": o.name,
                    "color": o.color,
                    "writable": o.writable,
                }));
            }
        }
        json!({
            "enabled": s.enabled,
            "accounts": accounts
                .into_iter()
                .map(|(name, collections)| json!({ "name": name, "collections": collections }))
                .collect::<Vec<_>>(),
        })
    }

    fn bridge_items(&self, repo: &dyn Repository, o: &Offered) -> Result<Value> {
        let mut items = Vec::new();
        for listed in repo.items(&o.id)? {
            let Some((etag, text)) = repo.read(&o.id, &listed.name)? else {
                continue;
            };
            if let Some(fields) = rows::fields_of(o.holds, &text) {
                items.push(json!({ "name": listed.name, "etag": etag, "fields": fields }));
            }
        }
        Ok(json!({ "items": items }))
    }

    fn bridge_put(&self, repo: &dyn Repository, o: &Offered, asked: &Value) -> Result<Value> {
        let put = put_item(
            repo,
            o,
            asked["name"].as_str().filter(|n| !n.is_empty()),
            asked["etag"].as_str().filter(|e| !e.is_empty()),
            &|_| asked["fields"].clone(),
        )?;
        Ok(json!({ "name": put.name, "etag": put.etag, "conflict": put.conflict }))
    }

    fn bridge_delete(&self, repo: &dyn Repository, o: &Offered, asked: &Value) -> Result<Value> {
        let conflict = delete_item(
            repo,
            o,
            asked["name"].as_str().unwrap_or_default(),
            asked["etag"].as_str().filter(|e| !e.is_empty()),
        )?;
        Ok(if conflict {
            json!({ "conflict": true })
        } else {
            json!({})
        })
    }
}

/// What a change from a phone's app came to.
pub(super) struct Put {
    pub name: String,
    pub etag: String,
    /// Changed in Picacho meanwhile: Picacho's stays, and the phone's
    /// change is the item `name`, beside it.
    pub conflict: bool,
}

/// Writes the fields a phone's app changed (`fields`, given the item as
/// Picacho keeps it now, if there is one) onto item `name` of `o` at the
/// version the phone had (`etag`), or as a new item. An item changed in
/// Picacho meanwhile keeps Picacho's version; the phone's change becomes an
/// item of its own beside it.
pub(super) fn put_item(
    repo: &dyn Repository,
    o: &Offered,
    name: Option<&str>,
    etag: Option<&str>,
    fields: &dyn Fn(Option<&str>) -> Value,
) -> Result<Put> {
    let kind = if o.holds == Holds::Contacts {
        Kind::AddressBook
    } else {
        Kind::Calendar
    };
    let current = match name {
        Some(n) => repo.read(&o.id, n)?,
        None => None,
    };
    let conflict = match (&current, etag) {
        (Some((now, _)), Some(had)) => now != had,
        (None, Some(_)) => true,
        _ => false,
    };
    let fields = fields(current.as_ref().map(|(_, text)| text.as_str()));
    let (base, name, when) = if conflict {
        (None, None, Condition::New)
    } else {
        match (&current, name) {
            (Some((now, text)), Some(n)) => {
                (Some(text.as_str()), Some(n), Condition::Match(now.clone()))
            }
            _ => (None, None, Condition::New),
        }
    };
    let text = rows::apply(o.holds, base, &fields)?;
    let uid = match o.holds {
        Holds::Contacts => crate::sync::carddav::parse_vcards(&text)
            .into_iter()
            .next()
            .map(|c| c.uid)
            .unwrap_or_default(),
        _ => super::zero_access::dav_uid(&text),
    };
    let name = name
        .map(str::to_owned)
        .unwrap_or_else(|| super::dav_server::default_name(&uid, kind));
    let etag =
        crate::sync::dav_server::schedule::write_scheduled(repo, &o.id, &name, &text, &when)?;
    Ok(Put {
        name,
        etag,
        conflict,
    })
}

/// Removes item `name` of `o`, removed on the phone, if it's still the
/// version the phone had (`etag`). True if it was changed in Picacho
/// meanwhile: then it stays, and goes back to the phone.
pub(super) fn delete_item(
    repo: &dyn Repository,
    o: &Offered,
    name: &str,
    etag: Option<&str>,
) -> Result<bool> {
    let Some((now, _)) = repo.read(&o.id, name)? else {
        return Ok(false);
    };
    if etag.is_some_and(|e| e != now) {
        return Ok(true);
    }
    crate::sync::dav_server::schedule::remove_scheduled(repo, &o.id, name, Some(&now))?;
    Ok(false)
}

/// Watches what Picacho keeps and tells the platform when it changed, so
/// the phone's apps are brought up to date soon (Android: a sync asked
/// for). Once a process.
pub fn watch(backend: Arc<Backend>) {
    if !AVAILABLE {
        return;
    }
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(move || {
        let _ = crate::sys::thread::Builder::new()
            .name("android-bridge".into())
            .spawn(move || {
                // Brought up to date once at start (an update, a restore,
                // accounts removed meanwhile, a policy now forbidding it:
                // what was on is told it's off), then as things change.
                if BridgeSettings::load(&backend.store).enabled {
                    tell_platform();
                }
                let mut seen = (
                    backend.store.records_revision(),
                    crate::manage::store::journal_revision(),
                );
                loop {
                    crate::sys::thread::sleep(std::time::Duration::from_secs(20));
                    if !backend.android_bridge().enabled {
                        continue;
                    }
                    let now = (
                        backend.store.records_revision(),
                        crate::manage::store::journal_revision(),
                    );
                    if now != seen {
                        seen = now;
                        tell_platform();
                    }
                }
            });
    });
}

#[cfg(test)]
#[path = "android_bridge_tests.rs"]
mod android_bridge_tests;
