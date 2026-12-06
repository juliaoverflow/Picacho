//! Text for the preview: decoded from whatever encoding it is in, cut into
//! lines, and made safe to show.
//!
//! Each line is shown as written except for what could mislead or can't
//! be seen: control characters become their visible symbols (␀, ␛…), and
//! the characters that reorder text (bidirectional overrides, embeddings
//! and isolates, the "Trojan Source" characters, CVE-2021-42574) are shown
//! as their code (`⟨U+202E⟩`) instead of silently reversing what follows.
//! Tabs become spaces, so columns line up in the monospace views.

use std::sync::Arc;

/// The most text decoded for the preview (after decoding, in bytes).
pub const MAX_TEXT: usize = 16 << 20;
/// The most lines shown.
pub const MAX_LINES: usize = 200_000;
/// The longest line shown, in characters; the rest is cut (`…`).
pub const MAX_LINE_CHARS: usize = 4_000;
/// How many columns a tab stands for.
const TAB: usize = 4;
/// What a cut line ends with.
const CUT: char = '…';

/// A text, a line each, as shown.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lines {
    pub lines: Vec<Arc<str>>,
    /// Whether the text was longer than shown: past `MAX_TEXT` or
    /// `MAX_LINES`, or with lines cut at `MAX_LINE_CHARS`.
    pub truncated: bool,
    /// How many characters were made visible that would otherwise have
    /// reordered the text (bidirectional controls).
    pub bidi_controls: usize,
}

impl Lines {
    /// `text`, cut into lines and made safe to show.
    pub fn new(text: &str) -> Self {
        let mut out = Self::default();
        let text = if text.len() > MAX_TEXT {
            out.truncated = true;
            &text[..floor_char_boundary(text, MAX_TEXT)]
        } else {
            text
        };
        // `\r\n`, `\n` and a lone `\r` (classic Mac) each end a line.
        for line in text.split('\n') {
            if out.lines.len() >= MAX_LINES {
                out.truncated = true;
                break;
            }
            let line = line.strip_suffix('\r').unwrap_or(line);
            for (i, part) in line.split('\r').enumerate() {
                if i > 0 && out.lines.len() >= MAX_LINES {
                    out.truncated = true;
                    break;
                }
                let (shown, cut, bidi) = sanitize(part);
                out.truncated |= cut;
                out.bidi_controls += bidi;
                out.lines.push(Arc::from(shown));
            }
        }
        // A text ending with a line break doesn't have one more empty line.
        if out.lines.len() > 1 && out.lines.last().is_some_and(|l| l.is_empty()) {
            out.lines.pop();
        }
        out
    }

    /// The text as shown, its lines joined (for copying).
    pub fn joined(&self) -> String {
        let mut text = String::with_capacity(self.lines.iter().map(|l| l.len() + 1).sum());
        for (i, line) in self.lines.iter().enumerate() {
            if i > 0 {
                text.push('\n');
            }
            text.push_str(line);
        }
        text
    }
}

/// The largest index at most `at` that is a character boundary of `text`.
pub(crate) fn floor_char_boundary(text: &str, at: usize) -> usize {
    let mut at = at.min(text.len());
    while !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// Whether `c` reorders the text around it (Unicode's bidirectional
/// formatting characters): shown as its code instead.
pub(crate) fn is_bidi_control(c: char) -> bool {
    matches!(
        c,
        '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}' | '\u{061C}'
    )
}

/// One line as shown: tabs expanded, control characters as their visible
/// symbols, bidirectional controls as their code, and cut at
/// `MAX_LINE_CHARS`. Also whether it was cut, and how many bidirectional
/// controls it had.
pub(crate) fn sanitize(line: &str) -> (String, bool, usize) {
    let mut out = String::with_capacity(line.len().min(MAX_LINE_CHARS * 4));
    let mut column = 0usize;
    let mut bidi = 0usize;
    for c in line.chars() {
        if column >= MAX_LINE_CHARS {
            out.push(CUT);
            return (out, true, bidi);
        }
        match c {
            '\t' => {
                let n = TAB - column % TAB;
                out.extend(std::iter::repeat_n(' ', n));
                column += n;
            }
            // C0 controls: Unicode's Control Pictures (U+2400…U+241F).
            '\0'..='\u{1F}' => {
                out.push(char::from_u32(0x2400 + c as u32).unwrap_or('\u{FFFD}'));
                column += 1;
            }
            '\u{7F}' => {
                out.push('\u{2421}');
                column += 1;
            }
            // C1 controls have no pictures of their own.
            '\u{80}'..='\u{9F}' => {
                out.push('\u{FFFD}');
                column += 1;
            }
            // A byte order mark inside the text: invisible, so shown.
            '\u{FEFF}' => {
                out.push_str("⟨U+FEFF⟩");
                column += 8;
            }
            c if is_bidi_control(c) => {
                bidi += 1;
                let code = format!("⟨U+{:04X}⟩", c as u32);
                column += code.chars().count();
                out.push_str(&code);
            }
            c => {
                out.push(c);
                column += 1;
            }
        }
    }
    (out, false, bidi)
}

/// How sure a decoding is that bytes are text.
#[derive(Debug, PartialEq, Eq)]
pub enum Decoded {
    /// Text, and the encoding it was read as.
    Text(String, &'static str),
    /// Not text: a binary file (NUL bytes or many control characters).
    Binary,
}

/// `bytes` as text: by a byte order mark (UTF-8, UTF-16 LE/BE), as UTF-8
/// when it is valid, as UTF-16 when it looks like it (every other byte
/// NUL), and otherwise as Windows-1252, the most common legacy encoding
/// of mail attachments (each byte is some character, so nothing is lost).
/// `charset` (a MIME parameter, if known) is tried before guessing.
pub fn decode(bytes: &[u8], charset: Option<&str>) -> Decoded {
    let cut = bytes.len() > MAX_TEXT;
    let bytes = &bytes[..bytes.len().min(MAX_TEXT)];
    if let Some((encoding, _)) = encoding_rs::Encoding::for_bom(bytes) {
        let (text, _) = encoding.decode_with_bom_removal(bytes);
        return Decoded::Text(text.into_owned(), encoding.name());
    }
    if let Some(encoding) = charset.and_then(|c| encoding_rs::Encoding::for_label(c.as_bytes())) {
        let (text, _, _) = encoding.decode(bytes);
        if !looks_binary(&text) {
            return Decoded::Text(text.into_owned(), encoding.name());
        }
    }
    if let Some(utf16) = utf16_without_bom(bytes) {
        let (text, _, _) = utf16.decode(bytes);
        return Decoded::Text(text.into_owned(), utf16.name());
    }
    // Valid UTF-8, perhaps cut short mid-character at `MAX_TEXT` (here,
    // not in the file: a file ending mid-character isn't UTF-8).
    let text = match std::str::from_utf8(bytes) {
        Ok(text) => Some(text.to_owned()),
        Err(e) if cut && e.error_len().is_none() && bytes.len() - e.valid_up_to() < 4 => {
            std::str::from_utf8(&bytes[..e.valid_up_to()])
                .ok()
                .map(str::to_owned)
        }
        Err(_) => None,
    };
    let (text, name) = match text {
        Some(text) => (text, "UTF-8"),
        None => {
            let (text, _, _) = encoding_rs::WINDOWS_1252.decode(bytes);
            (text.into_owned(), "windows-1252")
        }
    };
    if looks_binary(&text) {
        Decoded::Binary
    } else {
        Decoded::Text(text, name)
    }
}

/// UTF-16 (LE or BE) without a byte order mark: in the first 512 bytes,
/// most of the high (or low) bytes NUL and none of the others.
fn utf16_without_bom(bytes: &[u8]) -> Option<&'static encoding_rs::Encoding> {
    let head = &bytes[..bytes.len().min(512) & !1];
    if head.len() < 4 {
        return None;
    }
    let pairs = head.len() / 2;
    let (mut even, mut odd) = (0, 0);
    for [first, second] in head.as_chunks::<2>().0 {
        even += usize::from(*first == 0);
        odd += usize::from(*second == 0);
    }
    if odd * 10 >= pairs * 9 && even == 0 {
        Some(encoding_rs::UTF_16LE)
    } else if even * 10 >= pairs * 9 && odd == 0 {
        Some(encoding_rs::UTF_16BE)
    } else {
        None
    }
}

/// Whether decoded text is really a binary file: any NUL in its first 8 KB,
/// or more than one in ten of its characters there controls other than
/// whitespace.
fn looks_binary(text: &str) -> bool {
    let mut seen = 0usize;
    let mut controls = 0usize;
    for c in text.chars().take(8192) {
        seen += 1;
        match c {
            '\0' => return true,
            '\t' | '\n' | '\r' | '\u{0C}' => {}
            c if c.is_control() => controls += 1,
            _ => {}
        }
    }
    seen > 0 && controls * 10 > seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_split_on_every_line_ending() {
        let l = Lines::new("one\r\ntwo\nthree\rfour\n");
        assert_eq!(
            l.lines.iter().map(|l| &**l).collect::<Vec<_>>(),
            ["one", "two", "three", "four"]
        );
        assert!(!l.truncated);
        assert_eq!(Lines::new("").lines.len(), 1);
    }

    #[test]
    fn controls_and_reordering_characters_are_shown() {
        // "Trojan Source": a right-to-left override inside a line.
        let (shown, cut, bidi) = sanitize("if admin\u{202E} {\u{2066}x\u{1b}[31m\u{7f}");
        assert_eq!(shown, "if admin⟨U+202E⟩ {⟨U+2066⟩x␛[31m␡");
        assert!(!cut);
        assert_eq!(bidi, 2);
        assert!(!shown.chars().any(is_bidi_control));
        assert_eq!(sanitize("a\u{85}b\u{feff}").0, "a\u{FFFD}b⟨U+FEFF⟩");
    }

    #[test]
    fn tabs_line_up_and_long_lines_are_cut() {
        assert_eq!(sanitize("a\tb\tc").0, "a   b   c");
        assert_eq!(sanitize("abcd\te").0, "abcd    e");
        let long = "x".repeat(MAX_LINE_CHARS + 10);
        let (shown, cut, _) = sanitize(&long);
        assert!(cut);
        assert_eq!(shown.chars().count(), MAX_LINE_CHARS + 1);
        assert!(shown.ends_with(CUT));
    }

    #[test]
    fn many_lines_are_cut() {
        let text = "a\n".repeat(MAX_LINES + 5);
        let l = Lines::new(&text);
        assert_eq!(l.lines.len(), MAX_LINES);
        assert!(l.truncated);
        // Classic Mac line endings count too.
        let text = "a\r".repeat(MAX_LINES + 5);
        assert_eq!(Lines::new(&text).lines.len(), MAX_LINES);
    }

    #[test]
    fn decodes_by_bom_charset_and_guess() {
        assert_eq!(
            decode(b"\xEF\xBB\xBFh\xC3\xA9", None),
            Decoded::Text("hé".into(), "UTF-8")
        );
        assert_eq!(
            decode(b"\xFF\xFEh\0i\0", None),
            Decoded::Text("hi".into(), "UTF-16LE")
        );
        assert_eq!(
            decode(b"h\0e\0l\0l\0o\0", None),
            Decoded::Text("hello".into(), "UTF-16LE")
        );
        assert_eq!(
            decode(b"\0h\0e\0l\0l\0o", None),
            Decoded::Text("hello".into(), "UTF-16BE")
        );
        assert_eq!(
            decode(b"caf\xE9", None),
            Decoded::Text("café".into(), "windows-1252")
        );
        assert_eq!(
            decode(b"\xCF\xF0\xE8", Some("windows-1251")),
            Decoded::Text("При".into(), "windows-1251")
        );
        assert_eq!(decode(b"PK\x03\x04\0\0\x08\0", None), Decoded::Binary);
        assert_eq!(decode(b"\x01\x02\x03\x04\x05abc", None), Decoded::Binary);
    }

    #[test]
    fn text_cut_mid_character_is_still_utf8() {
        // Cut here at `MAX_TEXT`, in the middle of an "é".
        let bytes = format!("a{}", "é".repeat(MAX_TEXT / 2)).into_bytes();
        let Decoded::Text(text, encoding) = decode(&bytes, None) else {
            panic!()
        };
        assert_eq!(encoding, "UTF-8");
        assert_eq!(text.len(), MAX_TEXT - 1);
        // A file that itself ends mid-character isn't UTF-8.
        let mut bytes = "é".repeat(10).into_bytes();
        bytes.pop();
        assert!(matches!(
            decode(&bytes, None),
            Decoded::Text(_, "windows-1252")
        ));
    }
}
