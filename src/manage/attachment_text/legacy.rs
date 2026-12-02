//! The text of legacy (97–2003) Office documents: Word's `.doc` (its piece
//! table, MS-DOC §2.4.1; Word 6 and 95's text run), Excel's `.xls` (the
//! shared strings and labels of BIFF8 and BIFF5, MS-XLS) and PowerPoint's
//! `.ppt` (its text atoms, MS-PPT). Each is a compound file, read by
//! `sync::msg::root_streams` within its bounds. Encrypted documents add
//! nothing.
use super::push;
use crate::sync::msg::root_streams;

/// Which legacy document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Legacy {
    Word,
    Excel,
    PowerPoint,
}

/// The most pieces of a Word piece table read, and records of a workbook
/// or presentation.
const MAX_PIECES: usize = 65_536;
const MAX_RECORDS: usize = 4_000_000;
/// The most sheet names of a workbook kept.
const MAX_SHEETS: usize = 4096;

/// The text of legacy document `bytes`, up to `limit` bytes.
pub(super) fn legacy_text(bytes: &[u8], which: Legacy, limit: usize) -> String {
    let mut out = match which {
        Legacy::Word => word_text(bytes, limit),
        Legacy::Excel => excel_text(bytes, limit),
        Legacy::PowerPoint => powerpoint_text(bytes, limit),
    };
    super::truncate(&mut out, limit);
    out
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        b.get(at..at.checked_add(2)?)?.try_into().ok()?,
    ))
}
fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        b.get(at..at.checked_add(4)?)?.try_into().ok()?,
    ))
}

fn utf16(bytes: &[u8]) -> String {
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| u16::from_le_bytes(*c))
        .collect();
    String::from_utf16_lossy(&units)
}

fn latin1(bytes: &[u8]) -> String {
    encoding_rs::WINDOWS_1252
        .decode_without_bom_handling(bytes)
        .0
        .into_owned()
}

// Word.

fn word_text(bytes: &[u8], limit: usize) -> String {
    let streams = root_streams(bytes, &["WordDocument", "0Table", "1Table"]);
    let stream = |name: &str| {
        streams
            .iter()
            .find(|(n, _)| n.eq_ignore_ascii_case(name))
            .map(|(_, d)| d.as_slice())
    };
    let Some(doc) = stream("WordDocument") else {
        return String::new();
    };
    let (Some(ident), Some(nfib), Some(flags)) = (u16_at(doc, 0), u16_at(doc, 2), u16_at(doc, 10))
    else {
        return String::new();
    };
    // fEncrypted (or obfuscated): nothing readable.
    if flags & 0x0100 != 0 || !matches!(ident, 0xA5EC | 0xA5DC) {
        return String::new();
    }
    let raw = if ident == 0xA5EC && nfib >= 0x00C1 {
        // Word 97 and later: the pieces the piece table names.
        let table = stream(if flags & 0x0200 != 0 {
            "1Table"
        } else {
            "0Table"
        });
        table.and_then(|t| word97_pieces(doc, t, limit))
    } else {
        None
    };
    let raw = raw.unwrap_or_else(|| {
        // Word 6 and 95 (and a piece table that can't be read): the text
        // runs from fcMin to fcMac, in the code page.
        let (Some(min), Some(max)) = (u32_at(doc, 0x18), u32_at(doc, 0x1C)) else {
            return String::new();
        };
        let (min, max) = (min as usize, (max as usize).min(doc.len()));
        doc.get(min..max)
            .map(|t| latin1(&t[..t.len().min(limit)]))
            .unwrap_or_default()
    });
    clean_word(&raw)
}

/// The text of a Word 97 document: its piece table (in the Clx, MS-DOC
/// §2.9.38), each piece eight-bit (compressed) or UTF-16.
fn word97_pieces(doc: &[u8], table: &[u8], limit: usize) -> Option<String> {
    // The FIB: its fixed part, then counted arrays of 16-bit, 32-bit and
    // fc/lcb pairs; fcClx is the 34th pair.
    let csw = u16_at(doc, 32)? as usize;
    let lw_count_at = 34 + csw * 2;
    let cslw = u16_at(doc, lw_count_at)? as usize;
    let pairs_count_at = lw_count_at + 2 + cslw * 4;
    let pairs_at = pairs_count_at + 2;
    let pairs = u16_at(doc, pairs_count_at)? as usize;
    if pairs <= 33 {
        return None;
    }
    let fc_clx = u32_at(doc, pairs_at + 33 * 8)? as usize;
    let lcb_clx = u32_at(doc, pairs_at + 33 * 8 + 4)? as usize;
    let clx = table.get(fc_clx..fc_clx.checked_add(lcb_clx)?)?;
    // Prcs (0x01, a 16-bit size, then that much) before the Pcdt (0x02).
    let mut at = 0;
    while clx.get(at) == Some(&0x01) {
        at += 3 + u16_at(clx, at + 1)? as usize;
    }
    if clx.get(at) != Some(&0x02) {
        return None;
    }
    let lcb = u32_at(clx, at + 1)? as usize;
    let plc = clx.get(at + 5..(at + 5).checked_add(lcb)?)?;
    // n+1 character positions, then n eight-byte piece descriptors.
    if plc.len() < 4 {
        return None;
    }
    let n = ((plc.len() - 4) / 12).min(MAX_PIECES);
    let mut out = String::new();
    for i in 0..n {
        if out.len() >= limit {
            break;
        }
        let (Some(start), Some(end)) = (u32_at(plc, i * 4), u32_at(plc, i * 4 + 4)) else {
            break;
        };
        let count = end.saturating_sub(start) as usize;
        let Some(fc) = u32_at(plc, (n + 1) * 4 + i * 8 + 2) else {
            break;
        };
        let room = limit.saturating_sub(out.len());
        if fc & 0x4000_0000 != 0 {
            let from = ((fc & 0x3FFF_FFFF) / 2) as usize;
            let len = count.min(room);
            if let Some(piece) = doc.get(from..from.saturating_add(len).min(doc.len())) {
                out.push_str(&latin1(piece));
            }
        } else {
            let from = fc as usize;
            let len = count.min(room).saturating_mul(2);
            if let Some(piece) = doc.get(from..from.saturating_add(len).min(doc.len())) {
                out.push_str(&utf16(piece));
            }
        }
    }
    Some(out)
}

/// A Word document's characters as text: paragraphs and cells apart, field
/// instructions left out (their results kept), objects' marks dropped.
fn clean_word(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    // Fields' nesting: inside a field's instructions (before its
    // separator) nothing is shown.
    let mut fields: Vec<bool> = Vec::new();
    for c in raw.chars() {
        match c {
            '\u{13}' => {
                if fields.len() < 64 {
                    fields.push(true);
                }
            }
            '\u{14}' => {
                if let Some(f) = fields.last_mut() {
                    *f = false;
                }
            }
            '\u{15}' => {
                fields.pop();
            }
            _ if fields.last() == Some(&true) => {}
            '\r' | '\u{0B}' | '\u{0C}' | '\u{0E}' => out.push('\n'),
            '\u{07}' | '\t' => out.push('\t'),
            '\u{1E}' => out.push('-'),
            '\u{A0}' => out.push(' '),
            c if (c as u32) < 0x20 => {}
            c => out.push(c),
        }
    }
    out
}

// Excel.

fn excel_text(bytes: &[u8], limit: usize) -> String {
    let streams = root_streams(bytes, &["Workbook", "Book"]);
    let Some((_, book)) = streams
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case("Workbook"))
        .or_else(|| streams.first())
    else {
        return String::new();
    };
    let mut out = String::new();
    let mut at = 0;
    let mut biff8 = true;
    let mut sheets: Vec<String> = Vec::new();
    let mut records = 0;
    while at + 4 <= book.len() && out.len() < limit && records < MAX_RECORDS {
        records += 1;
        let (Some(kind), Some(len)) = (u16_at(book, at), u16_at(book, at + 2)) else {
            break;
        };
        let len = len as usize;
        let Some(data) = book.get(at + 4..at + 4 + len) else {
            break;
        };
        at += 4 + len;
        match kind {
            // BOF: which BIFF.
            0x0809 => {
                if let Some(v) = u16_at(data, 0) {
                    biff8 = v >= 0x0600;
                }
            }
            // FILEPASS: encrypted.
            0x002F => return String::new(),
            // BOUNDSHEET: a sheet's name.
            0x0085 => {
                let name = if biff8 {
                    short_unicode(data.get(6..).unwrap_or_default())
                } else {
                    data.get(6)
                        .and_then(|&n| data.get(7..7 + n as usize))
                        .map(latin1)
                };
                if let Some(name) = name
                    && sheets.len() < MAX_SHEETS
                {
                    sheets.push(name);
                }
            }
            // SST: the shared strings, continued in CONTINUE records.
            0x00FC => {
                let mut segments = vec![data];
                let mut next = at;
                while let (Some(0x003C), Some(len)) = (u16_at(book, next), u16_at(book, next + 2)) {
                    let Some(more) = book.get(next + 4..next + 4 + len as usize) else {
                        break;
                    };
                    segments.push(more);
                    next += 4 + len as usize;
                }
                at = next;
                shared_strings(&segments, &mut out, limit);
            }
            // LABEL: a cell's text, in BIFF5 (and some BIFF8 writers).
            0x0204 => {
                let text = if biff8 {
                    data.get(6..).and_then(long_unicode)
                } else {
                    u16_at(data, 6)
                        .and_then(|n| data.get(8..8 + n as usize))
                        .map(latin1)
                };
                if let Some(t) = text {
                    push(&mut out, &t);
                }
            }
            _ => {}
        }
    }
    let mut text = sheets.join("\n");
    push(&mut text, &out);
    text
}

/// A ShortXLUnicodeString: an 8-bit count, flags, the characters.
fn short_unicode(b: &[u8]) -> Option<String> {
    let n = *b.first()? as usize;
    let high = b.get(1)? & 1 != 0;
    Some(if high {
        utf16(b.get(2..2 + n * 2)?)
    } else {
        latin1(b.get(2..2 + n)?)
    })
}

/// An XLUnicodeString: a 16-bit count, flags, the characters.
fn long_unicode(b: &[u8]) -> Option<String> {
    let n = u16_at(b, 0)? as usize;
    let high = b.get(2)? & 1 != 0;
    Some(if high {
        utf16(b.get(3..3 + n * 2)?)
    } else {
        latin1(b.get(3..3 + n)?)
    })
}

/// Bytes read across an SST record and its CONTINUE records.
struct Segments<'a> {
    segments: &'a [&'a [u8]],
    index: usize,
    at: usize,
}

impl Segments<'_> {
    /// Moves to the next segment where this one is used up; whether there
    /// was one.
    fn settle(&mut self) -> bool {
        while self.index < self.segments.len() && self.at >= self.segments[self.index].len() {
            self.index += 1;
            self.at = 0;
        }
        self.index < self.segments.len()
    }
    fn byte(&mut self) -> Option<u8> {
        if !self.settle() {
            return None;
        }
        let b = self.segments[self.index][self.at];
        self.at += 1;
        Some(b)
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes([self.byte()?, self.byte()?]))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes([
            self.byte()?,
            self.byte()?,
            self.byte()?,
            self.byte()?,
        ]))
    }
    fn skip(&mut self, mut n: usize) -> Option<()> {
        while n > 0 {
            if !self.settle() {
                return None;
            }
            let left = self.segments[self.index].len() - self.at;
            let step = left.min(n);
            self.at += step;
            n -= step;
        }
        Some(())
    }
    /// `count` characters, each one or two bytes as `high` says; where
    /// they go on in the next segment, it starts with flags of its own.
    fn chars(&mut self, count: usize, mut high: bool, out: &mut String) -> Option<()> {
        let mut left = count;
        let mut units: Vec<u16> = Vec::new();
        while left > 0 {
            if self.index < self.segments.len() && self.at >= self.segments[self.index].len() {
                // A string continued: the next segment's first byte is its
                // flags again.
                self.index += 1;
                self.at = 0;
                high = self.byte()? & 1 != 0;
            }
            let seg = self.segments.get(self.index)?;
            let avail = (seg.len() - self.at) / if high { 2 } else { 1 };
            if avail == 0 {
                // A half character at a segment's end: damaged.
                return None;
            }
            let take = avail.min(left);
            let bytes = &seg[self.at..self.at + take * if high { 2 } else { 1 }];
            if high {
                units.extend(
                    bytes
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|c| u16::from_le_bytes(*c)),
                );
            } else {
                units.extend(bytes.iter().map(|&b| u16::from(b)));
            }
            self.at += bytes.len();
            left -= take;
        }
        // Eight-bit characters are Latin-1 (their high byte left out).
        out.push_str(&String::from_utf16_lossy(&units));
        Some(())
    }
}

/// The strings of an SST, each on a line of its own.
fn shared_strings(segments: &[&[u8]], out: &mut String, limit: usize) {
    let mut r = Segments {
        segments,
        index: 0,
        at: 0,
    };
    // cstTotal and cstUnique.
    if r.skip(8).is_none() {
        return;
    }
    while out.len() < limit {
        let Some(count) = r.u16() else { break };
        let Some(flags) = r.byte() else { break };
        let runs = if flags & 0x08 != 0 { r.u16() } else { Some(0) };
        let ext = if flags & 0x04 != 0 { r.u32() } else { Some(0) };
        let (Some(runs), Some(ext)) = (runs, ext) else {
            break;
        };
        let mut s = String::new();
        if r.chars(count as usize, flags & 1 != 0, &mut s).is_none() {
            push(out, &s);
            break;
        }
        push(out, &s);
        if r.skip(runs as usize * 4).is_none() || r.skip(ext as usize).is_none() {
            break;
        }
    }
}

// PowerPoint.

fn powerpoint_text(bytes: &[u8], limit: usize) -> String {
    let streams = root_streams(bytes, &["PowerPoint Document"]);
    let Some((_, doc)) = streams.first() else {
        return String::new();
    };
    let mut out = String::new();
    let mut at = 0;
    let mut records = 0;
    // Newer files keep each text twice (the outline's and the slide's
    // shape's): once is enough.
    let mut seen = std::collections::HashSet::new();
    let mut add = |out: &mut String, text: String| {
        use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
        let text = text.replace(['\r', '\u{0B}'], "\n");
        if text.trim().is_empty() {
            return;
        }
        // Past this many, every text is kept (the set stays small).
        if seen.len() >= 65_536
            || seen.insert(BuildHasherDefault::<DefaultHasher>::default().hash_one(&text))
        {
            push(out, &text);
        }
    };
    while at + 8 <= doc.len() && out.len() < limit && records < MAX_RECORDS {
        records += 1;
        let (Some(ver_inst), Some(kind), Some(len)) =
            (u16_at(doc, at), u16_at(doc, at + 2), u32_at(doc, at + 4))
        else {
            break;
        };
        let len = len as usize;
        let container = ver_inst & 0x000F == 0x000F;
        match kind {
            // A master slide's text is its placeholders' prompts
            // ("Click to edit…"), not the presentation's: past it whole.
            0x03F8 => {
                at = at.saturating_add(8).saturating_add(len);
                continue;
            }
            // Containers: into them.
            _ if container => {
                at += 8;
                continue;
            }
            // TextCharsAtom (UTF-16) and TextBytesAtom (eight-bit).
            0x0FA0 => {
                if let Some(t) = doc.get(at + 8..(at + 8).saturating_add(len).min(doc.len())) {
                    add(&mut out, utf16(t));
                }
            }
            0x0FA8 => {
                if let Some(t) = doc.get(at + 8..(at + 8).saturating_add(len).min(doc.len())) {
                    add(&mut out, latin1(t));
                }
            }
            _ => {}
        }
        at = at.saturating_add(8).saturating_add(len);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sync::msg::tests::CfbfBuilder;

    fn compound(streams: &[(&str, Vec<u8>)]) -> Vec<u8> {
        let mut b = CfbfBuilder::new();
        for (name, data) in streams {
            b.add_stream(0, name, data.clone());
        }
        b.build()
    }

    fn utf16le(s: &str) -> Vec<u8> {
        s.encode_utf16().flat_map(u16::to_le_bytes).collect()
    }

    /// A Word 97 document whose piece table has an eight-bit piece and a
    /// UTF-16 one.
    #[test]
    fn word_97_pieces() {
        let first = b"Tender \x13 HYPERLINK x \x14bid\x15\r".to_vec();
        let second = utf16le("Fecha límite\u{7}");
        let mut doc = vec![0u8; 1024];
        doc[0..2].copy_from_slice(&0xA5ECu16.to_le_bytes());
        doc[2..4].copy_from_slice(&0x00C1u16.to_le_bytes());
        // fWhichTblStm: 1Table.
        doc[10..12].copy_from_slice(&0x0200u16.to_le_bytes());
        // csw = 14, cslw = 22, cbRgFcLcb = 93 (Word 97).
        doc[32..34].copy_from_slice(&14u16.to_le_bytes());
        let lw = 34 + 28;
        doc[lw..lw + 2].copy_from_slice(&22u16.to_le_bytes());
        let pairs = lw + 2 + 88;
        doc[pairs..pairs + 2].copy_from_slice(&93u16.to_le_bytes());
        let text_at = 2048;
        doc.resize(text_at, 0);
        doc.extend(&first);
        let second_at = doc.len();
        doc.extend(&second);
        // The Clx: one Pcdt, two pieces.
        let mut plc = Vec::new();
        let cps = [
            0u32,
            first.len() as u32,
            (first.len() + second.len() / 2) as u32,
        ];
        for cp in cps {
            plc.extend(cp.to_le_bytes());
        }
        for (fc, compressed) in [(text_at as u32, true), (second_at as u32, false)] {
            plc.extend(0u16.to_le_bytes());
            let fc = if compressed {
                (fc * 2) | 0x4000_0000
            } else {
                fc
            };
            plc.extend(fc.to_le_bytes());
            plc.extend(0u16.to_le_bytes());
        }
        let mut clx = vec![0x01, 2, 0, 0xAA, 0xBB, 0x02];
        clx.extend((plc.len() as u32).to_le_bytes());
        clx.extend(&plc);
        let mut table = vec![0u8; 16];
        let fc_clx = table.len() as u32;
        table.extend(&clx);
        let at = pairs + 2 + 33 * 8;
        doc[at..at + 4].copy_from_slice(&fc_clx.to_le_bytes());
        doc[at + 4..at + 8].copy_from_slice(&(clx.len() as u32).to_le_bytes());
        let file = compound(&[("WordDocument", doc.clone()), ("1Table", table)]);
        assert_eq!(
            legacy_text(&file, Legacy::Word, 1 << 20),
            "Tender bid\nFecha límite\t"
        );
        // Encrypted: nothing.
        doc[10..12].copy_from_slice(&0x0300u16.to_le_bytes());
        let file = compound(&[("WordDocument", doc)]);
        assert_eq!(legacy_text(&file, Legacy::Word, 1 << 20), "");
    }

    fn record(kind: u16, data: &[u8]) -> Vec<u8> {
        let mut r = kind.to_le_bytes().to_vec();
        r.extend((data.len() as u16).to_le_bytes());
        r.extend(data);
        r
    }

    /// An SST whose strings are eight-bit, UTF-16, rich, and continued in
    /// a CONTINUE record in the other width.
    #[test]
    fn excel_shared_strings() {
        let mut book = record(0x0809, &[0x00, 0x06, 0x05, 0x00]);
        let mut sheet = vec![0u8; 6];
        sheet.extend([6, 0]);
        sheet.extend(b"Budget");
        book.extend(record(0x0085, &sheet));
        let mut sst = Vec::new();
        sst.extend(4u32.to_le_bytes());
        sst.extend(4u32.to_le_bytes());
        // "Invoice", eight-bit.
        sst.extend(7u16.to_le_bytes());
        sst.push(0);
        sst.extend(b"Invoice");
        // "Año", UTF-16.
        sst.extend(3u16.to_le_bytes());
        sst.push(1);
        sst.extend(utf16le("Año"));
        // "Total", rich with one run.
        sst.extend(5u16.to_le_bytes());
        sst.push(0x08);
        sst.extend(1u16.to_le_bytes());
        sst.extend(b"Total");
        sst.extend([0, 0, 0, 0]);
        // "Continued", split after "Conti", the rest UTF-16.
        sst.extend(9u16.to_le_bytes());
        sst.push(0);
        sst.extend(b"Conti");
        book.extend(record(0x00FC, &sst));
        let mut more = vec![1u8];
        more.extend(utf16le("nued"));
        book.extend(record(0x003C, &more));
        book.extend(record(0x000A, &[]));
        let file = compound(&[("Workbook", book.clone())]);
        assert_eq!(
            legacy_text(&file, Legacy::Excel, 1 << 20),
            "Budget\nInvoice\nAño\nTotal\nContinued"
        );
        // Encrypted.
        let mut locked = record(0x0809, &[0x00, 0x06, 0x05, 0x00]);
        locked.extend(record(0x002F, &[0; 4]));
        locked.extend(&book);
        assert_eq!(
            legacy_text(&compound(&[("Workbook", locked)]), Legacy::Excel, 1 << 20),
            ""
        );
    }

    fn atom(ver_inst: u16, kind: u16, data: &[u8]) -> Vec<u8> {
        let mut r = ver_inst.to_le_bytes().to_vec();
        r.extend(kind.to_le_bytes());
        r.extend((data.len() as u32).to_le_bytes());
        r.extend(data);
        r
    }

    #[test]
    fn powerpoint_text_atoms() {
        let mut inner = atom(0, 0x0FA0, &utf16le("Roadmap 2027\rGoals"));
        inner.extend(atom(0, 0x0FA8, b"Caf\xe9 budget"));
        let mut doc = atom(0x000F, 0x03E8, &inner);
        // A master's prompts are left out.
        doc.extend(atom(0x000F, 0x03F8, &atom(0, 0x0FA8, b"Click to edit")));
        let file = compound(&[("PowerPoint Document", doc)]);
        assert_eq!(
            legacy_text(&file, Legacy::PowerPoint, 1 << 20),
            "Roadmap 2027\nGoals\nCafé budget"
        );
        // Not a compound file at all.
        assert_eq!(legacy_text(b"garbage", Legacy::PowerPoint, 1 << 20), "");
    }
}
