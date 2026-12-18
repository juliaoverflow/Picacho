//! WBXML (WAP Binary XML 1.3) as Exchange ActiveSync writes it
//! (MS-ASWBXML): elements named by a code page and a token, text inline
//! (`STR_I`) or as opaque bytes, no attributes, no string table of its own.
//! Only the code pages and tokens Picacho sends or reads are named here;
//! others decode by number and are skipped by whoever reads the tree.
use anyhow::{Result, bail, ensure};

/// Elements nested deeper than this are refused (a server's answer is a
/// few levels deep).
const MAX_DEPTH: usize = 32;
/// The most elements one answer may hold. A Sync answer of 100 messages
/// has a few thousand.
const MAX_ELEMENTS: usize = 400_000;

const SWITCH_PAGE: u8 = 0x00;
const END: u8 = 0x01;
const ENTITY: u8 = 0x02;
const STR_I: u8 = 0x03;
const STR_T: u8 = 0x83;
const OPAQUE: u8 = 0xC3;
/// A tag token with content (its children or text follow, then `END`).
const CONTENT: u8 = 0x40;
/// A tag token with attributes, which ActiveSync never uses.
const ATTRIBUTES: u8 = 0x80;

/// An element's name: its code page and its token there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tag(pub u8, pub u8);

/// An element: its children, or its text (or opaque bytes).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Element {
    pub tag: Tag,
    pub children: Vec<Element>,
    pub data: Vec<u8>,
    /// Written as opaque bytes rather than a string (MIME, which may hold
    /// any byte).
    pub opaque: bool,
}

impl Element {
    pub fn new(tag: Tag) -> Self {
        Self {
            tag,
            children: Vec::new(),
            data: Vec::new(),
            opaque: false,
        }
    }
    /// An element holding `text`.
    pub fn text(tag: Tag, text: impl AsRef<[u8]>) -> Self {
        Self {
            data: text.as_ref().to_vec(),
            ..Self::new(tag)
        }
    }
    /// An element holding `bytes` as opaque data.
    pub fn opaque(tag: Tag, bytes: Vec<u8>) -> Self {
        Self {
            data: bytes,
            opaque: true,
            ..Self::new(tag)
        }
    }
    pub fn with(mut self, child: Element) -> Self {
        self.children.push(child);
        self
    }
    pub fn with_all(mut self, children: impl IntoIterator<Item = Element>) -> Self {
        self.children.extend(children);
        self
    }
    pub fn child(&self, tag: Tag) -> Option<&Element> {
        self.children.iter().find(|c| c.tag == tag)
    }
    pub fn children(&self, tag: Tag) -> impl Iterator<Item = &Element> {
        self.children.iter().filter(move |c| c.tag == tag)
    }
    /// The element at the end of `path`, each step a child of the last.
    pub fn at(&self, path: &[Tag]) -> Option<&Element> {
        path.iter().try_fold(self, |e, tag| e.child(*tag))
    }
    /// Its text (invalid UTF-8 replaced).
    pub fn string(&self) -> String {
        String::from_utf8_lossy(&self.data).into_owned()
    }
    /// A child's text, or "" without one.
    pub fn text_of(&self, tag: Tag) -> String {
        self.child(tag).map(Element::string).unwrap_or_default()
    }
    /// A child's text as a number.
    pub fn number_of(&self, tag: Tag) -> Option<u64> {
        self.child(tag)?.string().trim().parse().ok()
    }
}

/// Writes `root` as a WBXML document.
pub fn encode(root: &Element) -> Vec<u8> {
    // Version 1.3, unknown public id, UTF-8, no string table.
    let mut out = vec![0x03, 0x01, 0x6A, 0x00];
    let mut page = 0u8;
    // Written without recursion: (element, whether its end is due).
    let mut stack: Vec<(&Element, bool)> = vec![(root, false)];
    while let Some((e, closing)) = stack.pop() {
        if closing {
            out.push(END);
            continue;
        }
        if e.tag.0 != page {
            out.extend([SWITCH_PAGE, e.tag.0]);
            page = e.tag.0;
        }
        let has_content = !e.children.is_empty() || !e.data.is_empty();
        out.push(e.tag.1 | if has_content { CONTENT } else { 0 });
        if !has_content {
            continue;
        }
        if !e.data.is_empty() {
            // A string can't hold a NUL; opaque data can.
            if e.opaque || e.data.contains(&0) {
                out.push(OPAQUE);
                write_number(&mut out, e.data.len() as u32);
                out.extend_from_slice(&e.data);
            } else {
                out.push(STR_I);
                out.extend_from_slice(&e.data);
                out.push(0);
            }
        }
        stack.push((e, true));
        for child in e.children.iter().rev() {
            stack.push((child, false));
        }
    }
    out
}

fn write_number(out: &mut Vec<u8>, mut n: u32) {
    let mut bytes = vec![(n & 0x7f) as u8];
    n >>= 7;
    while n > 0 {
        bytes.push((n & 0x7f) as u8 | 0x80);
        n >>= 7;
    }
    out.extend(bytes.iter().rev());
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}
impl Reader<'_> {
    fn byte(&mut self) -> Result<u8> {
        let b = *self
            .bytes
            .get(self.at)
            .ok_or_else(|| anyhow::anyhow!("the WBXML answer ended early"))?;
        self.at += 1;
        Ok(b)
    }
    /// A multi-byte unsigned integer (at most 32 bits).
    fn number(&mut self) -> Result<u32> {
        let mut n: u32 = 0;
        for _ in 0..5 {
            let b = self.byte()?;
            n = n
                .checked_mul(128)
                .ok_or_else(|| anyhow::anyhow!("a WBXML number is too large"))?
                | u32::from(b & 0x7f);
            if b & 0x80 == 0 {
                return Ok(n);
            }
        }
        bail!("a WBXML number is too large")
    }
    fn take(&mut self, n: usize) -> Result<&[u8]> {
        let end = self
            .at
            .checked_add(n)
            .filter(|&e| e <= self.bytes.len())
            .ok_or_else(|| anyhow::anyhow!("the WBXML answer ended early"))?;
        let out = &self.bytes[self.at..end];
        self.at = end;
        Ok(out)
    }
    fn string(&mut self) -> Result<&[u8]> {
        let rest = &self.bytes[self.at..];
        let len = rest
            .iter()
            .position(|&b| b == 0)
            .ok_or_else(|| anyhow::anyhow!("a WBXML string has no end"))?;
        self.at += len + 1;
        Ok(&rest[..len])
    }
}

/// Reads a WBXML document: its root element.
pub fn decode(bytes: &[u8]) -> Result<Element> {
    let mut r = Reader { bytes, at: 0 };
    let version = r.byte()?;
    ensure!(
        (0x01..=0x03).contains(&version),
        "this isn't a WBXML answer"
    );
    if r.number()? == 0 {
        // A public id named in the string table.
        r.number()?;
    }
    let charset = r.number()?;
    ensure!(
        charset == 0x6A || charset == 0,
        "the WBXML answer isn't UTF-8"
    );
    let table_len = r.number()? as usize;
    let table = r.take(table_len)?.to_vec();
    let mut page = 0u8;
    let mut stack: Vec<Element> = Vec::new();
    let mut root: Option<Element> = None;
    let mut count = 0usize;
    while r.at < bytes.len() {
        let token = r.byte()?;
        match token {
            SWITCH_PAGE => page = r.byte()?,
            END => {
                let done = stack
                    .pop()
                    .ok_or_else(|| anyhow::anyhow!("the WBXML answer closes more than it opens"))?;
                match stack.last_mut() {
                    Some(parent) => parent.children.push(done),
                    None => {
                        root = Some(done);
                        break;
                    }
                }
            }
            STR_I => {
                let text = r.string()?;
                let e = stack
                    .last_mut()
                    .ok_or_else(|| anyhow::anyhow!("WBXML text outside an element"))?;
                e.data.extend_from_slice(text);
            }
            STR_T => {
                let at = r.number()? as usize;
                let text = table.get(at..).unwrap_or_default();
                let text = &text[..text.iter().position(|&b| b == 0).unwrap_or(text.len())];
                if let Some(e) = stack.last_mut() {
                    e.data.extend_from_slice(text);
                }
            }
            OPAQUE => {
                let len = r.number()? as usize;
                let data = r.take(len)?;
                let e = stack
                    .last_mut()
                    .ok_or_else(|| anyhow::anyhow!("WBXML data outside an element"))?;
                e.data.extend_from_slice(data);
                e.opaque = true;
            }
            ENTITY => {
                let c = char::from_u32(r.number()?).unwrap_or('\u{fffd}');
                if let Some(e) = stack.last_mut() {
                    let mut buf = [0; 4];
                    e.data.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
                }
            }
            t if t & 0x3f < 0x05 => bail!("the WBXML answer uses a token ActiveSync doesn't"),
            t => {
                ensure!(t & ATTRIBUTES == 0, "the WBXML answer has attributes");
                count += 1;
                ensure!(count <= MAX_ELEMENTS, "the WBXML answer is too large");
                let e = Element::new(Tag(page, t & 0x3f));
                if t & CONTENT != 0 {
                    ensure!(
                        stack.len() < MAX_DEPTH,
                        "the WBXML answer is nested too deep"
                    );
                    stack.push(e);
                } else {
                    match stack.last_mut() {
                        Some(parent) => parent.children.push(e),
                        None => {
                            root = Some(e);
                            break;
                        }
                    }
                }
            }
        }
    }
    root.ok_or_else(|| anyhow::anyhow!("the WBXML answer ended early"))
}

/// Code page 0.
pub mod airsync {
    use super::Tag;
    pub const SYNC: Tag = Tag(0, 0x05);
    pub const RESPONSES: Tag = Tag(0, 0x06);
    pub const ADD: Tag = Tag(0, 0x07);
    pub const CHANGE: Tag = Tag(0, 0x08);
    pub const DELETE: Tag = Tag(0, 0x09);
    pub const SYNC_KEY: Tag = Tag(0, 0x0B);
    pub const SERVER_ID: Tag = Tag(0, 0x0D);
    pub const STATUS: Tag = Tag(0, 0x0E);
    pub const COLLECTION: Tag = Tag(0, 0x0F);
    pub const CLASS: Tag = Tag(0, 0x10);
    pub const COLLECTION_ID: Tag = Tag(0, 0x12);
    pub const GET_CHANGES: Tag = Tag(0, 0x13);
    pub const MORE_AVAILABLE: Tag = Tag(0, 0x14);
    pub const WINDOW_SIZE: Tag = Tag(0, 0x15);
    pub const COMMANDS: Tag = Tag(0, 0x16);
    pub const OPTIONS: Tag = Tag(0, 0x17);
    pub const FILTER_TYPE: Tag = Tag(0, 0x18);
    pub const COLLECTIONS: Tag = Tag(0, 0x1C);
    pub const APPLICATION_DATA: Tag = Tag(0, 0x1D);
    pub const DELETES_AS_MOVES: Tag = Tag(0, 0x1E);
    pub const SOFT_DELETE: Tag = Tag(0, 0x21);
    pub const MIME_SUPPORT: Tag = Tag(0, 0x22);
}

/// Code page 2.
pub mod email {
    use super::Tag;
    pub const DATE_RECEIVED: Tag = Tag(2, 0x0F);
    pub const DISPLAY_TO: Tag = Tag(2, 0x11);
    pub const IMPORTANCE: Tag = Tag(2, 0x12);
    pub const MESSAGE_CLASS: Tag = Tag(2, 0x13);
    pub const SUBJECT: Tag = Tag(2, 0x14);
    pub const READ: Tag = Tag(2, 0x15);
    pub const TO: Tag = Tag(2, 0x16);
    pub const CC: Tag = Tag(2, 0x17);
    pub const FROM: Tag = Tag(2, 0x18);
    pub const CATEGORIES: Tag = Tag(2, 0x1B);
    pub const CATEGORY: Tag = Tag(2, 0x1C);
    pub const FLAG: Tag = Tag(2, 0x3A);
    pub const FLAG_STATUS: Tag = Tag(2, 0x3B);
    pub const FLAG_TYPE: Tag = Tag(2, 0x3D);
}

/// Code page 5.
pub mod mv {
    use super::Tag;
    pub const MOVE_ITEMS: Tag = Tag(5, 0x05);
    pub const MOVE: Tag = Tag(5, 0x06);
    pub const SRC_MSG_ID: Tag = Tag(5, 0x07);
    pub const SRC_FLD_ID: Tag = Tag(5, 0x08);
    pub const DST_FLD_ID: Tag = Tag(5, 0x09);
    pub const RESPONSE: Tag = Tag(5, 0x0A);
    pub const STATUS: Tag = Tag(5, 0x0B);
    pub const DST_MSG_ID: Tag = Tag(5, 0x0C);
}

/// Code page 6.
pub mod estimate {
    use super::Tag;
    pub const GET_ITEM_ESTIMATE: Tag = Tag(6, 0x05);
    pub const COLLECTIONS: Tag = Tag(6, 0x07);
    pub const COLLECTION: Tag = Tag(6, 0x08);
    pub const CLASS: Tag = Tag(6, 0x09);
    pub const COLLECTION_ID: Tag = Tag(6, 0x0A);
    pub const ESTIMATE: Tag = Tag(6, 0x0C);
    pub const RESPONSE: Tag = Tag(6, 0x0D);
    pub const STATUS: Tag = Tag(6, 0x0E);
}

/// Code page 7.
pub mod folders {
    use super::Tag;
    pub const DISPLAY_NAME: Tag = Tag(7, 0x07);
    pub const SERVER_ID: Tag = Tag(7, 0x08);
    pub const PARENT_ID: Tag = Tag(7, 0x09);
    pub const TYPE: Tag = Tag(7, 0x0A);
    pub const STATUS: Tag = Tag(7, 0x0C);
    pub const CHANGES: Tag = Tag(7, 0x0E);
    pub const ADD: Tag = Tag(7, 0x0F);
    pub const DELETE: Tag = Tag(7, 0x10);
    pub const UPDATE: Tag = Tag(7, 0x11);
    pub const SYNC_KEY: Tag = Tag(7, 0x12);
    pub const FOLDER_CREATE: Tag = Tag(7, 0x13);
    pub const FOLDER_DELETE: Tag = Tag(7, 0x14);
    pub const FOLDER_UPDATE: Tag = Tag(7, 0x15);
    pub const FOLDER_SYNC: Tag = Tag(7, 0x16);
}

/// Code page 13.
pub mod ping {
    use super::Tag;
    pub const PING: Tag = Tag(13, 0x05);
    pub const STATUS: Tag = Tag(13, 0x07);
    pub const HEARTBEAT_INTERVAL: Tag = Tag(13, 0x08);
    pub const FOLDERS: Tag = Tag(13, 0x09);
    pub const FOLDER: Tag = Tag(13, 0x0A);
    pub const ID: Tag = Tag(13, 0x0B);
    pub const CLASS: Tag = Tag(13, 0x0C);
}

/// Code page 14.
pub mod provision {
    use super::Tag;
    pub const PROVISION: Tag = Tag(14, 0x05);
    pub const POLICIES: Tag = Tag(14, 0x06);
    pub const POLICY: Tag = Tag(14, 0x07);
    pub const POLICY_TYPE: Tag = Tag(14, 0x08);
    pub const POLICY_KEY: Tag = Tag(14, 0x09);
    pub const DATA: Tag = Tag(14, 0x0A);
    pub const STATUS: Tag = Tag(14, 0x0B);
    pub const REMOTE_WIPE: Tag = Tag(14, 0x0C);
    pub const EAS_PROVISION_DOC: Tag = Tag(14, 0x0D);
    pub const DEVICE_PASSWORD_ENABLED: Tag = Tag(14, 0x0E);
    pub const REQUIRE_STORAGE_CARD_ENCRYPTION: Tag = Tag(14, 0x10);
    pub const REQUIRE_DEVICE_ENCRYPTION: Tag = Tag(14, 0x1D);
}

/// Code page 17.
pub mod base {
    use super::Tag;
    pub const BODY_PREFERENCE: Tag = Tag(17, 0x05);
    pub const TYPE: Tag = Tag(17, 0x06);
    pub const TRUNCATION_SIZE: Tag = Tag(17, 0x07);
    pub const BODY: Tag = Tag(17, 0x0A);
    pub const DATA: Tag = Tag(17, 0x0B);
    pub const ESTIMATED_DATA_SIZE: Tag = Tag(17, 0x0C);
    pub const TRUNCATED: Tag = Tag(17, 0x0D);
    pub const ATTACHMENTS: Tag = Tag(17, 0x0E);
    pub const ATTACHMENT: Tag = Tag(17, 0x0F);
    pub const DISPLAY_NAME: Tag = Tag(17, 0x10);
    pub const FILE_REFERENCE: Tag = Tag(17, 0x11);
    pub const METHOD: Tag = Tag(17, 0x12);
    pub const CONTENT_TYPE: Tag = Tag(17, 0x17);
}

/// Code page 18.
pub mod settings {
    use super::Tag;
    pub const SET: Tag = Tag(18, 0x08);
    pub const DEVICE_INFORMATION: Tag = Tag(18, 0x16);
    pub const MODEL: Tag = Tag(18, 0x17);
    pub const FRIENDLY_NAME: Tag = Tag(18, 0x19);
    pub const OS: Tag = Tag(18, 0x1A);
    pub const USER_AGENT: Tag = Tag(18, 0x20);
}

/// Code page 20.
pub mod items {
    use super::Tag;
    pub const ITEM_OPERATIONS: Tag = Tag(20, 0x05);
    pub const FETCH: Tag = Tag(20, 0x06);
    pub const STORE: Tag = Tag(20, 0x07);
    pub const OPTIONS: Tag = Tag(20, 0x08);
    pub const PROPERTIES: Tag = Tag(20, 0x0B);
    pub const DATA: Tag = Tag(20, 0x0C);
    pub const STATUS: Tag = Tag(20, 0x0D);
    pub const RESPONSE: Tag = Tag(20, 0x0E);
    pub const EMPTY_FOLDER_CONTENTS: Tag = Tag(20, 0x12);
}

/// Code page 21.
pub mod compose {
    use super::Tag;
    pub const SEND_MAIL: Tag = Tag(21, 0x05);
    pub const SAVE_IN_SENT_ITEMS: Tag = Tag(21, 0x08);
    pub const MIME: Tag = Tag(21, 0x10);
    pub const CLIENT_ID: Tag = Tag(21, 0x11);
    pub const STATUS: Tag = Tag(21, 0x12);
}

/// Code page 22.
pub mod email2 {
    use super::Tag;
    pub const CONVERSATION_ID: Tag = Tag(22, 0x09);
    pub const LAST_VERB_EXECUTED: Tag = Tag(22, 0x0B);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_and_reads_what_the_documentation_shows() {
        // MS-ASWBXML's FolderSync request with SyncKey 0.
        let request =
            Element::new(folders::FOLDER_SYNC).with(Element::text(folders::SYNC_KEY, "0"));
        let bytes = encode(&request);
        assert_eq!(
            bytes,
            [
                0x03, 0x01, 0x6A, 0x00, 0x00, 0x07, 0x56, 0x52, 0x03, 0x30, 0x00, 0x01, 0x01
            ]
        );
        assert_eq!(decode(&bytes).unwrap(), request);
    }

    #[test]
    fn opaque_data_pages_and_empty_elements_round_trip() {
        let mime = b"Subject: x\r\n\r\nnul \0 inside".to_vec();
        let doc = Element::new(compose::SEND_MAIL)
            .with(Element::text(compose::CLIENT_ID, "abc"))
            .with(Element::new(compose::SAVE_IN_SENT_ITEMS))
            .with(Element::opaque(compose::MIME, mime.clone()))
            .with(
                Element::new(airsync::OPTIONS)
                    .with(Element::text(airsync::FILTER_TYPE, "3"))
                    .with(Element::new(base::BODY_PREFERENCE).with(Element::text(base::TYPE, "1"))),
            );
        let back = decode(&encode(&doc)).unwrap();
        assert_eq!(back, doc);
        assert_eq!(back.child(compose::MIME).unwrap().data, mime);
        assert_eq!(
            back.at(&[airsync::OPTIONS, base::BODY_PREFERENCE])
                .unwrap()
                .text_of(base::TYPE),
            "1"
        );
        // A large opaque length takes several bytes.
        let big = Element::opaque(compose::MIME, vec![7; 300]);
        assert_eq!(decode(&encode(&big)).unwrap().data.len(), 300);
    }

    #[test]
    fn hostile_answers_are_refused() {
        assert!(decode(b"").is_err());
        assert!(
            decode(&[0x03, 0x01, 0x6A, 0x00, 0x45]).is_err(),
            "never closed"
        );
        assert!(
            decode(&[0x03, 0x01, 0x6A, 0x00, 0xC5, 0x01]).is_err(),
            "attributes"
        );
        // Opaque data longer than the answer.
        assert!(decode(&[0x03, 0x01, 0x6A, 0x00, 0x45, 0xC3, 0x7F, 0x01]).is_err());
        // Nested past the limit.
        let mut deep = vec![0x03, 0x01, 0x6A, 0x00];
        deep.extend(std::iter::repeat_n(0x45, MAX_DEPTH + 1));
        deep.extend(std::iter::repeat_n(0x01, MAX_DEPTH + 1));
        assert!(decode(&deep).is_err());
        // A number too large for 32 bits.
        assert!(
            decode(&[
                0x03, 0x01, 0x6A, 0x00, 0x45, 0xC3, 0xFF, 0xFF, 0xFF, 0xFF, 0x7F
            ])
            .is_err()
        );
    }
}
