//! The iPhone's own apps (iOS): address books in Contacts, calendars in
//! Calendar, task lists in Reminders. iOS lets no app register an account
//! the way Android's sync adapters do, so each goes its own way, chosen per
//! collection (`Target`), off by default:
//!
//! - `Contacts`: through Picacho's Contact Provider extension (iOS 18 and
//!   later), in a list of their own, read-only in Apple's apps. The
//!   extension (packaging/ios/ContactProvider) asks here for pages of
//!   contacts and what changed (`provider_page`, `provider_changes`) on
//!   the store in the App Group container, which it opens beside the app.
//! - `ContactsCopy`: a copy in a group of the contacts kept on the iPhone
//!   (not iCloud's), both ways.
//! - `Calendar` and `Reminders`: a copy in a calendar or list "On My
//!   iPhone", both ways. iOS hides that place while iCloud keeps the
//!   calendars or reminders; then they aren't offered (`State`).
//!
//! The copies (packaging/ios/SystemBridge.swift) work as Android's sync
//! adapters do, with a map instead of the providers' sync columns: for each
//! item copied, its identifier in iOS's store, Picacho's name and ETag for
//! it, and a fingerprint of the fields as iOS last held them (`Map`, this
//! device's, not backed up). A pass over a collection (`sync`):
//!
//! 1. Swift lists the iOS items with their fingerprints; Rust asks for the
//!    fields of those whose fingerprint isn't the one it kept (`want`).
//! 2. Those are written to Picacho, merged onto the item as kept
//!    (`ios_rows::from_ios`, `android_bridge::put_item`); items gone from
//!    iOS are removed. An item changed in Picacho meanwhile keeps
//!    Picacho's version, and the iPhone's change becomes an item beside it.
//! 3. Rust answers what to write to iOS (items whose ETag isn't the one
//!    the map has) and what to remove; Swift writes them and says what came
//!    of each (`written`).
//!
//! Deleting a copy's calendar, list or group in iOS turns the collection
//! off (`container_gone`) rather than removing its items from the account.
//!
//! What iOS keeps isn't end-to-end encrypted: Settings says so for Pinal
//! and Proton collections.
// Called by the Swift side alone.
#![cfg_attr(not(target_os = "ios"), allow(dead_code))]
use super::android_bridge::{delete_item, put_item, rows};
use super::dav_server::{Holds, Offered};
use super::ios_rows;
use super::*;
use crate::sync::dav_server::Repository;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// The bridge's settings, JSON (this device's: not backed up or shared).
pub const PREFERENCE: &str = "ios_bridge";
/// A collection's map (`Map`), by its id.
const MAP: &str = "ios_bridge_map:";
/// What the Contact Provider extension last told iOS (`Snapshot`).
const SNAPSHOT: &str = "ios_bridge_provider";

/// The most items a collection's map keeps, and taken from one request.
const MAX_ITEMS: usize = 20_000;
/// The most items written to iOS in one answer; the rest in the next.
const MAX_WRITES: usize = 400;
/// The most changes told to Contacts at once; more, and it reads them all.
const MAX_CHANGES: usize = 2_000;
/// The largest page of contacts.
const MAX_PAGE: usize = 500;
/// More copied items than this gone from iOS at once, every one of them,
/// isn't taken for removals: the copy is put back instead.
const MOST_GONE_AT_ONCE: usize = 5;

/// Whether this build has the bridge: iOS's.
pub const AVAILABLE: bool = cfg!(target_os = "ios");

/// Where a collection goes on the iPhone.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    /// Calendar, "On My iPhone".
    Calendar,
    /// Reminders, "On My iPhone".
    Reminders,
    /// Contacts, through the Contact Provider extension: read-only there.
    Contacts,
    /// A copy in Contacts on the iPhone, both ways.
    ContactsCopy,
}

impl Target {
    pub fn fits(self, holds: Holds) -> bool {
        match self {
            Target::Calendar => holds == Holds::Calendar,
            Target::Reminders => holds == Holds::Tasks,
            Target::Contacts | Target::ContactsCopy => holds == Holds::Contacts,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Target::Calendar => "calendar",
            Target::Reminders => "reminders",
            Target::Contacts => "contacts",
            Target::ContactsCopy => "contacts_copy",
        }
    }
    /// The targets a collection holding `holds` may go to, first the one
    /// offered first.
    pub fn for_holds(holds: Holds) -> &'static [Target] {
        match holds {
            Holds::Calendar => &[Target::Calendar],
            Holds::Tasks => &[Target::Reminders],
            Holds::Contacts => &[Target::Contacts, Target::ContactsCopy],
            Holds::Notes => &[],
        }
    }
    /// Whether it's a copy in iOS's stores (not the extension's list).
    fn copied(self) -> bool {
        self != Target::Contacts
    }
}

/// The bridge's settings.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BridgeSettings {
    #[serde(default)]
    pub enabled: bool,
    /// Each collection shown on the iPhone (`Offered::id`), and where.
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

/// What iOS allows, as the Swift side last told (`state`).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    /// The Swift side has told: until then nothing is offered.
    #[serde(default)]
    pub known: bool,
    /// iOS 18 or later, with the Contact Provider extension.
    #[serde(default)]
    pub provider: bool,
    /// Contacts has contacts kept on the iPhone (not iCloud's alone).
    #[serde(default)]
    pub local_contacts: bool,
    /// Calendar has "On My iPhone" (iCloud Calendars is off).
    #[serde(default)]
    pub local_calendars: bool,
    /// Reminders has "On My iPhone".
    #[serde(default)]
    pub local_reminders: bool,
    /// What the person refused Picacho in iOS's Settings: `calendars`,
    /// `reminders`, `contacts`, `provider`.
    #[serde(default)]
    pub denied: Vec<String>,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
/// Whether the store is in the App Group container, where the extension
/// opens it (not while it's encrypted, `app_group`).
static SHARED_STORE: AtomicBool = AtomicBool::new(false);

/// What iOS allows now.
pub fn state() -> State {
    STATE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_default()
}

fn set_state(s: State) {
    *STATE.lock().unwrap_or_else(|e| e.into_inner()) = Some(s);
}

/// Says whether the store is in the App Group container (`ios.rs`).
pub fn set_store_shared(shared: bool) {
    SHARED_STORE.store(shared, Ordering::Relaxed);
}

/// Whether the extension can open the store.
pub fn store_shared() -> bool {
    SHARED_STORE.load(Ordering::Relaxed)
}

/// Why `target` can't be offered now; None where it can.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable {
    /// Contacts lists apps' contacts from iOS 18.
    OldIos,
    /// The extension can't open an encrypted store.
    Encrypted,
    /// The contacts on this iPhone are iCloud's alone.
    ICloudContacts,
    /// iCloud keeps the calendars: "On My iPhone" is hidden.
    ICloudCalendars,
    ICloudReminders,
    /// The person refused Picacho access in iOS's Settings.
    Denied,
}

impl Target {
    /// Why it isn't offered by state `s`, if it isn't.
    pub fn unavailable(self, s: &State, shared_store: bool) -> Option<Unavailable> {
        let denied = |what: &str| s.denied.iter().any(|d| d == what);
        match self {
            Target::Contacts if !s.provider => Some(Unavailable::OldIos),
            Target::Contacts if !shared_store => Some(Unavailable::Encrypted),
            Target::Contacts if denied("provider") => Some(Unavailable::Denied),
            Target::ContactsCopy if denied("contacts") => Some(Unavailable::Denied),
            Target::ContactsCopy if !s.local_contacts => Some(Unavailable::ICloudContacts),
            Target::Calendar if denied("calendars") => Some(Unavailable::Denied),
            Target::Calendar if !s.local_calendars => Some(Unavailable::ICloudCalendars),
            Target::Reminders if denied("reminders") => Some(Unavailable::Denied),
            Target::Reminders if !s.local_reminders => Some(Unavailable::ICloudReminders),
            _ => None,
        }
    }
}

/// What the platform is told when the bridge's settings or Picacho's items
/// change (iOS: a pass, and Contacts asked to read the extension again).
static PLATFORM: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

/// Sets what the platform is told (`ios.rs`).
pub fn set_platform(told: fn()) {
    let _ = PLATFORM.set(told);
}

fn tell_platform() {
    if let Some(told) = PLATFORM.get() {
        told();
    }
}

fn failed(e: impl std::fmt::Display) -> String {
    json!({ "error": e.to_string() }).to_string()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A collection's items copied to iOS.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct Map {
    #[serde(default)]
    target: Option<Target>,
    /// The calendar, list or group holding them in iOS's store.
    #[serde(default)]
    container: String,
    /// By identifier in iOS's store.
    #[serde(default)]
    items: BTreeMap<String, Mapped>,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct Mapped {
    /// Picacho's name for it.
    name: String,
    /// Picacho's ETag of the version iOS has; empty to have Picacho's
    /// version written over iOS's.
    etag: String,
    /// The fingerprint of its fields as iOS last held them.
    seen: String,
}

impl Map {
    fn load(store: &Store, id: &str) -> Self {
        store
            .preference(&format!("{MAP}{id}"))
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default()
    }
    fn save(&self, store: &Store, id: &str) -> Result<()> {
        store.set_preference(&format!("{MAP}{id}"), &serde_json::to_string(self)?)
    }
    /// The collections with a map.
    fn ids(store: &Store) -> Vec<String> {
        store
            .database_preference_keys()
            .unwrap_or_default()
            .into_iter()
            .filter_map(|k| k.strip_prefix(MAP).map(str::to_owned))
            .collect()
    }
}

/// What the extension last told Contacts: each contact's id and ETag, at a
/// generation.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
struct Snapshot {
    generation: String,
    items: BTreeMap<String, String>,
}

/// A contact the extension lists: its id (the collection's and its name),
/// and where it is.
struct Listed {
    id: String,
    collection: String,
    name: String,
    etag: String,
}

fn generation(listed: &[Listed]) -> String {
    use sha2::Digest;
    let mut h = sha2::Sha256::new();
    for l in listed {
        h.update(l.id.as_bytes());
        h.update(b"\t");
        h.update(l.etag.as_bytes());
        h.update(b"\n");
    }
    hex(&h.finalize()[..12])
}

impl Backend {
    /// The bridge's settings, off while the organization's policy forbids
    /// it (`DisableSystemBridges`) or the database opens only with a
    /// security key: then the iPhone is told of nothing, and removes what
    /// it had, whatever was chosen before.
    pub fn ios_bridge(&self) -> BridgeSettings {
        if crate::manage::policy::current().disable_system_bridges || self.store_on_security_keys()
        {
            return BridgeSettings::default();
        }
        BridgeSettings::load(&self.store)
    }

    /// Turns the bridge on or off. Off, every collection leaves the
    /// iPhone's apps, Picacho's left as they are.
    pub fn set_ios_bridge(&self, on: bool) -> Result<()> {
        ensure!(
            !on || !crate::manage::policy::current().disable_system_bridges,
            t!("manage-android-bridge-policy")
        );
        ensure!(
            !on || !self.store_on_security_keys(),
            t!("manage-dav-server-security-keys")
        );
        let mut s = self.ios_bridge();
        s.enabled = on;
        if !on {
            s.chosen.clear();
        }
        s.save(&self.store)?;
        tell_platform();
        Ok(())
    }

    /// Shows collection `id` in `target` on the iPhone, or (None) no longer.
    pub fn set_ios_bridge_collection(&self, id: &str, target: Option<Target>) -> Result<()> {
        let mut s = self.ios_bridge();
        ensure!(s.enabled, t!("manage-ios-bridge-off"));
        match target {
            Some(t) => {
                let o = self
                    .dav_offered()
                    .into_iter()
                    .find(|o| o.id == id)
                    .with_context(|| t!("manage-dav-server-no-such-collection"))?;
                ensure!(t.fits(o.holds), t!("manage-android-bridge-wrong-app"));
                ensure!(
                    t.unavailable(&state(), store_shared()).is_none(),
                    t!("manage-ios-bridge-unavailable")
                );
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

    /// Answers a request of the Swift side (JSON), with JSON: the app's
    /// passes, and the Contact Provider extension's pages.
    pub fn ios_bridge_call(self: &Arc<Self>, request: &str) -> String {
        let Ok(asked) = serde_json::from_str::<Value>(request) else {
            return failed("not JSON");
        };
        let settings = self.ios_bridge();
        let op = asked["op"].as_str().unwrap_or_default();
        let answer = match op {
            "state" => {
                let mut s: State =
                    serde_json::from_value(asked["state"].clone()).unwrap_or_default();
                s.known = true;
                set_state(s);
                Ok(json!({}))
            }
            "plan" => Ok(self.ios_plan(&settings)),
            "dropped" => {
                let id = asked["collection"].as_str().unwrap_or_default();
                self.store
                    .remove_preference(&format!("{MAP}{id}"))
                    .map(|_| json!({}))
            }
            "container_gone" => {
                let id = asked["collection"].as_str().unwrap_or_default();
                self.ios_container_gone(id).map(|_| json!({}))
            }
            "provider_page" => self.provider_page(&settings, &asked),
            "provider_done" => self.provider_done(&settings, &asked),
            "provider_changes" => self.provider_changes(&settings, &asked),
            "sync" | "written" => self.ios_collection_call(&settings, op, &asked),
            _ => Err(anyhow::anyhow!("unknown op {op}")),
        };
        match answer {
            Ok(v) => v.to_string(),
            Err(e) => failed(format!("{e:#}")),
        }
    }

    /// The calendar, list or group holding a copy was deleted in iOS: the
    /// collection is no longer shown there, and nothing in it is removed
    /// from its account.
    fn ios_container_gone(&self, id: &str) -> Result<()> {
        let mut s = BridgeSettings::load(&self.store);
        if s.chosen.get(id).is_some_and(|t| t.copied()) {
            s.chosen.remove(id);
            s.save(&self.store)?;
        }
        self.store.remove_preference(&format!("{MAP}{id}"))
    }

    fn ios_repo(self: &Arc<Self>, settings: &BridgeSettings) -> Box<dyn Repository> {
        super::dav_server::bridge_repo(
            self.clone(),
            "iOS",
            settings.chosen.keys().cloned().collect(),
        )
    }

    /// What the Swift side keeps: each collection copied, with the
    /// container and items it has; those to remove from iOS's stores
    /// (`drop`); and whether Contacts lists the extension's.
    fn ios_plan(&self, s: &BridgeSettings) -> Value {
        let offered = if s.enabled {
            self.dav_offered()
        } else {
            Vec::new()
        };
        let mut collections = Vec::new();
        let mut kept = HashSet::new();
        for o in &offered {
            let Some(&target) = s.chosen.get(&o.id) else {
                continue;
            };
            if !target.fits(o.holds) || !target.copied() {
                continue;
            }
            let map = Map::load(&self.store, &o.id);
            let (container, ids): (String, Vec<&String>) = if map.target == Some(target) {
                (map.container.clone(), map.items.keys().collect())
            } else {
                (String::new(), Vec::new())
            };
            kept.insert((o.id.clone(), target));
            collections.push(json!({
                "id": o.id,
                "target": target.name(),
                "title": shown_name(o),
                "color": o.color,
                "writable": o.writable,
                "container": container,
                "ids": ids,
            }));
        }
        let mut drop = Vec::new();
        for id in Map::ids(&self.store) {
            let map = Map::load(&self.store, &id);
            let Some(target) = map.target else {
                drop.push(json!({ "collection": id, "target": "", "container": "", "ids": [] }));
                continue;
            };
            if kept.contains(&(id.clone(), target)) {
                continue;
            }
            drop.push(json!({
                "collection": id,
                "target": target.name(),
                "container": map.container,
                "ids": map.items.keys().collect::<Vec<_>>(),
            }));
        }
        json!({
            "enabled": s.enabled,
            "provider": s.enabled && s.chosen.values().any(|t| *t == Target::Contacts),
            "collections": collections,
            "drop": drop,
        })
    }

    fn ios_collection_call(
        self: &Arc<Self>,
        settings: &BridgeSettings,
        op: &str,
        asked: &Value,
    ) -> Result<Value> {
        ensure!(settings.enabled, t!("manage-ios-bridge-off"));
        let id = asked["collection"].as_str().unwrap_or_default();
        let target = settings
            .chosen
            .get(id)
            .copied()
            .filter(|t| t.copied())
            .with_context(|| t!("manage-dav-server-no-such-collection"))?;
        let o = self
            .dav_offered()
            .into_iter()
            .find(|o| o.id == id && target.fits(o.holds))
            .with_context(|| t!("manage-dav-server-no-such-collection"))?;
        let repo = self.ios_repo(settings);
        let mut map = Map::load(&self.store, id);
        if map.target != Some(target) {
            map = Map {
                target: Some(target),
                ..Default::default()
            };
        }
        let answer = if op == "sync" {
            ios_sync(&*repo, &o, &mut map, asked)?
        } else {
            ios_written(&mut map, asked);
            json!({})
        };
        map.save(&self.store, id)?;
        Ok(answer)
    }

    /// The contacts the extension lists: every item of the collections
    /// chosen for Contacts, in a fixed order.
    fn provider_listed(&self, settings: &BridgeSettings, repo: &dyn Repository) -> Vec<Listed> {
        let mut out = Vec::new();
        for o in self.dav_offered() {
            if settings.chosen.get(&o.id) != Some(&Target::Contacts) || o.holds != Holds::Contacts {
                continue;
            }
            match repo.items(&o.id) {
                Ok(items) => out.extend(items.into_iter().map(|i| Listed {
                    id: format!("{}/{}", o.id, i.name),
                    collection: o.id.clone(),
                    name: i.name,
                    etag: i.etag,
                })),
                Err(e) => eprintln!("Picacho: contacts for iOS: {e:#}"),
            }
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        out.truncate(MAX_ITEMS);
        out
    }

    fn provider_fields(repo: &dyn Repository, l: &Listed) -> Option<Value> {
        let (_, text) = repo.read(&l.collection, &l.name).ok()??;
        let fields = ios_rows::fields_of(Holds::Contacts, &text)?;
        Some(json!({ "id": l.id, "fields": fields }))
    }

    /// A page of contacts for the extension: `offset` and `count` within
    /// `generation` (empty for the first page). A generation no longer the
    /// current one is `expired`: Contacts starts over.
    fn provider_page(self: &Arc<Self>, s: &BridgeSettings, asked: &Value) -> Result<Value> {
        let repo = self.ios_repo(s);
        let listed = self.provider_listed(s, &*repo);
        let now = generation(&listed);
        let given = asked["generation"].as_str().unwrap_or_default();
        if !given.is_empty() && given != now {
            return Ok(json!({ "expired": true }));
        }
        let offset = asked["offset"].as_u64().unwrap_or(0) as usize;
        let count = (asked["count"].as_u64().unwrap_or(100) as usize).clamp(1, MAX_PAGE);
        let items: Vec<Value> = listed
            .iter()
            .skip(offset)
            .take(count)
            .filter_map(|l| Self::provider_fields(&*repo, l))
            .collect();
        Ok(json!({
            "generation": now,
            "items": items,
            "next": offset + count,
            "more": offset + count < listed.len(),
        }))
    }

    /// Contacts has every page of `generation`: what it holds is kept, to
    /// tell it what changed next time.
    fn provider_done(self: &Arc<Self>, s: &BridgeSettings, asked: &Value) -> Result<Value> {
        let repo = self.ios_repo(s);
        let listed = self.provider_listed(s, &*repo);
        let now = generation(&listed);
        if asked["generation"].as_str() == Some(now.as_str()) {
            self.save_snapshot(&now, &listed)?;
        }
        Ok(json!({}))
    }

    fn save_snapshot(&self, generation: &str, listed: &[Listed]) -> Result<()> {
        let snapshot = Snapshot {
            generation: generation.to_owned(),
            items: listed
                .iter()
                .map(|l| (l.id.clone(), l.etag.clone()))
                .collect(),
        };
        self.store
            .set_preference(SNAPSHOT, &serde_json::to_string(&snapshot)?)
    }

    /// What changed since `generation`, which Contacts holds: contacts new
    /// or changed, and those gone. `expired` where it isn't the one kept,
    /// or too much changed: Contacts then reads them all.
    fn provider_changes(self: &Arc<Self>, s: &BridgeSettings, asked: &Value) -> Result<Value> {
        let kept: Snapshot = self
            .store
            .preference(SNAPSHOT)
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        let given = asked["generation"].as_str().unwrap_or_default();
        if kept.generation.is_empty() || kept.generation != given {
            return Ok(json!({ "expired": true }));
        }
        let repo = self.ios_repo(s);
        let listed = self.provider_listed(s, &*repo);
        let now = generation(&listed);
        if now == kept.generation {
            return Ok(json!({ "generation": now, "updated": [], "deleted": [] }));
        }
        let changed: Vec<&Listed> = listed
            .iter()
            .filter(|l| kept.items.get(&l.id) != Some(&l.etag))
            .collect();
        let present: HashSet<&str> = listed.iter().map(|l| l.id.as_str()).collect();
        let deleted: Vec<&String> = kept
            .items
            .keys()
            .filter(|id| !present.contains(id.as_str()))
            .collect();
        if changed.len() + deleted.len() > MAX_CHANGES {
            return Ok(json!({ "expired": true }));
        }
        let updated: Vec<Value> = changed
            .into_iter()
            .filter_map(|l| Self::provider_fields(&*repo, l))
            .collect();
        let answer = json!({ "generation": now, "updated": updated, "deleted": deleted });
        self.save_snapshot(&now, &listed)?;
        Ok(answer)
    }
}

/// The name a calendar, list or group has on the iPhone: the collection's,
/// with its account's.
fn shown_name(o: &Offered) -> String {
    if o.place.trim().is_empty() || o.place == o.name || o.on_this_computer() {
        o.name.clone()
    } else {
        format!("{} ({})", o.name, o.place)
    }
}

/// One pass over collection `o` (see the module's comment).
fn ios_sync(repo: &dyn Repository, o: &Offered, map: &mut Map, asked: &Value) -> Result<Value> {
    if let Some(c) = asked["container"].as_str().filter(|c| !c.is_empty()) {
        map.container = c.to_owned();
    }
    let listed: Vec<(&str, &str, Option<&Value>)> = asked["items"]
        .as_array()
        .into_iter()
        .flatten()
        .take(MAX_ITEMS)
        .filter_map(|i| {
            let id = i["id"].as_str().filter(|s| !s.is_empty())?;
            let fp = i["fp"].as_str().unwrap_or_default();
            Some((id, fp, i.get("fields").filter(|f| f.is_object())))
        })
        .collect();
    let want: Vec<&str> = listed
        .iter()
        .filter(|(id, fp, fields)| {
            fields.is_none() && map.items.get(*id).is_none_or(|m| m.seen != *fp)
        })
        .map(|(id, _, _)| *id)
        .collect();
    if !want.is_empty() {
        return Ok(json!({ "want": want }));
    }

    // Changed and made in iOS.
    let mut failures = 0;
    for (id, fp, fields) in &listed {
        let Some(fields) = fields else { continue };
        let had = map.items.get(*id).cloned();
        if had.as_ref().is_some_and(|m| m.seen == *fp) {
            continue;
        }
        if !o.writable {
            // Picacho's version goes back over it; one made there stays
            // there, apart.
            if let Some(mut m) = had {
                m.etag.clear();
                m.seen = (*fp).to_owned();
                map.items.insert((*id).to_owned(), m);
            }
            continue;
        }
        // Nothing Picacho keeps changed (iOS rewrote it, or changed what
        // Picacho doesn't hold): nothing is written to the account.
        if let Some(m) = &had
            && !m.etag.is_empty()
            && let Ok(Some((now, text))) = repo.read(&o.id, &m.name)
            && now == m.etag
            && rows::fields_of(o.holds, &text)
                == Some(ios_rows::from_ios(o.holds, fields, Some(&text)))
        {
            let mut m = m.clone();
            m.seen = (*fp).to_owned();
            map.items.insert((*id).to_owned(), m);
            continue;
        }
        let put = put_item(
            repo,
            o,
            had.as_ref().map(|m| m.name.as_str()),
            had.as_ref().map(|m| m.etag.as_str()),
            &|base| ios_rows::from_ios(o.holds, fields, base),
        );
        match put {
            Ok(put) if put.conflict => {
                // Picacho's goes back over it; iOS's change, an item of
                // its own now, is copied over as one.
                if let Some(mut m) = had {
                    m.etag.clear();
                    m.seen = (*fp).to_owned();
                    map.items.insert((*id).to_owned(), m);
                }
            }
            Ok(put) => {
                map.items.insert(
                    (*id).to_owned(),
                    Mapped {
                        name: put.name,
                        etag: put.etag,
                        seen: (*fp).to_owned(),
                    },
                );
            }
            Err(e) => {
                // Tried again next pass; the fingerprint still differs.
                eprintln!("Picacho: a change from iOS wasn't saved: {e:#}");
                failures += 1;
            }
        }
    }

    // Removed in iOS. Every one of many at once is more likely iOS's
    // store reset or read short than the person deleting each: they're
    // copied back rather than removed from the account.
    let present: HashSet<&str> = listed.iter().map(|(id, _, _)| *id).collect();
    let gone: Vec<String> = map
        .items
        .keys()
        .filter(|id| !present.contains(id.as_str()))
        .cloned()
        .collect();
    if gone.len() > MOST_GONE_AT_ONCE && gone.len() == map.items.len() {
        map.items.clear();
    }
    for id in gone {
        let Some(m) = map.items.get(&id).cloned() else {
            continue;
        };
        // Changed in Picacho, or a version iOS mustn't keep: it goes back.
        if !o.writable || m.etag.is_empty() {
            map.items.remove(&id);
            continue;
        }
        match delete_item(repo, o, &m.name, Some(&m.etag)) {
            Ok(_) => {
                map.items.remove(&id);
            }
            Err(e) => {
                eprintln!("Picacho: a removal in iOS wasn't saved: {e:#}");
                failures += 1;
            }
        }
    }

    // Picacho's, to iOS.
    let by_name: HashMap<&str, &str> = map
        .items
        .iter()
        .map(|(id, m)| (m.name.as_str(), id.as_str()))
        .collect();
    let mut writes = Vec::new();
    let mut names = HashSet::new();
    let mut more = false;
    for item in repo.items(&o.id)?.into_iter().take(MAX_ITEMS) {
        names.insert(item.name.clone());
        let id = by_name.get(item.name.as_str()).copied();
        if id.is_some_and(|id| map.items[id].etag == item.etag) {
            continue;
        }
        if writes.len() >= MAX_WRITES {
            more = true;
            continue;
        }
        let Some((etag, text)) = repo.read(&o.id, &item.name)? else {
            continue;
        };
        let Some(fields) = ios_rows::fields_of(o.holds, &text) else {
            continue;
        };
        writes.push(json!({ "id": id, "name": item.name, "etag": etag, "fields": fields }));
    }
    let removes: Vec<&String> = map
        .items
        .iter()
        .filter(|(_, m)| !names.contains(&m.name))
        .map(|(id, _)| id)
        .collect();
    Ok(json!({
        "writes": writes,
        "removes": removes,
        "failures": failures,
        "more": more,
    }))
}

/// What came of the writes `sync` answered: each item's identifier in
/// iOS's store now, the version written and its fingerprint there; and
/// the identifiers removed.
fn ios_written(map: &mut Map, asked: &Value) {
    for w in asked["written"]
        .as_array()
        .into_iter()
        .flatten()
        .take(MAX_ITEMS)
    {
        let (Some(id), Some(name)) = (
            w["id"].as_str().filter(|s| !s.is_empty()),
            w["name"].as_str().filter(|s| !s.is_empty()),
        ) else {
            continue;
        };
        // Made again under another identifier (a repeating event is).
        map.items.retain(|k, m| m.name != name || k == id);
        map.items.insert(
            id.to_owned(),
            Mapped {
                name: name.to_owned(),
                etag: w["etag"].as_str().unwrap_or_default().to_owned(),
                seen: w["fp"].as_str().unwrap_or_default().to_owned(),
            },
        );
    }
    for id in asked["removed"].as_array().into_iter().flatten() {
        if let Some(id) = id.as_str() {
            map.items.remove(id);
        }
    }
    if map.items.len() > MAX_ITEMS {
        let extra: Vec<String> = map.items.keys().skip(MAX_ITEMS).cloned().collect();
        for k in extra {
            map.items.remove(&k);
        }
    }
}

/// Watches what Picacho keeps and tells the platform when it changed, so
/// the iPhone's apps are brought up to date soon. Once a process (the
/// app's; the extension only answers).
pub fn watch(backend: Arc<Backend>) {
    if !AVAILABLE {
        return;
    }
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(move || {
        let _ = crate::sys::thread::Builder::new()
            .name("ios-bridge".into())
            .spawn(move || {
                // Once at start (an update, a restore, a policy now
                // forbidding it: what was on is told it's off).
                if BridgeSettings::load(&backend.store).enabled
                    || !Map::ids(&backend.store).is_empty()
                {
                    tell_platform();
                }
                let mut seen = (
                    backend.store.records_revision(),
                    crate::manage::store::journal_revision(),
                );
                loop {
                    crate::sys::thread::sleep(std::time::Duration::from_secs(20));
                    if !backend.ios_bridge().enabled {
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
#[path = "ios_bridge_tests.rs"]
mod ios_bridge_tests;
