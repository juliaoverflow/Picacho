//! Google, Microsoft, JMAP and Proton Calendar keep events and contacts in
//! their own formats and drop an app's `X-` properties, extra alarms and
//! the like. Without this, the app would read its item back without them
//! after the next sync and take that for a change made elsewhere.
//!
//! An item's overlay holds what an app wrote, but what says what the item
//! is and when (`CORE`), and adds back what the account's copy lacks. Once
//! the item reads otherwise than right after the write, it's the account's
//! copy: names it holds leave the overlay, so a later change made there
//! isn't undone. Kept on this device only (`dav_server_overlay@<id>`).
use crate::manage::store::Store;
use crate::sync::ical::{fold, unfold};
use std::collections::{BTreeMap, HashSet};

pub(super) const KEY: &str = "dav_server_overlay";
const MOST_BYTES: usize = 64 * 1024;
// An inline attachment, say.
const MOST_PROPERTY_BYTES: usize = 16 * 1024;
const MOST_ITEMS: usize = 5_000;

const MAIN: &[&str] = &["VEVENT", "VTODO", "VJOURNAL", "VCARD"];

// Added back to an account's copy, these could contradict what it keeps.
const CORE: &[&str] = &[
    "UID",
    "DTSTAMP",
    "LAST-MODIFIED",
    "CREATED",
    "SEQUENCE",
    "DTSTART",
    "DTEND",
    "DURATION",
    "DUE",
    "RRULE",
    "RDATE",
    "EXDATE",
    "EXRULE",
    "RECURRENCE-ID",
    "ORGANIZER",
    "ATTENDEE",
    "STATUS",
    "COMPLETED",
    "PERCENT-COMPLETE",
    "VERSION",
    "PRODID",
    "REV",
];

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct Prop {
    pub name: String,
    pub lines: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(super) struct Overlay {
    pub uid: String,
    /// The item's ETag right after the app wrote it: while it still reads
    /// so, the account's copy isn't back yet.
    pub written: String,
    pub props: Vec<Prop>,
}

// A vCard group's prefix (`item1.`) is left out.
fn name_of(line: &str) -> String {
    let end = line.find([';', ':']).unwrap_or(line.len());
    let name = &line[..end];
    let name = name.rsplit_once('.').map(|(_, n)| n).unwrap_or(name);
    name.to_ascii_uppercase()
}

// The first VEVENT, VTODO, VJOURNAL or VCARD that isn't one occurrence of
// a series: where its BEGIN and END are, and its properties.
fn main_component(lines: &[String]) -> Option<(usize, usize, Vec<Prop>)> {
    let mut i = 0;
    while i < lines.len() {
        let upper = lines[i].to_ascii_uppercase();
        let Some(kind) = upper
            .strip_prefix("BEGIN:")
            .filter(|k| MAIN.contains(&k.trim()))
            .map(|k| k.trim().to_owned())
        else {
            i += 1;
            continue;
        };
        let start = i;
        let mut props = Vec::new();
        let mut j = i + 1;
        let mut end = None;
        while j < lines.len() {
            let line = &lines[j];
            let up = line.to_ascii_uppercase();
            if up.trim() == format!("END:{kind}") {
                end = Some(j);
                break;
            }
            if let Some(sub) = up.strip_prefix("BEGIN:") {
                let sub = sub.trim().to_owned();
                let mut block = vec![line.clone()];
                let mut depth = 1;
                j += 1;
                while j < lines.len() && depth > 0 {
                    let u = lines[j].to_ascii_uppercase();
                    if u.starts_with("BEGIN:") {
                        depth += 1;
                    } else if u.starts_with("END:") {
                        depth -= 1;
                    }
                    block.push(lines[j].clone());
                    j += 1;
                }
                props.push(Prop {
                    name: sub,
                    lines: block,
                });
                continue;
            }
            if !line.is_empty() {
                props.push(Prop {
                    name: name_of(line),
                    lines: vec![line.clone()],
                });
            }
            j += 1;
        }
        let end = end?;
        if props.iter().any(|p| p.name == "RECURRENCE-ID") {
            i = end + 1;
            continue;
        }
        return Some((start, end, props));
    }
    None
}

pub(super) fn kept_aside(text: &str) -> Vec<Prop> {
    let lines = unfold(text);
    let Some((_, _, props)) = main_component(&lines) else {
        return Vec::new();
    };
    let mut total = 0;
    let mut out = Vec::new();
    for p in props {
        if CORE.contains(&p.name.as_str()) {
            continue;
        }
        let size: usize = p.lines.iter().map(|l| l.len() + 2).sum();
        if size > MOST_PROPERTY_BYTES || total + size > MOST_BYTES {
            continue;
        }
        total += size;
        out.push(p);
    }
    out
}

fn names(lines: &[String]) -> HashSet<String> {
    main_component(lines)
        .map(|(_, _, props)| props.into_iter().map(|p| p.name).collect())
        .unwrap_or_default()
}

pub(super) fn merged(served: &str, etag: &str, overlay: &Overlay) -> (String, Overlay) {
    let lines = unfold(served);
    let held = names(&lines);
    let mut now = overlay.clone();
    if etag != overlay.written {
        now.props.retain(|p| !held.contains(&p.name));
    }
    let added: Vec<&Prop> = now
        .props
        .iter()
        .filter(|p| !held.contains(&p.name))
        .collect();
    let Some((_, end, _)) = main_component(&lines).filter(|_| !added.is_empty()) else {
        return (served.to_owned(), now);
    };
    let mut out = String::with_capacity(served.len() + 256);
    for (i, line) in lines.iter().enumerate() {
        if i == end {
            for p in &added {
                for l in &p.lines {
                    out.push_str(&fold(l));
                }
            }
        }
        out.push_str(&fold(line));
    }
    (out, now)
}

fn key(collection: &str) -> String {
    format!("{KEY}@{collection}")
}

pub(super) fn load(store: &Store, collection: &str) -> BTreeMap<String, Overlay> {
    store
        .preference(&key(collection))
        .and_then(|j| serde_json::from_str::<Vec<Overlay>>(&j).ok())
        .unwrap_or_default()
        .into_iter()
        .map(|o| (o.uid.clone(), o))
        .collect()
}

pub(super) fn save(
    store: &Store,
    collection: &str,
    overlays: &BTreeMap<String, Overlay>,
) -> anyhow::Result<()> {
    if overlays.is_empty() {
        return store.remove_preference(&key(collection));
    }
    let list: Vec<&Overlay> = overlays.values().collect();
    store.set_preference(&key(collection), &serde_json::to_string(&list)?)
}

/// None forgets the item's overlay.
pub(super) fn put(
    store: &Store,
    collection: &str,
    uid: &str,
    overlay: Option<Overlay>,
) -> anyhow::Result<()> {
    let mut all = load(store, collection);
    let before = all.len();
    let had = all.remove(uid).is_some();
    match overlay.filter(|o| !o.props.is_empty()) {
        Some(o) if all.len() < MOST_ITEMS => {
            all.insert(uid.to_owned(), o);
        }
        _ if !had && all.len() == before => return Ok(()),
        _ => {}
    }
    save(store, collection, &all)
}
