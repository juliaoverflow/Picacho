//! Outlook's winmail.dat (application/ms-tnef): the Transport Neutral
//! Encapsulation Format, MS-OXTNEF. Its attachments, from both the
//! attributes (attAttachData, attAttachTitle) and the MAPI properties laid
//! in attAttachment, and its body where the message has no other.
//!
//! A checksum that's wrong, an attribute's or the compressed RTF's, hides
//! nothing: what there is still shows, and the part is listed as well, as
//! one cut short is. Message classes' aren't looked at (§2.3.3.4), nor any
//! of a writer that fills none in.
//!
//! Outlook's items (meetings, contacts, tasks) are in `tnef_items`.
//! Recipients and the sender are only read for attached messages: for the
//! message itself its header says them (§2.1.3.5.2).
use super::inside::{MAX_FILES, Packed, PackedFile};
use super::{macbinary, tnef_items};
use crate::manage::attachment_text::code_page;
use crate::sync::msg::{self, MapiAttachment, MapiMessage, MapiProps};
use encoding_rs::Encoding;
use mailparse::{ParsedContentType, ParsedMail};
use std::borrow::Cow;
use std::collections::HashMap;
use std::ops::Range;

/// TNEFSignature (§2.1.3.2).
const SIGNATURE: [u8; 4] = [0x78, 0x9f, 0x3e, 0x22];
/// The largest stream read.
pub(crate) const MAX_BYTES: usize = 100 * 1024 * 1024;
/// The most attributes, properties of one object, and recipients read:
/// Outlook writes a few hundred at most.
const MAX_ATTRIBUTES: usize = 16_384;
const MAX_PROPERTIES: usize = 16_384;
const MAX_RECIPIENTS: usize = 2_048;
/// The most values of one object's properties kept for `tnef_items`.
const MAX_VALUES: usize = 65_536;
/// The shortest attribute: its level, ID, length and checksum.
const ATTRIBUTE: usize = 11;
/// How deep attached messages are read into one another.
const MAX_DEPTH: usize = 5;

/// Attributes' tags: the low half of their IDs (§2.1.3.2).
mod attribute {
    pub const FROM: u16 = 0x8000;
    pub const SUBJECT: u16 = 0x8004;
    pub const MESSAGE_CLASS: u16 = 0x8008;
    pub const ORIGINAL_CLASS: u16 = 0x0600;
    pub const DATE_SENT: u16 = 0x8005;
    pub const BODY: u16 = 0x800C;
    pub const ATTACH_DATA: u16 = 0x800F;
    pub const ATTACH_TITLE: u16 = 0x8010;
    pub const ATTACH_METAFILE: u16 = 0x8011;
    pub const ATTACH_CREATED: u16 = 0x8012;
    pub const ATTACH_MODIFIED: u16 = 0x8013;
    pub const ATTACH_TRANSPORT_FILENAME: u16 = 0x9001;
    pub const ATTACH_REND_DATA: u16 = 0x9002;
    pub const MSG_PROPS: u16 = 0x9003;
    pub const RECIP_TABLE: u16 = 0x9004;
    pub const ATTACHMENT: u16 = 0x9005;
    pub const OEM_CODEPAGE: u16 = 0x9007;
}

/// Properties' IDs (MS-OXPROPS).
pub(super) mod property {
    pub const MESSAGE_CLASS: u16 = 0x001A;
    pub const SUBJECT: u16 = 0x0037;
    pub const CLIENT_SUBMIT_TIME: u16 = 0x0039;
    pub const SENDER_NAME: u16 = 0x0C1A;
    pub const SENDER_EMAIL_ADDRESS: u16 = 0x0C1F;
    pub const BODY: u16 = 0x1000;
    pub const DISPLAY_NAME: u16 = 0x3001;
    pub const RTF_COMPRESSED: u16 = 0x1009;
    pub const ATTACH_DATA: u16 = 0x3701;
    pub const ATTACH_ENCODING: u16 = 0x3702;
    pub const ATTACH_EXTENSION: u16 = 0x3703;
    pub const ATTACH_FILENAME: u16 = 0x3704;
    pub const ATTACH_METHOD: u16 = 0x3705;
    pub const ATTACH_LONG_FILENAME: u16 = 0x3707;
    pub const ATTACH_LONG_PATHNAME: u16 = 0x370D;
    pub const ATTACH_MIME_TAG: u16 = 0x370E;
    pub const ATTACH_CONTENT_ID: u16 = 0x3712;
    pub const INTERNET_CODEPAGE: u16 = 0x3FDE;
}

/// The Interface Identifiers an object's data starts with (§2.1.3.4): a
/// message, and a stream or storage holding an OLE object.
const IID_MESSAGE: [u8; 16] = iid(0x0002_0307);
const IID_STREAM: [u8; 16] = iid(0x0000_000C);
const IID_STORAGE: [u8; 16] = iid(0x0000_000B);
const fn iid(first: u32) -> [u8; 16] {
    let [a, b, c, d] = first.to_le_bytes();
    [a, b, c, d, 0, 0, 0, 0, 0xC0, 0, 0, 0, 0, 0, 0, 0x46]
}
/// ATTACH_EMBEDDED_MSG and ATTACH_OLE (MS-OXCMSG §2.2.2.9).
const EMBEDDED_MESSAGE: u64 = 5;
const OLE: u64 = 6;
/// afByReference, afByReferenceOnly and afByWebReference.
const BY_REFERENCE: [u64; 3] = [2, 4, 7];
/// PidTagAttachEncoding of an attachment in MacBinary (MS-OXCMSG §2.2.2.20).
const MAC_BINARY: [u8; 9] = [0x2A, 0x86, 0x48, 0x86, 0xF7, 0x14, 0x03, 0x0B, 0x01];
/// The longest address a link is shown for.
const MAX_LINK: usize = 2_048;

/// Whether `part` says it is a TNEF stream: by its type, or by the name
/// Exchange gives them, whatever its type (`unpack` checks its signature).
pub(super) fn is_tnef(part: &ParsedMail<'_>) -> bool {
    is_tnef_named(&part.ctype.mimetype, "")
        || part
            .get_content_disposition()
            .params
            .get("filename")
            .or_else(|| part.ctype.params.get("name"))
            .is_some_and(|name| is_tnef_named("", name))
}

pub(crate) fn is_tnef_named(mime: &str, name: &str) -> bool {
    mime.eq_ignore_ascii_case("application/ms-tnef")
        || mime.eq_ignore_ascii_case("application/vnd.ms-tnef")
        || name.trim().eq_ignore_ascii_case("winmail.dat")
}

/// Whether `bytes` start as a TNEF stream does.
pub(super) fn is_stream(bytes: &[u8]) -> bool {
    bytes.starts_with(&SIGNATURE)
}

/// What the stream `bytes`, of a part of type `ctype`, holds; `None` where
/// that's nothing to show in its place.
pub(super) fn unpack<'a>(
    bytes: &'a [u8],
    ctype: &ParsedContentType,
    with_text: bool,
) -> Option<Packed<'a>> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let stream = labelled(bytes, ctype)?;
    let encoding = stream.encoding();
    let scheduling = tnef_items::is_scheduling(&stream, encoding);
    let mut packed = Packed {
        // An item that can't be shown as one is said to be there.
        incomplete: stream.incomplete
            || stream.damaged_rtf()
            || !scheduling && tnef_items::is_item(&stream.class(encoding)),
        ..Packed::default()
    };
    for (i, attachment) in stream.attachments.iter().enumerate() {
        if i >= MAX_FILES {
            packed.incomplete = true;
            break;
        }
        match attachment.file(i, encoding) {
            Some((file, whole)) => {
                packed.files.push(file);
                packed.incomplete |= !whole;
            }
            None => match attachment.link(encoding) {
                Some(link) => packed.links.push(link),
                None => packed.incomplete = true,
            },
        }
    }
    if with_text {
        for (kind, text) in stream.texts(encoding) {
            let content_type = format!("text/{kind}; charset=utf-8");
            packed
                .texts
                .push((content_type.into_bytes(), text.into_bytes()));
        }
    }
    let shown = !packed.files.is_empty()
        || !packed.texts.is_empty()
        || !packed.links.is_empty()
        || scheduling;
    shown.then_some(packed)
}

/// The stream `bytes` of a part of type `ctype`: a MIME charset other than
/// US-ASCII comes before the code page it names itself (§2.3.3.2).
pub(super) fn labelled<'a>(bytes: &'a [u8], ctype: &ParsedContentType) -> Option<Stream<'a>> {
    if bytes.len() > MAX_BYTES {
        return None;
    }
    let mut stream = read(bytes)?;
    let labelled = Encoding::for_label(ctype.charset.trim().as_bytes())
        .filter(|_| !ctype.charset.eq_ignore_ascii_case("us-ascii"))
        .filter(|e| e.is_ascii_compatible());
    if labelled.is_some() {
        stream.encoding = labelled;
    }
    Some(stream)
}

/// The text and HTML of the message in `bytes`, each with its subtype.
pub(super) fn texts(bytes: &[u8], ctype: &ParsedContentType) -> Vec<(&'static str, String)> {
    labelled(bytes, ctype)
        .map(|stream| stream.texts(stream.encoding()))
        .unwrap_or_default()
}

/// The files the message in `bytes` keeps elsewhere on the web: each one's
/// name and address.
pub(super) fn links(bytes: &[u8], ctype: &ParsedContentType) -> Vec<(String, String)> {
    let Some(stream) = labelled(bytes, ctype) else {
        return Vec::new();
    };
    let encoding = stream.encoding();
    let all = stream.attachments.iter().take(MAX_FILES).enumerate();
    all.filter(|(i, attached)| attached.file(*i, encoding).is_none())
        .filter_map(|(_, attached)| attached.link(encoding))
        .collect()
}

/// Whether `unpack` gives all there is of the file it lists at `file`. A
/// message or an Outlook item attached is written anew as a file, which
/// leaves out what that has no place for; so is a Mac file's resource fork.
pub(super) fn is_whole(bytes: &[u8], file: usize) -> bool {
    let Some(stream) = read(bytes) else {
        return false;
    };
    let encoding = stream.encoding();
    let all = stream.attachments.iter().take(MAX_FILES).enumerate();
    all.filter_map(|(i, attached)| Some((attached, attached.file(i, encoding)?)))
        .nth(file)
        .is_some_and(|(attached, (given, whole))| {
            whole
                && attached.message().is_none()
                && !attached
                    .bytes()
                    .filter(|bytes| bytes.len() != given.data.len())
                    .and_then(macbinary::read)
                    .is_some_and(|mac| mac.resources > 0)
        })
}

/// The stream `bytes` without the files `unpack` lists at the places
/// `files`: their attributes left out, all else as it was.
pub(super) fn without(bytes: &[u8], files: &[usize]) -> Option<Vec<u8>> {
    let stream = read(bytes)?;
    let encoding = stream.encoding();
    let mut at = 0;
    let mut gone: Vec<Range<usize>> = Vec::new();
    for (i, attachment) in stream.attachments.iter().take(MAX_FILES).enumerate() {
        if attachment.file(i, encoding).is_none() {
            continue;
        }
        if files.contains(&at) {
            gone.extend(attachment.attributes.iter().cloned());
        }
        at += 1;
    }
    gone.sort_by_key(|r| r.start);
    let mut out = Vec::with_capacity(bytes.len());
    let mut from = 0;
    for range in gone {
        out.extend_from_slice(bytes.get(from..range.start)?);
        from = range.end;
    }
    out.extend_from_slice(bytes.get(from..)?);
    Some(out)
}

/// Whether the stream `bytes` holds something still of use: attachments, a
/// meeting or another item, something that couldn't be read, or a text the
/// message doesn't have elsewhere, as `own_text` says.
pub(super) fn has_more(
    bytes: &[u8],
    ctype: &ParsedContentType,
    own_text: &dyn Fn(&str) -> bool,
) -> bool {
    let Some(stream) = labelled(bytes, ctype) else {
        return true;
    };
    let encoding = stream.encoding();
    !stream.attachments.is_empty()
        || stream.incomplete
        || stream.damaged_rtf()
        || tnef_items::is_item(&stream.class(encoding))
        || stream.texts(encoding).iter().any(|(_, t)| !own_text(t))
}

/// A stream's attributes, still in its bytes.
#[derive(Default)]
pub(super) struct Stream<'a> {
    /// attOemCodepage's, where it names one known.
    encoding: Option<&'static Encoding>,
    class: Option<&'a [u8]>,
    from: Option<&'a [u8]>,
    subject: Option<&'a [u8]>,
    sent: Option<&'a [u8]>,
    body: Option<&'a [u8]>,
    pub(super) props: Props<'a>,
    recipients: Vec<Props<'a>>,
    pub(super) attachments: Vec<Attached<'a>>,
    /// Cut short, damaged, or with more in it than is read.
    incomplete: bool,
}

#[derive(Default)]
pub(super) struct Attached<'a> {
    title: Option<&'a [u8]>,
    transport_name: Option<&'a [u8]>,
    data: Option<&'a [u8]>,
    /// attAttachRendData says the data is in MacBinary (§2.1.3.3.15).
    mac_binary: bool,
    pub(super) props: Props<'a>,
    /// Where its attributes are in the stream.
    attributes: Vec<Range<usize>>,
}

/// What a property is called: an ID, or a number or name within a set.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) enum Name<'a> {
    Id(u16),
    Number(&'a [u8], u32),
    /// UTF-16, with its end.
    Text(&'a [u8], &'a [u8]),
}

/// A property as it's written: its type (without the bit for several
/// values), and its values.
pub(super) struct Property<'a> {
    pub(super) name: Name<'a>,
    pub(super) kind: u16,
    pub(super) several: bool,
    pub(super) values: Vec<&'a [u8]>,
}

/// An object's MAPI properties (§2.1.3.4). By ID, all but the named ones
/// and those of several values.
#[derive(Default)]
pub(super) struct Props<'a> {
    pub(super) all: Vec<Property<'a>>,
    values: usize,
    unicode: HashMap<u16, &'a [u8]>,
    ansi: HashMap<u16, &'a [u8]>,
    binaries: HashMap<u16, &'a [u8]>,
    objects: HashMap<u16, &'a [u8]>,
    pub(super) fixed: HashMap<u16, u64>,
}

/// Bytes taken from the front, never past the end.
struct Cursor<'a>(&'a [u8]);
impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }
    fn u16(&mut self) -> Option<u16> {
        self.take(2)?.try_into().ok().map(u16::from_le_bytes)
    }
    fn u32(&mut self) -> Option<u32> {
        self.take(4)?.try_into().ok().map(u32::from_le_bytes)
    }
    fn size(&mut self) -> Option<usize> {
        self.u32().and_then(|n| usize::try_from(n).ok())
    }
    /// `n` bytes and the padding to a multiple of four after them, which
    /// the end of the attribute may lack.
    fn padded(&mut self, n: usize) -> Option<&'a [u8]> {
        let value = self.take(n)?;
        let pad = n.wrapping_neg() % 4;
        self.0 = self.0.get(pad..).unwrap_or_default();
        Some(value)
    }
}

/// The attributes of the TNEF stream `bytes`; `None` where it isn't one.
pub(super) fn read(bytes: &[u8]) -> Option<Stream<'_>> {
    let mut c = Cursor(bytes);
    if c.take(4)? != SIGNATURE {
        return None;
    }
    let _legacy_key = c.u16()?;
    let mut out = Stream::default();
    // Whether the writer sums attributes at all, and one's sum is wrong.
    let (mut sums, mut wrong) = (false, false);
    for count in 0.. {
        let start = bytes.len() - c.0.len();
        // Levels 1 (the message) and 2 (an attachment).
        let Some(&(1 | 2)) = c.0.first() else {
            // Too short for an attribute, or only what gateways add.
            out.incomplete |=
                c.0.len() >= ATTRIBUTE && !c.0.iter().all(|b| matches!(b, b'\r' | b'\n' | 0));
            break;
        };
        let attribute = (|| {
            c.take(1)?;
            let id = c.u32()?;
            let len = c.size()?;
            Some(((id & 0xFFFF) as u16, c.take(len)?))
        })();
        let Some((tag, data)) = attribute.filter(|_| count < MAX_ATTRIBUTES) else {
            out.incomplete = true;
            break;
        };
        // The last attribute's may be missing.
        let written = c.u16();
        if !matches!(tag, attribute::MESSAGE_CLASS | attribute::ORIGINAL_CLASS)
            && let Some(written) = written.filter(|&w| w != 0)
        {
            let right = written == sum(data);
            sums |= right;
            wrong |= !right;
        }
        let here = start..bytes.len() - c.0.len();
        match tag {
            attribute::OEM_CODEPAGE => {
                out.encoding = Cursor(data)
                    .u32()
                    .and_then(|cp| code_page(i64::from(cp)))
                    .filter(|e| e.is_ascii_compatible());
            }
            attribute::MESSAGE_CLASS => out.class = Some(data),
            attribute::FROM => out.from = Some(data),
            attribute::SUBJECT => out.subject = Some(data),
            attribute::DATE_SENT => out.sent = Some(data),
            attribute::BODY => out.body = Some(data),
            attribute::MSG_PROPS => out.props = Props::read(&mut Cursor(data)),
            attribute::RECIP_TABLE => {
                let mut rows = Cursor(data);
                let count = rows.size().unwrap_or(0).min(MAX_RECIPIENTS);
                out.recipients = (0..count)
                    .map_while(|_| (!rows.0.is_empty()).then(|| Props::read(&mut rows)))
                    .collect();
            }
            attribute::ATTACH_REND_DATA => out.attachments.push(Attached {
                mac_binary: data.get(10).is_some_and(|flags| flags & 1 != 0),
                attributes: vec![here],
                ..Attached::default()
            }),
            attribute::ATTACH_DATA
            | attribute::ATTACH_TITLE
            | attribute::ATTACH_TRANSPORT_FILENAME
            | attribute::ATTACHMENT
            | attribute::ATTACH_METAFILE
            | attribute::ATTACH_CREATED
            | attribute::ATTACH_MODIFIED => {
                // attAttachRendData begins each attachment (§2.1.3.3.15);
                // one without it is read all the same.
                if out.attachments.is_empty() {
                    out.attachments.push(Attached::default());
                }
                let Some(a) = out.attachments.last_mut() else {
                    break;
                };
                a.attributes.push(here);
                match tag {
                    attribute::ATTACH_DATA => a.data = Some(data),
                    attribute::ATTACH_TITLE => a.title = Some(data),
                    attribute::ATTACHMENT => a.props = Props::read(&mut Cursor(data)),
                    attribute::ATTACH_TRANSPORT_FILENAME => a.transport_name = Some(data),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    out.incomplete |= sums && wrong;
    Some(out)
}

/// An attribute's checksum (§2.1.3.2).
fn sum(data: &[u8]) -> u16 {
    data.iter()
        .fold(0u16, |sum, &b| sum.wrapping_add(u16::from(b)))
}

impl<'a> Props<'a> {
    /// A counted list of properties; those up to the first that can't be
    /// read.
    fn read(c: &mut Cursor<'a>) -> Self {
        let mut out = Self::default();
        let count = c.size().unwrap_or(0).min(MAX_PROPERTIES);
        for _ in 0..count {
            if out.property(c).is_none() {
                break;
            }
        }
        out
    }

    fn property(&mut self, c: &mut Cursor<'a>) -> Option<()> {
        let kind = c.u16()?;
        let id = c.u16()?;
        let named = id >= 0x8000;
        let name = if !named {
            Name::Id(id)
        } else {
            let set = c.take(16)?;
            if c.u32()? == 0 {
                Name::Number(set, c.u32()?)
            } else {
                let len = c.size()?;
                Name::Text(set, c.padded(len)?)
            }
        };
        // PtypMultiple… types: the same with this bit.
        let several = kind & 0x1000 != 0;
        let kind = kind & !0x1000;
        let fixed = match kind {
            0x0000 | 0x0001 => 0,
            0x0002 | 0x000B => 2,
            0x0003 | 0x0004 | 0x000A => 4,
            0x0005 | 0x0006 | 0x0007 | 0x0014 | 0x0040 => 8,
            0x0048 => 16,
            0x000D | 0x001E | 0x001F | 0x0102 => {
                let count = c.size()?;
                let mut values = Vec::new();
                for i in 0..count {
                    let len = c.size()?;
                    let value = c.padded(len)?;
                    if self.values < MAX_VALUES {
                        self.values += 1;
                        values.push(value);
                    }
                    if i > 0 || several || named {
                        continue;
                    }
                    match kind {
                        0x000D => self.objects.insert(id, value),
                        0x001E => self.ansi.insert(id, value),
                        0x001F => self.unicode.insert(id, value),
                        _ => self.binaries.insert(id, value),
                    };
                }
                self.all.push(Property {
                    name,
                    kind,
                    several,
                    values,
                });
                return Some(());
            }
            _ => return None,
        };
        let count = if several { c.size()? } else { 1 };
        let mut values = Vec::new();
        // Nothing is read for a value of no size: no use counting them.
        for _ in 0..if fixed == 0 { 0 } else { count } {
            let value = c.padded(fixed)?;
            if self.values < MAX_VALUES {
                self.values += 1;
                values.push(value);
            }
            if !several && !named && fixed <= 8 {
                let mut le = [0; 8];
                le[..fixed].copy_from_slice(value);
                self.fixed.insert(id, u64::from_le_bytes(le));
            }
        }
        self.all.push(Property {
            name,
            kind,
            several,
            values,
        });
        Some(())
    }

    pub(super) fn text(&self, id: u16, encoding: &'static Encoding) -> Option<String> {
        let text = match self.unicode.get(&id) {
            Some(bytes) => utf16(bytes),
            None => ansi(self.ansi.get(&id)?, encoding),
        };
        (!text.trim().is_empty()).then_some(text)
    }

    /// As `sync::msg` takes them.
    fn to_mapi(&self, encoding: &'static Encoding) -> MapiProps {
        MapiProps {
            strings: self
                .ansi
                .keys()
                .chain(self.unicode.keys())
                .filter_map(|&id| Some((id, self.text(id, encoding)?)))
                .collect(),
            binaries: self
                .binaries
                .iter()
                .map(|(&id, value)| (id, value.to_vec()))
                .collect(),
            fixed: self.fixed.clone(),
        }
    }
}

impl<'a> Attached<'a> {
    fn name(&self, encoding: &'static Encoding) -> Option<String> {
        let attribute = |value: Option<&[u8]>| {
            value
                .map(|v| ansi(v, encoding))
                .filter(|v| !v.trim().is_empty())
        };
        self.props
            .text(property::ATTACH_LONG_FILENAME, encoding)
            .or_else(|| attribute(self.title))
            .or_else(|| attribute(self.transport_name))
            .or_else(|| self.props.text(property::ATTACH_FILENAME, encoding))
            .or_else(|| self.props.text(property::DISPLAY_NAME, encoding))
    }

    /// Where a file kept elsewhere is (MS-OXCMSG §2.2.2.9), with its name:
    /// only on the web. A path on a server or a disk isn't given.
    fn link(&self, encoding: &'static Encoding) -> Option<(String, String)> {
        let method = self.props.fixed.get(&property::ATTACH_METHOD)?;
        let path = self
            .props
            .text(property::ATTACH_LONG_PATHNAME, encoding)
            .filter(|p| BY_REFERENCE.contains(method) && p.len() <= MAX_LINK)?;
        let url = url::Url::parse(path.trim()).ok()?;
        let safe = matches!(url.scheme(), "https" | "http")
            && url.has_host()
            && url.username().is_empty()
            && url.password().is_none();
        let name = crate::sync::apart::clean_name(&self.name(encoding).unwrap_or_default());
        safe.then(|| (name, url.to_string()))
    }

    /// The message attached, where it's one.
    pub(super) fn message(&self) -> Option<&'a [u8]> {
        self.props
            .objects
            .get(&property::ATTACH_DATA)?
            .strip_prefix(&IID_MESSAGE)
    }

    /// The bytes attached, as a file.
    pub(super) fn bytes(&self) -> Option<&'a [u8]> {
        let method = self.props.fixed.get(&property::ATTACH_METHOD).copied();
        let object = self.props.objects.get(&property::ATTACH_DATA).map(|o| {
            o.strip_prefix(&IID_STREAM)
                .or_else(|| o.strip_prefix(&IID_STORAGE))
                .unwrap_or(o)
        });
        // §2.3.3.7: attAttachData isn't the object itself.
        let attribute = self
            .data
            .filter(|_| object.is_none() || !matches!(method, Some(EMBEDDED_MESSAGE | OLE)));
        self.props
            .binaries
            .get(&property::ATTACH_DATA)
            .copied()
            .filter(|b| !b.is_empty())
            .or(attribute)
            .or(object)
    }

    /// Attachment `index` as a file, and whether all of it was read.
    fn file(&self, index: usize, encoding: &'static Encoding) -> Option<(PackedFile<'a>, bool)> {
        let name = self.name(encoding);
        if let Some(attached) = self.message() {
            if let Some(item) = tnef_items::file(attached, name.as_deref()) {
                return Some(item);
            }
            let (message, whole) = message(attached, 1)?;
            let eml = msg::eml_from_mapi(&message, MAX_BYTES * 2).ok()?;
            let name = name
                .or_else(|| message.props.strings.get(&property::SUBJECT).cloned())
                .unwrap_or_else(|| format!("message-{}", index + 1));
            let file = PackedFile {
                name: with_extension(&name, ".eml"),
                mime: "message/rfc822".into(),
                content_id: String::new(),
                data: Cow::Owned(eml),
            };
            return Some((file, whole));
        }
        let text = |id| self.props.text(id, encoding).unwrap_or_default();
        let name = name.unwrap_or_else(|| {
            let extension = text(property::ATTACH_EXTENSION);
            with_extension(&format!("attachment-{}", index + 1), extension.trim())
        });
        let mut file = PackedFile {
            name,
            mime: text(property::ATTACH_MIME_TAG),
            content_id: text(property::ATTACH_CONTENT_ID),
            data: Cow::Borrowed(self.bytes()?),
        };
        let encoded = self.props.binaries.get(&property::ATTACH_ENCODING);
        if self.mac_binary || encoded.is_some_and(|e| **e == MAC_BINARY) {
            let data = self.bytes()?;
            // One that's only a resource fork, or isn't MacBinary, is given
            // as it came.
            if let Some(mac) = macbinary::read(data) {
                if self.name(encoding).is_none() {
                    file.name = mac.name.clone();
                }
                file.mime = super::mac::mime_of(&file.name, Some(mac.kind));
                file.data = Cow::Borrowed(mac.data);
            }
        }
        Some((file, true))
    }
}

/// `name` ending in `extension`, cut so that it still does as long as a
/// listed name may be.
pub(super) fn with_extension(name: &str, extension: &str) -> String {
    if name.to_lowercase().ends_with(&extension.to_lowercase()) {
        return name.to_owned();
    }
    let name: String = name.chars().take(200).collect();
    format!("{name}{extension}")
}

impl Stream<'_> {
    pub(super) fn encoding(&self) -> &'static Encoding {
        self.encoding
            .or_else(|| {
                let cp = *self.props.fixed.get(&property::INTERNET_CODEPAGE)?;
                code_page(i64::from(cp as u32)).filter(|e| e.is_ascii_compatible())
            })
            .unwrap_or(encoding_rs::WINDOWS_1252)
    }

    pub(super) fn incomplete(&self) -> bool {
        self.incomplete
    }

    /// The message's class: its property, else its attribute as
    /// §2.3.3.4 reads it.
    pub(super) fn class(&self, encoding: &'static Encoding) -> String {
        if let Some(class) = self.props.text(property::MESSAGE_CLASS, encoding) {
            return class;
        }
        let class = self.class.map(|c| ansi(c, encoding)).unwrap_or_default();
        let class = class.strip_prefix("Microsoft Mail v3.0 ").unwrap_or(&class);
        match class {
            "IPM.Microsoft Mail.Note" => "IPM.Note",
            "IPM.Microsoft Mail.Read Receipt" => "Report.IPM.Note.IPNRN",
            "IPM.Microsoft Mail.Non-Delivery" => "Report.IPM.Note.NDR",
            "IPM.Microsoft Schedule.MtgRespP" => "IPM.Schedule.Meeting.Resp.Pos",
            "IPM.Microsoft Schedule.MtgRespN" => "IPM.Schedule.Meeting.Resp.Neg",
            "IPM.Microsoft Schedule.MtgRespA" => "IPM.Schedule.Meeting.Resp.Tent",
            "IPM.Microsoft Schedule.MtgReq" => "IPM.Schedule.Meeting.Request",
            "IPM.Microsoft Schedule.MtgCncl" => "IPM.Schedule.Meeting.Canceled",
            other => other,
        }
        .to_owned()
    }

    fn damaged_rtf(&self) -> bool {
        self.props
            .binaries
            .get(&property::RTF_COMPRESSED)
            .is_some_and(|rtf| !msg::rtf_is_whole(rtf))
    }

    /// The message's text and HTML, each with its subtype.
    fn texts(&self, encoding: &'static Encoding) -> Vec<(&'static str, String)> {
        let mut props = self.message_props(encoding);
        // MS-OXRTFCP §2.2.3.2: corrupt. Shown all the same where there's
        // nothing else.
        if self.damaged_rtf() && props.strings.contains_key(&property::BODY) {
            props.binaries.remove(&property::RTF_COMPRESSED);
        }
        let (plain, html) = msg::mapi_texts(&props);
        [("plain", plain), ("html", html)]
            .into_iter()
            .filter(|(_, text)| !text.trim().is_empty())
            .collect()
    }

    /// The recipients, as `sync::msg` takes them.
    pub(super) fn recipients(&self, encoding: &'static Encoding) -> Vec<MapiProps> {
        self.recipients
            .iter()
            .map(|r| r.to_mapi(encoding))
            .collect()
    }

    /// The message's properties, with those only its attributes give.
    pub(super) fn message_props(&self, encoding: &'static Encoding) -> MapiProps {
        let mut props = self.props.to_mapi(encoding);
        for (id, value) in [
            (property::SUBJECT, self.subject),
            (property::BODY, self.body),
        ] {
            if let Some(value) = value {
                props
                    .strings
                    .entry(id)
                    .or_insert_with(|| ansi(value, encoding));
            }
        }
        if let Some((name, address)) = self.from.and_then(|from| sender(from, encoding)) {
            props.strings.entry(property::SENDER_NAME).or_insert(name);
            props
                .strings
                .entry(property::SENDER_EMAIL_ADDRESS)
                .or_insert(address);
        }
        if let Some(at) = self.sent.and_then(filetime) {
            props
                .fixed
                .entry(property::CLIENT_SUBMIT_TIME)
                .or_insert(at);
        }
        props
    }
}

/// The TNEF stream of an attached message, `depth` messages in, and
/// whether all of it was read.
fn message(bytes: &[u8], depth: usize) -> Option<(MapiMessage, bool)> {
    if depth > MAX_DEPTH {
        return None;
    }
    let stream = read(bytes)?;
    let encoding = stream.encoding();
    let mut whole = !stream.incomplete && stream.attachments.len() <= MAX_FILES;
    let mut attachments = Vec::new();
    for attached in stream.attachments.iter().take(MAX_FILES) {
        let mut props = attached.props.to_mapi(encoding);
        if let Some(name) = attached.name(encoding) {
            props.strings.insert(property::ATTACH_LONG_FILENAME, name);
        }
        if let Some(inner) = attached.message() {
            match message(inner, depth + 1) {
                Some((inner, all)) => {
                    whole &= all;
                    attachments.push(MapiAttachment::Embedded(props, Box::new(inner)));
                }
                None => whole = false,
            }
        } else if let Some(data) = attached.bytes() {
            props.binaries.insert(property::ATTACH_DATA, data.to_vec());
            attachments.push(MapiAttachment::Data(props));
        } else {
            whole = false;
        }
    }
    // An item's details (a meeting's time), which an email has no place for.
    let item = tnef_items::attachment(&stream, encoding);
    whole &= item.is_some() || !tnef_items::is_item(&stream.class(encoding));
    attachments.extend(item.map(MapiAttachment::Data));
    let message = MapiMessage {
        props: stream.message_props(encoding),
        recipients: stream.recipients(encoding),
        attachments,
    };
    Some((message, whole))
}

pub(super) fn ansi(bytes: &[u8], encoding: &'static Encoding) -> String {
    let end = memchr::memchr(0, bytes).unwrap_or(bytes.len());
    encoding
        .decode_without_bom_handling(&bytes[..end])
        .0
        .into_owned()
}

pub(super) fn utf16(bytes: &[u8]) -> String {
    let units = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&c| u16::from_le_bytes(c))
        .take_while(|&u| u != 0);
    char::decode_utf16(units)
        .map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER))
        .collect()
}

/// attFrom's display name and address (§2.1.3.3.3).
fn sender(bytes: &[u8], encoding: &'static Encoding) -> Option<(String, String)> {
    let mut c = Cursor(bytes);
    let _type_and_length = c.take(4)?;
    let name = usize::from(c.u16()?);
    let address = usize::from(c.u16()?);
    let name = ansi(c.take(name)?, encoding);
    let address = ansi(c.take(address)?, encoding);
    let address = match address.split_once(':') {
        Some((_, address)) => address.to_owned(),
        None => address,
    };
    Some((name, address))
}

/// A Date Time Record (§2.1.3.3.4) as a FILETIME. It names no time zone:
/// read as UTC.
fn filetime(bytes: &[u8]) -> Option<u64> {
    let mut c = Cursor(bytes);
    let mut next = || c.u16().map(u32::from);
    let (year, month, day) = (next()?, next()?, next()?);
    let (hour, minute, second) = (next()?, next()?, next()?);
    let at = chrono::NaiveDate::from_ymd_opt(year as i32, month, day)?
        .and_hms_opt(hour, minute, second)?
        .and_utc()
        .timestamp();
    u64::try_from(at.checked_add(11_644_473_600)?)
        .ok()?
        .checked_mul(10_000_000)
}

#[cfg(test)]
#[path = "tnef_tests.rs"]
pub(crate) mod tests;
