//! A card's further properties as JSContact (RFC 9553) has them, by RFC
//! 9555's mapping: labels as `contexts`, `features` and `pref`, names in
//! other languages as `localizations`, KEY as `cryptoKeys`, LOGO and SOUND
//! as `media`, CATEGORIES as `keywords`, ROLE as a `titles` role, GEO and
//! TZ as an address's `coordinates` and `timeZone`, LANG as
//! `preferredLanguages`, FBURL and CALURI as `calendars`, CALADRURI as
//! `schedulingAddresses`, RFC 6715's as `personalInfo` and `directories`,
//! GENDER (which JSContact lacks) in `vCardProps`, and JSPROP as the
//! vendor properties themselves (`example.com:name`).
use crate::sync::carddav::{Card, fields};
use serde_json::{Map, Value, json};

/// The most vendor properties read from a card, and the longest JSON
/// text of one.
const MOST_VENDOR: usize = 64;
const LONGEST_VENDOR: usize = 16 * 1024;

fn entries(v: &Value) -> impl Iterator<Item = (&String, &Value)> {
    v.as_object().into_iter().flatten()
}

fn string(v: &Value) -> String {
    v.as_str().unwrap_or_default().trim().to_owned()
}

/// An email's, phone's or address's labels (`Card`'s form) from its
/// entry.
pub(super) fn labels_of(e: &Value) -> String {
    let mut types: Vec<&str> = Vec::new();
    for (k, on) in entries(&e["contexts"]) {
        if on.as_bool() == Some(true) {
            match k.as_str() {
                "work" => types.push("work"),
                "private" => types.push("home"),
                _ => {}
            }
        }
    }
    for (k, on) in entries(&e["features"]) {
        if on.as_bool() == Some(true) {
            match k.as_str() {
                "mobile" => types.push("cell"),
                "fax" => types.push("fax"),
                "pager" => types.push("pager"),
                "text" => types.push("text"),
                "video" => types.push("video"),
                "textphone" => types.push("textphone"),
                _ => {}
            }
        }
    }
    if e["pref"].as_u64() == Some(1) {
        types.push("pref");
    }
    fields::normalize_types(&types.join(","))
}

/// `e` with `types` (`Card`'s labels) as its contexts, features and
/// pref; contexts and features JSContact has that vCard doesn't stay.
pub(super) fn with_labels(mut e: Value, types: &str) -> Value {
    let has = |t: &str| fields::has_type(types, t);
    let Some(o) = e.as_object_mut() else {
        return e;
    };
    let mut contexts: Map<String, Value> = o
        .get("contexts")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    contexts.retain(|k, _| k != "work" && k != "private");
    if has("work") {
        contexts.insert("work".into(), json!(true));
    }
    if has("home") {
        contexts.insert("private".into(), json!(true));
    }
    let mut features: Map<String, Value> = o
        .get("features")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    for (vcard, js) in [
        ("cell", "mobile"),
        ("fax", "fax"),
        ("pager", "pager"),
        ("text", "text"),
        ("video", "video"),
        ("textphone", "textphone"),
    ] {
        features.remove(js);
        if has(vcard) {
            features.insert(js.into(), json!(true));
        }
    }
    // Features are a phone's alone (RFC 9553 §2.3.3).
    let phone = o.get("@type").and_then(Value::as_str) == Some("Phone");
    for (key, map) in [("contexts", contexts), ("features", features)] {
        if map.is_empty() || (key == "features" && !phone) {
            o.remove(key);
        } else {
            o.insert(key.into(), Value::Object(map));
        }
    }
    if has("pref") {
        o.insert("pref".into(), json!(1));
    } else if o.get("pref").and_then(Value::as_u64) == Some(1) {
        o.remove("pref");
    }
    e
}

/// Each value of a card's `key` (`emails`, `phones`, `addresses`), as
/// `value` reads it, with its labels where it has some.
fn typed(v: &Value, key: &str, value: impl Fn(&Value) -> Option<String>) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (_, e) in entries(&v[key]) {
        let Some(value) = value(e) else { continue };
        let types = labels_of(e);
        if !value.is_empty() && !types.is_empty() && !out.iter().any(|(v, _)| *v == value) {
            out.push((value, types));
        }
    }
    out
}

/// An EXPERTISE level as JSContact's (RFC 9555 §2.6), and back.
fn level_to_js(property: &str, level: &str) -> Option<&'static str> {
    Some(match (property, level) {
        ("EXPERTISE", "beginner") | (_, "low") => "low",
        ("EXPERTISE", "average") | (_, "medium") => "medium",
        ("EXPERTISE", "expert") | (_, "high") => "high",
        _ => return None,
    })
}
fn level_from_js(kind: &str, level: &str) -> String {
    match (kind, level) {
        ("expertise", "low") => "beginner",
        ("expertise", "medium") => "average",
        ("expertise", "high") => "expert",
        (_, l @ ("low" | "medium" | "high")) => l,
        _ => "",
    }
    .to_owned()
}

/// Fills `card`'s further properties from JSContact `v`. `address`
/// reads an address entry as `from_jscontact` lists it.
pub(super) fn read(v: &Value, card: &mut Card, address: impl Fn(&Value) -> Option<String>) {
    card.email_types = typed(v, "emails", |e| Some(string(&e["address"])));
    card.phone_types = typed(v, "phones", |e| {
        Some(string(&e["number"]).trim_start_matches("tel:").to_owned())
    });
    card.address_types = typed(v, "addresses", &address);
    card.alt_names = entries(&v["localizations"])
        .filter_map(|(lang, patch)| {
            let name = patch["name/full"]
                .as_str()
                .or_else(|| patch["name"]["full"].as_str())?
                .trim()
                .to_owned();
            let lang = fields::language_tag(lang)?;
            (!name.is_empty()).then_some((lang, name))
        })
        .collect();
    card.keys = entries(&v["cryptoKeys"])
        .map(|(_, k)| string(&k["uri"]))
        .filter(|u| !u.is_empty())
        .collect();
    let media = |kind: &str| {
        entries(&v["media"])
            .find(|(_, m)| m["kind"].as_str() == Some(kind))
            .map(|(_, m)| string(&m["uri"]))
            .unwrap_or_default()
    };
    card.logo = media("logo");
    card.sound = media("sound");
    card.categories = entries(&v["keywords"])
        .filter(|(_, on)| on.as_bool() == Some(true))
        .map(|(k, _)| k.clone())
        .collect();
    card.role = entries(&v["titles"])
        .find(|(_, t)| t["kind"].as_str() == Some("role"))
        .map(|(_, t)| string(&t["name"]))
        .unwrap_or_default();
    for (_, a) in entries(&v["addresses"]) {
        if card.geo.is_empty()
            && let Some(geo) = a["coordinates"].as_str().and_then(fields::geo_uri)
        {
            card.geo = geo;
        }
        if card.tz.is_empty() {
            card.tz = string(&a["timeZone"]);
        }
    }
    let mut langs: Vec<(u64, String)> = entries(&v["preferredLanguages"])
        .filter_map(|(_, l)| {
            Some((
                l["pref"].as_u64().unwrap_or(100),
                fields::language_tag(l["language"].as_str()?)?,
            ))
        })
        .collect();
    langs.sort_by_key(|(pref, _)| *pref);
    card.langs = langs.into_iter().map(|(_, l)| l).collect();
    let calendars = |kind: &str| {
        entries(&v["calendars"])
            .filter(|(_, c)| c["kind"].as_str() == Some(kind))
            .map(|(_, c)| string(&c["uri"]))
            .filter(|u| !u.is_empty())
            .collect::<Vec<_>>()
    };
    card.cal_uris = calendars("calendar");
    card.fb_urls = calendars("freeBusy");
    card.cal_adr_uris = entries(&v["schedulingAddresses"])
        .map(|(_, a)| string(&a["uri"]))
        .filter(|u| !u.is_empty())
        .collect();
    let info = |kind: &str| {
        entries(&v["personalInfo"])
            .filter(|(_, i)| i["kind"].as_str() == Some(kind))
            .map(|(_, i)| {
                (
                    level_from_js(kind, i["level"].as_str().unwrap_or_default()),
                    string(&i["value"]),
                )
            })
            .filter(|(_, t)| !t.is_empty())
            .collect::<Vec<_>>()
    };
    card.expertise = info("expertise");
    card.hobbies = info("hobby");
    card.interests = info("interest");
    card.org_directories = entries(&v["directories"])
        .filter(|(_, d)| d["kind"].as_str() == Some("directory"))
        .map(|(_, d)| string(&d["uri"]))
        .filter(|u| !u.is_empty())
        .collect();
    if let Some(gender) = v["vCardProps"].as_array().into_iter().flatten().find(|p| {
        p[0].as_str()
            .is_some_and(|n| n.eq_ignore_ascii_case("gender"))
    }) {
        let parts: Vec<String> = match &gender[3] {
            Value::Array(a) => a.iter().map(string).collect(),
            other => vec![string(other)],
        };
        let sex = parts
            .first()
            .cloned()
            .unwrap_or_default()
            .to_ascii_uppercase();
        card.gender = if matches!(sex.as_str(), "M" | "F" | "O" | "N" | "U") {
            sex
        } else {
            String::new()
        };
        card.gender_identity = parts.get(1).cloned().unwrap_or_default();
    }
    card.js_props = entries(v)
        .filter(|(k, _)| k.contains(':'))
        .take(MOST_VENDOR)
        .map(|(k, value)| (k.clone(), value.to_string()))
        .filter(|(_, text)| text.len() <= LONGEST_VENDOR)
        .collect();
    card.model = fields::MODEL;
}

/// `list` as a JSContact map (`prefix` and a number as each id), else
/// null to take it off.
fn map_of(prefix: &str, list: impl IntoIterator<Item = Value>) -> Value {
    let map: Map<String, Value> = list
        .into_iter()
        .enumerate()
        .map(|(i, v)| (format!("{prefix}{}", i + 1), v))
        .collect();
    if map.is_empty() {
        Value::Null
    } else {
        Value::Object(map)
    }
}

/// `before`'s map `key` with the entries `drop` names taken out and
/// `add` put in; null where nothing is left.
fn replaced(
    before: Option<&Value>,
    key: &str,
    drop: impl Fn(&Value) -> bool,
    add: Vec<(String, Value)>,
) -> Value {
    let mut all: Map<String, Value> = before
        .and_then(|b| b[key].as_object().cloned())
        .unwrap_or_default();
    all.retain(|_, e| !drop(e));
    all.extend(add);
    if all.is_empty() {
        Value::Null
    } else {
        Value::Object(all)
    }
}

/// Writes what changed of `card`'s further properties, from `old` (the
/// card read from `before`), into patch `p`.
pub(super) fn write(card: &Card, old: &Card, before: Option<&Value>, p: &mut Map<String, Value>) {
    if old.alt_names != card.alt_names {
        let mut all: Map<String, Value> = before
            .and_then(|b| b["localizations"].as_object().cloned())
            .unwrap_or_default();
        for patch in all.values_mut() {
            if let Some(o) = patch.as_object_mut() {
                o.remove("name/full");
                o.remove("name");
            }
        }
        for (lang, name) in &card.alt_names {
            let Some(lang) = fields::language_tag(lang) else {
                continue;
            };
            let entry = all.entry(lang).or_insert_with(|| json!({}));
            entry["name"] = json!({ "@type": "Name", "full": name });
        }
        all.retain(|_, patch| patch.as_object().is_some_and(|o| !o.is_empty()));
        p.insert(
            "localizations".into(),
            if all.is_empty() {
                Value::Null
            } else {
                Value::Object(all)
            },
        );
    }
    if old.keys != card.keys {
        p.insert(
            "cryptoKeys".into(),
            map_of(
                "k",
                card.keys.iter().map(|k| {
                    let mut e = json!({ "@type": "CryptoKey", "uri": k });
                    if let Some(media) = fields::data_media_type(k) {
                        e["mediaType"] = json!(media);
                    }
                    e
                }),
            ),
        );
    }
    if old.logo != card.logo || old.sound != card.sound {
        // The photo is `to_jscontact`'s; logos and sounds are these.
        let base = p.get("media").cloned().map(|m| json!({ "media": m }));
        let before_media = base.as_ref().or(before);
        let mut add = Vec::new();
        for (kind, uri) in [("logo", &card.logo), ("sound", &card.sound)] {
            if !uri.is_empty() {
                add.push((
                    kind.to_owned(),
                    json!({ "@type": "Media", "kind": kind, "uri": uri }),
                ));
            }
        }
        let media = replaced(
            before_media,
            "media",
            |m| matches!(m["kind"].as_str(), Some("logo" | "sound")),
            add,
        );
        p.insert("media".into(), media);
    }
    if old.categories != card.categories {
        let keywords: Map<String, Value> = card
            .categories
            .iter()
            .map(|c| (c.clone(), json!(true)))
            .collect();
        p.insert(
            "keywords".into(),
            if keywords.is_empty() {
                Value::Null
            } else {
                Value::Object(keywords)
            },
        );
    }
    if old.role != card.role {
        let add = if card.role.is_empty() {
            Vec::new()
        } else {
            vec![(
                "role".to_owned(),
                json!({ "@type": "Title", "kind": "role", "name": card.role }),
            )]
        };
        p.insert(
            "titles".into(),
            replaced(
                before,
                "titles",
                |t| t["kind"].as_str() == Some("role"),
                add,
            ),
        );
    }
    if old.geo != card.geo || old.tz != card.tz {
        // On the address that has them, else one of their own.
        let mut all: Map<String, Value> = p
            .get("addresses")
            .and_then(Value::as_object)
            .cloned()
            .or_else(|| before.and_then(|b| b["addresses"].as_object().cloned()))
            .unwrap_or_default();
        for (field, value) in [("coordinates", &card.geo), ("timeZone", &card.tz)] {
            let holder = all
                .iter()
                .find(|(_, a)| a.get(field).is_some())
                .map(|(k, _)| k.clone());
            match (value.is_empty(), holder) {
                (true, Some(k)) => {
                    if let Some(o) = all.get_mut(&k).and_then(Value::as_object_mut) {
                        o.remove(field);
                    }
                }
                (true, None) => {}
                (false, Some(k)) => all[&k][field] = json!(value),
                (false, None) => {
                    let entry = all
                        .entry("where".to_owned())
                        .or_insert_with(|| json!({ "@type": "Address" }));
                    entry[field] = json!(value);
                }
            }
        }
        // An address left with nothing but its type goes.
        all.retain(|_, a| {
            a.as_object()
                .is_some_and(|o| o.keys().any(|k| k != "@type"))
        });
        p.insert(
            "addresses".into(),
            if all.is_empty() {
                Value::Null
            } else {
                Value::Object(all)
            },
        );
    }
    if old.langs != card.langs {
        p.insert(
            "preferredLanguages".into(),
            map_of(
                "l",
                card.langs
                    .iter()
                    .enumerate()
                    .map(|(i, l)| json!({ "@type": "LanguagePref", "language": l, "pref": i + 1 })),
            ),
        );
    }
    if old.cal_uris != card.cal_uris || old.fb_urls != card.fb_urls {
        let list = card
            .cal_uris
            .iter()
            .map(|u| json!({ "@type": "Calendar", "kind": "calendar", "uri": u }))
            .chain(
                card.fb_urls
                    .iter()
                    .map(|u| json!({ "@type": "Calendar", "kind": "freeBusy", "uri": u })),
            );
        p.insert("calendars".into(), map_of("c", list));
    }
    if old.cal_adr_uris != card.cal_adr_uris {
        p.insert(
            "schedulingAddresses".into(),
            map_of(
                "s",
                card.cal_adr_uris
                    .iter()
                    .map(|u| json!({ "@type": "SchedulingAddress", "uri": u })),
            ),
        );
    }
    if old.expertise != card.expertise
        || old.hobbies != card.hobbies
        || old.interests != card.interests
    {
        let mut list = Vec::new();
        for (property, kind, entries) in [
            ("EXPERTISE", "expertise", &card.expertise),
            ("HOBBY", "hobby", &card.hobbies),
            ("INTEREST", "interest", &card.interests),
        ] {
            for (level, text) in entries {
                let mut e = json!({ "@type": "PersonalInfo", "kind": kind, "value": text });
                if let Some(l) = level_to_js(property, level) {
                    e["level"] = json!(l);
                }
                list.push(e);
            }
        }
        p.insert("personalInfo".into(), map_of("i", list));
    }
    if old.org_directories != card.org_directories {
        let add = card
            .org_directories
            .iter()
            .enumerate()
            .map(|(i, u)| {
                (
                    format!("d{}", i + 1),
                    json!({ "@type": "Directory", "kind": "directory", "uri": u }),
                )
            })
            .collect();
        p.insert(
            "directories".into(),
            replaced(
                before,
                "directories",
                |d| d["kind"].as_str() == Some("directory"),
                add,
            ),
        );
    }
    if old.gender != card.gender || old.gender_identity != card.gender_identity {
        let mut props: Vec<Value> = before
            .and_then(|b| b["vCardProps"].as_array().cloned())
            .unwrap_or_default();
        props.retain(|p| {
            !p[0]
                .as_str()
                .is_some_and(|n| n.eq_ignore_ascii_case("gender"))
        });
        if !card.gender.is_empty() || !card.gender_identity.is_empty() {
            props.push(json!([
                "gender",
                {},
                "text",
                [card.gender, card.gender_identity]
            ]));
        }
        p.insert(
            "vCardProps".into(),
            if props.is_empty() {
                Value::Null
            } else {
                Value::Array(props)
            },
        );
    }
    if old.js_props != card.js_props {
        for (pointer, _) in &old.js_props {
            if !card.js_props.iter().any(|(q, _)| q == pointer) {
                p.insert(pointer.clone(), Value::Null);
            }
        }
        for (pointer, text) in &card.js_props {
            // Only vendor properties: JSPROP never overrides what
            // JSContact itself defines.
            if !pointer.contains(':') || old.js_props.iter().any(|(q, t)| q == pointer && t == text)
            {
                continue;
            }
            let value = serde_json::from_str(text).unwrap_or_else(|_| json!(text));
            if before.is_none() && pointer.contains('/') {
                // A new card has no patch paths: its objects are made.
                set_pointer(p, pointer, value);
            } else {
                p.insert(pointer.clone(), value);
            }
        }
    }
}

/// Sets `value` at JSON pointer `pointer` (without its first `/`) in
/// `map`, making the objects on its way.
fn set_pointer(map: &mut Map<String, Value>, pointer: &str, value: Value) {
    let segments: Vec<String> = pointer
        .split('/')
        .map(|s| s.replace("~1", "/").replace("~0", "~"))
        .collect();
    let Some((last, path)) = segments.split_last() else {
        return;
    };
    let mut at = map;
    for segment in path {
        let next = at.entry(segment.clone()).or_insert_with(|| json!({}));
        if !next.is_object() {
            *next = json!({});
        }
        let Some(o) = next.as_object_mut() else {
            return;
        };
        at = o;
    }
    at.insert(last.clone(), value);
}

#[cfg(test)]
#[path = "card_fields_tests.rs"]
mod tests;
