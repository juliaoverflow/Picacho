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
    let title = |role: bool| {
        entries(&v["titles"])
            .find(|(_, t)| (t["kind"].as_str() == Some("role")) == role)
            .map(|(_, t)| string(&t["name"]))
            .unwrap_or_default()
    };
    card.title = title(false);
    card.role = title(true);
    let by_pref = |key: &str, field: &str, mine: &dyn Fn(&Value) -> bool| {
        let mut list: Vec<(u64, String)> = entries(&v[key])
            .filter(|(_, e)| mine(e))
            .map(|(_, e)| (e["pref"].as_u64().unwrap_or(101), string(&e[field])))
            .filter(|(_, value)| !value.is_empty())
            .collect();
        list.sort_by_key(|(pref, _)| *pref);
        list.into_iter().map(|(_, value)| value).collect::<Vec<_>>()
    };
    card.nicknames = by_pref("nicknames", "name", &|_| true);
    card.urls = by_pref("links", "uri", &is_page);
    card.impps = by_pref("onlineServices", "uri", &is_chat);
    card.anniversary = entries(&v["anniversaries"])
        .find(|(_, a)| a["kind"].as_str() == Some("wedding"))
        .and_then(|(_, a)| date_text(&a["date"]))
        .unwrap_or_default();
    card.related = entries(&v["relatedTo"])
        .map(|(who, r)| {
            let how = entries(&r["relation"])
                .find(|(_, on)| on.as_bool() == Some(true))
                .map(|(how, _)| how.clone())
                .unwrap_or_default();
            (how, who.clone())
        })
        .collect();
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

/// A web page (vCard's URL) among a card's `links`: those of a kind
/// (`contact`) are others.
fn is_page(l: &Value) -> bool {
    l["kind"].is_null()
}

/// Where to write to someone (vCard's CONTACT-URI) among a card's `links`.
fn is_contact(l: &Value) -> bool {
    l["kind"].as_str() == Some("contact")
}

/// A chat address (vCard's IMPP) among a card's `onlineServices`, as RFC
/// 9555 §2.3.18 marks them; the others are social profiles.
pub(super) fn is_chat(o: &Value) -> bool {
    o["vCardName"]
        .as_str()
        .is_some_and(|n| n.eq_ignore_ascii_case("impp"))
}

/// An anniversary's date as `Card` writes them (`2015-06-07`, `--06-07`).
fn date_text(d: &Value) -> Option<String> {
    if let Some(utc) = d["utc"].as_str() {
        return Some(utc.split('T').next().unwrap_or(utc).to_owned());
    }
    let (month, day) = (d["month"].as_u64()?, d["day"].as_u64()?);
    Some(match d["year"].as_u64() {
        Some(year) => format!("{year:04}-{month:02}-{day:02}"),
        None => format!("--{month:02}-{day:02}"),
    })
}

/// `date_text` back; `None` where it isn't such a date.
fn date_of(text: &str) -> Option<Value> {
    let (year, rest) = match text.strip_prefix("--") {
        Some(rest) => (None, rest),
        None => {
            let (year, rest) = text.split_once('-')?;
            (Some(year.parse::<u64>().ok()?), rest)
        }
    };
    let (month, day) = rest.split_once('-')?;
    let within =
        |text: &str, most: u64| text.parse::<u64>().ok().filter(|n| (1..=most).contains(n));
    let mut date =
        json!({ "@type": "PartialDate", "month": within(month, 12)?, "day": within(day, 31)? });
    if let Some(year) = year {
        date["year"] = json!(year);
    }
    Some(date)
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

/// The map `key` as `p` has it by now, else as it was `before`.
fn written(p: &Map<String, Value>, before: Option<&Value>, key: &str) -> Map<String, Value> {
    match p.get(key) {
        Some(now) => now.as_object().cloned().unwrap_or_default(),
        None => before
            .and_then(|b| b[key].as_object().cloned())
            .unwrap_or_default(),
    }
}

fn or_null(map: Map<String, Value>) -> Value {
    if map.is_empty() {
        Value::Null
    } else {
        Value::Object(map)
    }
}

/// An id with `prefix` that no entry of `all` has.
fn free_id(all: &Map<String, Value>, prefix: &str) -> String {
    (1..=all.len() + 1)
        .map(|n| format!("{prefix}{n}"))
        .find(|id| !all.contains_key(id))
        .unwrap_or_default()
}

/// Puts `list` in the place of the entries of `all` that are `mine`. One
/// that was there (`same`) keeps its id, and what else it says: its label,
/// its contexts. Ids are the server's, so a new entry takes none in use.
fn put_list(
    all: &mut Map<String, Value>,
    prefix: &str,
    mine: impl Fn(&Value) -> bool,
    same: impl Fn(&Value, &Value) -> bool,
    list: impl IntoIterator<Item = Value>,
) {
    let mut was: Vec<(String, Value)> = all
        .iter()
        .filter(|(_, e)| mine(e))
        .map(|(k, e)| (k.clone(), e.clone()))
        .collect();
    let mut kept = Vec::new();
    for new in list {
        let (id, mut entry) = match was.iter().position(|(_, e)| same(e, &new)) {
            Some(at) => was.remove(at),
            None => {
                let id = free_id(all, prefix);
                all.insert(id.clone(), Value::Null);
                (id, json!({}))
            }
        };
        for (k, v) in entries(&new) {
            entry[k.as_str()] = v.clone();
        }
        kept.push((id, entry));
    }
    for (id, _) in was {
        all.remove(&id);
    }
    all.extend(kept);
}

/// Social profiles; chat addresses are `write`'s.
pub(super) fn write_social(card: &Card, before: Option<&Value>, p: &mut Map<String, Value>) {
    let value = |o: &Value| {
        o["uri"]
            .as_str()
            .or(o["user"].as_str())
            .map(|v| v.trim().to_owned())
    };
    let made = card.social.iter().map(|(service, value)| {
        let mut o = json!({ "@type": "OnlineService" });
        if !service.is_empty() {
            o["service"] = json!(service);
        }
        o[if value.contains(':') { "uri" } else { "user" }] = json!(value);
        o
    });
    let mut all = written(p, before, "onlineServices");
    put_list(
        &mut all,
        "s",
        |o| !is_chat(o),
        |a, b| a["service"] == b["service"] && value(a) == value(b),
        made,
    );
    p.insert("onlineServices".into(), or_null(all));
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
    if old.title != card.title {
        // The first one, which is the one shown; others stay.
        let mut all = written(p, before, "titles");
        let key = all
            .iter()
            .find(|(_, t)| t["kind"].as_str() != Some("role"))
            .map(|(k, _)| k.clone());
        if card.title.is_empty() {
            all.retain(|k, _| Some(k) != key.as_ref());
        } else {
            let key = key.unwrap_or_else(|| free_id(&all, "t"));
            let entry = all
                .entry(key)
                .or_insert_with(|| json!({ "@type": "Title", "kind": "title" }));
            entry["name"] = json!(card.title);
        }
        p.insert("titles".into(), or_null(all));
    }
    if old.nicknames != card.nicknames {
        let mut all = written(p, before, "nicknames");
        let made = card
            .nicknames
            .iter()
            .enumerate()
            .map(|(i, n)| json!({ "@type": "Nickname", "name": n, "pref": i + 1 }));
        put_list(
            &mut all,
            "n",
            |_| true,
            |a, b| string(&a["name"]) == string(&b["name"]),
            made,
        );
        p.insert("nicknames".into(), or_null(all));
    }
    for (key, prefix, was, is, mine, made) in [
        (
            "links",
            "u",
            &old.urls,
            &card.urls,
            is_page as fn(&Value) -> bool,
            json!({ "@type": "Link" }),
        ),
        (
            "links",
            "c",
            &old.contact_uris,
            &card.contact_uris,
            is_contact,
            json!({ "@type": "Link", "kind": "contact" }),
        ),
        (
            "onlineServices",
            "i",
            &old.impps,
            &card.impps,
            is_chat,
            json!({ "@type": "OnlineService", "vCardName": "impp" }),
        ),
    ] {
        if was == is {
            continue;
        }
        let mut all = written(p, before, key);
        let list = is.iter().enumerate().map(|(i, uri)| {
            let mut entry = made.clone();
            entry["uri"] = json!(uri);
            entry["pref"] = json!(i + 1);
            entry
        });
        put_list(
            &mut all,
            prefix,
            mine,
            |a, b| string(&a["uri"]) == string(&b["uri"]),
            list,
        );
        p.insert(key.into(), or_null(all));
    }
    if old.anniversary != card.anniversary {
        let mut all = written(p, before, "anniversaries");
        let key = all
            .iter()
            .find(|(_, a)| a["kind"].as_str() == Some("wedding"))
            .map(|(k, _)| k.clone());
        match date_of(&card.anniversary) {
            Some(date) => {
                let key = key.unwrap_or_else(|| free_id(&all, "w"));
                let entry = all
                    .entry(key)
                    .or_insert_with(|| json!({ "@type": "Anniversary", "kind": "wedding" }));
                entry["date"] = date;
            }
            None if card.anniversary.trim().is_empty() => {
                all.retain(|k, _| Some(k) != key.as_ref());
            }
            // Not a date: what the server has is better than nothing.
            None => {}
        }
        p.insert("anniversaries".into(), or_null(all));
    }
    if old.related != card.related {
        let was = written(p, before, "relatedTo");
        let related: Map<String, Value> = card
            .related
            .iter()
            .map(|(how, who)| {
                // `read` takes one relation of each; the others stay.
                if old.related.contains(&(how.clone(), who.clone()))
                    && let Some(kept) = was.get(who)
                {
                    return (who.clone(), kept.clone());
                }
                let relation = if how.is_empty() {
                    json!({})
                } else {
                    json!({ how.to_ascii_lowercase(): true })
                };
                (
                    who.clone(),
                    json!({ "@type": "Relation", "relation": relation }),
                )
            })
            .collect();
        p.insert("relatedTo".into(), or_null(related));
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
