//! PROPPATCH (RFC 4918 §9.2): a collection's `displayname` and, for a
//! calendar, Apple's `calendar-color` change it at its account
//! (`Repository::retitle`); the live properties the server works out are
//! protected; every other property is kept as the app gave it, a dead
//! property (`DeadProp`), and given back by PROPFIND. All or nothing: one
//! refused, none is changed.
use super::*;

/// The most dead properties kept on one collection or item.
pub const MAX_DEAD_PROPS: usize = 64;
/// The largest dead property kept, as XML.
pub const MAX_PROP_VALUE: usize = 16 * 1024;
/// How deep a dead property's XML may nest.
const MAX_XML_DEPTH: usize = 16;
/// The longest display name taken.
const MAX_DISPLAY_NAME: usize = 255;

const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

/// Whether `name` can be written back as an element's local name.
fn name_ok(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && name
            .chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '_')
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

fn write_children(out: &mut String, node: roxmltree::Node, depth: usize, max: usize) -> Option<()> {
    for child in node.children() {
        if out.len() > max {
            return None;
        }
        if child.is_text() {
            out.push_str(&escape(child.text().unwrap_or_default()));
            continue;
        }
        if !child.is_element() {
            continue;
        }
        if depth >= MAX_XML_DEPTH {
            return None;
        }
        let tag = child.tag_name();
        if !name_ok(tag.name()) {
            return None;
        }
        let name = match tag.namespace().filter(|ns| !ns.is_empty()) {
            Some(ns) => {
                let _ = write!(
                    out,
                    "<p{depth}:{} xmlns:p{depth}=\"{}\"",
                    tag.name(),
                    escape(ns)
                );
                format!("p{depth}:{}", tag.name())
            }
            None => {
                let _ = write!(out, "<{}", tag.name());
                tag.name().to_owned()
            }
        };
        for (i, a) in child.attributes().enumerate() {
            if !name_ok(a.name()) {
                return None;
            }
            let v = escape(a.value());
            match a.namespace().filter(|ns| !ns.is_empty()) {
                Some(XML_NS) => {
                    let _ = write!(out, " xml:{}=\"{v}\"", a.name());
                }
                Some(ns) => {
                    let _ = write!(
                        out,
                        " xmlns:a{depth}x{i}=\"{}\" a{depth}x{i}:{}=\"{v}\"",
                        escape(ns),
                        a.name()
                    );
                }
                None => {
                    let _ = write!(out, " {}=\"{v}\"", a.name());
                }
            }
        }
        out.push('>');
        write_children(out, child, depth + 1, max)?;
        let _ = write!(out, "</{name}>");
    }
    (out.len() <= max).then_some(())
}

/// `node`'s content as XML that stands on its own (each element declares
/// its namespace), at most `max` octets; None past that, or nested too
/// deep.
pub(super) fn inner_xml(node: roxmltree::Node, max: usize) -> Option<String> {
    let mut out = String::new();
    write_children(&mut out, node, 0, max)?;
    Some(out)
}

/// A dead property as an element of a `prop`.
pub(super) fn dead_xml(d: &DeadProp) -> String {
    if !name_ok(&d.name) {
        return String::new();
    }
    if d.ns.is_empty() {
        return format!("<{0}>{1}</{0}>", d.name, d.value);
    }
    format!(
        "<y:{0} xmlns:y=\"{1}\">{2}</y:{0}>",
        d.name,
        escape(&d.ns),
        d.value
    )
}

/// The dead properties of what's at `path` (none where it holds none).
pub(super) fn dead_at(repo: &dyn Repository, path: &str) -> Vec<DeadProp> {
    let kept = match target(path) {
        Target::Collection(_, id) => repo.dead_props(id, None),
        Target::Item(_, id, name) => repo.dead_props(id, Some(name)),
        _ => return Vec::new(),
    };
    kept.unwrap_or_default()
}

/// Whether a property is one the server works out, which can't be set.
pub(super) fn protected(p: &Prop) -> bool {
    const DAV_LIVE: &[&str] = &[
        "resourcetype",
        "getetag",
        "getcontenttype",
        "getcontentlength",
        "getlastmodified",
        "creationdate",
        "lockdiscovery",
        "supportedlock",
        "sync-token",
        "current-user-privilege-set",
        "current-user-principal",
        "principal-URL",
        "owner",
        "group",
        "acl",
        "acl-restrictions",
        "supported-privilege-set",
        "inherited-acl-set",
        "principal-collection-set",
        "supported-report-set",
        "resource-id",
        "parent-set",
        "add-member",
        "invite",
        "share-access",
        "share-resource-uri",
        "sharer-resource-uri",
        "alternate-URI-set",
        "group-membership",
        "group-member-set",
        "quota-available-bytes",
        "quota-used-bytes",
    ];
    const CALDAV_LIVE: &[&str] = &[
        "calendar-home-set",
        "supported-calendar-component-set",
        "supported-calendar-data",
        "supported-collation-set",
        "max-resource-size",
        "min-date-time",
        "max-date-time",
        "max-instances",
        "max-attendees-per-instance",
        "calendar-data",
        "schedule-inbox-URL",
        "schedule-outbox-URL",
        "schedule-default-calendar-URL",
        "calendar-user-address-set",
        "calendar-user-type",
        "managed-attachments-server-URL",
        "max-attachment-size",
        "max-attachments-per-resource",
        "schedule-tag",
        "calendar-availability",
    ];
    const CARDDAV_LIVE: &[&str] = &[
        "addressbook-home-set",
        "supported-address-data",
        "supported-collation-set",
        "max-resource-size",
        "address-data",
    ];
    let among = |list: &[&str]| list.contains(&p.name.as_str());
    match p.ns.as_str() {
        DAV => among(DAV_LIVE),
        CALDAV => among(CALDAV_LIVE),
        CARDDAV => among(CARDDAV_LIVE),
        CS => matches!(
            p.name.as_str(),
            "getctag" | "invite" | "allowed-sharing-modes"
        ),
        acl::OC => p.name == "invite",
        _ => false,
    }
}

/// A colour as `calendar-color` gives it (`#RRGGBB`, maybe with alpha), as
/// `#RRGGBB`.
fn color(text: &str) -> Option<String> {
    let t = text.trim();
    let hex = t.strip_prefix('#')?;
    ((hex.len() == 6 || hex.len() == 8) && hex.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| format!("#{}", &hex[..6]).to_ascii_uppercase())
}

/// Whether a `calendar-timezone` set is an iCalendar object of one
/// VTIMEZONE (RFC 4791 §5.2.2), and a `calendar-timezone-id` a zone the
/// time zone database knows (RFC 7809 §5.2): the precondition failed
/// where it isn't.
fn zone_refusal(p: &Prop, node: roxmltree::Node) -> Option<&'static str> {
    let text = node.text().unwrap_or_default();
    if p.is(CALDAV, "calendar-timezone") {
        let lines = crate::sync::ical::unfold(text);
        let said = |what: &str| {
            lines
                .iter()
                .filter(|l| l.trim().eq_ignore_ascii_case(what))
                .count()
        };
        let one = said("BEGIN:VCALENDAR") == 1
            && said("BEGIN:VTIMEZONE") == 1
            && said("END:VTIMEZONE") == 1
            && !lines.iter().any(|l| {
                let u = l.trim().to_ascii_uppercase();
                [
                    "BEGIN:VEVENT",
                    "BEGIN:VTODO",
                    "BEGIN:VJOURNAL",
                    "BEGIN:VFREEBUSY",
                ]
                .contains(&u.as_str())
            });
        return (!one).then_some("<c:valid-calendar-data/>");
    }
    if p.is(CALDAV, "calendar-timezone-id") {
        return text
            .trim()
            .parse::<chrono_tz::Tz>()
            .is_err()
            .then_some("<c:valid-timezone/>");
    }
    None
}

/// How one property of the request went: its status and, for a refusal,
/// the precondition it failed.
struct Outcome {
    prop: Prop,
    status: u16,
    error: Option<&'static str>,
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        403 => "Forbidden",
        409 => "Conflict",
        424 => "Failed Dependency",
        507 => "Insufficient Storage",
        _ => "Error",
    }
}

fn answered(path: &str, outcomes: &[Outcome]) -> Response {
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><d:multistatus {NAMESPACES}><d:response><d:href>{}</d:href>",
        href(path)
    );
    let mut statuses: Vec<(u16, Option<&str>)> =
        outcomes.iter().map(|o| (o.status, o.error)).collect();
    statuses.sort_unstable();
    statuses.dedup();
    for (status, error) in statuses {
        out.push_str("<d:propstat><d:prop>");
        for (i, o) in outcomes
            .iter()
            .enumerate()
            .filter(|(_, o)| o.status == status && o.error == error)
        {
            let _ = write!(
                out,
                "<x{i}:{} xmlns:x{i}=\"{}\"/>",
                o.prop.name,
                escape(&o.prop.ns)
            );
        }
        let _ = write!(
            out,
            "</d:prop><d:status>HTTP/1.1 {status} {}</d:status>",
            reason(status)
        );
        if let Some(e) = error {
            let _ = write!(out, "<d:error>{e}</d:error>");
        }
        out.push_str("</d:propstat>");
    }
    out.push_str("</d:response></d:multistatus>");
    Response::xml(207, out)
}

/// PROPPATCH of a collection or an item.
pub(super) fn proppatch(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let (kind, id, name) = match *t {
        Target::Collection(kind, id) => (kind, id, None),
        Target::Item(kind, id, name) => (kind, id, Some(name)),
        _ => return Ok(refused(403, "<d:cannot-modify-protected-property/>")),
    };
    let Some(c) = collection(repo, kind, id)? else {
        return Ok(Response::status(404));
    };
    if let Some(n) = name
        && repo.read(id, n)?.is_none()
    {
        return Ok(Response::status(404));
    }
    if !c.writable {
        return Ok(Response::text(403, t!("sync-dav-server-read-only")));
    }
    let path = t.path().unwrap_or_default();
    if let Some(refusal) = locks::guard(repo, r, t, &[locks::Change::Resource(path.clone())])? {
        return Ok(refusal);
    }
    let doc = match xml_body(r) {
        Ok(d) => d,
        Err(refusal) => return Ok(refusal),
    };
    let root = doc.root_element();
    if !root.has_tag_name((DAV, "propertyupdate")) {
        return Ok(Response::status(400));
    }
    let before = repo.dead_props(id, name)?;
    let mut dead = before.clone();
    let mut title: Option<String> = None;
    let mut new_color: Option<String> = None;
    let mut outcomes = Vec::new();
    for op in root.children().filter(|n| n.is_element()) {
        let set = op.has_tag_name((DAV, "set"));
        if !set && !op.has_tag_name((DAV, "remove")) {
            continue;
        }
        for p in op
            .children()
            .filter(|n| n.has_tag_name((DAV, "prop")))
            .flat_map(|n| n.children().filter(|c| c.is_element()))
        {
            if outcomes.len() >= MAX_PROPS {
                return Ok(Response::status(400));
            }
            let prop = Prop::new(p.tag_name().namespace().unwrap_or(""), p.tag_name().name());
            let (status, error) = if protected(&prop) {
                (403, Some("<d:cannot-modify-protected-property/>"))
            } else if name.is_none() && prop.is(DAV, "displayname") {
                let text: String = p
                    .text()
                    .unwrap_or_default()
                    .trim()
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(MAX_DISPLAY_NAME)
                    .collect();
                match (set, text.is_empty()) {
                    (true, false) => {
                        title = Some(text);
                        (200, None)
                    }
                    (true, true) => (409, None),
                    (false, _) => (403, Some("<d:cannot-modify-protected-property/>")),
                }
            } else if name.is_none() && kind == Kind::Calendar && prop.is(ICAL, "calendar-color") {
                match (set, color(p.text().unwrap_or_default())) {
                    (true, Some(c)) => {
                        new_color = Some(c);
                        (200, None)
                    }
                    (true, None) => (409, None),
                    (false, _) => (403, Some("<d:cannot-modify-protected-property/>")),
                }
            } else if !name_ok(&prop.name) {
                (403, None)
            } else if let Some(error) = zone_refusal(&prop, p).filter(|_| set && name.is_none()) {
                (403, Some(error))
            } else if set {
                dead.retain(|d| !(d.ns == prop.ns && d.name == prop.name));
                match inner_xml(p, MAX_PROP_VALUE) {
                    Some(value) if dead.len() < MAX_DEAD_PROPS => {
                        dead.push(DeadProp {
                            ns: prop.ns.clone(),
                            name: prop.name.clone(),
                            value,
                        });
                        (200, None)
                    }
                    _ => (507, None),
                }
            } else {
                dead.retain(|d| !(d.ns == prop.ns && d.name == prop.name));
                (200, None)
            };
            outcomes.push(Outcome {
                prop,
                status,
                error,
            });
        }
    }
    let fail_rest = |outcomes: &mut Vec<Outcome>| {
        for o in outcomes.iter_mut().filter(|o| o.status == 200) {
            o.status = 424;
        }
    };
    if outcomes.iter().any(|o| o.status != 200) {
        fail_rest(&mut outcomes);
        return Ok(answered(&path, &outcomes));
    }
    let dead_changed = dead != before;
    if dead_changed {
        repo.set_dead_props(id, name, dead)?;
    }
    if title.is_some() || new_color.is_some() {
        match repo.retitle(id, title.as_deref(), new_color.as_deref()) {
            Ok(()) => {}
            Err(e) if e.downcast_ref::<Forbidden>().is_some() => {
                if dead_changed {
                    repo.set_dead_props(id, name, before)?;
                }
                for o in outcomes
                    .iter_mut()
                    .filter(|o| o.prop.is(DAV, "displayname") || o.prop.is(ICAL, "calendar-color"))
                {
                    o.status = 403;
                }
                fail_rest(&mut outcomes);
                return Ok(answered(&path, &outcomes));
            }
            Err(e) => {
                if dead_changed {
                    repo.set_dead_props(id, name, before)?;
                }
                return Err(e);
            }
        }
    }
    // Everything changed: nothing more to say (RFC 8144 §3.2).
    if negotiate::Prefer::of(r).minimal {
        return Ok(negotiate::Prefer::applied(
            Response::status(200),
            &["return=minimal"],
        ));
    }
    Ok(answered(&path, &outcomes))
}

#[cfg(test)]
#[path = "props_tests.rs"]
mod tests;
