//! The calendar a message carries: a part of its own, else what Outlook
//! packed in winmail.dat (a meeting, or an `.ics` file attached there).
use super::{Calendar, imip, parse, unfold, vcal};
use crate::sync::mime::{collect_leaves, inside, tnef_items};
use mailparse::ParsedMail;

/// Whether a MIME part, by its type and file name, holds a calendar:
/// iCalendar (`text/calendar`, `application/ics`, `.ics`) or vCalendar
/// 1.0 (`text/x-vcalendar`, `.vcs`).
pub fn is_calendar_part(mime: &str, name: &str) -> bool {
    let mime = mime
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let name = name.trim().to_ascii_lowercase();
    matches!(
        mime.as_str(),
        "text/calendar"
            | "application/ics"
            | "text/x-vcalendar"
            | "text/vcalendar"
            | "application/x-vcalendar"
    ) || name.ends_with(".ics")
        || name.ends_with(".vcs")
}

/// The calendar parts of a message: iCalendar and vCalendar 1.0 parts
/// anywhere in it (`is_calendar_part`), and without any, those in
/// winmail.dat.
pub fn from_message(raw: &[u8]) -> Option<Calendar> {
    let parsed = mailparse::parse_mail(raw).ok()?;
    let mut leaves = Vec::new();
    collect_leaves(&parsed, &mut leaves);
    if let Some(cal) = leaves.iter().find_map(|leaf| of_part(leaf)) {
        return Some(cal);
    }
    let meeting = leaves
        .iter()
        .find_map(|leaf| tnef_items::calendar(leaf, &parsed))
        .and_then(|text| said(parse(&text)));
    meeting.or_else(|| {
        leaves.iter().find_map(|leaf| {
            let opened = inside::open(leaf, false)?;
            let entity = mailparse::parse_mail(&opened.entity).ok()?;
            entity.subparts.iter().find_map(of_part)
        })
    })
}

/// The calendar in one part.
fn of_part(leaf: &ParsedMail<'_>) -> Option<Calendar> {
    let name = leaf
        .get_content_disposition()
        .params
        .get("filename")
        .or_else(|| leaf.ctype.params.get("name"))
        .cloned()
        .unwrap_or_default();
    if !is_calendar_part(&leaf.ctype.mimetype, &name) {
        return None;
    }
    let body = leaf.get_body_raw().ok()?;
    // vCalendar's values name their own character sets; the part's is for
    // those that don't.
    let mut cal = if vcal::is_vcal_bytes(&body) {
        parse(&vcal::to_icalendar(
            &body,
            leaf.ctype.params.get("charset").map(String::as_str),
        ))
    } else {
        parse(&leaf.get_body().ok()?)
    };
    if cal.method.is_empty()
        && let Some(method) = leaf.ctype.params.get("method")
    {
        cal.method = method.trim().to_ascii_uppercase();
    }
    said(cal)
}

/// `cal`, if there's anything in it, with its other components read.
fn said(mut cal: Calendar) -> Option<Calendar> {
    let lines = unfold(&cal.text);
    imip::read_other_components(&mut cal, &lines);
    (!cal.events.is_empty()
        || !cal.polls.is_empty()
        || !cal.tasks.is_empty()
        || !cal.journals.is_empty()
        || !cal.free_busy.is_empty())
    .then_some(cal)
}
