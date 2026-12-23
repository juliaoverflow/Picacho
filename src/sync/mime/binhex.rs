//! BinHex 4.0 (RFC 1741, application/mac-binhex40, `.hqx`): a Mac file as
//! text, its data fork read out of it.
use super::mac::{File, MAX_DATA, mac_name};

/// The 64 characters a BinHex body is written in, each worth its place
/// here. (RFC 1741 Appendix A prints them with a stray space.)
const ALPHABET: &[u8; 64] = b"!\"#$%&'()*+,-012345689@ABCDEFGHIJKLMNPQRSTUVXYZ[`abcdefhijklmpqr";
/// What the line before the body starts with.
const COMMENT: &[u8] = b"(This file must be converted with BinHex";
/// Marks a repeated byte, or itself where a zero follows.
const MARKER: u8 = 0x90;

/// A byte's place in `ALPHABET`, or `NOT_IN_IT`.
const NOT_IN_IT: u8 = 0xff;
const VALUES: [u8; 256] = {
    let mut table = [NOT_IN_IT; 256];
    let mut i = 0;
    while i < ALPHABET.len() {
        table[ALPHABET[i] as usize] = i as u8;
        i += 1;
    }
    table
};

/// CRC-16 with CCITT's polynomial, from zero, as BinHex sums each section.
pub(super) fn crc(sum: u16, byte: u8) -> u16 {
    const TABLE: [u16; 256] = {
        let mut table = [0; 256];
        let mut i = 0;
        while i < 256 {
            let mut sum = (i as u16) << 8;
            let mut bit = 0;
            while bit < 8 {
                sum = if sum & 0x8000 == 0 {
                    sum << 1
                } else {
                    (sum << 1) ^ 0x1021
                };
                bit += 1;
            }
            table[i] = sum;
            i += 1;
        }
        table
    };
    (sum << 8) ^ TABLE[usize::from((sum >> 8) as u8 ^ byte)]
}

/// The body between the colons: after the comment line, or, without one,
/// from the first line that starts with a colon.
fn body(text: &[u8]) -> Option<&[u8]> {
    let at = match memchr::memmem::find(text, COMMENT) {
        Some(at) => {
            let after = at + COMMENT.len();
            after + memchr::memchr2(b'\r', b'\n', &text[after..])?
        }
        None => 0,
    };
    let text = &text[at..];
    let start = memchr::memchr_iter(b':', text)
        .find(|&i| i == 0 || matches!(text[i - 1], b'\r' | b'\n'))?;
    let text = &text[start + 1..];
    // One cut off before its closing colon may still hold the data fork.
    Some(&text[..memchr::memchr(b':', text).unwrap_or(text.len())])
}

/// Whether `text` has a BinHex file's comment near its start, or starts
/// with a body, blank lines aside.
pub(super) fn starts(text: &[u8]) -> bool {
    let head = &text[..text.len().min(8 * 1024)];
    memchr::memmem::find(head, COMMENT).is_some() || head.trim_ascii_start().starts_with(b":")
}

/// The file's bytes, as they come out of the text: six bits a character,
/// then repeated bytes written out.
struct Bytes<'a> {
    text: std::slice::Iter<'a, u8>,
    bits: u32,
    held: u32,
    last: u8,
    /// How many more times `last` comes.
    again: u8,
    sum: u16,
}

impl<'a> Bytes<'a> {
    fn new(text: &'a [u8]) -> Self {
        Self {
            text: text.iter(),
            bits: 0,
            held: 0,
            last: 0,
            again: 0,
            sum: 0,
        }
    }
    fn packed(&mut self) -> Option<u8> {
        while self.held < 8 {
            let c = *self.text.next()?;
            if c.is_ascii_whitespace() {
                continue;
            }
            let value = VALUES[usize::from(c)];
            if value == NOT_IN_IT {
                return None;
            }
            self.bits = (self.bits << 6 | u32::from(value)) & 0xffff;
            self.held += 6;
        }
        self.held -= 8;
        Some((self.bits >> self.held) as u8)
    }
    fn next(&mut self) -> Option<u8> {
        loop {
            if self.again > 0 {
                self.again -= 1;
                return Some(self.last);
            }
            let byte = self.packed()?;
            if byte != MARKER {
                self.last = byte;
                return Some(byte);
            }
            match self.packed()? {
                0 => {
                    self.last = MARKER;
                    return Some(MARKER);
                }
                // The byte itself came already.
                times => self.again = times - 1,
            }
        }
    }
    fn summed(&mut self) -> Option<u8> {
        let byte = self.next()?;
        self.sum = crc(self.sum, byte);
        Some(byte)
    }
    fn number(&mut self) -> Option<u32> {
        (0..4).try_fold(0, |n, _| Some(n << 8 | u32::from(self.summed()?)))
    }
    /// Ends a section: whether its checksum, which comes next, is right.
    fn checks(&mut self) -> Option<()> {
        let sum = std::mem::take(&mut self.sum);
        let written = u16::from(self.next()?) << 8 | u16::from(self.next()?);
        (sum == written).then_some(())
    }
}

/// The data fork of the BinHex file in `text`, where its header's and its
/// own checksums are right. The resource fork after it isn't read, so
/// damage there loses nothing kept.
pub(super) fn decode(text: &[u8]) -> Option<File> {
    let mut bytes = Bytes::new(body(text)?);
    let Header {
        name, kind, data, ..
    } = header(&mut bytes)?;
    // The length is the sender's word: room is made as the bytes come.
    let mut out = Vec::with_capacity(data.min(text.len()));
    for _ in 0..data {
        out.push(bytes.summed()?);
    }
    bytes.checks()?;
    Some(File {
        name: mac_name(&name),
        kind: Some(kind),
        data: out,
    })
}

/// How long the data fork of the BinHex file in `text` is, as its header
/// says; `None` where `decode` would give nothing for it.
pub(super) fn size(text: &[u8]) -> Option<usize> {
    header(&mut Bytes::new(body(text)?)).map(|h| h.data)
}

/// Whether the BinHex file in `text` has a resource fork with something in
/// it, as its header says.
pub(super) fn has_resources(text: &[u8]) -> bool {
    body(text)
        .and_then(|text| header(&mut Bytes::new(text)))
        .is_some_and(|h| h.resources > 0)
}

/// The file's name and type, and how long its forks are.
struct Header {
    name: Vec<u8>,
    kind: [u8; 4],
    data: usize,
    resources: u32,
}
fn header(bytes: &mut Bytes<'_>) -> Option<Header> {
    let length = bytes.summed()?;
    if length == 0 {
        return None;
    }
    let name: Vec<u8> = (0..length).map(|_| bytes.summed()).collect::<Option<_>>()?;
    let _version = bytes.summed()?;
    let kind = bytes.number()?.to_be_bytes();
    let _creator = bytes.number()?;
    let _flags = (bytes.summed()?, bytes.summed()?);
    let data = usize::try_from(bytes.number()?).ok()?;
    let resources = bytes.number()?;
    bytes.checks()?;
    (data > 0 && data <= MAX_DATA).then_some(Header {
        name,
        kind,
        data,
        resources,
    })
}

/// A BinHex file, for tests: written as RFC 1741 Appendix A says.
#[cfg(test)]
pub(crate) fn encode(name: &[u8], kind: &[u8; 4], data: &[u8], resources: &[u8]) -> Vec<u8> {
    let mut plain = vec![name.len() as u8];
    plain.extend_from_slice(name);
    plain.push(0);
    plain.extend_from_slice(kind);
    plain.extend_from_slice(b"????\0\0");
    plain.extend_from_slice(&(data.len() as u32).to_be_bytes());
    plain.extend_from_slice(&(resources.len() as u32).to_be_bytes());
    let sum = |b: &[u8]| b.iter().fold(0, |s, b| crc(s, *b)).to_be_bytes();
    let header = sum(&plain);
    plain.extend_from_slice(&header);
    for fork in [data, resources] {
        plain.extend_from_slice(fork);
        plain.extend_from_slice(&sum(fork));
    }
    let mut packed = Vec::new();
    for run in plain.chunk_by(|a, b| a == b) {
        for run in run.chunks(255) {
            let one: &[u8] = if run[0] == MARKER {
                &[MARKER, 0]
            } else {
                &run[..1]
            };
            if run.len() > 2 {
                packed.extend_from_slice(one);
                packed.extend_from_slice(&[MARKER, run.len() as u8]);
            } else {
                run.iter().for_each(|_| packed.extend_from_slice(one));
            }
        }
    }
    let mut body = vec![b':'];
    for three in packed.chunks(3) {
        let mut group = [0; 3];
        group[..three.len()].copy_from_slice(three);
        let bits = u32::from_be_bytes([0, group[0], group[1], group[2]]);
        for i in 0..=three.len() {
            body.push(ALPHABET[(bits >> (18 - 6 * i) & 63) as usize]);
        }
    }
    body.push(b':');
    let mut out = b"(This file must be converted with BinHex 4.0)\r\n\r\n".to_vec();
    for line in body.chunks(64) {
        out.extend_from_slice(line);
        out.extend_from_slice(b"\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Written by Python 3.10's `binascii` (`rlecode_hqx`, `b2a_hqx`,
    /// `crc_hqx`), not by `encode` above.
    const FROM_PYTHON: &[u8] = include_bytes!("../../../tests/fixtures/mac/hello.hqx");

    #[test]
    fn a_file_another_program_wrote_is_read() {
        let file = decode(FROM_PYTHON).unwrap();
        assert_eq!(file.name, "héllo.txt");
        assert_eq!(file.kind, Some(*b"TEXT"));
        let mut expected = b"Hello from a Mac.\r".to_vec();
        expected.extend(std::iter::repeat_n(b'=', 300));
        expected.extend([0x90, 0x90, 0x90, 0x90, 1, 0x90, b'\r']);
        assert_eq!(file.data, expected);
    }

    #[test]
    fn the_alphabet_and_checksum_are_the_formats() {
        assert_eq!(VALUES.iter().filter(|v| **v != NOT_IN_IT).count(), 64);
        // CRC-16/XMODEM's check value.
        assert_eq!(b"123456789".iter().fold(0, |s, b| crc(s, *b)), 0x31c3);
    }

    /// RFC 1741 Appendix A's own examples of repeated bytes.
    #[test]
    fn repeated_bytes_are_written_out() {
        for (packed, plain) in [
            (
                &[0x11, 0x22, 0x90, 0x06, 0x33][..],
                &[0x11, 0x22, 0x22, 0x22, 0x22, 0x22, 0x22, 0x33][..],
            ),
            (
                &[0x11, 0x22, 0x90, 0x00, 0x33, 0x44],
                &[0x11, 0x22, 0x90, 0x33, 0x44],
            ),
            (&[0x90, 0x00, 0x90, 0x03, 0x01], &[0x90, 0x90, 0x90, 0x01]),
        ] {
            let mut text = Vec::new();
            for three in packed.chunks(3) {
                let mut group = [0; 3];
                group[..three.len()].copy_from_slice(three);
                let bits = u32::from_be_bytes([0, group[0], group[1], group[2]]);
                for i in 0..=three.len() {
                    text.push(ALPHABET[(bits >> (18 - 6 * i) & 63) as usize]);
                }
            }
            let mut bytes = Bytes::new(&text);
            let read: Vec<u8> = std::iter::from_fn(|| bytes.next()).collect();
            assert_eq!(read, plain);
        }
    }

    #[test]
    fn every_byte_and_length_survives() {
        for length in [1usize, 2, 3, 4, 63, 64, 65, 255, 256, 700] {
            let data: Vec<u8> = (0..length).map(|i| (i * 7 / 3) as u8).collect();
            let file = decode(&encode(b"a", b"BINA", &data, b"res")).unwrap();
            assert_eq!(file.data, data, "{length}");
        }
        let every: Vec<u8> = (0..=255).collect();
        assert_eq!(
            decode(&encode(b"a", b"BINA", &every, b"")).unwrap().data,
            every
        );
    }

    #[test]
    fn a_damaged_file_isnt_read() {
        let good = encode(b"a.txt", b"TEXT", b"the data fork", b"");
        assert!(decode(&good).is_some());
        // Any one character of the body changed: a checksum catches it.
        let start = memchr::memchr(b':', &good).unwrap() + 1;
        for at in start..start + 50 {
            let mut bad = good.clone();
            bad[at] = if bad[at] == b'!' { b'"' } else { b'!' };
            assert!(
                decode(&bad).is_none_or(|f| f.data == b"the data fork"),
                "{at}"
            );
        }
        for cut in 0..good.len() {
            let file = decode(&good[..cut]);
            assert!(file.is_none_or(|f| f.data == b"the data fork"), "{cut}");
        }
        assert!(decode(b"").is_none());
        assert!(decode(b":::::").is_none());
        assert!(decode(b"(This file must be converted with BinHex 4.0)").is_none());
        // Only a resource fork.
        assert!(decode(&encode(b"a", b"rsrc", b"", b"icons")).is_none());
    }

    /// Text before the comment is skipped, colons and all; a file without
    /// the comment is still read.
    #[test]
    fn what_comes_before_the_body_is_skipped() {
        let mut text = b"From: Ana\r\n:-) see below\r\n".to_vec();
        text.extend(encode(b"a", b"TEXT", b"data", b""));
        assert_eq!(decode(&text).unwrap().data, b"data");
        let bare = encode(b"a", b"TEXT", b"data", b"");
        let at = memchr::memchr(b':', &bare).unwrap();
        assert_eq!(decode(&bare[at..]).unwrap().data, b"data");
    }

    /// A header promising more than `MAX_DATA` is refused, and one promising
    /// more than there is makes no room for it.
    #[test]
    fn lengths_are_only_believed_as_far_as_the_bytes_go() {
        for length in [u32::MAX, MAX_DATA as u32 + 1, MAX_DATA as u32] {
            let mut plain = b"\x01a\0TEXT????\0\0".to_vec();
            plain.extend_from_slice(&length.to_be_bytes());
            plain.extend_from_slice(&[0; 4]);
            let sum = plain.iter().fold(0, |s, b| crc(s, *b));
            plain.extend_from_slice(&sum.to_be_bytes());
            plain.extend_from_slice(b"short");
            let mut text = vec![b':'];
            for three in plain.chunks(3) {
                let mut group = [0; 3];
                group[..three.len()].copy_from_slice(three);
                let bits = u32::from_be_bytes([0, group[0], group[1], group[2]]);
                for i in 0..=three.len() {
                    text.push(ALPHABET[(bits >> (18 - 6 * i) & 63) as usize]);
                }
            }
            assert!(decode(&text).is_none());
        }
    }
}
