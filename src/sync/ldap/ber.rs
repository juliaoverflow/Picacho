//! The subset of BER (X.690) LDAP speaks (RFC 4511 §5.1): definite lengths
//! only, single-octet tags, read from untrusted bytes without recursion or
//! allocation beyond what was received.
use anyhow::{Result, bail, ensure};
use std::io::Read;

/// Universal tags.
pub(super) const BOOLEAN: u8 = 0x01;
pub(super) const INTEGER: u8 = 0x02;
pub(super) const OCTET_STRING: u8 = 0x04;
pub(super) const ENUMERATED: u8 = 0x0a;
pub(super) const SEQUENCE: u8 = 0x30;
pub(super) const SET: u8 = 0x31;

/// The largest LDAP message read: an entry with a few photos fits many
/// times over, and a server can't make Picacho hold more than this at once.
pub(super) const MAX_MESSAGE: usize = 8 * 1024 * 1024;

fn malformed() -> anyhow::Error {
    anyhow::anyhow!(t!("sync-ldap-the-directory-sent-an-answer"))
}

/// Writes `len` as a BER definite length.
fn push_len(out: &mut Vec<u8>, len: usize) {
    if len < 0x80 {
        out.push(len as u8);
        return;
    }
    let bytes = len.to_be_bytes();
    let skip = bytes.iter().take_while(|b| **b == 0).count();
    out.push(0x80 | (bytes.len() - skip) as u8);
    out.extend_from_slice(&bytes[skip..]);
}

/// `tag`, its length and `content`.
pub(super) fn tlv(out: &mut Vec<u8>, tag: u8, content: &[u8]) {
    out.push(tag);
    push_len(out, content.len());
    out.extend_from_slice(content);
}

/// A constructed element whose content `fill` writes.
pub(super) fn constructed(out: &mut Vec<u8>, tag: u8, fill: impl FnOnce(&mut Vec<u8>)) {
    let mut content = Vec::new();
    fill(&mut content);
    tlv(out, tag, &content);
}

/// An integer (or enumerated), in the fewest octets.
pub(super) fn integer(out: &mut Vec<u8>, tag: u8, value: i64) {
    let bytes = value.to_be_bytes();
    let mut start = 0;
    // Drop leading octets that only repeat the sign.
    while start < 7 {
        let (b, next) = (bytes[start], bytes[start + 1]);
        if (b == 0 && next & 0x80 == 0) || (b == 0xff && next & 0x80 != 0) {
            start += 1;
        } else {
            break;
        }
    }
    tlv(out, tag, &bytes[start..]);
}

pub(super) fn boolean(out: &mut Vec<u8>, tag: u8, value: bool) {
    tlv(out, tag, &[if value { 0xff } else { 0 }]);
}

/// One element read: its tag and content.
#[derive(Clone, Copy, Debug)]
pub(super) struct Element<'a> {
    pub tag: u8,
    pub body: &'a [u8],
}

impl<'a> Element<'a> {
    /// The element's content read as an INTEGER or ENUMERATED (at most 8
    /// octets, as LDAP's are).
    pub fn integer(&self) -> Result<i64> {
        let b = self.body;
        ensure!(!b.is_empty() && b.len() <= 8, malformed());
        let mut v: i64 = if b[0] & 0x80 != 0 { -1 } else { 0 };
        for byte in b {
            v = (v << 8) | i64::from(*byte);
        }
        Ok(v)
    }
    /// The content as text: UTF-8 as LDAP strings are, any invalid
    /// sequence replaced rather than refused.
    pub fn text(&self) -> String {
        String::from_utf8_lossy(self.body).into_owned()
    }
    /// A reader of the elements a constructed one holds.
    pub fn children(&self) -> Reader<'a> {
        Reader { data: self.body }
    }
}

/// Reads elements one after another from bytes received.
#[derive(Clone, Copy, Debug)]
pub(super) struct Reader<'a> {
    data: &'a [u8],
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data }
    }
    /// The next element's tag, without reading it.
    pub fn peek_tag(&self) -> Option<u8> {
        self.data.first().copied()
    }
    /// The next element, if any.
    pub fn next(&mut self) -> Result<Option<Element<'a>>> {
        if self.data.is_empty() {
            return Ok(None);
        }
        let tag = self.data[0];
        // High tag numbers aren't used by LDAP.
        ensure!(tag & 0x1f != 0x1f, malformed());
        let (len, header) = read_len(&self.data[1..])?;
        let start = 1 + header;
        let end = start.checked_add(len).ok_or_else(malformed)?;
        ensure!(end <= self.data.len(), malformed());
        let body = &self.data[start..end];
        self.data = &self.data[end..];
        Ok(Some(Element { tag, body }))
    }
    /// The next element, which must be there with tag `tag`.
    pub fn expect(&mut self, tag: u8) -> Result<Element<'a>> {
        match self.next()? {
            Some(e) if e.tag == tag => Ok(e),
            _ => Err(malformed()),
        }
    }
    /// The next element if it has tag `tag`; otherwise nothing is read.
    pub fn optional(&mut self, tag: u8) -> Result<Option<Element<'a>>> {
        if self.peek_tag() == Some(tag) {
            self.next()
        } else {
            Ok(None)
        }
    }
}

/// A definite length at the start of `data`: (length, octets it took).
fn read_len(data: &[u8]) -> Result<(usize, usize)> {
    let first = *data.first().ok_or_else(malformed)?;
    if first & 0x80 == 0 {
        return Ok((usize::from(first), 1));
    }
    let count = usize::from(first & 0x7f);
    // 0x80 is the indefinite form, which LDAP forbids (RFC 4511 §5.1); more
    // than four octets is past any message read.
    ensure!((1..=4).contains(&count), malformed());
    ensure!(data.len() > count, malformed());
    let len = data[1..=count]
        .iter()
        .fold(0usize, |n, b| (n << 8) | usize::from(*b));
    Ok((len, 1 + count))
}

/// Reads one whole LDAPMessage (a SEQUENCE) from `stream`: its content,
/// at most `MAX_MESSAGE` octets.
pub(super) fn read_message(stream: &mut impl Read) -> Result<Vec<u8>> {
    let mut head = [0u8; 2];
    stream.read_exact(&mut head)?;
    if head[0] != SEQUENCE {
        bail!(malformed());
    }
    let len = if head[1] & 0x80 == 0 {
        usize::from(head[1])
    } else {
        let count = usize::from(head[1] & 0x7f);
        ensure!((1..=4).contains(&count), malformed());
        let mut bytes = [0u8; 4];
        stream.read_exact(&mut bytes[..count])?;
        bytes[..count]
            .iter()
            .fold(0usize, |n, b| (n << 8) | usize::from(*b))
    };
    ensure!(
        len <= MAX_MESSAGE,
        t!("sync-ldap-an-answer-from-the-directory-was-too-large")
    );
    let mut body = vec![0u8; len];
    stream.read_exact(&mut body)?;
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_and_lengths_are_written_minimally() {
        let enc = |v: i64| {
            let mut out = Vec::new();
            integer(&mut out, INTEGER, v);
            out
        };
        assert_eq!(enc(0), [2, 1, 0]);
        assert_eq!(enc(127), [2, 1, 0x7f]);
        assert_eq!(enc(128), [2, 2, 0, 0x80]);
        assert_eq!(enc(-1), [2, 1, 0xff]);
        assert_eq!(enc(-129), [2, 2, 0xff, 0x7f]);
        assert_eq!(enc(i64::MAX).len(), 10);
        for v in [
            0,
            1,
            -1,
            255,
            256,
            -256,
            65_535,
            i64::from(i32::MAX),
            i64::MIN,
        ] {
            let e = enc(v);
            let el = Reader::new(&e).expect(INTEGER).unwrap();
            assert_eq!(el.integer().unwrap(), v);
        }
        let mut out = Vec::new();
        tlv(&mut out, OCTET_STRING, &[7; 300]);
        assert_eq!(&out[..4], &[4, 0x82, 0x01, 0x2c]);
        assert_eq!(
            Reader::new(&out).expect(OCTET_STRING).unwrap().body.len(),
            300
        );
    }

    #[test]
    fn malformed_input_is_refused_not_trusted() {
        // Length past the data, indefinite length, high tag numbers, huge lengths.
        for bad in [
            &[0x04, 0x05, 1, 2][..],
            &[0x30, 0x80, 0, 0],
            &[0x1f, 0x01, 0],
            &[0x04, 0x85, 1, 1, 1, 1, 1],
            &[0x04, 0x84, 0xff, 0xff, 0xff, 0xff],
            &[0x04],
        ] {
            assert!(Reader::new(bad).next().is_err(), "{bad:?}");
        }
        assert!(
            Element {
                tag: INTEGER,
                body: &[]
            }
            .integer()
            .is_err()
        );
        assert!(
            Element {
                tag: INTEGER,
                body: &[1; 9]
            }
            .integer()
            .is_err()
        );
        // A message claiming more than the limit isn't allocated.
        let mut huge: &[u8] = &[0x30, 0x84, 0x7f, 0xff, 0xff, 0xff];
        assert!(read_message(&mut huge).is_err());
        let mut not_seq: &[u8] = &[0x04, 0x00];
        assert!(read_message(&mut not_seq).is_err());
        let mut ok: &[u8] = &[0x30, 0x03, 0x02, 0x01, 0x05];
        assert_eq!(read_message(&mut ok).unwrap(), [2, 1, 5]);
    }
}
