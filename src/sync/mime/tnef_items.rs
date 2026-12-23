//! Outlook's own items in a TNEF stream (`tnef`): the meeting requests,
//! answers and cancellations Outlook sends to people it takes for Outlook
//! users, as the iTIP message (RFC 5546) they would have been, and
//! appointments, tasks, contacts and distribution lists attached to a
//! message, as `.ics` and `.vcf` files. `importers::outlook::mailed` writes
//! both from the MAPI properties.
use super::inside::PackedFile;
use super::tnef::{self, Name, Property, Props, Stream, property};
use crate::manage::backend::importers::outlook::mailed::{self, Envelope, Item, Key, Value};
use crate::sync::msg::MapiProps;
use encoding_rs::Encoding;
use mailparse::{MailHeaderMap as _, ParsedMail};
use std::borrow::Cow;

/// The largest contact picture taken from an attachment.
const MAX_PHOTO: usize = 1024 * 1024;
/// The most changed occurrences of a repeating meeting read.
const MAX_EXCEPTIONS: usize = 2_048;
/// The class of an item holding a changed occurrence (MS-OXOCAL §2.2.10.2.1).
const EXCEPTION_CLASS: &str = "IPM.OLE.CLASS.{00061055-0000-0000-C000-000000000046}";
/// PidTagAttachmentContactPhoto.
const CONTACT_PHOTO: u16 = 0x7FFF;

/// Whether a message of `class` is an item of Outlook's rather than mail.
pub(super) fn is_item(class: &str) -> bool {
    let class = class.to_ascii_lowercase();
    [
        "ipm.schedule.meeting.",
        "ipm.appointment",
        "ipm.task",
        "ipm.contact",
        "ipm.distlist",
    ]
    .iter()
    .any(|start| class.starts_with(start))
}

fn value(p: &Property<'_>, encoding: &'static Encoding) -> Option<Value> {
    let text = |v: &&[u8]| match p.kind {
        0x001F => tnef::utf16(v),
        _ => tnef::ansi(v, encoding),
    };
    let first = p.values.first();
    if p.several {
        return match p.kind {
            0x001E | 0x001F => Some(Value::Texts(p.values.iter().map(text).collect())),
            0x0102 => Some(Value::Binaries(
                p.values.iter().map(|v| v.to_vec()).collect(),
            )),
            _ => None,
        };
    }
    let first = first?;
    let number = || {
        let mut le = [0; 8];
        le.get_mut(..first.len())?.copy_from_slice(first);
        Some(u64::from_le_bytes(le))
    };
    Some(match p.kind {
        0x001E | 0x001F => Value::Text(text(first)),
        0x0102 => Value::Binary(first.to_vec()),
        0x0002 => Value::Int(i64::from(number()? as i16)),
        0x0003 => Value::Int(i64::from(number()? as i32)),
        0x000B => Value::Int(i64::from(number()? as u16 != 0)),
        0x0014 => Value::Int(number()? as i64),
        0x0004 => Value::Float(f64::from(f32::from_bits(number()? as u32))),
        0x0005 => Value::Float(f64::from_bits(number()?)),
        0x0040 => Value::Time(number()? as i64),
        _ => return None,
    })
}

fn properties(props: &Props<'_>, encoding: &'static Encoding) -> Vec<(Key, Value)> {
    props
        .all
        .iter()
        .filter_map(|p| {
            let key = match p.name {
                Name::Id(id) => Key::Id(id),
                Name::Number(set, number) => Key::Number(set.try_into().ok()?, number),
                Name::Text(set, name) => Key::Name(set.try_into().ok()?, tnef::utf16(name)),
            };
            Some((key, value(p, encoding)?))
        })
        .collect()
}

/// The item a stream is, and whether it carries files as well.
fn item(stream: &Stream<'_>, encoding: &'static Encoding) -> (Item, bool) {
    let mut out = Item {
        props: properties(&stream.props, encoding),
        recipients: stream.recipients(encoding),
        ..Item::default()
    };
    let mut files = false;
    for attached in &stream.attachments {
        let photo = attached.props.fixed.get(&CONTACT_PHOTO) == Some(&1);
        if let Some(data) = attached
            .bytes()
            .filter(|d| photo && d.len() <= MAX_PHOTO && out.photo.is_none())
        {
            out.photo = Some(data.to_vec());
            continue;
        }
        if let Some(changed) = attached.message().and_then(tnef::read)
            && out.exceptions.len() < MAX_EXCEPTIONS
        {
            let encoding = changed.encoding();
            if changed
                .class(encoding)
                .eq_ignore_ascii_case(EXCEPTION_CLASS)
            {
                out.exceptions.push(properties(&changed.props, encoding));
                continue;
            }
        }
        files = true;
    }
    (out, files)
}

/// Whether the message in `stream` is one the reader shows as an
/// invitation, an answer to one, or an event.
pub(super) fn is_scheduling(stream: &Stream<'_>, encoding: &'static Encoding) -> bool {
    let someone = Some((String::new(), "someone@example.invalid".to_owned()));
    let mail = Envelope {
        from: someone,
        ..Envelope::default()
    };
    scheduling(stream, encoding, &mail).is_some()
}

fn scheduling(stream: &Stream<'_>, encoding: &'static Encoding, mail: &Envelope) -> Option<String> {
    let class = stream.class(encoding);
    is_item(&class)
        .then(|| mailed::scheduling(item(stream, encoding).0, &class, mail))
        .flatten()
}

/// The iTIP message in winmail.dat `leaf` of the message `mail`.
pub(crate) fn calendar(leaf: &ParsedMail<'_>, mail: &ParsedMail<'_>) -> Option<String> {
    with_body(leaf, mail, true)
}

/// `calendar`, without the message's text for a description, which changes
/// apart from the meeting.
pub(super) fn meeting(leaf: &ParsedMail<'_>, mail: &ParsedMail<'_>) -> Option<String> {
    with_body(leaf, mail, false)
}

fn with_body(leaf: &ParsedMail<'_>, mail: &ParsedMail<'_>, body: bool) -> Option<String> {
    if !tnef::is_tnef(leaf) {
        return None;
    }
    let bytes = leaf.get_body_raw().ok()?;
    let stream = tnef::labelled(&bytes, &leaf.ctype)?;
    let encoding = stream.encoding();
    if !is_item(&stream.class(encoding)) {
        return None;
    }
    let people = |header: &str| {
        mail.headers
            .get_all_values(header)
            .iter()
            .filter_map(|v| crate::sync::smtp::recipients(v).ok())
            .flatten()
            .map(|(name, email)| (name.unwrap_or_default(), email))
            .collect::<Vec<_>>()
    };
    let mut leaves = Vec::new();
    super::collect_leaves(mail, &mut leaves);
    let body = leaves
        .iter()
        .find(|l| body && l.ctype.mimetype == "text/plain" && !super::strip::is_attachment(l))
        .and_then(|l| l.get_body().ok())
        .unwrap_or_default();
    let envelope = Envelope {
        from: people("From").into_iter().next(),
        to: people("To"),
        cc: people("Cc"),
        subject: mail.headers.get_first_value("Subject").unwrap_or_default(),
        body,
    };
    scheduling(&stream, encoding, &envelope)
}

/// An attached item that is all there is to its attachment, as a file; one
/// carrying files stays the message it is, with this beside them
/// (`attachment`).
pub(super) fn file(attached: &[u8], name: Option<&str>) -> Option<(PackedFile<'static>, bool)> {
    let stream = tnef::read(attached)?;
    let encoding = stream.encoding();
    let class = stream.class(encoding);
    if !is_item(&class) {
        return None;
    }
    let (item, files) = item(&stream, encoding);
    if files {
        return None;
    }
    let made = mailed::file(item, &class)?;
    let name = [name.unwrap_or_default(), &made.name]
        .into_iter()
        .map(str::trim)
        .find(|n| !n.is_empty())
        .unwrap_or("item")
        .to_owned();
    let file = PackedFile {
        name: tnef::with_extension(&name, made.extension),
        mime: made.mime.into(),
        content_id: String::new(),
        data: Cow::Owned(made.text.into_bytes()),
    };
    Some((file, !stream.incomplete()))
}

/// The item a message is, as an attachment to it: for one shown as an
/// email, which has no place for a meeting's time or a contact's numbers.
pub(super) fn attachment(stream: &Stream<'_>, encoding: &'static Encoding) -> Option<MapiProps> {
    let class = stream.class(encoding);
    if !is_item(&class) {
        return None;
    }
    let (mut item, _) = item(stream, encoding);
    let mail = Envelope::of(
        &stream.message_props(encoding),
        &std::mem::take(&mut item.recipients),
    );
    let (name, mime, text) = if class.to_ascii_lowercase().starts_with("ipm.schedule.") {
        let text = mailed::scheduling(item, &class, &mail)?;
        ("invite.ics".to_owned(), "text/calendar", text)
    } else {
        item.recipients = stream.recipients(encoding);
        let made = mailed::file(item, &class)?;
        let name = if made.name.trim().is_empty() {
            "item"
        } else {
            made.name.trim()
        };
        let name = tnef::with_extension(name, made.extension);
        (name, made.mime, made.text)
    };
    let mut out = MapiProps::default();
    out.strings.insert(property::ATTACH_LONG_FILENAME, name);
    out.strings
        .insert(property::ATTACH_MIME_TAG, mime.to_owned());
    out.binaries
        .insert(property::ATTACH_DATA, text.into_bytes());
    Some(out)
}

#[cfg(test)]
#[path = "tnef_items_tests.rs"]
mod tests;
