//! A Proton contact's sending preferences, as Proton's apps keep them in
//! its vCard: per address (each `EMAIL` in a group, `item1.EMAIL`), the
//! group's `X-PM-ENCRYPT` (and `X-PM-ENCRYPT-UNTRUSTED`, for keys Proton
//! finds itself), `X-PM-SIGN`, `X-PM-SCHEME` (PGP/MIME or inline),
//! `X-PM-MIMETYPE` (plain text or HTML) and the keys pinned for it
//! (`KEY`). These go in the contact's signed card (`pim::split_vcard`),
//! the only one Proton reads them from, so mail sent through Proton, from
//! here or its apps, follows them.
use super::pim::unfold;

/// The properties a setting is written as, besides pinned keys.
const SETTINGS: [&str; 5] = [
    "X-PM-ENCRYPT",
    "X-PM-ENCRYPT-UNTRUSTED",
    "X-PM-SIGN",
    "X-PM-SCHEME",
    "X-PM-MIMETYPE",
];
/// The most keys pinned for one address here.
const MAX_PIN: usize = 1;
/// The largest key pinned (binary), as Proton's apps take them.
pub const MAX_KEY: usize = 64 * 1024;

/// How mail to a contact is signed and encrypted when it goes through
/// Proton; `None` leaves each to Proton's defaults.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContactPgp {
    pub encrypt: Option<bool>,
    pub sign: Option<bool>,
    pub scheme: Option<Scheme>,
    /// The format of mail to them, where it isn't signed or encrypted.
    pub mime: Option<Mime>,
    /// Keys pinned for the address (read only).
    pub pinned: usize,
}

/// The format of mail to a contact (`X-PM-MIMETYPE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mime {
    Plain,
    Html,
}

impl Mime {
    fn value(self) -> &'static str {
        match self {
            Self::Plain => "text/plain",
            Self::Html => "text/html",
        }
    }
    fn parse(v: &str) -> Option<Self> {
        match v.trim().to_ascii_lowercase().as_str() {
            "text/plain" => Some(Self::Plain),
            "text/html" => Some(Self::Html),
            _ => None,
        }
    }
}

/// How a signed or encrypted message is put together for them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    /// PGP/MIME (RFC 3156).
    Mime,
    /// Inline PGP, in plain text.
    Inline,
}

impl Scheme {
    fn value(self) -> &'static str {
        match self {
            Self::Mime => "pgp-mime",
            Self::Inline => "pgp-inline",
        }
    }
    fn parse(v: &str) -> Option<Self> {
        match v.trim().to_ascii_lowercase().as_str() {
            "pgp-mime" => Some(Self::Mime),
            "pgp-inline" => Some(Self::Inline),
            _ => None,
        }
    }
}

/// Whether a line's group is `group` (RFC 6350: case doesn't count).
fn same(line_group: &Option<String>, group: &str) -> bool {
    line_group
        .as_deref()
        .is_some_and(|g| g.eq_ignore_ascii_case(group))
}

fn boolean(v: &str) -> Option<bool> {
    match v.trim().to_ascii_lowercase().as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

/// A content line's group (as written), name (uppercase) and value.
fn parts(line: &str) -> Option<(Option<String>, String, &str)> {
    let colon = line.find(':')?;
    let head = &line[..colon];
    let name = head.split(';').next().unwrap_or_default();
    let (group, name) = match name.split_once('.') {
        Some((g, n)) => (Some(g.trim().to_owned()), n),
        None => (None, name),
    };
    Some((group, name.trim().to_ascii_uppercase(), &line[colon + 1..]))
}

/// The plain address of an EMAIL value.
fn address(value: &str) -> String {
    let v = value.trim();
    v.strip_prefix("mailto:").unwrap_or(v).trim().to_lowercase()
}

/// The lines of the first VCARD, unfolded, without its BEGIN and END.
fn card_lines(vcard: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in unfold(vcard) {
        let upper = line.to_ascii_uppercase();
        if upper == "BEGIN:VCARD" {
            inside = true;
        } else if upper == "END:VCARD" {
            if inside {
                break;
            }
        } else if inside {
            out.push(line);
        }
    }
    out
}

/// Each address's settings, in the card's order (addresses lowercase).
pub fn read_each(vcard: &str) -> Vec<(String, ContactPgp)> {
    let lines = card_lines(vcard);
    let parsed: Vec<_> = lines.iter().filter_map(|l| parts(l)).collect();
    let of = |group: &str| {
        let mut pgp = ContactPgp::default();
        let mut untrusted = None;
        for (_, name, value) in parsed.iter().filter(|(g, _, _)| same(g, group)) {
            match name.as_str() {
                "X-PM-ENCRYPT" => pgp.encrypt = boolean(value),
                "X-PM-ENCRYPT-UNTRUSTED" => untrusted = boolean(value),
                "X-PM-SIGN" => pgp.sign = boolean(value),
                "X-PM-SCHEME" => pgp.scheme = Scheme::parse(value),
                "X-PM-MIMETYPE" => pgp.mime = Mime::parse(value),
                "KEY" => pgp.pinned += 1,
                _ => {}
            }
        }
        pgp.encrypt = pgp.encrypt.or(untrusted);
        pgp
    };
    let mut out: Vec<(String, ContactPgp)> = Vec::new();
    for (group, name, value) in &parsed {
        if name != "EMAIL" {
            continue;
        }
        let email = address(value);
        if email.is_empty() || out.iter().any(|(e, _)| *e == email) {
            continue;
        }
        let pgp = group.as_deref().map(of).unwrap_or_default();
        out.push((email, pgp));
    }
    out
}

/// Whether `email` has a key pinned in `vcard`.
pub fn pinned(vcard: &str, email: &str) -> bool {
    let lines = card_lines(vcard);
    let parsed: Vec<_> = lines.iter().filter_map(|l| parts(l)).collect();
    let email = address(email);
    parsed
        .iter()
        .filter(|(g, n, v)| n == "EMAIL" && g.is_some() && address(v) == email)
        .any(|(g, _, _)| {
            let g = g.as_deref().unwrap_or_default();
            parsed.iter().any(|(kg, n, _)| n == "KEY" && same(kg, g))
        })
}

/// `vcard` with each address of `each` given its settings (every address
/// put in a group where it had none; those not in `each` keep theirs), and
/// each key of `pins` (an address and its key, binary) pinned for its
/// address where none is. Unset settings are taken off.
pub fn apply(vcard: &str, each: &[(String, ContactPgp)], pins: &[(String, Vec<u8>)]) -> String {
    use base64::Engine as _;
    let lines = card_lines(vcard);
    let mut used: Vec<String> = lines
        .iter()
        .filter_map(|l| parts(l).and_then(|(g, _, _)| g))
        .map(|g| g.to_ascii_lowercase())
        .collect();
    let mut next = 1usize;
    let mut fresh = || loop {
        let g = format!("item{next}");
        next += 1;
        if !used.contains(&g) {
            used.push(g.clone());
            return g;
        }
    };
    // Every address in a group of its own.
    let mut grouped: Vec<String> = Vec::with_capacity(lines.len());
    let mut emails: Vec<(String, String)> = Vec::new();
    for line in lines {
        match parts(&line) {
            Some((group, name, value)) if name == "EMAIL" => {
                let group = match group {
                    Some(g) => {
                        grouped.push(line.clone());
                        g
                    }
                    None => {
                        let g = fresh();
                        grouped.push(format!("{g}.{line}"));
                        g
                    }
                };
                emails.push((group, address(value)));
            }
            _ => grouped.push(line),
        }
    }
    let has_key = |group: &str, lines: &[String]| {
        lines
            .iter()
            .any(|l| parts(l).is_some_and(|(g, n, _)| n == "KEY" && same(&g, group)))
    };
    let mut out = String::from("BEGIN:VCARD\r\n");
    let mut wrote_version = false;
    for line in &grouped {
        let Some((group, name, value)) = parts(line) else {
            continue;
        };
        if name == "VERSION" {
            wrote_version = true;
        }
        let replaced = |g: &Option<String>| {
            emails
                .iter()
                .any(|(e, a)| same(g, e) && each.iter().any(|(x, _)| address(x) == *a))
        };
        if SETTINGS.contains(&name.as_str()) && replaced(&group) {
            continue;
        }
        out.push_str(&crate::sync::ical::fold(line));
        if name != "EMAIL" {
            continue;
        }
        let Some(group) = group else { continue };
        let email = address(value);
        let mut set = Vec::new();
        let chosen = each
            .iter()
            .find(|(x, _)| address(x) == email)
            .map(|(_, p)| p);
        let none = ContactPgp::default();
        let pgp = chosen.unwrap_or(&none);
        if let Some(e) = pgp.encrypt {
            set.push(format!("{group}.X-PM-ENCRYPT:{e}"));
            set.push(format!("{group}.X-PM-ENCRYPT-UNTRUSTED:{e}"));
        }
        if let Some(s) = pgp.sign {
            set.push(format!("{group}.X-PM-SIGN:{s}"));
        }
        if let Some(s) = pgp.scheme {
            set.push(format!("{group}.X-PM-SCHEME:{}", s.value()));
        }
        if let Some(m) = pgp.mime {
            set.push(format!("{group}.X-PM-MIMETYPE:{}", m.value()));
        }
        if !has_key(&group, &grouped) {
            for (_, key) in pins
                .iter()
                .filter(|(e, k)| address(e) == email && !k.is_empty() && k.len() <= MAX_KEY)
                .take(MAX_PIN)
            {
                set.push(format!(
                    "{group}.KEY;PREF=1:data:application/pgp-keys;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(key)
                ));
            }
        }
        for s in set {
            out.push_str(&crate::sync::ical::fold(&s));
        }
    }
    if !wrote_version {
        out.insert_str("BEGIN:VCARD\r\n".len(), "VERSION:4.0\r\n");
    }
    out.push_str("END:VCARD\r\n");
    out
}

#[cfg(test)]
#[path = "contact_pgp_tests.rs"]
mod tests;
