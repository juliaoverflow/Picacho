//! iCalendar and vCard in their JSON and XML forms: jCal (RFC 7265),
//! jCard (RFC 7095), xCal (RFC 6321) and xCard (RFC 6351).
//!
//! Each is the same data as the text form, property for property, with
//! values typed (a date-time is `2026-11-24T09:00:00Z`, a repeat rule an
//! object, a structured name an array). Picacho keeps everything as text;
//! these turn a server's JSON or XML into text when it is read and back
//! when it is written, for calendars and address books that take only
//! those (CalDAV's `supported-calendar-data`, RFC 4791 §5.2.4; CardDAV's
//! `supported-address-data`, RFC 6352 §6.2.2).
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};

pub const JCAL_TYPE: &str = "application/calendar+json";
pub const XCAL_TYPE: &str = "application/calendar+xml";
pub const JCARD_TYPE: &str = "application/vcard+json";
pub const XCARD_TYPE: &str = "application/vcard+xml";
const XCAL_NS: &str = "urn:ietf:params:xml:ns:icalendar-2.0";
const XCARD_NS: &str = "urn:ietf:params:xml:ns:vcard-4.0";

/// Which vocabulary: their properties' default value types differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Calendar,
    Card,
}

/// A content line, parsed: group (vCard), name, parameters (each with its
/// values) and value as written.
#[derive(Clone, Debug, Default, PartialEq)]
struct Line {
    group: String,
    name: String,
    params: Vec<(String, Vec<String>)>,
    value: String,
}

/// A component (VCALENDAR, VEVENT, VCARD…) and what's in it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Component {
    name: String,
    properties: Vec<Line>,
    components: Vec<Component>,
}

fn unfold(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if let Some(rest) = line.strip_prefix([' ', '\t'])
            && let Some(last) = lines.last_mut()
        {
            last.push_str(rest);
        } else if !line.trim().is_empty() {
            lines.push(line.to_owned());
        }
    }
    lines
}

/// RFC 6868: `^n`, `^^` and `^'` in a parameter value.
fn caret_decode(v: &str) -> String {
    let mut out = String::new();
    let mut chars = v.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '^' {
            match chars.peek() {
                Some('n') => {
                    chars.next();
                    out.push('\n');
                }
                Some('^') => {
                    chars.next();
                    out.push('^');
                }
                Some('\'') => {
                    chars.next();
                    out.push('"');
                }
                _ => out.push('^'),
            }
        } else {
            out.push(c);
        }
    }
    out
}
fn caret_encode(v: &str) -> String {
    v.replace('^', "^^").replace('\n', "^n").replace('"', "^'")
}

fn parse_line(line: &str) -> Option<Line> {
    // Name (and group) up to the first ';' or ':'.
    let name_end = line.find([';', ':'])?;
    let (full_name, mut rest) = line.split_at(name_end);
    let (group, name) = match full_name.rsplit_once('.') {
        Some((g, n)) => (g.to_owned(), n.to_ascii_uppercase()),
        None => (String::new(), full_name.to_ascii_uppercase()),
    };
    let mut params = Vec::new();
    while let Some(after) = rest.strip_prefix(';') {
        // A parameter: name=value[,value…], values maybe quoted.
        let eq = after.find(['=', ';', ':'])?;
        let pname = after[..eq].to_ascii_uppercase();
        let mut values = Vec::new();
        let mut i = eq;
        if after[eq..].starts_with('=') {
            i = eq + 1;
            loop {
                let bytes = after.as_bytes();
                if bytes.get(i) == Some(&b'"') {
                    let close = after[i + 1..].find('"')? + i + 1;
                    values.push(caret_decode(&after[i + 1..close]));
                    i = close + 1;
                } else {
                    let end = after[i..]
                        .find([',', ';', ':'])
                        .map_or(after.len(), |e| e + i);
                    values.push(caret_decode(&after[i..end]));
                    i = end;
                }
                if after.as_bytes().get(i) == Some(&b',') {
                    i += 1;
                    continue;
                }
                break;
            }
        }
        params.push((pname, values));
        rest = &after[i..];
    }
    let value = rest.strip_prefix(':')?.to_owned();
    Some(Line {
        group,
        name,
        params,
        value,
    })
}

/// How deep components nest at most (a VCALENDAR's VEVENT's VALARM is
/// three): deeper data is malformed, rather than recursed into without
/// end as it's converted.
const MAX_DEPTH: usize = 32;

/// Whether `name` may be written as an XML element's name: a property's,
/// a parameter's, a component's or a recurrence rule part's, all of which
/// come from the data (RFC 5545 §3.1's names are letters, digits and
/// dashes). Anything else could close the element and open others.
fn xml_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn parse_text(text: &str) -> Result<Vec<Component>> {
    let mut stack: Vec<Component> = Vec::new();
    let mut top = Vec::new();
    for raw in unfold(text) {
        let Some(line) = parse_line(&raw) else {
            continue;
        };
        match line.name.as_str() {
            "BEGIN" if stack.len() >= MAX_DEPTH => bail!(t!("sync-jcal-the-data-is-malformed")),
            "BEGIN" => stack.push(Component {
                name: line.value.trim().to_ascii_uppercase(),
                ..Default::default()
            }),
            "END" => {
                let done = stack.pop().context(t!("sync-jcal-the-data-is-malformed"))?;
                match stack.last_mut() {
                    Some(parent) => parent.components.push(done),
                    None => top.push(done),
                }
            }
            _ => {
                if let Some(c) = stack.last_mut() {
                    c.properties.push(line);
                }
            }
        }
    }
    ensure!(stack.is_empty(), t!("sync-jcal-the-data-is-malformed"));
    Ok(top)
}

fn param_text(values: &[String]) -> String {
    values
        .iter()
        .map(|v| {
            if v.contains([';', ':', ',', '"', '\n', '^']) || v.is_empty() {
                format!("\"{}\"", caret_encode(v))
            } else {
                v.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn fold(line: &str) -> String {
    let mut out = String::new();
    let mut width = 0;
    for c in line.chars() {
        let n = c.len_utf8();
        if width + n > 75 {
            out.push_str("\r\n ");
            width = 1;
        }
        out.push(c);
        width += n;
    }
    out.push_str("\r\n");
    out
}

fn write_text(components: &[Component]) -> String {
    fn write(c: &Component, out: &mut String) {
        out.push_str(&fold(&format!("BEGIN:{}", c.name)));
        for p in &c.properties {
            let mut line = String::new();
            if !p.group.is_empty() {
                line.push_str(&p.group);
                line.push('.');
            }
            line.push_str(&p.name);
            for (k, v) in &p.params {
                line.push(';');
                line.push_str(k);
                if !v.is_empty() {
                    line.push('=');
                    line.push_str(&param_text(v));
                }
            }
            line.push(':');
            line.push_str(&p.value);
            out.push_str(&fold(&line));
        }
        for sub in &c.components {
            write(sub, out);
        }
        out.push_str(&fold(&format!("END:{}", c.name)));
    }
    let mut out = String::new();
    for c in components {
        write(c, &mut out);
    }
    out
}

/// A property's default value type (RFC 5545 §3.8, RFC 7986, RFC 9073,
/// RFC 9253, RFC 7953; RFC 6350 §6, RFC 6474, RFC 8605, RFC 9554), in
/// jCal's names; `unknown` for one not known (RFC 7265 §5).
fn default_type(kind: Kind, name: &str) -> &'static str {
    match kind {
        Kind::Calendar => match name {
            "DTSTART" | "DTEND" | "DUE" | "RECURRENCE-ID" | "EXDATE" | "RDATE" | "COMPLETED"
            | "CREATED" | "DTSTAMP" | "LAST-MODIFIED" | "ACKNOWLEDGED" => "date-time",
            // Series (draft-ietf-calext-icalendar-series §8).
            "SDATE" | "SXDATE" | "SERIES-ID" | "LAST-SERIES-ID" => "date-time",
            "SRULE" => "recur",
            // Polls (draft-ietf-calext-vpoll §5.4).
            "POLL-ITEM-ID" | "POLL-WINNER" | "RESPONSE" => "integer",
            "DURATION" | "TRIGGER" | "REFRESH-INTERVAL" => "duration",
            "PERCENT-COMPLETE" | "PRIORITY" | "REPEAT" | "SEQUENCE" => "integer",
            "GEO" => "float",
            "ATTENDEE" | "ORGANIZER" | "CALENDAR-ADDRESS" => "cal-address",
            "ATTACH" | "TZURL" | "URL" | "IMAGE" | "CONFERENCE" | "SOURCE" | "LINK" | "CONCEPT" => {
                "uri"
            }
            "TZOFFSETFROM" | "TZOFFSETTO" => "utc-offset",
            "RRULE" | "EXRULE" => "recur",
            "FREEBUSY" => "period",
            "REQUEST-STATUS" => "text",
            n if n.starts_with("X-") => "unknown",
            "CALSCALE" | "METHOD" | "PRODID" | "VERSION" | "CATEGORIES" | "CLASS" | "COMMENT"
            | "DESCRIPTION" | "LOCATION" | "RESOURCES" | "STATUS" | "SUMMARY" | "TRANSP"
            | "TZID" | "TZNAME" | "CONTACT" | "RELATED-TO" | "UID" | "ACTION" | "NAME"
            | "COLOR" | "BUSYTYPE" | "STYLED-DESCRIPTION" | "STRUCTURED-DATA" | "LOCATION-TYPE"
            | "PARTICIPANT-TYPE" | "RESOURCE-TYPE" | "REFID" | "PROXIMITY" | "TZID-ALIAS-OF"
            | "TZUNTIL" | "SERIES-UID" | "POLL-MODE" | "POLL-COMPLETION" | "POLL-PROPERTIES"
            | "ACCEPT-RESPONSE" => {
                if matches!(name, "TZUNTIL") {
                    "date-time"
                } else {
                    "text"
                }
            }
            _ => "unknown",
        },
        Kind::Card => match name {
            "BDAY" | "ANNIVERSARY" | "DEATHDATE" => "date-and-or-time",
            "REV" | "CREATED" => "timestamp",
            "SOURCE" | "PHOTO" | "IMPP" | "GEO" | "LOGO" | "MEMBER" | "SOUND" | "URL" | "FBURL"
            | "CALADRURI" | "CALURI" | "ORG-DIRECTORY" | "CONTACT-URI" | "SOCIALPROFILE"
            | "KEY" => "uri",
            "LANG" | "LANGUAGE" => "language-tag",
            "TZ" | "UID" => "text",
            n if n.starts_with("X-") => "unknown",
            "FN" | "N" | "NICKNAME" | "GENDER" | "ADR" | "EMAIL" | "TEL" | "TITLE" | "ROLE"
            | "ORG" | "CATEGORIES" | "NOTE" | "PRODID" | "VERSION" | "KIND" | "XML" | "RELATED"
            | "CLIENTPIDMAP" | "EXPERTISE" | "HOBBY" | "INTEREST" | "BIRTHPLACE" | "DEATHPLACE"
            | "GRAMGENDER" | "PRONOUNS" | "JSPROP" => "text",
            _ => "unknown",
        },
    }
}

/// Properties whose value is a list (commas), not one value.
fn multi_valued(kind: Kind, name: &str) -> bool {
    match kind {
        Kind::Calendar => matches!(
            name,
            "CATEGORIES"
                | "RESOURCES"
                | "EXDATE"
                | "RDATE"
                | "FREEBUSY"
                | "LOCATION-TYPE"
                | "SDATE"
                | "SXDATE"
        ),
        Kind::Card => matches!(
            name,
            "NICKNAME" | "CATEGORIES" | "EXPERTISE" | "HOBBY" | "INTEREST"
        ),
    }
}

/// Properties whose value is structured (semicolons) and how many parts
/// they have at least.
fn structured(kind: Kind, name: &str) -> Option<usize> {
    match (kind, name) {
        (Kind::Calendar, "REQUEST-STATUS") => Some(2),
        (Kind::Card, "N") => Some(5),
        (Kind::Card, "ADR") => Some(7),
        (Kind::Card, "ORG") => Some(1),
        (Kind::Card, "GENDER") => Some(1),
        (Kind::Card, "CLIENTPIDMAP") => Some(2),
        _ => None,
    }
}

/// Parameters whose values are a list in jCal (RFC 7265 §3.5.2, RFC
/// 7095 §3.4.1.2): written as arrays when there is more than one.
fn split_at(text: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            current.push(c);
            current.extend(chars.next());
        } else if c == sep {
            out.push(std::mem::take(&mut current));
        } else {
            current.push(c);
        }
    }
    out.push(current);
    out
}

fn unescape(v: &str) -> String {
    let mut out = String::new();
    let mut chars = v.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => out.push('\n'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}
fn escape(v: &str) -> String {
    v.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace("\r\n", "\\n")
        .replace('\n', "\\n")
}

/// A basic-format date or time as jCal writes it (extended format):
/// `20261124T090000Z` → `2026-11-24T09:00:00Z`, `--0412` → `--04-12`.
fn extended(v: &str) -> String {
    let v = v.trim();
    let (date, time) = match v.split_once('T') {
        Some((d, t)) => (d, Some(t)),
        None => (v, None),
    };
    let date_out = if date.contains('-') && !date.starts_with("--") && date.len() != 8 {
        date.to_owned()
    } else if date.len() == 8 && date.bytes().all(|b| b.is_ascii_digit()) {
        format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..])
    } else if let Some(md) = date
        .strip_prefix("--")
        .filter(|d| d.len() == 4 && !d.contains('-'))
    {
        format!("--{}-{}", &md[..2], &md[2..])
    } else if date.len() == 6 && date.bytes().all(|b| b.is_ascii_digit()) {
        // YYYYMM (vCard reduced precision): `YYYY-MM`.
        format!("{}-{}", &date[..4], &date[4..])
    } else {
        date.to_owned()
    };
    match time {
        Some(t) => {
            let (clock, zone) = match t.find(['Z', '+', '-']) {
                Some(i) => t.split_at(i),
                None => (t, ""),
            };
            let clock = if clock.contains(':') || clock.len() < 4 {
                clock.to_owned()
            } else {
                clock
                    .as_bytes()
                    .chunks(2)
                    .map(|c| String::from_utf8_lossy(c).into_owned())
                    .collect::<Vec<_>>()
                    .join(":")
            };
            let zone = if zone.len() == 5 && !zone.contains(':') {
                format!("{}:{}", &zone[..3], &zone[3..])
            } else {
                zone.to_owned()
            };
            if date_out.is_empty() {
                format!("T{clock}{zone}")
            } else {
                format!("{date_out}T{clock}{zone}")
            }
        }
        None => date_out,
    }
}
/// The other way: `2026-11-24T09:00:00Z` → `20261124T090000Z`; a
/// truncated vCard date's leading dashes stay (`--04-12` → `--0412`).
fn basic(v: &str) -> String {
    let v = v.trim();
    let (date, time) = match v.split_once('T') {
        Some((d, t)) => (d, Some(t)),
        None => (v, None),
    };
    let date_out = match date.strip_prefix("--") {
        Some(rest) => format!("--{}", rest.replace('-', "")),
        None => date.replace('-', ""),
    };
    match time {
        Some(t) => {
            let (clock, zone) = match t.find(['Z', '+', '-']) {
                Some(i) => t.split_at(i),
                None => (t, ""),
            };
            format!(
                "{date_out}T{}{}",
                clock.replace(':', ""),
                zone.replace(':', "")
            )
        }
        None => date_out,
    }
}

fn utc_offset_out(v: &str) -> String {
    let v = v.trim();
    if v.len() >= 5 && !v.contains(':') {
        let mut s = format!("{}:{}", &v[..3], &v[3..5]);
        if v.len() >= 7 {
            s.push(':');
            s.push_str(&v[5..7]);
        }
        s
    } else {
        v.to_owned()
    }
}

/// The value type a line has: its VALUE parameter, else the default.
fn value_type(kind: Kind, line: &Line) -> String {
    line.params
        .iter()
        .find(|(k, _)| k == "VALUE")
        .and_then(|(_, v)| v.first())
        .map(|v| v.to_ascii_lowercase())
        .unwrap_or_else(|| default_type(kind, &line.name).to_owned())
}

/// RECUR parts a jCal object holds as numbers.
const RECUR_NUMBERS: [&str; 9] = [
    "count",
    "interval",
    "bysecond",
    "byminute",
    "byhour",
    "bymonthday",
    "byyearday",
    "byweekno",
    "bysetpos",
];

fn recur_to_json(v: &str) -> Value {
    let mut out = serde_json::Map::new();
    for part in v.split(';') {
        let Some((k, val)) = part.split_once('=') else {
            continue;
        };
        let k = k.trim().to_ascii_lowercase();
        let items: Vec<Value> = val
            .split(',')
            .map(|x| {
                if k == "until" {
                    Value::String(extended(x))
                } else if RECUR_NUMBERS.contains(&k.as_str())
                    && let Ok(n) = x.trim().parse::<i64>()
                {
                    json!(n)
                } else if k == "bymonth"
                    && let Ok(n) = x.trim().parse::<i64>()
                {
                    json!(n)
                } else {
                    Value::String(x.trim().to_owned())
                }
            })
            .collect();
        let single = matches!(
            k.as_str(),
            "freq" | "until" | "count" | "interval" | "wkst" | "rscale" | "skip"
        );
        out.insert(
            k,
            if single || items.len() == 1 {
                items.into_iter().next().unwrap_or(Value::Null)
            } else {
                Value::Array(items)
            },
        );
    }
    Value::Object(out)
}

fn recur_from_json(v: &Value) -> String {
    let Some(map) = v.as_object() else {
        return v.as_str().unwrap_or_default().to_owned();
    };
    // FREQ first (RFC 5545 §3.3.10 says it SHOULD be; some readers need it).
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort_by_key(|k| (k.as_str() != "freq", k.as_str() != "rscale"));
    keys.iter()
        .map(|k| {
            let one = |x: &Value| match x {
                Value::String(s) if k.as_str() == "until" => basic(s),
                Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            let val = match &map[k.as_str()] {
                Value::Array(items) => items.iter().map(one).collect::<Vec<_>>().join(","),
                other => one(other),
            };
            format!("{}={val}", k.to_ascii_uppercase())
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// One value of a line as jCal/jCard JSON, by its type.
fn value_to_json(kind: Kind, name: &str, ty: &str, v: &str) -> Value {
    match ty {
        "date-time" | "date" | "time" | "date-and-or-time" | "timestamp" => {
            Value::String(extended(v))
        }
        "utc-offset" => Value::String(utc_offset_out(v)),
        "integer" => v
            .trim()
            .parse::<i64>()
            .map_or_else(|_| json!(v), |n| json!(n)),
        "float" if name == "GEO" && kind == Kind::Calendar => {
            let parts: Vec<Value> = v
                .split(';')
                .map(|p| {
                    p.trim()
                        .parse::<f64>()
                        .map_or_else(|_| json!(p), |n| json!(n))
                })
                .collect();
            Value::Array(parts)
        }
        "float" => v
            .trim()
            .parse::<f64>()
            .map_or_else(|_| json!(v), |n| json!(n)),
        "boolean" => json!(v.trim().eq_ignore_ascii_case("TRUE")),
        "recur" => recur_to_json(v),
        "period" => {
            let (a, b) = v.split_once('/').unwrap_or((v, ""));
            let b = if b.starts_with(['P', '+', '-']) && !b.contains('T') || b.starts_with('P') {
                b.to_owned()
            } else {
                extended(b)
            };
            Value::String(format!("{}/{}", extended(a), b))
        }
        "text" | "unknown" | "language-tag" => Value::String(unescape(v)),
        _ => Value::String(v.to_owned()),
    }
}

fn value_from_json(kind: Kind, name: &str, ty: &str, v: &Value) -> String {
    match (ty, v) {
        ("date-time" | "date" | "time" | "date-and-or-time" | "timestamp", Value::String(s)) => {
            basic(s)
        }
        ("utc-offset", Value::String(s)) => s.replace(':', ""),
        ("recur", v) => recur_from_json(v),
        ("float", Value::Array(parts)) if name == "GEO" && kind == Kind::Calendar => parts
            .iter()
            .map(|p| p.as_f64().map_or_else(|| p.to_string(), |n| n.to_string()))
            .collect::<Vec<_>>()
            .join(";"),
        ("boolean", Value::Bool(b)) => if *b { "TRUE" } else { "FALSE" }.into(),
        ("period", Value::String(s)) => {
            let (a, b) = s.split_once('/').unwrap_or((s, ""));
            let b = if b.starts_with('P') {
                b.to_owned()
            } else {
                basic(b)
            };
            format!("{}/{b}", basic(a))
        }
        ("text" | "unknown" | "language-tag", Value::String(s)) => escape(s),
        (_, Value::String(s)) => s.clone(),
        (_, Value::Null) => String::new(),
        (_, other) => other.to_string(),
    }
}

fn line_to_json(kind: Kind, line: &Line) -> Value {
    let ty = value_type(kind, line);
    let mut params = serde_json::Map::new();
    if !line.group.is_empty() {
        params.insert("group".into(), json!(line.group.to_ascii_lowercase()));
    }
    for (k, v) in &line.params {
        if k == "VALUE" {
            continue;
        }
        params.insert(
            k.to_ascii_lowercase(),
            if v.len() == 1 { json!(v[0]) } else { json!(v) },
        );
    }
    let mut out = vec![
        json!(line.name.to_ascii_lowercase()),
        Value::Object(params),
        json!(ty),
    ];
    if let Some(least) = structured(kind, &line.name) {
        let mut parts: Vec<Value> = split_at(&line.value, ';')
            .into_iter()
            .map(|part| {
                let items = split_at(&part, ',');
                if items.len() > 1 {
                    Value::Array(items.iter().map(|i| json!(unescape(i))).collect())
                } else {
                    json!(unescape(&part))
                }
            })
            .collect();
        while parts.len() < least {
            parts.push(json!(""));
        }
        if parts.len() == 1 && least == 1 && line.name != "ORG" && line.name != "GENDER" {
            out.push(parts.remove(0));
        } else {
            out.push(Value::Array(parts));
        }
    } else if multi_valued(kind, &line.name) {
        for v in split_at(&line.value, ',') {
            out.push(value_to_json(kind, &line.name, &ty, &v));
        }
    } else {
        out.push(value_to_json(kind, &line.name, &ty, &line.value));
    }
    Value::Array(out)
}

fn line_from_json(kind: Kind, v: &Value) -> Result<Line> {
    let items = v
        .as_array()
        .context(t!("sync-jcal-the-data-is-malformed"))?;
    ensure!(items.len() >= 4, t!("sync-jcal-the-data-is-malformed"));
    let name = items[0]
        .as_str()
        .context(t!("sync-jcal-the-data-is-malformed"))?
        .to_ascii_uppercase();
    let ty = items[2].as_str().unwrap_or("unknown").to_ascii_lowercase();
    let mut line = Line {
        name: name.clone(),
        ..Default::default()
    };
    if let Some(params) = items[1].as_object() {
        for (k, val) in params {
            if k == "group" {
                line.group = val.as_str().unwrap_or_default().to_owned();
                continue;
            }
            let values = match val {
                Value::Array(a) => a
                    .iter()
                    .map(|x| x.as_str().map_or_else(|| x.to_string(), str::to_owned))
                    .collect(),
                Value::String(s) => vec![s.clone()],
                other => vec![other.to_string()],
            };
            line.params.push((k.to_ascii_uppercase(), values));
        }
    }
    if ty != default_type(kind, &name) && ty != "unknown" {
        line.params
            .push(("VALUE".into(), vec![ty.to_ascii_uppercase()]));
    }
    let values = &items[3..];
    line.value = if structured(kind, &name).is_some() {
        let parts: Vec<Value> = match &values[0] {
            Value::Array(a) => a.clone(),
            other => vec![other.clone()],
        };
        parts
            .iter()
            .map(|p| match p {
                Value::Array(items) => items
                    .iter()
                    .map(|i| escape(i.as_str().unwrap_or_default()))
                    .collect::<Vec<_>>()
                    .join(","),
                Value::String(s) => escape(s),
                other => other.to_string(),
            })
            .collect::<Vec<_>>()
            .join(";")
    } else {
        values
            .iter()
            .map(|x| value_from_json(kind, &name, &ty, x))
            .collect::<Vec<_>>()
            .join(",")
    };
    Ok(line)
}

fn component_to_json(kind: Kind, c: &Component) -> Value {
    let props: Vec<Value> = c.properties.iter().map(|l| line_to_json(kind, l)).collect();
    match kind {
        // RFC 7095 §3.1: a vCard is ["vcard", [properties]].
        Kind::Card => json!([c.name.to_ascii_lowercase(), props]),
        Kind::Calendar => {
            let subs: Vec<Value> = c
                .components
                .iter()
                .map(|s| component_to_json(kind, s))
                .collect();
            json!([c.name.to_ascii_lowercase(), props, subs])
        }
    }
}

fn component_from_json(kind: Kind, v: &Value) -> Result<Component> {
    component_from_json_at(kind, v, 0)
}

fn component_from_json_at(kind: Kind, v: &Value, depth: usize) -> Result<Component> {
    ensure!(depth < MAX_DEPTH, t!("sync-jcal-the-data-is-malformed"));
    let items = v
        .as_array()
        .context(t!("sync-jcal-the-data-is-malformed"))?;
    let name = items
        .first()
        .and_then(Value::as_str)
        .context(t!("sync-jcal-the-data-is-malformed"))?
        .to_ascii_uppercase();
    let mut c = Component {
        name,
        ..Default::default()
    };
    if let Some(props) = items.get(1).and_then(Value::as_array) {
        for p in props {
            c.properties.push(line_from_json(kind, p)?);
        }
    }
    if let Some(subs) = items.get(2).and_then(Value::as_array) {
        for s in subs {
            c.components
                .push(component_from_json_at(kind, s, depth + 1)?);
        }
    }
    Ok(c)
}

/// iCalendar text as jCal (RFC 7265): the VCALENDAR, or an array of them.
pub fn to_jcal(text: &str) -> Result<Value> {
    let comps = parse_text(text)?;
    ensure!(!comps.is_empty(), t!("sync-jcal-the-data-is-malformed"));
    let mut out: Vec<Value> = comps
        .iter()
        .map(|c| component_to_json(Kind::Calendar, c))
        .collect();
    Ok(if out.len() == 1 {
        out.remove(0)
    } else {
        Value::Array(out)
    })
}

/// jCal (RFC 7265) as iCalendar text.
pub fn from_jcal(value: &Value) -> Result<String> {
    from_json(Kind::Calendar, value)
}

/// vCard text as jCard (RFC 7095): one card, or an array of them.
pub fn to_jcard(text: &str) -> Result<Value> {
    let comps = parse_text(text)?;
    ensure!(!comps.is_empty(), t!("sync-jcal-the-data-is-malformed"));
    let mut out: Vec<Value> = comps
        .iter()
        .map(|c| component_to_json(Kind::Card, c))
        .collect();
    Ok(if out.len() == 1 {
        out.remove(0)
    } else {
        Value::Array(out)
    })
}

/// jCard (RFC 7095) as vCard text.
pub fn from_jcard(value: &Value) -> Result<String> {
    from_json(Kind::Card, value)
}

fn from_json(kind: Kind, value: &Value) -> Result<String> {
    let items = value
        .as_array()
        .context(t!("sync-jcal-the-data-is-malformed"))?;
    // One component (["vcalendar", …]) or several ([[…], […]]).
    let comps = if items.first().is_some_and(Value::is_string) {
        vec![component_from_json(kind, value)?]
    } else {
        items
            .iter()
            .map(|c| component_from_json(kind, c))
            .collect::<Result<Vec<_>>>()?
    };
    Ok(write_text(&comps))
}

/// Text in either JSON form as the text form, by the media type it came
/// as; text already in the text form as it is.
pub fn to_text(content_type: &str, data: &str) -> Result<String> {
    let ty = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match ty.as_str() {
        JCAL_TYPE => from_jcal(&serde_json::from_str(data)?),
        JCARD_TYPE => from_jcard(&serde_json::from_str(data)?),
        XCAL_TYPE => from_xml(Kind::Calendar, data),
        XCARD_TYPE => from_xml(Kind::Card, data),
        _ => Ok(data.to_owned()),
    }
}

/// Text in the text form as the media type wanted.
pub fn from_text(content_type: &str, text: &str) -> Result<String> {
    let ty = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match ty.as_str() {
        JCAL_TYPE => Ok(to_jcal(text)?.to_string()),
        JCARD_TYPE => Ok(to_jcard(text)?.to_string()),
        XCAL_TYPE => to_xml(Kind::Calendar, text),
        XCARD_TYPE => to_xml(Kind::Card, text),
        _ => Ok(text.to_owned()),
    }
}

// ----- xCal and xCard -----

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// The XML element names of a structured property's parts (RFC 6321
/// §3.6.5 REQUEST-STATUS, RFC 6351 §5 N, ADR, GENDER, CLIENTPIDMAP).
fn part_names(kind: Kind, name: &str) -> &'static [&'static str] {
    match (kind, name) {
        (Kind::Calendar, "REQUEST-STATUS") => &["code", "description", "data"],
        (Kind::Card, "N") => &["surname", "given", "additional", "prefix", "suffix"],
        (Kind::Card, "ADR") => &[
            "pobox", "ext", "street", "locality", "region", "code", "country",
        ],
        (Kind::Card, "GENDER") => &["sex", "identity"],
        (Kind::Card, "CLIENTPIDMAP") => &["sourceid", "uri"],
        _ => &[],
    }
}

/// The value type element a parameter's values go in (RFC 6321 §3.5,
/// RFC 6351 §4).
fn param_type(name: &str) -> &'static str {
    match name {
        "DELEGATED-FROM" | "DELEGATED-TO" | "MEMBER" | "SENT-BY" => "cal-address",
        "ALTREP" | "DIR" | "SCHEMA" => "uri",
        "PREF" | "INDEX" | "ORDER" => "integer",
        _ => "text",
    }
}

fn line_to_xml(kind: Kind, line: &Line, out: &mut String) {
    let name = line.name.to_ascii_lowercase();
    // A name that can't be an element's is left out, never written.
    if !xml_name(&name) {
        return;
    }
    let ty = value_type(kind, line);
    out.push_str(&format!("<{name}>"));
    let params: Vec<&(String, Vec<String>)> = line
        .params
        .iter()
        .filter(|(k, _)| k != "VALUE" && xml_name(k))
        .collect();
    if !params.is_empty() {
        out.push_str("<parameters>");
        for (k, values) in params {
            let pname = k.to_ascii_lowercase();
            let pty = param_type(k);
            out.push_str(&format!("<{pname}>"));
            for v in values {
                out.push_str(&format!("<{pty}>{}</{pty}>", xml_escape(v)));
            }
            out.push_str(&format!("</{pname}>"));
        }
        out.push_str("</parameters>");
    }
    let parts = part_names(kind, &line.name);
    if !parts.is_empty() {
        for (i, part) in split_at(&line.value, ';').iter().enumerate() {
            let el = parts.get(i).copied().unwrap_or("text");
            if part.is_empty() {
                out.push_str(&format!("<{el}/>"));
                continue;
            }
            for item in split_at(part, ',') {
                out.push_str(&format!("<{el}>{}</{el}>", xml_escape(&unescape(&item))));
            }
        }
    } else if kind == Kind::Card && line.name == "ORG" {
        for part in split_at(&line.value, ';') {
            out.push_str(&format!("<text>{}</text>", xml_escape(&unescape(&part))));
        }
    } else {
        let values = if multi_valued(kind, &line.name) {
            split_at(&line.value, ',')
        } else {
            vec![line.value.clone()]
        };
        for v in values {
            match value_to_json(kind, &line.name, &ty, &v) {
                Value::Object(mut rule) => {
                    out.push_str("<recur>");
                    // The order RFC 6321 §3.6.10's schema has them in.
                    const ORDER: [&str; 16] = [
                        "freq",
                        "until",
                        "count",
                        "interval",
                        "bysecond",
                        "byminute",
                        "byhour",
                        "byday",
                        "bymonthday",
                        "byyearday",
                        "byweekno",
                        "bymonth",
                        "bysetpos",
                        "wkst",
                        "rscale",
                        "skip",
                    ];
                    let mut parts: Vec<(String, Value)> = ORDER
                        .iter()
                        .filter_map(|k| rule.remove(*k).map(|v| ((*k).to_owned(), v)))
                        .collect();
                    parts.extend(rule);
                    for (k, val) in parts {
                        if !xml_name(&k) {
                            continue;
                        }
                        let items = match val {
                            Value::Array(a) => a,
                            other => vec![other],
                        };
                        for item in items {
                            let text = item
                                .as_str()
                                .map_or_else(|| item.to_string(), str::to_owned);
                            out.push_str(&format!("<{k}>{}</{k}>", xml_escape(&text)));
                        }
                    }
                    out.push_str("</recur>");
                }
                Value::Array(geo) if line.name == "GEO" => {
                    let n = |i: usize| geo.get(i).map(|v| v.to_string()).unwrap_or_default();
                    out.push_str(&format!(
                        "<latitude>{}</latitude><longitude>{}</longitude>",
                        n(0),
                        n(1)
                    ));
                }
                Value::String(s) if ty == "period" => {
                    let (a, b) = s.split_once('/').unwrap_or((&s, ""));
                    let end = if b.starts_with('P') {
                        "duration"
                    } else {
                        "end"
                    };
                    out.push_str(&format!(
                        "<period><start>{}</start><{end}>{}</{end}></period>",
                        xml_escape(a),
                        xml_escape(b)
                    ));
                }
                other => {
                    let text = other
                        .as_str()
                        .map_or_else(|| other.to_string(), str::to_owned);
                    out.push_str(&format!("<{ty}>{}</{ty}>", xml_escape(&text)));
                }
            }
        }
    }
    out.push_str(&format!("</{name}>"));
}

fn component_to_xml(kind: Kind, c: &Component, out: &mut String) {
    let name = c.name.to_ascii_lowercase();
    if !xml_name(&name) {
        return;
    }
    out.push_str(&format!("<{name}>"));
    match kind {
        Kind::Calendar => {
            out.push_str("<properties>");
            for p in &c.properties {
                line_to_xml(kind, p, out);
            }
            out.push_str("</properties>");
            if !c.components.is_empty() {
                out.push_str("<components>");
                for s in &c.components {
                    component_to_xml(kind, s, out);
                }
                out.push_str("</components>");
            }
        }
        Kind::Card => {
            // RFC 6351 §5: grouped properties go inside a <group name="…">.
            let mut groups: Vec<(&str, Vec<&Line>)> = Vec::new();
            for p in &c.properties {
                if p.group.is_empty() {
                    line_to_xml(kind, p, out);
                } else {
                    match groups
                        .iter_mut()
                        .find(|(g, _)| g.eq_ignore_ascii_case(&p.group))
                    {
                        Some((_, lines)) => lines.push(p),
                        None => groups.push((&p.group, vec![p])),
                    }
                }
            }
            for (g, lines) in groups {
                out.push_str(&format!("<group name=\"{}\">", xml_escape(g)));
                for p in lines {
                    line_to_xml(kind, p, out);
                }
                out.push_str("</group>");
            }
        }
    }
    out.push_str(&format!("</{name}>"));
}

fn to_xml(kind: Kind, text: &str) -> Result<String> {
    let comps = parse_text(text)?;
    ensure!(!comps.is_empty(), t!("sync-jcal-the-data-is-malformed"));
    let (root, ns) = match kind {
        Kind::Calendar => ("icalendar", XCAL_NS),
        Kind::Card => ("vcards", XCARD_NS),
    };
    let mut out = format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><{root} xmlns=\"{ns}\">");
    for c in &comps {
        component_to_xml(kind, c, &mut out);
    }
    out.push_str(&format!("</{root}>"));
    Ok(out)
}

fn element_text(n: roxmltree::Node) -> String {
    n.text().unwrap_or_default().to_owned()
}

fn line_from_xml(kind: Kind, node: roxmltree::Node, group: &str) -> Line {
    let name = node.tag_name().name().to_ascii_uppercase();
    let mut line = Line {
        group: group.to_owned(),
        name: name.clone(),
        ..Default::default()
    };
    let mut value_nodes = Vec::new();
    for child in node.children().filter(|c| c.is_element()) {
        if child.tag_name().name() == "parameters" {
            for p in child.children().filter(|c| c.is_element()) {
                let values = p
                    .children()
                    .filter(|c| c.is_element())
                    .map(element_text)
                    .collect();
                line.params
                    .push((p.tag_name().name().to_ascii_uppercase(), values));
            }
        } else {
            value_nodes.push(child);
        }
    }
    let parts = part_names(kind, &name);
    if !parts.is_empty() {
        let mut out: Vec<Vec<String>> = vec![Vec::new(); parts.len()];
        for v in &value_nodes {
            if let Some(i) = parts.iter().position(|p| *p == v.tag_name().name()) {
                let t = element_text(*v);
                if !t.is_empty() {
                    out[i].push(escape(&t));
                }
            }
        }
        while out.len() > 1 && out.last().is_some_and(Vec::is_empty) && name == "REQUEST-STATUS" {
            out.pop();
        }
        line.value = out
            .iter()
            .map(|p| p.join(","))
            .collect::<Vec<_>>()
            .join(";");
        return line;
    }
    if kind == Kind::Card && name == "ORG" {
        line.value = value_nodes
            .iter()
            .map(|v| escape(&element_text(*v)))
            .collect::<Vec<_>>()
            .join(";");
        return line;
    }
    let default = default_type(kind, &name);
    let mut values = Vec::new();
    let mut ty_seen = None;
    let mut geo = (None, None);
    for v in value_nodes {
        let ty = v.tag_name().name().to_owned();
        match ty.as_str() {
            "latitude" => geo.0 = Some(element_text(v)),
            "longitude" => geo.1 = Some(element_text(v)),
            "recur" => {
                let mut map = serde_json::Map::new();
                for part in v.children().filter(|c| c.is_element()) {
                    let k = part.tag_name().name().to_owned();
                    let t = element_text(part);
                    match map.get_mut(&k) {
                        Some(Value::Array(a)) => a.push(json!(t)),
                        Some(existing) => {
                            let first = existing.take();
                            *existing = json!([first, t]);
                        }
                        None => {
                            map.insert(k, json!(t));
                        }
                    }
                }
                values.push(recur_from_json(&Value::Object(map)));
                ty_seen = Some("recur".to_owned());
            }
            "period" => {
                let get = |n: &str| {
                    v.children()
                        .find(|c| c.tag_name().name() == n)
                        .map(element_text)
                };
                let start = get("start").map(|s| basic(&s)).unwrap_or_default();
                let end = get("end")
                    .map(|s| basic(&s))
                    .or_else(|| get("duration"))
                    .unwrap_or_default();
                values.push(format!("{start}/{end}"));
                ty_seen = Some("period".to_owned());
            }
            _ => {
                let t = element_text(v);
                values.push(value_from_json(kind, &name, &ty, &Value::String(t)));
                ty_seen = Some(ty);
            }
        }
    }
    if let (Some(lat), Some(lon)) = geo {
        values.push(format!("{lat};{lon}"));
        ty_seen = Some("float".to_owned());
    }
    if let Some(ty) = ty_seen
        && ty != default
        && ty != "unknown"
    {
        line.params
            .push(("VALUE".into(), vec![ty.to_ascii_uppercase()]));
    }
    line.value = values.join(",");
    line
}

fn component_from_xml(kind: Kind, node: roxmltree::Node) -> Component {
    component_from_xml_at(kind, node, 0)
}

fn component_from_xml_at(kind: Kind, node: roxmltree::Node, depth: usize) -> Component {
    let mut c = Component {
        name: node.tag_name().name().to_ascii_uppercase(),
        ..Default::default()
    };
    for child in node.children().filter(|c| c.is_element()) {
        match (kind, child.tag_name().name()) {
            (Kind::Calendar, "properties") => {
                for p in child.children().filter(|c| c.is_element()) {
                    c.properties.push(line_from_xml(kind, p, ""));
                }
            }
            // Deeper than components nest: left out.
            (Kind::Calendar, "components") if depth + 1 < MAX_DEPTH => {
                for s in child.children().filter(|c| c.is_element()) {
                    c.components.push(component_from_xml_at(kind, s, depth + 1));
                }
            }
            (Kind::Card, "group") => {
                let g = child.attribute("name").unwrap_or_default();
                for p in child.children().filter(|c| c.is_element()) {
                    c.properties.push(line_from_xml(kind, p, g));
                }
            }
            (Kind::Card, _) => c.properties.push(line_from_xml(kind, child, "")),
            _ => {}
        }
    }
    c
}

fn from_xml(kind: Kind, xml: &str) -> Result<String> {
    let doc = roxmltree::Document::parse(xml).context(t!("sync-jcal-the-data-is-malformed"))?;
    let root = doc.root_element();
    let ns = match kind {
        Kind::Calendar => XCAL_NS,
        Kind::Card => XCARD_NS,
    };
    if root.tag_name().namespace() != Some(ns) {
        bail!(t!("sync-jcal-the-data-is-malformed"));
    }
    // The root (<icalendar>, <vcards>) holds the components.
    let comps: Vec<Component> = root
        .children()
        .filter(|c| c.is_element())
        .map(|c| component_from_xml(kind, c))
        .collect();
    ensure!(!comps.is_empty(), t!("sync-jcal-the-data-is-malformed"));
    Ok(write_text(&comps))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Names from the data never become markup: a property, parameter,
    /// component or recurrence part whose name can't be an element's is
    /// left out of xCal.
    #[test]
    fn names_never_inject_xml() -> Result<()> {
        let hostile = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:e1\r\nX-A></x-a><evil>:v\r\nSUMMARY;X-P></x-p><evil a=\"1\">=v:s\r\nRRULE:FREQ=DAILY;X></x><evil>=1\r\nEND:VEVENT\r\nBEGIN:X></x><evil>\r\nEND:X></x><evil>\r\nEND:VCALENDAR\r\n";
        let x = to_xml(Kind::Calendar, hostile)?;
        assert!(!x.contains("<evil"), "{x}");
        assert!(roxmltree::Document::parse(&x).is_ok(), "{x}");
        assert!(x.contains("<uid>"));
        Ok(())
    }

    /// A series master's properties (draft-ietf-calext-icalendar-series)
    /// keep their values through jCal and xCal: SXDATE's list isn't
    /// escaped into text.
    #[test]
    fn series_properties_go_through_jcal_and_xcal() -> Result<()> {
        let text = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:m\r\nSERIES-UID:s-1\r\nDTSTART:20270104T090000Z\r\nSRULE;LOOKAHEAD-COUNT=4:FREQ=WEEKLY;BYDAY=MO\r\nSXDATE:20270111T090000Z,20270118T090000Z\r\nLAST-SERIES-ID:20270125T090000Z\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        for kind in ["application/calendar+json", "application/calendar+xml"] {
            let back = to_text(kind, &from_text(kind, text)?)?;
            let m = crate::sync::ical::series::master_in(
                &crate::sync::ical::series::first_component(&back).unwrap(),
            )
            .unwrap();
            assert_eq!(m.excluded.len(), 2, "{kind}: {back}");
            assert_eq!(m.rule, "FREQ=WEEKLY;BYDAY=MO", "{kind}: {back}");
            assert_eq!(m.lookahead_count, Some(4));
            assert_eq!(m.series_uid, "s-1", "{kind}: {back}");
            assert!(m.last.is_some(), "{kind}: {back}");
        }
        Ok(())
    }

    /// Components nested past any calendar's are malformed (text, jCal)
    /// or left out (xCal), never recursed into without end.
    #[test]
    fn deep_nesting_is_bounded() {
        let deep = "BEGIN:VCALENDAR\r\n".to_owned()
            + &"BEGIN:X\r\n".repeat(10_000)
            + &"END:X\r\n".repeat(10_000)
            + "END:VCALENDAR\r\n";
        assert!(to_jcal(&deep).is_err());
        let mut json = serde_json::json!(["vcalendar", [], []]);
        for _ in 0..100 {
            json = serde_json::json!(["x", [], [json]]);
        }
        assert!(from_jcal(&json).is_err());
        let xml = format!(
            "<icalendar xmlns=\"{XCAL_NS}\"><vcalendar>{}{}</vcalendar></icalendar>",
            "<components><x>".repeat(500),
            "</x></components>".repeat(500)
        );
        let _ = from_xml(Kind::Calendar, &xml);
    }

    const EVENT: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Example//EN\r\nBEGIN:VEVENT\r\nUID:e1\r\nDTSTAMP:20261120T080000Z\r\nDTSTART;TZID=Europe/Berlin:20261124T090000\r\nDURATION:PT1H\r\nSUMMARY:Plan\\, then lunch\r\nCATEGORIES:Work,Q4\r\nGEO:52.52;13.405\r\nRRULE:FREQ=WEEKLY;COUNT=5;BYDAY=MO,WE\r\nATTENDEE;CN=\"Bo, Ek\";PARTSTAT=ACCEPTED:mailto:bo@example.se\r\nEXDATE;VALUE=DATE:20261201\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nTRIGGER:-PT15M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";

    #[test]
    fn jcal_is_typed_and_reads_back() -> Result<()> {
        let j = to_jcal(EVENT)?;
        let event = &j[2][0];
        assert_eq!(event[0], "vevent");
        let prop = |name: &str| {
            event[1]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p[0] == name)
                .cloned()
                .unwrap()
        };
        assert_eq!(
            prop("dtstart"),
            json!(["dtstart", {"tzid": "Europe/Berlin"}, "date-time", "2026-11-24T09:00:00"])
        );
        assert_eq!(prop("summary")[3], "Plan, then lunch");
        assert_eq!(
            prop("categories"),
            json!(["categories", {}, "text", "Work", "Q4"])
        );
        assert_eq!(prop("geo")[3], json!([52.52, 13.405]));
        assert_eq!(
            prop("rrule")[3],
            json!({"freq": "WEEKLY", "count": 5, "byday": ["MO", "WE"]})
        );
        assert_eq!(prop("exdate"), json!(["exdate", {}, "date", "2026-12-01"]));
        assert_eq!(prop("attendee")[1]["cn"], "Bo, Ek");
        assert_eq!(event[2][0][0], "valarm");
        let back = from_jcal(&j)?;
        assert_eq!(unfold(&back), unfold(EVENT));
        Ok(())
    }

    #[test]
    fn xcal_reads_back() -> Result<()> {
        let x = to_xml(Kind::Calendar, EVENT)?;
        assert!(x.contains("<dtstart><parameters><tzid><text>Europe/Berlin</text></tzid></parameters><date-time>2026-11-24T09:00:00</date-time></dtstart>"), "{x}");
        assert!(x.contains("<recur><freq>WEEKLY</freq><count>5</count><byday>MO</byday><byday>WE</byday></recur>"), "{x}");
        assert!(
            x.contains("<geo><latitude>52.52</latitude><longitude>13.405</longitude></geo>"),
            "{x}"
        );
        let back = from_xml(Kind::Calendar, &x)?;
        assert_eq!(unfold(&back), unfold(EVENT));
        Ok(())
    }

    const CARD: &str = "BEGIN:VCARD\r\nVERSION:4.0\r\nFN:Ana Ek\r\nN:Ek;Ana;;Dr.;\r\nNICKNAME:Annie,A\r\nBDAY:--0412\r\nitem1.EMAIL;TYPE=work,pref:ana@example.se\r\nADR;TYPE=home:;;Main St 1;Lund;;222 22;Sweden\r\nORG:Pinal;Mail\r\nGENDER:F\r\nREV:20261120T080000Z\r\nEND:VCARD\r\n";

    #[test]
    fn jcard_is_structured_and_reads_back() -> Result<()> {
        let j = to_jcard(CARD)?;
        assert_eq!(j[0], "vcard");
        let prop = |name: &str| {
            j[1].as_array()
                .unwrap()
                .iter()
                .find(|p| p[0] == name)
                .cloned()
                .unwrap()
        };
        assert_eq!(prop("n")[3], json!(["Ek", "Ana", "", "Dr.", ""]));
        assert_eq!(
            prop("bday"),
            json!(["bday", {}, "date-and-or-time", "--04-12"])
        );
        assert_eq!(
            prop("email")[1],
            json!({"group": "item1", "type": ["work", "pref"]})
        );
        assert_eq!(
            prop("nickname"),
            json!(["nickname", {}, "text", "Annie", "A"])
        );
        assert_eq!(prop("org")[3], json!(["Pinal", "Mail"]));
        assert_eq!(prop("rev")[3], "2026-11-20T08:00:00Z");
        let back = from_jcard(&j)?;
        let lower = |t: &str| {
            unfold(t)
                .iter()
                .map(|l| l.to_ascii_lowercase())
                .collect::<Vec<_>>()
        };
        assert_eq!(lower(&back), lower(CARD));
        Ok(())
    }

    #[test]
    fn xcard_reads_back() -> Result<()> {
        let x = to_xml(Kind::Card, CARD)?;
        assert!(x.contains("<n><surname>Ek</surname><given>Ana</given><additional/><prefix>Dr.</prefix><suffix/></n>"), "{x}");
        assert!(x.contains("<group name=\"item1\"><email><parameters><type><text>work</text><text>pref</text></type></parameters><text>ana@example.se</text></email></group>"), "{x}");
        let back = from_xml(Kind::Card, &x)?;
        assert_eq!(unfold(&back).len(), unfold(CARD).len(), "{back}");
        assert!(back.contains("N:Ek;Ana;;Dr.;"), "{back}");
        assert!(
            back.contains("item1.EMAIL;TYPE=work,pref:ana@example.se"),
            "{back}"
        );
        Ok(())
    }

    #[test]
    fn media_types_choose_the_form() -> Result<()> {
        let json = from_text("application/calendar+json; charset=utf-8", EVENT)?;
        assert!(json.starts_with("[\"vcalendar\""));
        assert_eq!(unfold(&to_text(JCAL_TYPE, &json)?), unfold(EVENT));
        assert_eq!(to_text("text/calendar", EVENT)?, EVENT);
        Ok(())
    }

    #[test]
    fn dates_change_form() {
        assert_eq!(extended("20261124T090000Z"), "2026-11-24T09:00:00Z");
        assert_eq!(extended("T1022"), "T10:22");
        assert_eq!(basic("2026-11-24T09:00:00+01:00"), "20261124T090000+0100");
        assert_eq!(basic("--04-12"), "--0412");
        assert_eq!(utc_offset_out("+0130"), "+01:30");
    }
}
