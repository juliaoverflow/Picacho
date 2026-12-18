//! POST: adding an item where the server names it (RFC 5995 `add-member`),
//! free/busy asked of the scheduling outbox (RFC 6638 §5), sharing a
//! collection (`acl::share`), and files kept for calendar items (RFC 8607
//! managed attachments: `action=attachment-add`, `-update`, `-remove`,
//! with `rid` for some repeats and `managed-id` for which file), served
//! back at `/dav/attachments/<id>/<file>`.
//!
//! The scheduling inbox is always empty: invitations reach Picacho by mail
//! and are answered there. Invitations go out as items are written
//! (`schedule`), not from the outbox.
use super::*;
use crate::sync::ical::{fold, unfold};

/// The most files one item keeps.
pub const MAX_ATTACHMENTS_PER_ITEM: usize = 20;
/// The most attendees a free/busy request asks about.
pub const MAX_ATTENDEES: usize = 64;
/// The longest time a free/busy request covers, in seconds (a year).
pub const MAX_FREE_BUSY_SECONDS: i64 = 366 * 86_400;
/// The most repeats one `rid` names.
pub const MAX_RIDS: usize = 64;
/// The longest query read, and file name kept.
const MAX_QUERY: usize = 2048;
const MAX_FILE_NAME: usize = 128;

/// Whether `id` is a file's id as `put_attachment` makes them: 32
/// lowercase hex digits.
pub(super) fn attachment_id_ok(id: &str) -> bool {
    id.len() == 32 && id.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'))
}

/// A new file's id.
pub fn new_attachment_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

/// The query's parameters, decoded; None past `MAX_QUERY`.
fn query(r: &Request) -> Option<Vec<(String, String)>> {
    if r.query.len() > MAX_QUERY {
        return None;
    }
    Some(
        r.query
            .split('&')
            .filter(|p| !p.is_empty())
            .map(|p| {
                let (k, v) = p.split_once('=').unwrap_or((p, ""));
                let decode = |s: &str| {
                    percent_encoding::percent_decode_str(&s.replace('+', " "))
                        .decode_utf8_lossy()
                        .into_owned()
                };
                (decode(k), decode(v))
            })
            .collect(),
    )
}

/// POST, by what's posted to.
pub(super) fn post(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Some(params) = query(r) else {
        return Ok(Response::status(414));
    };
    let param = |name: &str| {
        params
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    };
    match *t {
        Target::Outbox => free_busy(repo, r),
        Target::Collection(kind, id) if param("add-member").is_some() => {
            add_member(repo, r, kind, id)
        }
        Target::Collection(..) => {
            let doc = match xml_body(r) {
                Ok(d) => d,
                Err(refusal) => return Ok(refusal),
            };
            let root = doc.root_element();
            match acl::Dialect::of(root) {
                Some(dialect) => acl::share(repo, r, t, root, dialect),
                None => Ok(Response::status(415)),
            }
        }
        Target::Item(Kind::Calendar, id, name) => match param("action") {
            Some(action) => attachments(repo, r, t, id, name, action, &param),
            None => Ok(Response::status(400)),
        },
        _ => Ok(Response::status(405).header("Allow", ALLOW)),
    }
}

/// RFC 5995: the item posted, named here, as a PUT that makes it.
fn add_member(repo: &dyn Repository, r: &Request, kind: Kind, id: &str) -> Result<Response> {
    let name = format!("{}{}", new_attachment_id(), kind.extension());
    let put_request = Request {
        if_match: None,
        if_none_match: Some("*".into()),
        ..r.clone()
    };
    let target = Target::Item(kind, id, &name);
    let answer = put(repo, &put_request, &target)?;
    Ok(if answer.status == 201 {
        answer.header("Location", item_path(kind, id, &name))
    } else {
        answer
    })
}

/// A line's name and parameters, and its value.
fn split_line(line: &str) -> (&str, &str) {
    // A colon in a quoted parameter value isn't the value's start.
    let mut quoted = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ':' if !quoted => return (&line[..i], &line[i + 1..]),
            _ => {}
        }
    }
    (line, "")
}

fn line_name(line: &str) -> String {
    split_line(line)
        .0
        .split(';')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase()
}

fn param_of(line: &str, name: &str) -> Option<String> {
    split_line(line).0.split(';').skip(1).find_map(|p| {
        let (k, v) = p.split_once('=')?;
        k.trim()
            .eq_ignore_ascii_case(name)
            .then(|| v.trim().trim_matches('"').to_owned())
    })
}

/// The MANAGED-IDs of the files item text `text` keeps.
pub fn managed_ids(text: &str) -> Vec<String> {
    let mut out: Vec<String> = unfold(text)
        .iter()
        .filter(|l| line_name(l) == "ATTACH")
        .filter_map(|l| param_of(l, "MANAGED-ID"))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// `text` without characters a quoted parameter or a header can't hold.
fn clean(text: &str, max: usize) -> String {
    text.chars()
        .filter(|c| !c.is_control() && !matches!(c, '"' | '/' | '\\' | ';' | ':'))
        .take(max)
        .collect::<String>()
        .trim()
        .to_owned()
}

/// The file name of a `Content-Disposition` (RFC 6266), plain or
/// `filename*=UTF-8''…`.
fn file_name(disposition: Option<&str>) -> String {
    let Some(d) = disposition else {
        return "attachment".into();
    };
    let mut plain = None;
    let mut extended = None;
    for part in d.split(';').map(str::trim) {
        if let Some((k, v)) = part.split_once('=') {
            let k = k.trim().to_ascii_lowercase();
            if k == "filename*" {
                let v = v.trim();
                let encoded = v.splitn(3, '\'').nth(2).unwrap_or(v);
                extended = Some(
                    percent_encoding::percent_decode_str(encoded)
                        .decode_utf8_lossy()
                        .into_owned(),
                );
            } else if k == "filename" {
                plain = Some(v.trim().trim_matches('"').to_owned());
            }
        }
    }
    let name = clean(&extended.or(plain).unwrap_or_default(), MAX_FILE_NAME);
    if name.is_empty() || name.starts_with('.') {
        "attachment".into()
    } else {
        name
    }
}

/// A media type (`type/subtype`, parameters left out), else
/// `application/octet-stream`.
fn media_type(given: Option<&str>) -> String {
    let t = given
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let token = |s: &str| {
        !s.is_empty()
            && s.len() <= 64
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "!#$&-^_.+".contains(c))
    };
    match t.split_once('/') {
        Some((a, b)) if token(a) && token(b) => t,
        _ => "application/octet-stream".into(),
    }
}

/// The host part of URLs written for apps: the request's, where it's only
/// a host name and port, else `localhost`.
fn host(r: &Request) -> String {
    r.host
        .as_deref()
        .map(str::trim)
        .filter(|h| {
            !h.is_empty()
                && h.len() <= 255
                && h.chars()
                    .all(|c| c.is_ascii_alphanumeric() || ".-:[]".contains(c))
        })
        .unwrap_or("localhost")
        .to_owned()
}

/// Where a file is served.
fn attachment_url(r: &Request, id: &str, file: &str) -> String {
    const SET: &percent_encoding::AsciiSet = &percent_encoding::NON_ALPHANUMERIC
        .remove(b'.')
        .remove(b'-')
        .remove(b'_')
        .remove(b'~');
    format!(
        "http://{}/dav/attachments/{id}/{}",
        host(r),
        percent_encoding::utf8_percent_encode(file, SET)
    )
}

fn attach_line(r: &Request, id: &str, file: &str, media: &str, size: usize) -> String {
    format!(
        "ATTACH;MANAGED-ID={id};FILENAME=\"{file}\";FMTTYPE={media};SIZE={size}:{}",
        attachment_url(r, id, file)
    )
}

/// One component of an item (VEVENT, VTODO, VJOURNAL), by line indices,
/// and its RECURRENCE-ID line (None: the master).
struct Component {
    begin: usize,
    end: usize,
    rid: Option<String>,
}

fn components(lines: &[String]) -> Vec<Component> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    let mut open: Option<(usize, Option<String>)> = None;
    for (i, l) in lines.iter().enumerate() {
        let upper = l.to_ascii_uppercase();
        if let Some(kind) = upper.strip_prefix("BEGIN:") {
            depth += 1;
            if depth == 2 && matches!(kind.trim(), "VEVENT" | "VTODO" | "VJOURNAL") {
                open = Some((i, None));
            }
        } else if upper.starts_with("END:") {
            if depth == 2
                && let Some((begin, rid)) = open.take()
            {
                out.push(Component { begin, end: i, rid });
            }
            depth = depth.saturating_sub(1);
        } else if depth == 2
            && line_name(l) == "RECURRENCE-ID"
            && let Some((_, rid)) = open.as_mut()
        {
            *rid = Some(l.clone());
        }
    }
    out
}

/// A `rid` value (RFC 8607 §3.4): a UTC date-time or a date, as Unix
/// seconds (a date at midnight UTC, as all-day events start).
fn rid_time(value: &str) -> Option<i64> {
    utc(value).or_else(|| {
        chrono::NaiveDate::parse_from_str(value.trim(), "%Y%m%d")
            .ok()
            .and_then(|d| d.and_hms_opt(0, 0, 0))
            .map(|t| t.and_utc().timestamp())
    })
}

/// When a component's RECURRENCE-ID line falls, read with the item's
/// time zones.
fn recurrence_time(lines: &[String], c: &Component) -> Option<i64> {
    let zones: Vec<&String> = {
        let mut depth = 0;
        let mut inside = false;
        let mut out = Vec::new();
        for l in lines {
            let upper = l.to_ascii_uppercase();
            if upper == "BEGIN:VTIMEZONE" {
                inside = true;
            }
            if inside {
                out.push(l);
            }
            if upper.starts_with("BEGIN:") {
                depth += 1;
            } else if upper.starts_with("END:") {
                depth -= 1;
                if upper == "END:VTIMEZONE" && depth == 1 {
                    inside = false;
                }
            }
        }
        out
    };
    let mut text = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n");
    for l in zones.iter().copied().chain(&lines[c.begin..=c.end]) {
        text.push_str(&fold(l));
    }
    text.push_str("END:VCALENDAR\r\n");
    let parsed = crate::sync::ical::parse(&text);
    parsed
        .events
        .first()
        .and_then(|e| e.recurrence_id)
        .or_else(|| {
            crate::sync::ical::parse_tasks(&text)
                .first()
                .and_then(|t| t.recurrence_id)
        })
}

/// Which components a `rid` names, by index into `components`: those of
/// every repeat where none is given. A repeat not changed on its own yet
/// is made an override of the master's first (RFC 8607 §3.4), into
/// `lines`. Err: a `rid` naming no repeat.
fn chosen(lines: &mut Vec<String>, rid: Option<&str>) -> Result<Vec<usize>, ()> {
    let comps = components(lines);
    let Some(rid) = rid.filter(|r| !r.trim().is_empty()) else {
        return Ok((0..comps.len()).collect());
    };
    let mut picked = Vec::new();
    let mut made: Vec<(i64, String)> = Vec::new();
    let values: Vec<&str> = rid.split(',').map(str::trim).collect();
    if values.len() > MAX_RIDS {
        return Err(());
    }
    for value in values {
        if value.eq_ignore_ascii_case("M") {
            let master = comps.iter().position(|c| c.rid.is_none()).ok_or(())?;
            picked.push(master);
            continue;
        }
        let at = rid_time(value).ok_or(())?;
        let found = comps.iter().position(|c| {
            c.rid.as_deref().is_some_and(|l| {
                split_line(l).1.trim().eq_ignore_ascii_case(value)
                    || recurrence_time(lines, c) == Some(at)
            })
        });
        match found {
            Some(i) => picked.push(i),
            None => made.push((at, value.to_owned())),
        }
    }
    if made.is_empty() {
        picked.sort_unstable();
        picked.dedup();
        return Ok(picked);
    }
    // Overrides made from the master, for repeats it has.
    let text: String = lines.iter().map(|l| fold(l)).collect();
    let events = crate::sync::ical::parse(&text).events;
    let master = events
        .iter()
        .find(|e| e.recurrence_id.is_none())
        .ok_or(())?;
    let overrides: Vec<crate::sync::ical::Event> = events
        .iter()
        .filter(|e| e.recurrence_id.is_some())
        .cloned()
        .collect();
    let master_c = comps.iter().find(|c| c.rid.is_none()).ok_or(())?;
    let length = master.end.saturating_sub(master.start).max(0);
    let mut added = Vec::new();
    for (at, value) in made {
        let repeats = crate::sync::ical::occurrences(master, &overrides, at, at + 1)
            .iter()
            .any(|o| o.recurrence_id == Some(at) || o.start == at);
        if !repeats {
            return Err(());
        }
        let date = value.len() == 8;
        let kind = if date { ";VALUE=DATE" } else { "" };
        let mut block = vec![lines[master_c.begin].clone()];
        block.push(format!("RECURRENCE-ID{kind}:{value}"));
        block.push(format!("DTSTART{kind}:{value}"));
        block.push(if date {
            format!("DURATION:P{}D", (length / 86_400).max(1))
        } else {
            format!("DURATION:PT{length}S")
        });
        let mut depth = 0;
        for l in &lines[master_c.begin + 1..master_c.end] {
            let upper = l.to_ascii_uppercase();
            if upper.starts_with("BEGIN:") {
                depth += 1;
            } else if upper.starts_with("END:") {
                depth -= 1;
            }
            let skip = depth == 0
                && matches!(
                    line_name(l).as_str(),
                    "RRULE"
                        | "RDATE"
                        | "EXDATE"
                        | "EXRULE"
                        | "DTSTART"
                        | "DTEND"
                        | "DURATION"
                        | "RECURRENCE-ID"
                );
            if !skip {
                block.push(l.clone());
            }
        }
        block.push(lines[master_c.end].clone());
        added.push(block);
    }
    // After the last component, before END:VCALENDAR, in order: they're
    // the components after those there were.
    let mut at = comps
        .last()
        .map_or(lines.len().saturating_sub(1), |c| c.end + 1);
    for (k, block) in added.into_iter().enumerate() {
        let len = block.len();
        lines.splice(at..at, block);
        at += len;
        picked.push(comps.len() + k);
    }
    picked.sort_unstable();
    picked.dedup();
    Ok(picked)
}

/// The item's lines with `change` applied to each component chosen.
fn edit_components(
    lines: &mut Vec<String>,
    picked: &[usize],
    mut change: impl FnMut(&mut Vec<String>),
) {
    // From the last, so the indices of those before stay.
    let comps = components(lines);
    for &i in picked.iter().rev() {
        let Some(c) = comps.get(i) else {
            continue;
        };
        let mut inner: Vec<String> = lines[c.begin + 1..c.end].to_vec();
        change(&mut inner);
        lines.splice(c.begin + 1..c.end, inner);
    }
}

/// Puts `line` among a component's properties, before its sub-components.
fn add_line(inner: &mut Vec<String>, line: &str) {
    let at = inner
        .iter()
        .position(|l| l.to_ascii_uppercase().starts_with("BEGIN:"))
        .unwrap_or(inner.len());
    inner.insert(at, line.to_owned());
}

/// Whether `l` is an ATTACH line of file `id`, at the component's own level.
fn attaches(l: &str, id: &str) -> bool {
    line_name(l) == "ATTACH" && param_of(l, "MANAGED-ID").as_deref() == Some(id)
}

fn joined(lines: &[String]) -> String {
    lines.iter().map(|l| fold(l)).collect()
}

/// RFC 8607 §3.5–3.7: a file added, replaced or taken away.
#[allow(clippy::too_many_arguments)]
fn attachments<'a>(
    repo: &dyn Repository,
    r: &Request,
    t: &Target,
    id: &str,
    name: &str,
    action: &str,
    param: &dyn Fn(&str) -> Option<&'a str>,
) -> Result<Response> {
    let Some(c) = collection(repo, Kind::Calendar, id)? else {
        return Ok(Response::status(404));
    };
    let Some((etag, text)) = repo.read(id, name)? else {
        return Ok(Response::status(404));
    };
    if !c.writable {
        return Ok(Response::text(403, t!("sync-dav-server-read-only")));
    }
    let path = item_path(Kind::Calendar, id, name);
    if let Some(refusal) = locks::guard(repo, r, t, &[locks::Change::Resource(path)])? {
        return Ok(refusal);
    }
    let mut lines = unfold(&text);
    let Ok(picked) = chosen(&mut lines, param("rid")) else {
        return Ok(refused(403, "<c:valid-rid-parameter/>"));
    };
    let held = managed_ids(&text);
    let managed = param("managed-id").map(str::to_owned);
    let ours = |m: &str| -> Result<bool> {
        Ok(attachment_id_ok(m) && held.iter().any(|h| h == m) && repo.attachment(m)?.is_some())
    };
    let file = file_name(r.content_disposition.as_deref());
    let media = media_type(r.content_type.as_deref());
    match action {
        "attachment-add" => {
            if held.len() >= MAX_ATTACHMENTS_PER_ITEM {
                return Ok(refused(403, "<c:max-attachments-per-resource/>"));
            }
            let new = repo.put_attachment(id, name, &file, &media, &r.body)?;
            let line = attach_line(r, &new, &file, &media, r.body.len());
            edit_components(&mut lines, &picked, |inner| add_line(inner, &line));
            match repo.write(id, name, &joined(&lines), &Condition::Match(etag)) {
                Ok(etag) => Ok(Response::status(201)
                    .header("Cal-Managed-ID", new)
                    .header("ETag", etag)),
                Err(e) => {
                    repo.drop_attachment(&new)?;
                    Err(e)
                }
            }
        }
        "attachment-update" | "attachment-remove" => {
            let Some(old) = managed.filter(|m| ours(m).unwrap_or(false)) else {
                return Ok(refused(403, "<c:valid-managed-id-parameter/>"));
            };
            let new = if action == "attachment-update" {
                let new = repo.put_attachment(id, name, &file, &media, &r.body)?;
                Some((
                    new.clone(),
                    attach_line(r, &new, &file, &media, r.body.len()),
                ))
            } else {
                None
            };
            edit_components(&mut lines, &picked, |inner| {
                let had = inner.iter().any(|l| attaches(l, &old));
                inner.retain(|l| !attaches(l, &old));
                if let Some((_, line)) = new.as_ref().filter(|_| had) {
                    add_line(inner, line);
                }
            });
            let after = joined(&lines);
            match repo.write(id, name, &after, &Condition::Match(etag)) {
                Ok(etag) => {
                    if !managed_ids(&after).contains(&old) {
                        repo.drop_attachment(&old)?;
                    }
                    Ok(match new {
                        Some((new, _)) => Response::status(200)
                            .header("Cal-Managed-ID", new)
                            .header("ETag", etag),
                        None => Response::status(204).header("ETag", etag),
                    })
                }
                Err(e) => {
                    if let Some((new, _)) = &new {
                        repo.drop_attachment(new)?;
                    }
                    Err(e)
                }
            }
        }
        _ => Ok(Response::status(400)),
    }
}

/// `text`, a copy of an item about to go to `name` in `collection`, with
/// its files kept again for the copy (new ids), so removing one leaves the
/// other's.
pub(super) fn copied_attachments(
    repo: &dyn Repository,
    r: &Request,
    text: &str,
    collection: &str,
    name: &str,
) -> Result<String> {
    let mut lines: Option<Vec<String>> = None;
    for old in managed_ids(text) {
        if !attachment_id_ok(&old) {
            continue;
        }
        let Some(a) = repo.attachment(&old)? else {
            continue;
        };
        let new = repo.put_attachment(collection, name, &a.file, &a.media_type, &a.data)?;
        let line = attach_line(r, &new, &a.file, &a.media_type, a.data.len());
        let lines = lines.get_or_insert_with(|| unfold(text));
        for l in lines.iter_mut() {
            if attaches(l, &old) {
                *l = line.clone();
            }
        }
    }
    Ok(lines.map_or_else(|| text.to_owned(), |l| joined(&l)))
}

/// GET of a file kept.
pub(super) fn download(repo: &dyn Repository, r: &Request, t: &Target) -> Result<Response> {
    let Target::Attachment(id) = *t else {
        return Ok(Response::status(404));
    };
    let Some(a) = repo.attachment(id)? else {
        return Ok(Response::status(404));
    };
    let ascii: String = a
        .file
        .chars()
        .map(|c| if c.is_ascii() { c } else { '_' })
        .collect();
    let encoded =
        percent_encoding::utf8_percent_encode(&a.file, percent_encoding::NON_ALPHANUMERIC);
    Ok(Response {
        status: 200,
        headers: vec![
            ("Content-Type", media_type(Some(&a.media_type))),
            (
                "Content-Disposition",
                format!(
                    "attachment; filename=\"{}\"; filename*=UTF-8''{encoded}",
                    clean(&ascii, MAX_FILE_NAME)
                ),
            ),
            ("X-Content-Type-Options", "nosniff".into()),
        ],
        body: if r.method == "HEAD" {
            Vec::new()
        } else {
            a.data
        },
    })
}

/// The free/busy period lines of `periods`, within `from`..`to`.
pub(super) fn periods_line(
    kind: &str,
    periods: &[(i64, i64)],
    from: i64,
    to: i64,
) -> Option<String> {
    let stamp = |t: i64| {
        chrono::DateTime::from_timestamp(t, 0)
            .map(|d| d.format("%Y%m%dT%H%M%SZ").to_string())
            .unwrap_or_default()
    };
    let parts: Vec<String> = periods
        .iter()
        .map(|&(a, b)| (a.max(from), b.min(to)))
        .filter(|(a, b)| a < b)
        .map(|(a, b)| format!("{}/{}", stamp(a), stamp(b)))
        .collect();
    (!parts.is_empty()).then(|| format!("FREEBUSY;FBTYPE={kind}:{}", parts.join(",")))
}

fn without_mailto(a: &str) -> &str {
    let a = a.trim();
    match a.get(..7) {
        Some(p) if p.eq_ignore_ascii_case("mailto:") => &a[7..],
        _ => a,
    }
}

/// RFC 6638 §5: a VFREEBUSY request POSTed to the outbox, answered with
/// each attendee's busy time.
fn free_busy(repo: &dyn Repository, r: &Request) -> Result<Response> {
    if r.content_type
        .as_deref()
        .is_some_and(|c| !c.trim().to_ascii_lowercase().starts_with("text/calendar"))
    {
        return Ok(refused(415, "<c:supported-calendar-data/>"));
    }
    let Ok(text) = std::str::from_utf8(&r.body) else {
        return Ok(refused(400, "<c:valid-calendar-data/>"));
    };
    let lines = unfold(text);
    let mut method = None;
    let mut inside = false;
    let mut seen = false;
    let (mut organizer, mut attendees, mut start, mut end, mut uid) =
        (None, Vec::new(), None, None, String::new());
    for l in &lines {
        let upper = l.to_ascii_uppercase();
        match upper.as_str() {
            "BEGIN:VFREEBUSY" if !seen => {
                inside = true;
                seen = true;
                continue;
            }
            "END:VFREEBUSY" => {
                inside = false;
                continue;
            }
            _ => {}
        }
        let (head, value) = split_line(l);
        let name = line_name(head);
        if name == "METHOD" && !inside {
            method = Some(value.trim().to_ascii_uppercase());
        }
        if !inside {
            continue;
        }
        match name.as_str() {
            "ORGANIZER" => organizer = Some(without_mailto(value).to_owned()),
            "ATTENDEE" if attendees.len() <= MAX_ATTENDEES => {
                attendees.push(without_mailto(value).to_owned())
            }
            "DTSTART" => start = rid_time(value),
            "DTEND" => end = rid_time(value),
            "UID" => uid = value.trim().chars().take(MAX_NAME).collect(),
            _ => {}
        }
    }
    if !seen || method.as_deref() != Some("REQUEST") {
        return Ok(refused(403, "<c:valid-scheduling-message/>"));
    }
    let Some(organizer) =
        organizer.filter(|o| repo.addresses().iter().any(|a| a.eq_ignore_ascii_case(o)))
    else {
        return Ok(refused(403, "<c:organizer-allowed/>"));
    };
    if attendees.is_empty() {
        return Ok(refused(403, "<c:valid-scheduling-message/>"));
    }
    if attendees.len() > MAX_ATTENDEES {
        return Ok(refused(403, "<c:max-attendees-per-instance/>"));
    }
    let (Some(from), Some(to)) = (start, end) else {
        return Ok(refused(403, "<c:valid-scheduling-message/>"));
    };
    if to <= from || to - from > MAX_FREE_BUSY_SECONDS {
        return Ok(refused(403, "<c:valid-scheduling-message/>"));
    }
    attendees.dedup();
    let mut answers = match repo.free_busy(&organizer, &attendees, from, to) {
        Ok(a) => Some(a),
        Err(e) if e.downcast_ref::<Forbidden>().is_some() => return Ok(failure(&e)),
        Err(_) => None,
    };
    // Your availability counts in your own (RFC 7953 §7.2.4): outside it,
    // away (or busy, by its BUSYTYPE).
    if let (Some(all), Some(text)) = (answers.as_mut(), repo.availability()) {
        let mine = repo.addresses();
        let periods = crate::sync::ical::availability_busy(
            &crate::sync::ical::parse_availability(&text),
            from,
            to,
        );
        for b in all.iter_mut().filter(|b| {
            mine.iter()
                .any(|m| m.eq_ignore_ascii_case(without_mailto(&b.attendee)))
        }) {
            let Some(busy) = b.busy.as_mut() else {
                continue;
            };
            for (s, e, kind) in &periods {
                if kind == "BUSY-UNAVAILABLE" {
                    b.away.push((*s, *e));
                } else {
                    busy.push((*s, *e));
                }
            }
            *busy = busy::merged(std::mem::take(busy));
            b.away = busy::merged(std::mem::take(&mut b.away));
        }
    }
    let stamp = |t: i64| {
        chrono::DateTime::from_timestamp(t, 0)
            .map(|d| d.format("%Y%m%dT%H%M%SZ").to_string())
            .unwrap_or_default()
    };
    let now = stamp(chrono::Utc::now().timestamp());
    let mut out =
        format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><c:schedule-response {NAMESPACES}>");
    for a in &attendees {
        let found = answers.as_ref().and_then(|all| {
            all.iter()
                .find(|b| without_mailto(&b.attendee).eq_ignore_ascii_case(a))
        });
        let _ = write!(
            out,
            "<c:response><c:recipient><d:href>mailto:{}</d:href></c:recipient>",
            escape(a)
        );
        match found.and_then(|b| b.busy.as_ref().map(|busy| (busy, &b.away))) {
            Some((busy, away)) => {
                let mut reply = vec![
                    "BEGIN:VCALENDAR".to_owned(),
                    "VERSION:2.0".to_owned(),
                    "PRODID:-//Pinal Technologies//Picacho//EN".to_owned(),
                    "METHOD:REPLY".to_owned(),
                    "BEGIN:VFREEBUSY".to_owned(),
                ];
                if !uid.is_empty() {
                    reply.push(format!("UID:{uid}"));
                }
                reply.extend([
                    format!("DTSTAMP:{now}"),
                    format!("DTSTART:{}", stamp(from)),
                    format!("DTEND:{}", stamp(to)),
                    format!("ORGANIZER:mailto:{organizer}"),
                    format!("ATTENDEE:mailto:{a}"),
                ]);
                reply.extend(periods_line("BUSY", busy, from, to));
                reply.extend(periods_line("BUSY-UNAVAILABLE", away, from, to));
                reply.extend(["END:VFREEBUSY".to_owned(), "END:VCALENDAR".to_owned()]);
                let _ = write!(
                    out,
                    "<c:request-status>2.0;Success</c:request-status><c:calendar-data>{}</c:calendar-data>",
                    escape(&joined(&reply))
                );
            }
            None if answers.is_none() => {
                out.push_str("<c:request-status>5.1;Service unavailable</c:request-status>");
            }
            None => out.push_str("<c:request-status>3.7;Invalid calendar user</c:request-status>"),
        }
        out.push_str("</c:response>");
    }
    out.push_str("</c:schedule-response>");
    Ok(Response::xml(200, out))
}

/// The default calendar for invitations (RFC 6638 §9.2): the first that
/// takes events and may be written.
fn default_calendar(repo: &dyn Repository) -> Option<String> {
    repo.collections().ok()?.into_iter().find_map(|c| {
        (c.kind == Kind::Calendar && c.writable && c.components.iter().any(|k| k == "VEVENT"))
            .then(|| collection_path(c.kind, &c.id))
    })
}

/// `add-member`, scheduling's and managed attachments' properties.
pub(super) fn value(
    repo: &dyn Repository,
    path: &str,
    resource: &Resource,
    p: &Prop,
) -> Option<String> {
    match resource {
        Resource::Principal | Resource::Root => {
            if p.is(CALDAV, "schedule-inbox-URL") {
                return Some(format!(
                    "<c:schedule-inbox-URL><d:href>{INBOX}</d:href></c:schedule-inbox-URL>"
                ));
            }
            if p.is(CALDAV, "schedule-outbox-URL") {
                return Some(format!(
                    "<c:schedule-outbox-URL><d:href>{OUTBOX}</d:href></c:schedule-outbox-URL>"
                ));
            }
            if p.is(CALDAV, "calendar-user-address-set") {
                let mut out = String::from("<c:calendar-user-address-set>");
                for a in repo.addresses() {
                    let _ = write!(out, "<d:href>mailto:{}</d:href>", escape(&a));
                }
                out.push_str("</c:calendar-user-address-set>");
                return Some(out);
            }
            if p.is(CALDAV, "calendar-user-type") {
                return Some("<c:calendar-user-type>INDIVIDUAL</c:calendar-user-type>".into());
            }
            None
        }
        Resource::Inbox | Resource::Outbox => {
            let inbox = matches!(resource, Resource::Inbox);
            if inbox
                && p.is(CALDAV, "calendar-availability")
                && let Some(text) = repo.availability()
            {
                return Some(format!(
                    "<c:calendar-availability>{}</c:calendar-availability>",
                    escape(&text)
                ));
            }
            if p.is(DAV, "resourcetype") {
                return Some(if inbox {
                    "<d:resourcetype><d:collection/><c:schedule-inbox/></d:resourcetype>".into()
                } else {
                    "<d:resourcetype><d:collection/><c:schedule-outbox/></d:resourcetype>".into()
                });
            }
            if p.is(DAV, "current-user-privilege-set") {
                let own = if inbox {
                    "<d:privilege><d:read/></d:privilege><d:privilege><c:schedule-deliver/></d:privilege>"
                } else {
                    "<d:privilege><d:read/></d:privilege><d:privilege><c:schedule-send/></d:privilege><d:privilege><c:schedule-send-freebusy/></d:privilege>"
                };
                return Some(format!(
                    "<d:current-user-privilege-set>{own}</d:current-user-privilege-set>"
                ));
            }
            if inbox
                && p.is(CALDAV, "schedule-default-calendar-URL")
                && let Some(c) = default_calendar(repo)
            {
                return Some(format!(
                    "<c:schedule-default-calendar-URL><d:href>{}</d:href></c:schedule-default-calendar-URL>",
                    href(&c)
                ));
            }
            None
        }
        Resource::Home if path == Kind::Calendar.home() => p
            .is(CALDAV, "managed-attachments-server-URL")
            .then(|| "<c:managed-attachments-server-URL/>".to_owned()),
        Resource::Collection(c, _) => {
            if p.is(DAV, "add-member") {
                return Some(format!(
                    "<d:add-member><d:href>{}?add-member</d:href></d:add-member>",
                    href(&collection_path(c.kind, &c.id))
                ));
            }
            if c.kind != Kind::Calendar {
                return None;
            }
            if p.is(CALDAV, "managed-attachments-server-URL") {
                return Some("<c:managed-attachments-server-URL/>".into());
            }
            if p.is(CALDAV, "max-attachment-size") {
                return Some(format!(
                    "<c:max-attachment-size>{MAX_BODY}</c:max-attachment-size>"
                ));
            }
            if p.is(CALDAV, "max-attachments-per-resource") {
                return Some(format!(
                    "<c:max-attachments-per-resource>{MAX_ATTACHMENTS_PER_ITEM}</c:max-attachments-per-resource>"
                ));
            }
            None
        }
        _ => None,
    }
}

#[cfg(test)]
#[path = "post_tests.rs"]
mod tests;
