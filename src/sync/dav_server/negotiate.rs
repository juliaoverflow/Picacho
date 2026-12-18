//! What form items are given and taken in, and what a request prefers.
//!
//! Items are kept as iCalendar and vCard text; apps may ask for them as
//! jCal (RFC 7265), xCal (RFC 6321), jCard (RFC 7095) or xCard (RFC 6351)
//! instead: by `Accept` on GET, by the `content-type` of a REPORT's or
//! PROPFIND's `calendar-data`/`address-data` (RFC 4791 §9.6, RFC 6352
//! §10.4), and by `Content-Type` on PUT, turned into text before it's
//! kept. Every form of an item has the item's ETag, as other servers give
//! it, so an app writing back what it read in JSON is matched against it.
//!
//! `Prefer` (RFC 8144, and the older `Brief: t`): `return=minimal` leaves
//! properties not found out of PROPFIND and REPORT answers and answers a
//! PROPPATCH that changed everything with no body; `depth-noroot` leaves
//! the collection asked about out of a PROPFIND of depth 1;
//! `return=representation` answers a PUT with the item as it was kept.
use super::*;
use crate::sync::jcal;

/// The most media ranges read from an `Accept` header.
pub const MAX_ACCEPT_RANGES: usize = 32;
/// The most preferences read from `Prefer` headers.
const MAX_PREFERENCES: usize = 16;

/// A form an item is given or taken in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    /// iCalendar or vCard text, as items are kept.
    Text,
    /// jCal or jCard.
    Json,
    /// xCal or xCard.
    Xml,
}

impl Form {
    const ALL: [Form; 3] = [Form::Text, Form::Json, Form::Xml];

    /// Its media type for items of `kind`, without parameters.
    pub fn essence(self, kind: Kind) -> &'static str {
        match (self, kind) {
            (Form::Text, Kind::Calendar) => "text/calendar",
            (Form::Text, Kind::AddressBook) => "text/vcard",
            (Form::Json, Kind::Calendar) => jcal::JCAL_TYPE,
            (Form::Json, Kind::AddressBook) => jcal::JCARD_TYPE,
            (Form::Xml, Kind::Calendar) => jcal::XCAL_TYPE,
            (Form::Xml, Kind::AddressBook) => jcal::XCARD_TYPE,
        }
    }

    /// The `Content-Type` it's given with.
    pub fn content_type(self, kind: Kind) -> String {
        match self {
            Form::Text => kind.media_type().to_owned(),
            _ => format!("{}; charset=utf-8", self.essence(kind)),
        }
    }

    /// The form a media type names for items of `kind`; None for one that
    /// isn't theirs (another kind's included).
    pub fn of(media: &str, kind: Kind) -> Option<Form> {
        let essence = essence(media);
        if kind == Kind::AddressBook && essence == "text/x-vcard" {
            return Some(Form::Text);
        }
        Form::ALL.into_iter().find(|f| f.essence(kind) == essence)
    }

    /// Item text `text` in this form.
    pub fn write(self, kind: Kind, text: &str) -> Result<String> {
        match self {
            Form::Text => Ok(text.to_owned()),
            _ => jcal::from_text(self.essence(kind), text),
        }
    }

    /// Data `data` in this form as item text.
    pub fn read(self, kind: Kind, data: &str) -> Result<String> {
        match self {
            Form::Text => Ok(data.to_owned()),
            _ => jcal::to_text(self.essence(kind), data),
        }
    }

    /// The versions of it a calendar or address book takes (RFC 4791
    /// §5.2.4 `supported-calendar-data`, RFC 6352 §6.2.2
    /// `supported-address-data`).
    fn versions(self, kind: Kind) -> &'static [&'static str] {
        match (self, kind) {
            (_, Kind::Calendar) => &["2.0"],
            (Form::Text, Kind::AddressBook) => &["3.0", "4.0"],
            (_, Kind::AddressBook) => &["4.0"],
        }
    }
}

/// A form and, for vCard text, the version asked for (`3.0`, `4.0`;
/// None: as kept). jCard and xCard are always 4.0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Wanted {
    pub form: Form,
    pub version: Option<&'static str>,
}

impl Wanted {
    pub const TEXT: Wanted = Wanted {
        form: Form::Text,
        version: None,
    };

    fn of(form: Form) -> Self {
        Wanted {
            form,
            version: None,
        }
    }

    /// Item text `text` of `kind` as wanted.
    pub fn write(self, kind: Kind, text: &str) -> Result<String> {
        use crate::sync::carddav::{to_vcard3, to_vcard4};
        if kind == Kind::Calendar {
            return self.form.write(kind, text);
        }
        match (self.form, self.version) {
            (Form::Text, None) => Ok(text.to_owned()),
            (Form::Text, Some("3.0")) => Ok(to_vcard3(text)),
            (Form::Text, Some(_)) => Ok(to_vcard4(text)),
            (form, _) => form.write(kind, &to_vcard4(text)),
        }
    }

    /// The `Content-Type` it's given with.
    pub fn content_type(self, kind: Kind) -> String {
        match (self.form, self.version) {
            (Form::Text, Some(v)) if kind == Kind::AddressBook => {
                format!("text/vcard; charset=utf-8; version={v}")
            }
            (form, _) => form.content_type(kind),
        }
    }
}

/// A vCard version a media range or `address-data` names, of those given.
fn card_version(v: &str) -> Option<&'static str> {
    match v.trim().trim_matches('"') {
        "3.0" => Some("3.0"),
        "4.0" => Some("4.0"),
        _ => None,
    }
}

/// A media range's `version` parameter.
fn version_param(range: &str) -> Option<&str> {
    range.split(';').skip(1).find_map(|p| {
        let (k, v) = p.split_once('=')?;
        k.trim().eq_ignore_ascii_case("version").then_some(v)
    })
}

/// A media type's `type/subtype`, lower case, parameters left out.
fn essence(media: &str) -> String {
    media
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase()
}

/// A media range's quality (`q`, 0 to 1 in thousandths); 1000 where it
/// says none, 0 where it's unreadable.
fn quality(range: &str) -> u16 {
    for param in range.split(';').skip(1) {
        let Some((k, v)) = param.split_once('=') else {
            continue;
        };
        if k.trim().eq_ignore_ascii_case("q") {
            let v = v.trim();
            return match v.parse::<f32>() {
                Ok(q) if (0.0..=1.0).contains(&q) => (q * 1000.0).round() as u16,
                _ => 0,
            };
        }
    }
    1000
}

/// The form `accept` (an `Accept` header) prefers for an item of `kind`:
/// the one of the highest quality, the most specific range saying it;
/// text where none is said or none it names is offered, as a server that
/// ignores `Accept` would answer.
///
/// A vCard text range's `version` (`text/vcard; version=4.0`, RFC 6350
/// §10.1) says the version it's given in; one not offered isn't that
/// form.
pub fn accepted(accept: Option<&str>, kind: Kind) -> Wanted {
    let Some(accept) = accept.filter(|a| !a.trim().is_empty()) else {
        return Wanted::TEXT;
    };
    let ranges: Vec<(String, u16, Option<&'static str>)> = accept
        .split(',')
        .take(MAX_ACCEPT_RANGES)
        .filter_map(|r| {
            let version = match version_param(r) {
                None => None,
                Some(v) if kind == Kind::AddressBook => Some(card_version(v)?),
                Some(_) => None,
            };
            Some((essence(r), quality(r), version))
        })
        .filter(|(e, ..)| !e.is_empty())
        .collect();
    // Each form's quality by the most specific range naming it (the best
    // of those equally specific).
    let mut best: Option<(Wanted, u16)> = None;
    for form in Form::ALL {
        let ty = form.essence(kind);
        let major = ty.split('/').next().unwrap_or_default();
        let mut specificity = 0;
        let mut chosen: Option<(u16, Option<&'static str>)> = None;
        for (e, rq, version) in &ranges {
            let level = if e == ty || (form == Form::Text && Form::of(e, kind) == Some(form)) {
                3
            } else if e.strip_suffix("/*") == Some(major) {
                2
            } else if e == "*/*" {
                1
            } else {
                continue;
            };
            let better = level > specificity
                || (level == specificity && chosen.is_some_and(|(q, _)| *rq > q));
            if better {
                specificity = level;
                chosen = Some((*rq, version.filter(|_| level == 3 && form == Form::Text)));
            }
        }
        // Ties go to the earlier form: text first.
        if let Some((q, version)) = chosen.filter(|(q, _)| *q > 0)
            && best.is_none_or(|(_, b)| q > b)
        {
            best = Some((Wanted { form, version }, q));
        }
    }
    best.map_or(Wanted::TEXT, |(w, _)| w)
}

/// The form a `calendar-data` or `address-data` element asks for (its
/// `content-type` and `version`); Err: the 403 answering one not offered.
pub fn asked_form(element: Option<roxmltree::Node>, kind: Kind) -> Result<Wanted, Response> {
    let Some(element) = element else {
        return Ok(Wanted::TEXT);
    };
    let refusal = || match kind {
        Kind::Calendar => refused(403, "<c:supported-calendar-data/>"),
        Kind::AddressBook => refused(403, "<card:supported-address-data/>"),
    };
    let form = match element.attribute("content-type") {
        None => Form::Text,
        Some(t) => Form::of(t, kind).ok_or_else(refusal)?,
    };
    match element.attribute("version").map(str::trim) {
        None => Ok(Wanted::of(form)),
        Some(v) if form.versions(kind).contains(&v) => Ok(Wanted {
            form,
            version: (kind == Kind::AddressBook && form == Form::Text)
                .then(|| card_version(v))
                .flatten(),
        }),
        Some(_) => Err(refusal()),
    }
}

/// The `calendar-data` or `address-data` element among the properties of
/// `node` (a `propfind`, or a REPORT's root).
pub fn data_element<'a, 'i>(
    node: roxmltree::Node<'a, 'i>,
    kind: Kind,
) -> Option<roxmltree::Node<'a, 'i>> {
    let wanted = match kind {
        Kind::Calendar => (CALDAV, "calendar-data"),
        Kind::AddressBook => (CARDDAV, "address-data"),
    };
    node.children()
        .find(|n| n.has_tag_name((DAV, "prop")))?
        .children()
        .find(|n| n.has_tag_name(wanted))
}

/// `supported-calendar-data` or `supported-address-data`: every form and
/// version taken.
pub fn supported(kind: Kind) -> String {
    let (outer, inner, prefix) = match kind {
        Kind::Calendar => ("supported-calendar-data", "calendar-data", "c"),
        Kind::AddressBook => ("supported-address-data", "address-data-type", "card"),
    };
    let mut out = format!("<{prefix}:{outer}>");
    for form in Form::ALL {
        for v in form.versions(kind) {
            let _ = write!(
                out,
                "<{prefix}:{inner} content-type=\"{}\" version=\"{v}\"/>",
                form.essence(kind)
            );
        }
    }
    let _ = write!(out, "</{prefix}:{outer}>");
    out
}

/// What a request prefers (RFC 8144).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Prefer {
    pub minimal: bool,
    pub representation: bool,
    pub noroot: bool,
}

impl Prefer {
    /// The preferences of `r`'s `Prefer` (and `Brief`) headers. Of two
    /// `return`s, the first is taken (RFC 7240 §2).
    pub fn of(r: &Request) -> Self {
        let mut out = Prefer::default();
        let mut returned = false;
        if let Some(prefer) = &r.prefer {
            for p in prefer.split(',').take(MAX_PREFERENCES) {
                let token = p.split(';').next().unwrap_or_default().trim();
                let (name, value) = match token.split_once('=') {
                    Some((n, v)) => (n.trim(), v.trim().trim_matches('"')),
                    None => (token, ""),
                };
                if name.eq_ignore_ascii_case("return") && !returned {
                    returned = true;
                    out.minimal = value.eq_ignore_ascii_case("minimal");
                    out.representation = value.eq_ignore_ascii_case("representation");
                } else if name.eq_ignore_ascii_case("depth-noroot") {
                    out.noroot = true;
                }
            }
        }
        // `Brief: t`, as Microsoft's and Apple's clients send it: minimal.
        if !returned
            && r.brief
                .as_deref()
                .is_some_and(|b| b.trim().eq_ignore_ascii_case("t"))
        {
            out.minimal = true;
        }
        out
    }

    /// `response` saying which of `applied` were (`Preference-Applied`),
    /// varying by them where any was.
    pub fn applied(response: Response, applied: &[&str]) -> Response {
        if applied.is_empty() {
            return response;
        }
        response
            .header("Preference-Applied", applied.join(", "))
            .header("Vary", "Brief, Prefer")
    }
}

#[cfg(test)]
#[path = "negotiate_tests.rs"]
mod tests;
