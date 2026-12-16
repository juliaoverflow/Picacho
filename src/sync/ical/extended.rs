//! Event Publishing Extensions to iCalendar (RFC 9073) and Relationships
//! (RFC 9253): who takes part and how (PARTICIPANT), where (VLOCATION),
//! with what (VRESOURCE), descriptions with formatting
//! (STYLED-DESCRIPTION), machine-readable data (STRUCTURED-DATA), and
//! links to other things (LINK, CONCEPT, REFID, RELATED-TO's further
//! relationship types and GAP).
//!
//! They stay in an event's kept lines (`Event::kept`), are read from
//! there to show, and are edited by replacing them there
//! (`Event::set_extended`): each item read keeps its lines as they came
//! (`raw`), so what the editor shows unchanged is written back as it was,
//! with parameters and properties it doesn't show.
use super::{
    Event, escape, param, param_value, parse_duration, split_line, split_params, unescape, unfold,
};

/// A PARTICIPANT component (RFC 9073 §7.1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Participant {
    pub uid: String,
    /// PARTICIPANT-TYPE (§6.2): ACTIVE, INACTIVE, SPONSOR, CONTACT,
    /// BOOKING-CONTACT, EMERGENCY-CONTACT, PUBLICITY-CONTACT,
    /// PLANNER-CONTACT, PERFORMER, SPEAKER; uppercase.
    pub kind: String,
    /// CALENDAR-ADDRESS (§6.4): their address (`mailto:` taken off).
    pub address: String,
    /// SUMMARY: their name or what they do.
    pub name: String,
    pub description: String,
    pub url: String,
    /// Its lines as they came (CRLF between them); empty for a new one.
    pub raw: String,
}

/// A VLOCATION component (RFC 9073 §7.2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    pub uid: String,
    /// NAME (RFC 7986 §5.1).
    pub name: String,
    /// LOCATION-TYPE (§6.1), as RFC 4589 names them (`parking`, `airport`…).
    pub kinds: Vec<String>,
    pub description: String,
    pub url: String,
    /// GEO: `latitude;longitude`.
    pub geo: String,
    /// Its lines as they came; empty for a new one.
    pub raw: String,
}

/// A VRESOURCE component (RFC 9073 §7.3).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventResource {
    pub uid: String,
    pub name: String,
    /// RESOURCE-TYPE (§6.3): PROJECTOR, ROOM, REMOTE-CONFERENCE-AUDIO,
    /// REMOTE-CONFERENCE-VIDEO; uppercase.
    pub kind: String,
    pub description: String,
    /// Its lines as they came; empty for a new one.
    pub raw: String,
}

/// STRUCTURED-DATA (RFC 9073 §6.6): data for programs, inline or by URI.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StructuredData {
    /// FMTTYPE (`application/ld+json`…).
    pub media_type: String,
    /// SCHEMA (§5.6): what vocabulary it is in.
    pub schema: String,
    /// The data itself (VALUE=TEXT or BINARY), or where it is (VALUE=URI).
    pub value: String,
    pub is_uri: bool,
    /// Its line as it came; empty for a new one.
    pub raw: String,
}

/// LINK (RFC 9253 §6.2): something the event refers to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Link {
    /// A URI (VALUE=URI), a UID (VALUE=UID) or an XML reference
    /// (VALUE=XML-REFERENCE), as written.
    pub target: String,
    /// VALUE: URI, UID or XML-REFERENCE.
    pub kind: String,
    /// LINKREL (§5.4): `describedby`, `latest-version`, an IANA link
    /// relation or a URI.
    pub rel: String,
    /// LABEL (RFC 7986 §6.1).
    pub label: String,
    pub media_type: String,
    /// Its line as it came; empty for a new one.
    pub raw: String,
}

/// RELATED-TO (RFC 5545 §3.8.4.5, with RFC 9253 §5–§6): another component
/// related to this one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Relation {
    /// The other component: its UID, or a URI or XML reference (RFC 9253
    /// §9.1 lets RELATED-TO be either).
    pub target: String,
    /// RELTYPE: PARENT, CHILD, SIBLING, and RFC 9253 §5.2's FINISHTOSTART,
    /// FINISHTOFINISH, STARTTOFINISH, STARTTOSTART, FIRST, NEXT,
    /// DEPENDS-ON, REFID, CONCEPT; uppercase.
    pub kind: String,
    /// GAP (§5.3): time between the two, in seconds (negative a lead).
    pub gap: Option<i64>,
    /// Its line as it came; empty for a new one.
    pub raw: String,
}

/// STYLED-DESCRIPTION (RFC 9073 §6.5): a description with formatting.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StyledDescription {
    /// FMTTYPE, lowercase; `text/html` where not given (§6.5).
    pub media_type: String,
    /// The text itself (VALUE=TEXT), or where it is (VALUE=URI).
    pub value: String,
    pub is_uri: bool,
    /// DERIVED=TRUE (§5.3): made from another, never changed by clients.
    pub derived: bool,
    /// Its line as it came; empty for a new one.
    pub raw: String,
}

/// Everything of RFC 9073 and RFC 9253 an event has, to edit together
/// (`Event::extended`, `Event::set_extended`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extended {
    pub participants: Vec<Participant>,
    pub places: Vec<Place>,
    pub resources: Vec<EventResource>,
    pub styled: Vec<StyledDescription>,
    pub data: Vec<StructuredData>,
    pub links: Vec<Link>,
    /// CONCEPT values (URIs).
    pub concepts: Vec<String>,
    /// REFID values.
    pub refids: Vec<String>,
    pub relations: Vec<Relation>,
}

/// The most items of each kind read from one event: an object naming
/// thousands is cut short.
const MOST_ITEMS: usize = 200;
/// The top-level properties `set_extended` replaces.
const EXTENDED_PROPERTIES: [&str; 6] = [
    "STYLED-DESCRIPTION",
    "STRUCTURED-DATA",
    "LINK",
    "CONCEPT",
    "REFID",
    "RELATED-TO",
];
/// The sub-components `set_extended` replaces.
const EXTENDED_COMPONENTS: [&str; 3] = ["PARTICIPANT", "VLOCATION", "VRESOURCE"];

/// Each sub-component of a kind in kept lines, as its own lines.
pub(super) fn blocks<'a>(lines: &'a [String], kind: &str) -> Vec<&'a [String]> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut start = None;
    let begin = format!("BEGIN:{kind}");
    for (i, line) in lines.iter().enumerate() {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:") {
            if depth == 0 && upper == begin {
                start = Some(i);
            }
            depth += 1;
        } else if upper.starts_with("END:") {
            depth = depth.saturating_sub(1);
            if depth == 0
                && let Some(s) = start.take()
            {
                out.push(&lines[s..=i]);
            }
        }
    }
    out
}

/// The top-level lines of kept lines (outside sub-components).
fn top_lines(lines: &[String]) -> Vec<&String> {
    let mut depth = 0usize;
    let mut out = Vec::new();
    for line in lines {
        let upper = line.to_ascii_uppercase();
        if upper.starts_with("BEGIN:") {
            depth += 1;
        } else if upper.starts_with("END:") {
            depth = depth.saturating_sub(1);
        } else if depth == 0 {
            out.push(line);
        }
    }
    out
}

/// The lines directly in a block (not in its own sub-components).
fn own<'a>(
    block: &'a [String],
) -> impl Iterator<Item = (String, Vec<(String, String)>, String)> + 'a {
    let inner = if block.len() >= 2 {
        &block[1..block.len() - 1]
    } else {
        &[][..]
    };
    top_lines(inner)
        .into_iter()
        .filter_map(|l| split_line(l))
        .collect::<Vec<_>>()
        .into_iter()
}

fn mailto(v: &str) -> String {
    let v = v.trim();
    match v.get(..7) {
        Some(p) if p.eq_ignore_ascii_case("mailto:") => v[7..].to_owned(),
        _ => v.to_owned(),
    }
}

/// A VLOCATION block read (its BEGIN and END lines included).
pub(super) fn place_of(b: &[String]) -> Place {
    let mut p = Place {
        raw: b.join("\r\n"),
        ..Default::default()
    };
    for (name, _, value) in own(b) {
        match name.as_str() {
            "UID" => p.uid = value.trim().to_owned(),
            "NAME" => p.name = unescape(&value),
            "LOCATION-TYPE" => p.kinds.extend(
                value
                    .split(',')
                    .map(|k| k.trim().to_ascii_lowercase())
                    .filter(|k| !k.is_empty()),
            ),
            "DESCRIPTION" => p.description = unescape(&value),
            "URL" => p.url = value.trim().to_owned(),
            "GEO" => p.geo = value.trim().to_owned(),
            _ => {}
        }
    }
    p
}

/// The largest formatted description fetched by address.
pub const MAX_STYLED_BYTES: u64 = 512 * 1024;
/// How long fetching one may take, and how many redirects it follows.
const STYLED_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(20);
const STYLED_REDIRECTS: usize = 5;

/// Where a formatted description given by address (VALUE=URI) may be
/// fetched from: `https` (any `http` in tests, whose servers are plain) on
/// its default port, with a host and without a user name or password
/// (RFC 9073 §9.1: allowed protocols on well-known ports).
pub fn fetchable_styled(uri: &str) -> Option<url::Url> {
    let uri = uri.trim();
    if uri.is_empty() || uri.len() > 2048 {
        return None;
    }
    let url = url::Url::parse(uri).ok()?;
    let scheme_ok = url.scheme() == "https" || (cfg!(test) && url.scheme() == "http");
    (scheme_ok
        && url.host().is_some()
        && (url.port().is_none() || cfg!(test))
        && url.username().is_empty()
        && url.password().is_none())
    .then_some(url)
}

/// A formatted description at `url` (`fetchable_styled`), as plain text:
/// fetched only when asked (RFC 9073 §10.1), from the internet alone
/// (never this computer or its network), at most `MAX_STYLED_BYTES`,
/// HTML turned into text, other text types as they are.
pub fn fetch_styled(url: &url::Url, tls: native_tls::TlsConnector) -> anyhow::Result<String> {
    use anyhow::{bail, ensure};
    use std::io::Read as _;
    ensure!(
        !crate::sync::public_net::reaches_inside(url),
        t!("sync-public-net-the-address-leads-to-a-local")
    );
    let client = crate::sync::trust::http_client_public(tls)
        .timeout(STYLED_TIMEOUT)
        .https_only(!cfg!(test))
        .dns_resolver(std::sync::Arc::new(crate::sync::public_net::PublicOnly))
        .redirect(crate::sync::public_net::public_redirects(STYLED_REDIRECTS))
        .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let response = client
        .get(url.clone())
        .header(reqwest::header::ACCEPT, "text/html,text/plain;q=0.8")
        .send()?
        .error_for_status()?;
    let kind = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    // §6.5: text/html where it doesn't say; only text is shown.
    if !(kind.is_empty() || kind.starts_with("text/") || kind.contains("xhtml")) {
        bail!(t!("sync-ical-not-a-description"));
    }
    if response
        .content_length()
        .is_some_and(|n| n > MAX_STYLED_BYTES)
    {
        bail!(t!("sync-public-net-the-servers-answer-is-too-large"));
    }
    let mut bytes = Vec::new();
    response
        .take(MAX_STYLED_BYTES + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() as u64 <= MAX_STYLED_BYTES,
        t!("sync-public-net-the-servers-answer-is-too-large")
    );
    let text = String::from_utf8_lossy(&bytes);
    Ok(if kind.is_empty() || kind.contains("html") {
        crate::sync::mime::html_to_text(&text).trim().to_owned()
    } else {
        text.trim().to_owned()
    })
}

/// A new UID for an item made here.
fn new_uid() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// A property line `name:value` with `params` (name, value; empty ones
/// left out) in front of the value.
fn line(name: &str, params: &[(&str, &str)], value: &str) -> String {
    let mut out = name.to_owned();
    for (k, v) in params.iter().filter(|(_, v)| !v.is_empty()) {
        out.push(';');
        out.push_str(k);
        out.push('=');
        out.push_str(&param_value(v));
    }
    out.push(':');
    out.push_str(&value.replace(['\r', '\n'], ""));
    out
}

/// A place's VLOCATION, unfolded: as it came, or made from its fields.
pub(super) fn place_lines(p: &Place) -> Vec<String> {
    if !p.raw.is_empty() {
        return unfold(&p.raw);
    }
    let mut out = vec![
        "BEGIN:VLOCATION".to_owned(),
        format!(
            "UID:{}",
            if p.uid.is_empty() {
                new_uid()
            } else {
                p.uid.clone()
            }
        ),
    ];
    if !p.name.is_empty() {
        out.push(format!("NAME:{}", escape(&p.name)));
    }
    if !p.kinds.is_empty() {
        out.push(format!("LOCATION-TYPE:{}", p.kinds.join(",")));
    }
    if !p.description.is_empty() {
        out.push(format!("DESCRIPTION:{}", escape(&p.description)));
    }
    if !p.url.is_empty() {
        out.push(line("URL", &[], &p.url));
    }
    if !p.geo.is_empty() {
        out.push(line("GEO", &[], &p.geo));
    }
    out.push("END:VLOCATION".to_owned());
    out
}

fn participant_lines(p: &Participant) -> Vec<String> {
    if !p.raw.is_empty() {
        return unfold(&p.raw);
    }
    let mut out = vec![
        "BEGIN:PARTICIPANT".to_owned(),
        format!(
            "UID:{}",
            if p.uid.is_empty() {
                new_uid()
            } else {
                p.uid.clone()
            }
        ),
        // Required (§7.1); someone taking part where it isn't said.
        format!(
            "PARTICIPANT-TYPE:{}",
            if p.kind.is_empty() { "ACTIVE" } else { &p.kind }
        ),
    ];
    if !p.address.is_empty() {
        let address = if p.address.contains(':') {
            p.address.clone()
        } else {
            format!("mailto:{}", p.address)
        };
        out.push(line("CALENDAR-ADDRESS", &[], &address));
    }
    if !p.name.is_empty() {
        out.push(format!("SUMMARY:{}", escape(&p.name)));
    }
    if !p.description.is_empty() {
        out.push(format!("DESCRIPTION:{}", escape(&p.description)));
    }
    if !p.url.is_empty() {
        out.push(line("URL", &[], &p.url));
    }
    out.push("END:PARTICIPANT".to_owned());
    out
}

fn resource_lines(r: &EventResource) -> Vec<String> {
    if !r.raw.is_empty() {
        return unfold(&r.raw);
    }
    let mut out = vec![
        "BEGIN:VRESOURCE".to_owned(),
        format!(
            "UID:{}",
            if r.uid.is_empty() {
                new_uid()
            } else {
                r.uid.clone()
            }
        ),
    ];
    if !r.name.is_empty() {
        out.push(format!("NAME:{}", escape(&r.name)));
    }
    if !r.kind.is_empty() {
        out.push(line("RESOURCE-TYPE", &[], &r.kind));
    }
    if !r.description.is_empty() {
        out.push(format!("DESCRIPTION:{}", escape(&r.description)));
    }
    out.push("END:VRESOURCE".to_owned());
    out
}

fn styled_line(d: &StyledDescription) -> String {
    if !d.raw.is_empty() {
        return d.raw.clone();
    }
    let value = if d.is_uri {
        d.value.clone()
    } else {
        escape(&d.value)
    };
    line(
        "STYLED-DESCRIPTION",
        &[
            ("VALUE", if d.is_uri { "URI" } else { "TEXT" }),
            ("FMTTYPE", &d.media_type),
            ("DERIVED", if d.derived { "TRUE" } else { "" }),
        ],
        &value,
    )
}

fn data_line(d: &StructuredData) -> String {
    if !d.raw.is_empty() {
        return d.raw.clone();
    }
    let value = if d.is_uri {
        d.value.clone()
    } else {
        escape(&d.value)
    };
    line(
        "STRUCTURED-DATA",
        &[
            ("VALUE", if d.is_uri { "URI" } else { "TEXT" }),
            ("FMTTYPE", &d.media_type),
            ("SCHEMA", &d.schema),
        ],
        &value,
    )
}

fn link_line(l: &Link) -> String {
    if !l.raw.is_empty() {
        return l.raw.clone();
    }
    let kind = if l.kind.is_empty() { "URI" } else { &l.kind };
    // RFC 9253 §6.2: a link says how it relates; "related" where unsaid
    // (RFC 8288's registry).
    let rel = if l.rel.is_empty() { "related" } else { &l.rel };
    let target = if kind.eq_ignore_ascii_case("UID") {
        escape(&l.target)
    } else {
        l.target.clone()
    };
    line(
        "LINK",
        &[
            ("VALUE", kind),
            ("LINKREL", rel),
            ("LABEL", &l.label),
            ("FMTTYPE", &l.media_type),
        ],
        &target,
    )
}

fn relation_line(r: &Relation) -> String {
    if !r.raw.is_empty() {
        return r.raw.clone();
    }
    let gap = r.gap.filter(|g| *g != 0).map(gap_value).unwrap_or_default();
    let uri = url::Url::parse(&r.target).is_ok_and(|u| u.has_host() || u.scheme() == "urn");
    let kind = if r.kind.is_empty() { "PARENT" } else { &r.kind };
    // A UID is TEXT (RFC 9253 §9.1): escaped as such.
    let target = if uri {
        r.target.clone()
    } else {
        escape(&r.target)
    };
    line(
        "RELATED-TO",
        &[
            ("VALUE", if uri { "URI" } else { "" }),
            ("RELTYPE", kind),
            ("GAP", &gap),
        ],
        &target,
    )
}

/// A GAP (RFC 9253 §5.3) read: seconds, negative a lead.
pub fn parse_gap(text: &str) -> Option<i64> {
    parse_duration(text)
}

/// A GAP (RFC 9253 §5.3) of `seconds`: `PT15M`, `-PT1H`, `P1D`.
pub fn gap_value(seconds: i64) -> String {
    let sign = if seconds < 0 { "-" } else { "" };
    let s = seconds.unsigned_abs();
    if s.is_multiple_of(86_400) && s > 0 {
        format!("{sign}P{}D", s / 86_400)
    } else if s.is_multiple_of(3600) && s > 0 {
        format!("{sign}PT{}H", s / 3600)
    } else if s.is_multiple_of(60) {
        format!("{sign}PT{}M", s / 60)
    } else {
        format!("{sign}PT{s}S")
    }
}

impl Event {
    /// Who takes part beyond attendees (PARTICIPANT, RFC 9073 §7.1).
    pub fn participants(&self) -> Vec<Participant> {
        let lines = unfold(&self.kept);
        blocks(&lines, "PARTICIPANT")
            .into_iter()
            .take(MOST_ITEMS)
            .map(|b| {
                let mut p = Participant {
                    raw: b.join("\r\n"),
                    ..Default::default()
                };
                for (name, _, value) in own(b) {
                    match name.as_str() {
                        "UID" => p.uid = value.trim().to_owned(),
                        "PARTICIPANT-TYPE" => p.kind = value.trim().to_ascii_uppercase(),
                        "CALENDAR-ADDRESS" => p.address = mailto(&value),
                        "SUMMARY" => p.name = unescape(&value),
                        "DESCRIPTION" => p.description = unescape(&value),
                        "URL" => p.url = value.trim().to_owned(),
                        _ => {}
                    }
                }
                p
            })
            .collect()
    }

    /// Its places (VLOCATION, RFC 9073 §7.2).
    pub fn places(&self) -> Vec<Place> {
        let lines = unfold(&self.kept);
        blocks(&lines, "VLOCATION")
            .into_iter()
            .take(MOST_ITEMS)
            .map(place_of)
            .collect()
    }

    /// What it uses (VRESOURCE, RFC 9073 §7.3).
    pub fn event_resources(&self) -> Vec<EventResource> {
        let lines = unfold(&self.kept);
        blocks(&lines, "VRESOURCE")
            .into_iter()
            .take(MOST_ITEMS)
            .map(|b| {
                let mut r = EventResource {
                    raw: b.join("\r\n"),
                    ..Default::default()
                };
                for (name, _, value) in own(b) {
                    match name.as_str() {
                        "UID" => r.uid = value.trim().to_owned(),
                        "NAME" => r.name = unescape(&value),
                        "RESOURCE-TYPE" => r.kind = value.trim().to_ascii_uppercase(),
                        "DESCRIPTION" => r.description = unescape(&value),
                        _ => {}
                    }
                }
                r
            })
            .collect()
    }

    /// Its descriptions with formatting (STYLED-DESCRIPTION, RFC 9073
    /// §6.5), inline and by address, in order.
    pub fn styled_descriptions(&self) -> Vec<StyledDescription> {
        let lines = unfold(&self.kept);
        top_lines(&lines)
            .into_iter()
            .filter_map(|l| {
                let (name, params, value) = split_line(l)?;
                if name != "STYLED-DESCRIPTION" {
                    return None;
                }
                let is_uri = param(&params, "VALUE").is_some_and(|v| v.eq_ignore_ascii_case("URI"));
                // §6.5: other value types are passed over.
                if param(&params, "VALUE").is_some_and(|v| {
                    !v.eq_ignore_ascii_case("URI") && !v.eq_ignore_ascii_case("TEXT")
                }) {
                    return None;
                }
                Some(StyledDescription {
                    media_type: param(&params, "FMTTYPE")
                        .unwrap_or("text/html")
                        .to_ascii_lowercase(),
                    value: if is_uri {
                        value.trim().to_owned()
                    } else {
                        unescape(&value)
                    },
                    is_uri,
                    derived: param(&params, "DERIVED")
                        .is_some_and(|d| d.eq_ignore_ascii_case("TRUE")),
                    raw: l.clone(),
                })
            })
            .take(MOST_ITEMS)
            .collect()
    }

    /// Its description with formatting (STYLED-DESCRIPTION, RFC 9073
    /// §6.5): (media type, text), the first written inline, unless it is
    /// marked derived from DESCRIPTION (§5.5 `DERIVED=TRUE`).
    pub fn styled_description(&self) -> Option<(String, String)> {
        self.styled_descriptions()
            .into_iter()
            .find(|d| !d.derived && !d.is_uri)
            .map(|d| (d.media_type, d.value))
    }

    /// Where its description with formatting is, where it's given by
    /// address alone (STYLED-DESCRIPTION;VALUE=URI): fetched only when
    /// asked (RFC 9073 §9.1, §10.1).
    pub fn styled_description_uri(&self) -> Option<String> {
        let all = self.styled_descriptions();
        if all.iter().any(|d| !d.is_uri && !d.derived) {
            return None;
        }
        all.into_iter()
            .find(|d| d.is_uri && !d.derived)
            .map(|d| d.value)
    }

    /// Its data for programs (STRUCTURED-DATA, RFC 9073 §6.6).
    pub fn structured_data(&self) -> Vec<StructuredData> {
        let lines = unfold(&self.kept);
        top_lines(&lines)
            .into_iter()
            .filter_map(|l| split_line(l).map(|p| (l, p)))
            .filter(|(_, (n, _, _))| n == "STRUCTURED-DATA")
            .take(MOST_ITEMS)
            .map(|(l, (_, params, value))| {
                let is_uri = param(&params, "VALUE").is_some_and(|v| v.eq_ignore_ascii_case("URI"));
                StructuredData {
                    media_type: param(&params, "FMTTYPE").unwrap_or_default().to_owned(),
                    schema: param(&params, "SCHEMA").unwrap_or_default().to_owned(),
                    value: if is_uri {
                        value.trim().to_owned()
                    } else {
                        unescape(&value)
                    },
                    is_uri,
                    raw: l.clone(),
                }
            })
            .collect()
    }

    /// What it links to (LINK, RFC 9253 §6.2).
    pub fn links(&self) -> Vec<Link> {
        let lines = unfold(&self.kept);
        top_lines(&lines)
            .into_iter()
            .filter(|l| {
                l.get(..5).is_some_and(|n| {
                    n.eq_ignore_ascii_case("LINK;") || n.eq_ignore_ascii_case("LINK:")
                })
            })
            .take(MOST_ITEMS)
            .filter_map(|l| {
                let (known, _) = split_params(l, &["VALUE", "LINKREL", "LABEL", "FMTTYPE"]);
                let (_, _, value) = split_line(l)?;
                let get = |k: &str| {
                    known
                        .iter()
                        .find(|(n, _)| n == k)
                        .map(|(_, v)| v.clone())
                        .unwrap_or_default()
                };
                let kind = get("VALUE").to_ascii_uppercase();
                Some(Link {
                    target: if kind == "UID" {
                        unescape(value.trim())
                    } else {
                        value.trim().to_owned()
                    },
                    kind: if kind.is_empty() { "URI".into() } else { kind },
                    rel: get("LINKREL"),
                    label: get("LABEL"),
                    media_type: get("FMTTYPE"),
                    raw: l.clone(),
                })
            })
            .collect()
    }

    /// What it is about (CONCEPT, RFC 9253 §6.1): URIs naming categories.
    pub fn concepts(&self) -> Vec<String> {
        self.top_values("CONCEPT")
    }

    /// Keys grouping it with others (REFID, RFC 9253 §6.3).
    pub fn refids(&self) -> Vec<String> {
        self.top_values("REFID")
            .into_iter()
            .map(|r| unescape(&r))
            .collect()
    }

    fn top_values(&self, property: &str) -> Vec<String> {
        let lines = unfold(&self.kept);
        top_lines(&lines)
            .into_iter()
            .filter_map(|l| split_line(l))
            .filter(|(n, _, _)| n == property)
            .map(|(_, _, v)| v.trim().to_owned())
            .filter(|v| !v.is_empty())
            .take(MOST_ITEMS)
            .collect()
    }

    /// Its relations other than to its parent task (RELATED-TO, with RFC
    /// 9253's types and GAP), the parent's being `Event::parent`.
    pub fn relations(&self) -> Vec<Relation> {
        let lines = unfold(&self.kept);
        top_lines(&lines)
            .into_iter()
            .filter_map(|l| split_line(l).map(|p| (l, p)))
            .filter(|(_, (n, _, _))| n == "RELATED-TO")
            .take(MOST_ITEMS)
            .map(|(l, (_, params, value))| Relation {
                target: if param(&params, "VALUE").is_some_and(|v| v.eq_ignore_ascii_case("URI")) {
                    value.trim().to_owned()
                } else {
                    unescape(value.trim())
                },
                kind: param(&params, "RELTYPE")
                    .unwrap_or("PARENT")
                    .to_ascii_uppercase(),
                gap: param(&params, "GAP").and_then(parse_duration),
                raw: l.clone(),
            })
            .collect()
    }

    /// Everything of RFC 9073 and RFC 9253 it has, to edit.
    pub fn extended(&self) -> Extended {
        Extended {
            participants: self.participants(),
            places: self.places(),
            resources: self.event_resources(),
            styled: self.styled_descriptions(),
            data: self.structured_data(),
            links: self.links(),
            concepts: self.concepts(),
            refids: self.refids(),
            relations: self.relations(),
        }
    }

    /// Replaces what it has of RFC 9073 and RFC 9253 with `x`: items with
    /// their lines as they came (`raw`) are written so, the others made
    /// from their fields. Properties go before the kept sub-components
    /// (RFC 5545 §3.6.1 has them first), sub-components after.
    pub fn set_extended(&mut self, x: &Extended) {
        let lines = unfold(&self.kept);
        let mut properties: Vec<String> = Vec::new();
        let mut components: Vec<String> = Vec::new();
        let mut depth = 0usize;
        let mut skipping = false;
        for l in &lines {
            let upper = l.to_ascii_uppercase();
            if let Some(kind) = upper.strip_prefix("BEGIN:") {
                if depth == 0 {
                    skipping = EXTENDED_COMPONENTS.contains(&kind);
                }
                depth += 1;
                if !skipping {
                    components.push(l.clone());
                }
                continue;
            }
            if upper.starts_with("END:") {
                depth = depth.saturating_sub(1);
                if !skipping {
                    components.push(l.clone());
                }
                if depth == 0 {
                    skipping = false;
                }
                continue;
            }
            if depth > 0 {
                if !skipping {
                    components.push(l.clone());
                }
                continue;
            }
            let name = split_line(l).map(|(n, ..)| n).unwrap_or_default();
            if !EXTENDED_PROPERTIES.contains(&name.as_str()) {
                properties.push(l.clone());
            }
        }
        properties.extend(x.styled.iter().map(styled_line));
        properties.extend(x.data.iter().map(data_line));
        properties.extend(x.links.iter().map(link_line));
        let held_concepts = self.top_lines_named("CONCEPT");
        for c in &x.concepts {
            match held_concepts.iter().find(|(v, _)| v == c) {
                Some((_, raw)) => properties.push(raw.clone()),
                None => properties.push(line("CONCEPT", &[], c)),
            }
        }
        let held_refids = self.top_lines_named("REFID");
        for r in &x.refids {
            match held_refids.iter().find(|(v, _)| unescape(v) == *r) {
                Some((_, raw)) => properties.push(raw.clone()),
                None => properties.push(format!("REFID:{}", escape(r))),
            }
        }
        properties.extend(x.relations.iter().map(relation_line));
        for p in &x.participants {
            components.extend(participant_lines(p));
        }
        for p in &x.places {
            components.extend(place_lines(p));
        }
        for r in &x.resources {
            components.extend(resource_lines(r));
        }
        properties.extend(components);
        self.kept = if properties.is_empty() {
            String::new()
        } else {
            properties.join("\r\n") + "\r\n"
        };
    }

    /// Its top-level lines named `name`: (value, the line).
    fn top_lines_named(&self, name: &str) -> Vec<(String, String)> {
        let lines = unfold(&self.kept);
        top_lines(&lines)
            .into_iter()
            .filter_map(|l| {
                let (n, _, v) = split_line(l)?;
                (n == name).then(|| (v.trim().to_owned(), l.clone()))
            })
            .collect()
    }

    /// The rows these add to what an invitation shows (`Event::details`).
    pub(super) fn extended_details(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        let people: Vec<String> = self
            .participants()
            .into_iter()
            .filter(|p| !p.name.is_empty() || !p.address.is_empty())
            .map(|p| {
                let who = match (p.name.is_empty(), p.address.is_empty()) {
                    (false, false) => format!("{} <{}>", p.name, p.address),
                    (false, true) => p.name,
                    _ => p.address,
                };
                if p.kind.is_empty() {
                    who
                } else {
                    format!("{who} ({})", p.kind.to_lowercase().replace('-', " "))
                }
            })
            .collect();
        if !people.is_empty() {
            out.push((t!("sync-ical-participants"), people.join("; ")));
        }
        let places: Vec<String> = self
            .places()
            .into_iter()
            .map(|p| {
                let mut text = if p.name.is_empty() {
                    p.description.clone()
                } else {
                    p.name.clone()
                };
                if !p.kinds.is_empty() {
                    text = format!("{text} ({})", p.kinds.join(", "));
                }
                text
            })
            .filter(|t| !t.trim().is_empty())
            .collect();
        if !places.is_empty() {
            out.push((t!("sync-ical-places"), places.join("; ")));
        }
        let things: Vec<String> = self
            .event_resources()
            .into_iter()
            .map(|r| {
                if r.name.is_empty() {
                    r.kind.to_lowercase().replace('-', " ")
                } else {
                    r.name
                }
            })
            .filter(|t| !t.is_empty())
            .collect();
        if !things.is_empty() {
            out.push((t!("sync-ical-resources"), things.join(", ")));
        }
        let links: Vec<String> = self
            .links()
            .into_iter()
            .filter(|l| l.kind == "URI")
            .map(|l| {
                if l.label.is_empty() {
                    l.target
                } else {
                    format!("{}: {}", l.label, l.target)
                }
            })
            .collect();
        if !links.is_empty() {
            out.push((t!("sync-ical-links"), links.join("; ")));
        }
        let concepts = self.concepts();
        if !concepts.is_empty() {
            out.push((t!("sync-ical-about"), concepts.join(", ")));
        }
        // RFC 9253 §5: how it stands to other events (one following
        // another, a gap between), and the groups it is in (REFID).
        let related: Vec<String> = self
            .relations()
            .into_iter()
            .map(|r| match r.gap {
                Some(g) if g != 0 => t!(
                    "sync-ical-related-with-gap",
                    kind = r.kind.to_lowercase(),
                    target = r.target,
                    minutes = g / 60
                ),
                _ => t!(
                    "sync-ical-related",
                    kind = r.kind.to_lowercase(),
                    target = r.target
                ),
            })
            .collect();
        if !related.is_empty() {
            out.push((t!("sync-ical-related-to"), related.join("; ")));
        }
        let groups = self.refids();
        if !groups.is_empty() {
            out.push((t!("sync-ical-groups"), groups.join(", ")));
        }
        // RFC 9073 §6.6: data for programs, named by what it is.
        let data: Vec<String> = self
            .structured_data()
            .into_iter()
            .map(|d| {
                if d.schema.is_empty() {
                    d.media_type
                } else {
                    d.schema
                }
            })
            .filter(|d| !d.is_empty())
            .collect();
        if !data.is_empty() {
            out.push((t!("sync-ical-data"), data.join(", ")));
        }
        // RFC 9073 §6.5: a formatted description by address, read only
        // when asked; its address meanwhile.
        if let Some(uri) = self.styled_description_uri() {
            out.push((t!("sync-ical-formatted-notes"), uri));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::parse;

    #[test]
    fn publishing_and_relationship_extensions_are_read() {
        let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:e\r\nDTSTART:20261124T090000Z\r\nDTEND:20261124T100000Z\r\nSUMMARY:Talk\r\nSTYLED-DESCRIPTION;VALUE=TEXT;FMTTYPE=text/html:<p>A <b>long</b> talk</p>\r\nSTRUCTURED-DATA;VALUE=TEXT;FMTTYPE=application/ld+json;SCHEMA=\"https://schema.org/SportsEvent\":{\"@type\":\"Event\"}\r\nLINK;LINKREL=describedby;LABEL=Agenda;VALUE=URI:https://example.com/agenda\r\nLINK;VALUE=UID;LINKREL=latest-version:abc\r\nCONCEPT:https://example.com/tags/rust\r\nREFID:conf-2026\r\nRELATED-TO;RELTYPE=FINISHTOSTART;GAP=PT15M:other-uid\r\nBEGIN:PARTICIPANT\r\nUID:p1\r\nPARTICIPANT-TYPE:SPEAKER\r\nCALENDAR-ADDRESS:mailto:bo@example.se\r\nSUMMARY:Bo Ek\r\nEND:PARTICIPANT\r\nBEGIN:VLOCATION\r\nUID:l1\r\nNAME:Hall A\r\nLOCATION-TYPE:industrial,parking\r\nEND:VLOCATION\r\nBEGIN:VRESOURCE\r\nUID:r1\r\nRESOURCE-TYPE:PROJECTOR\r\nEND:VRESOURCE\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let e = parse(text).events.remove(0);
        assert_eq!(e.participants()[0].address, "bo@example.se");
        assert_eq!(e.participants()[0].kind, "SPEAKER");
        assert_eq!(
            e.places()[0].kinds,
            vec!["industrial".to_owned(), "parking".to_owned()]
        );
        assert_eq!(e.event_resources()[0].kind, "PROJECTOR");
        assert_eq!(e.styled_description().unwrap().0, "text/html");
        // Without a plain DESCRIPTION, the styled one's text is shown.
        assert_eq!(e.description, "A long talk");
        let data = &e.structured_data()[0];
        assert_eq!(
            (data.media_type.as_str(), data.schema.as_str()),
            ("application/ld+json", "https://schema.org/SportsEvent")
        );
        let links = e.links();
        assert_eq!(links[0].label, "Agenda");
        assert_eq!(links[1].kind, "UID");
        assert_eq!(
            e.concepts(),
            vec!["https://example.com/tags/rust".to_owned()]
        );
        assert_eq!(e.refids(), vec!["conf-2026".to_owned()]);
        let rel = &e.relations()[0];
        assert_eq!((rel.kind.as_str(), rel.gap), ("FINISHTOSTART", Some(900)));
        let details = e.details();
        assert!(
            details
                .iter()
                .any(|(_, v)| v.contains("Bo Ek <bo@example.se> (speaker)")),
            "{details:?}"
        );
        assert!(
            details
                .iter()
                .any(|(_, v)| v.contains("Hall A (industrial, parking)")),
            "{details:?}"
        );
        assert!(
            details
                .iter()
                .any(|(_, v)| v == "Agenda: https://example.com/agenda"),
            "{details:?}"
        );
        // Written back, all of it stays.
        let out = super::super::write_event(&e);
        for kept in [
            "BEGIN:PARTICIPANT",
            "BEGIN:VLOCATION",
            "STYLED-DESCRIPTION",
            "LINK;",
            "CONCEPT:",
            "REFID:",
            "GAP=PT15M",
        ] {
            assert!(out.contains(kept), "{kept}: {out}");
        }
    }
    /// Edited: unchanged items are written as they came (parameters and
    /// properties not shown too), changed and new ones from their fields,
    /// removed ones gone; what isn't RFC 9073's or 9253's stays.
    #[test]
    fn extensions_are_edited() {
        use super::*;
        let text = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:e\r\nDTSTART:20261124T090000Z\r\nDTEND:20261124T100000Z\r\nSUMMARY:Talk\r\nX-OTHER:stays\r\nLINK;LINKREL=describedby;LABEL=Agenda;X-P=1;VALUE=URI:https://example.com/agenda\r\nCONCEPT;X-Q=2:https://example.com/tags/rust\r\nREFID:conf-2026\r\nRELATED-TO;RELTYPE=NEXT:b\r\nBEGIN:PARTICIPANT\r\nUID:p1\r\nPARTICIPANT-TYPE:SPEAKER\r\nSUMMARY:Bo Ek\r\nX-SECRET:kept\r\nEND:PARTICIPANT\r\nBEGIN:VLOCATION\r\nUID:l1\r\nNAME:Hall A\r\nEND:VLOCATION\r\nBEGIN:VALARM\r\nACTION:AUDIO\r\nTRIGGER:-PT5M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let mut e = parse(text).events.remove(0);
        let mut x = e.extended();
        x.places.clear();
        x.participants.push(Participant {
            kind: "SPONSOR".into(),
            name: "Acme; Inc".into(),
            address: "acme@example.com".into(),
            ..Default::default()
        });
        x.resources.push(EventResource {
            kind: "PROJECTOR".into(),
            name: "Beamer".into(),
            ..Default::default()
        });
        x.relations.push(Relation {
            target: "c".into(),
            kind: "FINISHTOSTART".into(),
            gap: Some(-900),
            ..Default::default()
        });
        x.data.push(StructuredData {
            media_type: "application/ld+json".into(),
            schema: "https://schema.org".into(),
            value: "{\"a\":1}".into(),
            ..Default::default()
        });
        x.styled.push(StyledDescription {
            media_type: "text/html".into(),
            value: "<p>Hi</p>".into(),
            ..Default::default()
        });
        x.concepts.push("https://example.com/tags/gpui".into());
        x.refids.push("track, b".into());
        e.set_extended(&x);
        let kept = &e.kept;
        assert!(kept.contains("X-OTHER:stays"));
        assert!(kept.contains("X-P=1"), "{kept}");
        assert!(kept.contains("CONCEPT;X-Q=2:"));
        assert!(kept.contains("X-SECRET:kept"));
        assert!(!kept.contains("Hall A"));
        assert!(kept.contains("BEGIN:VALARM"));
        assert!(kept.contains("SUMMARY:Acme\\; Inc"), "{kept}");
        assert!(kept.contains("CALENDAR-ADDRESS:mailto:acme@example.com"));
        assert!(kept.contains("RESOURCE-TYPE:PROJECTOR"));
        assert!(kept.contains("RELATED-TO;RELTYPE=FINISHTOSTART;GAP=-PT15M:c"));
        assert!(kept.contains(
            "STRUCTURED-DATA;VALUE=TEXT;FMTTYPE=application/ld+json;SCHEMA=\"https://schema.org\":"
        ));
        assert!(kept.contains("STYLED-DESCRIPTION;VALUE=TEXT;FMTTYPE=text/html:<p>Hi</p>"));
        assert!(kept.contains("REFID:track\\, b"));
        // Properties before the sub-components.
        let first_begin = kept.find("BEGIN:").unwrap();
        assert!(kept.rfind("REFID").unwrap() < first_begin);
        // Read back the same.
        let again = parse(&format!(
            "BEGIN:VCALENDAR\r\n{}END:VCALENDAR\r\n",
            super::super::write_event(&e)
        ))
        .events
        .remove(0);
        let y = again.extended();
        assert_eq!(y.participants.len(), 2);
        assert_eq!(y.participants[1].name, "Acme; Inc");
        assert_eq!(y.relations[1].gap, Some(-900));
        assert_eq!(y.refids, ["conf-2026", "track, b"]);
        assert_eq!(again.styled_description().unwrap().1, "<p>Hi</p>");
    }

    /// A formatted description by address is fetched only from https on
    /// its default port, without a password in it.
    #[test]
    fn only_some_addresses_are_fetched() {
        use super::fetchable_styled;
        assert!(fetchable_styled("https://example.org/desc.html").is_some());
        assert!(fetchable_styled("ftp://example.org/desc.html").is_none());
        assert!(fetchable_styled("https://u:p@example.org/").is_none());
        assert!(fetchable_styled("file:///etc/passwd").is_none());
        let e = parse("BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nUID:e\r\nDTSTART:20261124T090000Z\r\nSTYLED-DESCRIPTION;VALUE=URI:https://example.org/d.html\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n").events.remove(0);
        assert_eq!(
            e.styled_description_uri().as_deref(),
            Some("https://example.org/d.html")
        );
        assert!(e.styled_description().is_none());
        assert!(
            e.details()
                .iter()
                .any(|(_, v)| v == "https://example.org/d.html")
        );
    }
}
