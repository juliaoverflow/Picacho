//! Event Publishing Extensions to iCalendar (RFC 9073) and Relationships
//! (RFC 9253): who takes part and how (PARTICIPANT), where (VLOCATION),
//! with what (VRESOURCE), descriptions with formatting
//! (STYLED-DESCRIPTION), machine-readable data (STRUCTURED-DATA), and
//! links to other things (LINK, CONCEPT, REFID, RELATED-TO's further
//! relationship types and GAP).
//!
//! Picacho doesn't edit these: they stay in an event's kept lines
//! (`Event::kept`), and are read from there to show.
use super::{Event, param, parse_duration, split_line, split_params, unescape, unfold};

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
}

/// Each sub-component of a kind in kept lines, as its own lines.
fn blocks<'a>(lines: &'a [String], kind: &str) -> Vec<&'a [String]> {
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

impl Event {
    /// Who takes part beyond attendees (PARTICIPANT, RFC 9073 §7.1).
    pub fn participants(&self) -> Vec<Participant> {
        let lines = unfold(&self.kept);
        blocks(&lines, "PARTICIPANT")
            .into_iter()
            .map(|b| {
                let mut p = Participant::default();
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
            .map(|b| {
                let mut p = Place::default();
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
            })
            .collect()
    }

    /// What it uses (VRESOURCE, RFC 9073 §7.3).
    pub fn event_resources(&self) -> Vec<EventResource> {
        let lines = unfold(&self.kept);
        blocks(&lines, "VRESOURCE")
            .into_iter()
            .map(|b| {
                let mut r = EventResource::default();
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

    /// Its description with formatting (STYLED-DESCRIPTION, RFC 9073
    /// §6.5): (media type, text), the first written inline, unless it is
    /// marked derived from DESCRIPTION (§5.5 `DERIVED=TRUE`).
    pub fn styled_description(&self) -> Option<(String, String)> {
        let lines = unfold(&self.kept);
        top_lines(&lines).into_iter().find_map(|l| {
            let (name, params, value) = split_line(l)?;
            if name != "STYLED-DESCRIPTION"
                || param(&params, "DERIVED").is_some_and(|d| d.eq_ignore_ascii_case("TRUE"))
                || param(&params, "VALUE").is_some_and(|v| v.eq_ignore_ascii_case("URI"))
            {
                return None;
            }
            let kind = param(&params, "FMTTYPE")
                .unwrap_or("text/html")
                .to_ascii_lowercase();
            Some((kind, unescape(&value)))
        })
    }

    /// Its data for programs (STRUCTURED-DATA, RFC 9073 §6.6).
    pub fn structured_data(&self) -> Vec<StructuredData> {
        let lines = unfold(&self.kept);
        top_lines(&lines)
            .into_iter()
            .filter_map(|l| split_line(l))
            .filter(|(n, _, _)| n == "STRUCTURED-DATA")
            .map(|(_, params, value)| {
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
                    target: value.trim().to_owned(),
                    kind: if kind.is_empty() { "URI".into() } else { kind },
                    rel: get("LINKREL"),
                    label: get("LABEL"),
                    media_type: get("FMTTYPE"),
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
            .collect()
    }

    /// Its relations other than to its parent task (RELATED-TO, with RFC
    /// 9253's types and GAP), the parent's being `Event::parent`.
    pub fn relations(&self) -> Vec<Relation> {
        let lines = unfold(&self.kept);
        top_lines(&lines)
            .into_iter()
            .filter_map(|l| split_line(l))
            .filter(|(n, _, _)| n == "RELATED-TO")
            .map(|(_, params, value)| Relation {
                target: value.trim().to_owned(),
                kind: param(&params, "RELTYPE")
                    .unwrap_or("PARENT")
                    .to_ascii_uppercase(),
                gap: param(&params, "GAP").and_then(parse_duration),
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
}
