//! How a card's further properties are read and written: the labels of
//! addresses and numbers (TYPE, PREF), keys and certificates (KEY), LOGO
//! and SOUND, GENDER, GEO, TZ, RFC 6715's levels, and parameter values
//! with RFC 6868's caret escapes.
use super::{unescape, vcard21};

/// Which properties `Card` reads (`Card::model`): this version reads
/// those of this module, the names in other languages, CLIENTPIDMAP and
/// JSPROP.
pub const MODEL: u8 = 1;

/// The kinds of a media property's data, for its media type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Media {
    Key,
    Logo,
    Sound,
}

impl Media {
    fn major(self) -> &'static str {
        match self {
            Media::Key => "application",
            Media::Logo => "image",
            Media::Sound => "audio",
        }
    }
    /// A TYPE or MEDIATYPE token (`PGP`, `JPEG`, `image/png`) as a media
    /// type.
    fn media_type(self, token: &str) -> Option<String> {
        let t = token.trim().to_ascii_lowercase();
        if t.is_empty() || t == "pref" || t.len() > 64 {
            return None;
        }
        if !t
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"+-./".contains(&b))
        {
            return None;
        }
        Some(match (self, t.as_str()) {
            (Media::Key, "pgp" | "gpg" | "pgp-keys" | "application/pgp-keys") => {
                "application/pgp-keys".to_owned()
            }
            (
                Media::Key,
                "x509"
                | "x-509"
                | "pkix-cert"
                | "application/pkix-cert"
                | "application/x-x509-ca-cert"
                | "application/x-x509-user-cert",
            ) => "application/pkix-cert".to_owned(),
            (Media::Logo, "jpg") => "image/jpeg".to_owned(),
            (Media::Sound, "mp3") => "audio/mpeg".to_owned(),
            (Media::Sound, "wave") => "audio/wav".to_owned(),
            (_, t) if t.contains('/') => t.to_owned(),
            (kind, t) => format!("{}/{t}", kind.major()),
        })
    }
    /// The TYPE vCard 3.0 writes for `media` (`PGP`, `X509`, `PNG`).
    fn type_token(self, media: &str) -> String {
        match (self, media.to_ascii_lowercase().as_str()) {
            (Media::Key, "application/pgp-keys") => "PGP".to_owned(),
            (Media::Key, "application/pkix-cert") => "X509".to_owned(),
            (_, m) => {
                let sub: String = m
                    .rsplit('/')
                    .next()
                    .unwrap_or_default()
                    .chars()
                    .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
                    .take(64)
                    .collect();
                if sub.is_empty() {
                    "BIN".to_owned()
                } else {
                    sub.to_ascii_uppercase()
                }
            }
        }
    }
}

/// A KEY, LOGO or SOUND line's data as one URI: a `data:` URI of base64
/// data (vCard 3's `ENCODING=b`, its kind from TYPE), a key written out as
/// text (an armored OpenPGP key) as one too, else the URI it gives.
pub(super) fn media_value(kind: Media, head: &str, value: &str) -> String {
    use base64::Engine as _;
    let params = vcard21::params_of(head);
    let base64 = params
        .iter()
        .any(|(k, v)| k == "ENCODING" && matches!(v.to_ascii_uppercase().as_str(), "B" | "BASE64"));
    let media = || {
        params
            .iter()
            .filter(|(k, _)| k == "TYPE" || k == "MEDIATYPE")
            .flat_map(|(_, v)| v.split(','))
            .find_map(|t| kind.media_type(t))
    };
    let value = value.trim();
    if base64 {
        let data: String = value.chars().filter(|c| !c.is_ascii_whitespace()).collect();
        let media = media().unwrap_or_else(|| "application/octet-stream".to_owned());
        return format!("data:{media};base64,{data}");
    }
    let uri_like = value.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty()
            && scheme
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b))
    });
    if kind == Media::Key && !value.is_empty() && !uri_like {
        // A key written as text (vCard 3 allows it): its text as data.
        let text = unescape(value);
        let media = media().unwrap_or_else(|| {
            if text.contains("BEGIN PGP") {
                "application/pgp-keys".to_owned()
            } else {
                "text/plain".to_owned()
            }
        });
        return format!(
            "data:{media};base64,{}",
            base64::engine::general_purpose::STANDARD.encode(text.as_bytes())
        );
    }
    unescape(value).trim().to_owned()
}

/// A KEY, LOGO or SOUND line as vCard 3.0 writes it: base64 with its
/// kind as TYPE, or a URI (which `to_vcard4` turns into 4.0's forms).
pub(super) fn media_line(kind: Media, name: &str, uri: &str) -> String {
    match uri
        .strip_prefix("data:")
        .and_then(|d| d.split_once(";base64,"))
    {
        Some((media, data)) => format!(
            "{name};ENCODING=b;TYPE={}:{}",
            kind.type_token(media),
            data.trim()
        ),
        None => format!("{name};VALUE=uri:{}", uri.trim()),
    }
}

/// A vCard 3.0 media line written by `media_line` as vCard 4.0 writes it
/// (`KEY:data:application/pgp-keys;base64,…`), else `None`.
pub(super) fn media_line_v4(line: &str) -> Option<String> {
    let (head, value) = line.split_once(':')?;
    let mut parts = head.split(';');
    let name = parts.next()?.to_ascii_uppercase();
    let kind = match name.as_str() {
        "KEY" => Media::Key,
        "LOGO" => Media::Logo,
        "SOUND" => Media::Sound,
        _ => return None,
    };
    let rest: Vec<String> = parts.map(str::to_ascii_uppercase).collect();
    if rest.len() == 1 && rest[0] == "VALUE=URI" {
        return Some(format!("{name}:{value}"));
    }
    let encoded = rest.len() == 2 && rest[0] == "ENCODING=B" && rest[1].starts_with("TYPE=");
    encoded.then(|| format!("{name}:{}", media_value(kind, head, value)))
}

/// The media type of a `data:` URI (`application/pgp-keys`), lowercase.
pub fn data_media_type(uri: &str) -> Option<String> {
    let rest = uri.strip_prefix("data:")?;
    let (media, _) = rest.split_once(',')?;
    let media = media.split(';').next().unwrap_or_default().trim();
    (!media.is_empty()).then(|| media.to_ascii_lowercase())
}

/// What a KEY holds, by its media type or the address it's at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyKind {
    OpenPgp,
    Smime,
    Other,
}

/// What `key` (a card's KEY, as `Card::keys` keeps it) is.
pub fn key_kind(key: &str) -> KeyKind {
    let media = data_media_type(key).unwrap_or_default();
    let lower = key.to_ascii_lowercase();
    if media == "application/pgp-keys"
        || lower.starts_with("openpgp4fpr:")
        || (!lower.starts_with("data:") && (lower.ends_with(".asc") || lower.ends_with(".gpg")))
    {
        KeyKind::OpenPgp
    } else if media == "application/pkix-cert"
        || media == "application/x-x509-ca-cert"
        || media == "application/x-x509-user-cert"
        || (!lower.starts_with("data:")
            && (lower.ends_with(".cer") || lower.ends_with(".crt") || lower.ends_with(".der")))
    {
        KeyKind::Smime
    } else {
        KeyKind::Other
    }
}

/// The labels of an EMAIL, TEL or ADR line as `Card` keeps them: its
/// TYPE values, lowercase, sorted, `pref` among them where it's
/// preferred (PREF, or 3.0's `TYPE=pref`). Types every such line has by
/// default (EMAIL's `internet`, TEL's `voice`) are left out.
pub(super) fn line_types(property: &str, head: &str) -> String {
    let mut types: Vec<String> = Vec::new();
    for (k, v) in vcard21::params_of(head) {
        match k.as_str() {
            "PREF" => types.push("pref".to_owned()),
            "TYPE" => types.extend(v.split(',').map(|t| t.trim().to_ascii_lowercase())),
            _ => {}
        }
    }
    types.retain(|t| match (property, t.as_str()) {
        ("EMAIL", "internet" | "x400") | ("TEL", "voice") => false,
        _ => token(t),
    });
    types.sort();
    types.dedup();
    types.join(",")
}

/// A TYPE value Picacho writes: letters, digits and `-`.
fn token(t: &str) -> bool {
    !t.is_empty() && t.len() <= 32 && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// Labels as people write them (`Work, pref`) as `Card` keeps them:
/// lowercase, sorted, each once; what isn't a label left out.
pub fn normalize_types(text: &str) -> String {
    let mut types: Vec<String> = text
        .split([',', ' '])
        .map(|t| t.trim().to_ascii_lowercase())
        .filter(|t| token(t))
        .collect();
    types.sort();
    types.dedup();
    types.join(",")
}

/// The labels kept for `value` in `list` (`Card::email_types`…), compared
/// as `same` says; empty where none.
pub fn types_for<'a>(
    list: &'a [(String, String)],
    value: &str,
    same: impl Fn(&str, &str) -> bool,
) -> &'a str {
    list.iter()
        .find(|(v, _)| same(v, value))
        .map_or("", |(_, t)| t.as_str())
}

/// The TYPE parameter vCard 3.0 writes for `types` (`pref` among them).
pub(super) fn type_param(types: &str) -> String {
    let list: Vec<&str> = types.split(',').filter(|t| token(t)).collect();
    if list.is_empty() {
        String::new()
    } else {
        format!(";TYPE={}", list.join(","))
    }
}

/// A head's TYPE `pref` as vCard 4.0's PREF=1 (RFC 6350 §5.3).
pub(super) fn pref_v4(head: &str) -> Option<String> {
    let mut out = Vec::new();
    let mut changed = false;
    for (i, part) in head.split(';').enumerate() {
        if i > 0
            && let Some((k, v)) = part.split_once('=')
            && k.trim().eq_ignore_ascii_case("TYPE")
            && !v.contains('"')
            && v.split(',').any(|t| t.trim().eq_ignore_ascii_case("pref"))
        {
            changed = true;
            let rest: Vec<&str> = v
                .split(',')
                .filter(|t| !t.trim().eq_ignore_ascii_case("pref"))
                .collect();
            if !rest.is_empty() {
                out.push(format!("{k}={}", rest.join(",")));
            }
            continue;
        }
        out.push(part.to_owned());
    }
    let has_pref = out.iter().skip(1).any(|p| {
        p.split_once('=')
            .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case("PREF"))
    });
    changed.then(|| {
        if has_pref {
            out.join(";")
        } else {
            format!("{};PREF=1", out.join(";"))
        }
    })
}

/// GENDER's value (RFC 6350 §6.2.7) as (sex, identity): the sex one of
/// `M`, `F`, `O`, `N`, `U`, else empty.
pub(super) fn gender_value(value: &str) -> (String, String) {
    let parts = super::components(value);
    let sex = parts
        .first()
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| matches!(s.as_str(), "M" | "F" | "O" | "N" | "U"))
        .unwrap_or_default();
    let identity = parts
        .get(1)
        .map(|s| unescape(s).trim().to_owned())
        .unwrap_or_default();
    (sex, identity)
}

/// GENDER's line, where either is said.
pub(super) fn gender_line(sex: &str, identity: &str) -> Option<String> {
    let sex = sex.trim().to_ascii_uppercase();
    let sex = if matches!(sex.as_str(), "M" | "F" | "O" | "N" | "U") {
        sex
    } else {
        String::new()
    };
    match (sex.is_empty(), identity.trim().is_empty()) {
        (true, true) => None,
        (_, true) => Some(format!("GENDER:{sex}")),
        _ => Some(format!("GENDER:{sex};{}", super::escape(identity.trim()))),
    }
}

/// A position as a `geo:` URI (RFC 5870) of its latitude and longitude:
/// from `geo:lat,lon` (its other parts kept), vCard 3's `lat;lon`, or
/// `lat, lon` as typed. `None` where it isn't one in range.
pub fn geo_uri(text: &str) -> Option<String> {
    let text = text.trim();
    let (numbers, rest) = match text.get(..4) {
        Some(s) if s.eq_ignore_ascii_case("geo:") => {
            let body = &text[4..];
            match body.split_once(';') {
                Some((n, r)) => (n, Some(r)),
                None => (body, None),
            }
        }
        _ => (text, None),
    };
    // The numbers as written, once they read as numbers in range.
    fn number(t: &str) -> Option<(&str, f64)> {
        let t = t.trim();
        let ok = !t.is_empty()
            && t.len() <= 32
            && t.bytes().all(|b| b.is_ascii_digit() || b"+-.".contains(&b));
        if !ok {
            return None;
        }
        Some((t, t.parse::<f64>().ok()?))
    }
    let mut it = numbers.split([',', ';']);
    let (lat_text, lat) = number(it.next()?)?;
    let (lon_text, lon) = number(it.next()?)?;
    let alt = it.next().map(number);
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) || it.next().is_some() {
        return None;
    }
    let mut out = format!("geo:{lat_text},{lon_text}");
    if let Some(alt) = alt {
        let (alt_text, _) = alt?;
        out.push_str(&format!(",{alt_text}"));
    }
    if let Some(rest) = rest.filter(|r| !r.trim().is_empty()) {
        out.push(';');
        out.push_str(rest.trim());
    }
    Some(out)
}

/// A GEO line's value as `Card::geo` keeps it: a `geo:` URI, or what it
/// says as written where it isn't a position.
pub(super) fn geo_value(value: &str) -> String {
    let v = unescape(value).trim().to_owned();
    geo_uri(&v).unwrap_or(v)
}

/// GEO's line as vCard 3.0 writes it (`lat;lon`), which `to_vcard4`
/// turns into a `geo:` URI.
pub(super) fn geo_line(geo: &str) -> Option<String> {
    let uri = geo_uri(geo)?;
    let body = uri.trim_start_matches("geo:");
    let numbers = body.split(';').next().unwrap_or_default();
    let mut it = numbers.split(',');
    let (lat, lon) = (it.next()?, it.next()?);
    Some(format!("GEO:{lat};{lon}"))
}

/// A vCard 3.0 GEO line (`GEO:lat;lon`) as 4.0's (`GEO:geo:lat,lon`).
pub(super) fn geo_line_v4(line: &str) -> Option<String> {
    let value = line
        .get(..4)
        .filter(|h| h.eq_ignore_ascii_case("GEO:"))
        .map(|_| &line[4..])?;
    if value.trim().to_ascii_lowercase().starts_with("geo:") {
        return None;
    }
    geo_uri(value).map(|u| format!("GEO:{u}"))
}

/// Whether TZ's value is a UTC offset (`-05:00`, `+0530`), vCard 3.0's
/// default kind.
fn utc_offset(tz: &str) -> bool {
    let b = tz.as_bytes();
    let digits = |s: &[u8]| s.iter().all(u8::is_ascii_digit);
    matches!(b.first(), Some(b'+' | b'-'))
        && match b.len() {
            3 => digits(&b[1..]),
            5 => digits(&b[1..]),
            6 => digits(&b[1..3]) && b[3] == b':' && digits(&b[4..]),
            _ => false,
        }
}

/// TZ's line: an offset as it is, a zone's name (or URI) as text.
pub(super) fn tz_line(tz: &str) -> String {
    let tz = tz.trim();
    if utc_offset(tz) {
        format!("TZ:{tz}")
    } else {
        format!("TZ;VALUE=text:{}", super::escape(tz))
    }
}

/// The LEVEL an RFC 6715 property may have: EXPERTISE's `beginner`,
/// `average`, `expert`; HOBBY's and INTEREST's `high`, `medium`, `low`.
pub fn known_level(property: &str, level: &str) -> bool {
    let level = level.trim().to_ascii_lowercase();
    match property {
        "EXPERTISE" => matches!(level.as_str(), "beginner" | "average" | "expert"),
        _ => matches!(level.as_str(), "high" | "medium" | "low"),
    }
}

/// A parameter value with RFC 6868's escapes (`^^`, `^'`, `^n`), quoted
/// where it holds `;`, `:` or `,`, or where `always`.
pub(super) fn param_text(value: &str, always: bool) -> String {
    let escaped = value
        .replace('^', "^^")
        .replace("\r\n", "^n")
        .replace(['\r', '\n'], "^n")
        .replace('"', "^'");
    if always || escaped.contains([';', ':', ',']) {
        format!("\"{escaped}\"")
    } else {
        escaped
    }
}

/// A language tag (RFC 5646) as written in LANGUAGE or LANG: letters,
/// digits and `-` only.
pub fn language_tag(text: &str) -> Option<String> {
    let t = text.trim();
    (!t.is_empty() && t.len() <= 64 && t.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        .then(|| t.to_owned())
}

/// The value of parameter `name` in a line's head, as written (quotes
/// and escapes kept), and the head without it.
pub(super) fn without_param(head: &str, name: &str) -> (String, Option<String>) {
    let mut out = Vec::new();
    let mut found = None;
    let mut quoted = false;
    let mut start = 0;
    let mut parts = Vec::new();
    for (i, c) in head.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => {
                parts.push(&head[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&head[start..]);
    for (i, p) in parts.into_iter().enumerate() {
        if i > 0
            && let Some((k, v)) = p.split_once('=')
            && k.trim().eq_ignore_ascii_case(name)
        {
            found = Some(v.to_owned());
            continue;
        }
        out.push(p);
    }
    (out.join(";"), found)
}

/// `line` with parameter `name` set to `value` (written as is): in its
/// place where the line has it, else last.
pub(super) fn with_param(line: &str, name: &str, value: &str) -> String {
    let Some((head, rest)) = super::split_content(line) else {
        return line.to_owned();
    };
    let mut quoted = false;
    let mut start = 0;
    let mut parts = Vec::new();
    for (i, c) in head.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => {
                parts.push(&head[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&head[start..]);
    let mut found = false;
    let mut out: Vec<String> = Vec::with_capacity(parts.len() + 1);
    for (i, p) in parts.into_iter().enumerate() {
        let named = i > 0
            && p.split_once('=')
                .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(name));
        if !named {
            out.push(p.to_owned());
        } else if !found {
            found = true;
            out.push(format!("{name}={value}"));
        }
    }
    if !found {
        out.push(format!("{name}={value}"));
    }
    format!("{}:{rest}", out.join(";"))
}

#[cfg(test)]
#[path = "fields_tests.rs"]
mod tests;
