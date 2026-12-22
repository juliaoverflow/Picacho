//! The text of Rich Text Format documents (`.rtf`; RTF 1.9.1): what their
//! groups show, in the code pages their fonts and `\ansicpg` name, with
//! `\u` characters, leaving out what isn't text (font and color tables,
//! style sheets, pictures, embedded objects, field instructions and every
//! `\*` destination not known).
use encoding_rs::Encoding;

/// The deepest group followed: deeper groups are read as their parent.
const MAX_DEPTH: usize = 256;
/// The most fonts kept from the font table.
const MAX_FONTS: usize = 4096;

/// Destinations whose contents aren't text shown.
const SKIPPED: &[&str] = &[
    "fonttbl",
    "colortbl",
    "stylesheet",
    "info",
    "pict",
    "objdata",
    "objclass",
    "objname",
    "fldinst",
    "themedata",
    "colorschememapping",
    "datastore",
    "latentstyles",
    "listtable",
    "listoverridetable",
    "rsidtbl",
    "generator",
    "xmlnstbl",
    "mmathPr",
    "pgdsctbl",
    "filetbl",
    "revtbl",
    "nonshppict",
    "private",
    "bkmkstart",
    "bkmkend",
    "xe",
    "tc",
    "listtext",
    "pntext",
    "pntxta",
    "pntxtb",
    "falt",
    "panose",
    "fname",
    "userprops",
    "docvar",
    "wgrffmtfilter",
    "protusertbl",
    "passwordhash",
];

#[derive(Clone, Copy)]
struct State {
    /// Inside a destination left out.
    skip: bool,
    /// How many characters stand in for each `\u` (`\uc`).
    uc: usize,
    encoding: &'static Encoding,
    /// Inside the font table (whose fonts' charsets are noted).
    fonts: bool,
    /// Inside an `\*\htmltag`: a piece of the HTML the RTF was written from.
    tag: bool,
    /// Written for RTF readers alone (`\htmlrtf`), not part of the HTML.
    rtf_only: bool,
}
impl State {
    fn hidden(&self) -> bool {
        self.skip || self.rtf_only
    }
}

/// The text of the RTF document `rtf`, stopping at `limit` bytes.
pub(crate) fn rtf_text(rtf: &[u8], limit: usize) -> String {
    read(rtf, limit, false)
}

/// The HTML an RTF body was written from, as Outlook and Exchange keep it
/// inside the RTF (MS-OXRTFEX §2.2.3.2), stopping at `limit` bytes; `None`
/// where it wasn't written from HTML.
pub(crate) fn rtf_html(rtf: &[u8], limit: usize) -> Option<String> {
    memchr::memmem::find(rtf, b"\\fromhtml1")?;
    let html = read(rtf, limit, true);
    let html = html.trim();
    html.contains('<').then(|| html.to_owned())
}

/// The text shown by `rtf`, or (`html`) the HTML kept in it.
fn read(rtf: &[u8], limit: usize, html: bool) -> String {
    let mut r = Reader {
        html,
        out: String::new(),
        bytes: Vec::new(),
        high: None,
        limit,
        default: encoding_rs::WINDOWS_1252,
        font_charsets: std::collections::HashMap::new(),
        font: None,
        to_skip: 0,
    };
    let mut stack: Vec<State> = Vec::new();
    let mut st = State {
        skip: false,
        uc: 1,
        encoding: encoding_rs::WINDOWS_1252,
        fonts: false,
        tag: false,
        rtf_only: false,
    };
    // Groups deeper than `MAX_DEPTH` are counted, not kept.
    let mut overflow = 0usize;
    // Whether the next control word is the first in its group (a
    // destination names itself first; `\*` before it marks one that
    // readers not knowing it skip).
    let mut group_start = false;
    let mut starred = false;
    let mut i = 0;
    while i < rtf.len() && r.out.len() < limit {
        let c = rtf[i];
        match c {
            b'{' => {
                r.flush(&st);
                if stack.len() >= MAX_DEPTH {
                    overflow += 1;
                } else {
                    stack.push(st);
                }
                group_start = true;
                starred = false;
                r.to_skip = 0;
                i += 1;
            }
            b'}' => {
                r.flush(&st);
                if st.fonts
                    && let Some((font, charset)) = r.font.take()
                    && r.font_charsets.len() < MAX_FONTS
                {
                    r.font_charsets.insert(font, charset);
                }
                if overflow > 0 {
                    overflow -= 1;
                } else if let Some(prev) = stack.pop() {
                    st = prev;
                }
                group_start = false;
                starred = false;
                r.to_skip = 0;
                i += 1;
            }
            b'\\' => {
                let Some(&next) = rtf.get(i + 1) else { break };
                if next.is_ascii_alphabetic() {
                    let start = i + 1;
                    let mut j = start;
                    while j < rtf.len() && j - start < 32 && rtf[j].is_ascii_alphabetic() {
                        j += 1;
                    }
                    let word = std::str::from_utf8(&rtf[start..j]).unwrap_or("");
                    let num_start = j;
                    if j < rtf.len() && rtf[j] == b'-' {
                        j += 1;
                    }
                    while j < rtf.len() && j - num_start < 11 && rtf[j].is_ascii_digit() {
                        j += 1;
                    }
                    let param: Option<i64> = std::str::from_utf8(&rtf[num_start..j])
                        .ok()
                        .and_then(|n| n.parse().ok());
                    if j < rtf.len() && rtf[j] == b' ' {
                        j += 1;
                    }
                    i = j;
                    let first = std::mem::take(&mut group_start);
                    if word == "bin" {
                        // Binary data: that many bytes, never text.
                        let n = param.unwrap_or(0).max(0) as usize;
                        i = i.saturating_add(n).min(rtf.len());
                        continue;
                    }
                    if r.to_skip > 0 && !st.hidden() && word != "htmlrtf" {
                        // A control word standing in for a `\u` character.
                        r.to_skip -= 1;
                        continue;
                    }
                    if first && starred && html && word == "htmltag" && !st.skip {
                        st.tag = true;
                        st.rtf_only = false;
                        st.encoding = r.default;
                        starred = false;
                        continue;
                    }
                    if first && (starred || SKIPPED.contains(&word)) {
                        if word == "fonttbl" {
                            st.fonts = true;
                        }
                        // The font table's fonts are read for their
                        // charsets; everything else in a skipped
                        // destination is dropped.
                        st.skip = true;
                        starred = false;
                        continue;
                    }
                    starred = false;
                    r.control(word, param, &mut st);
                } else {
                    i += 2;
                    match next {
                        b'*' => {
                            starred = true;
                            continue;
                        }
                        b'\'' => {
                            let hex = rtf.get(i..i + 2).and_then(|h| {
                                u8::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()
                            });
                            if let Some(b) = hex {
                                i += 2;
                                group_start = false;
                                if r.to_skip > 0 {
                                    r.to_skip -= 1;
                                } else if !st.hidden() {
                                    r.bytes.push(b);
                                }
                            }
                            continue;
                        }
                        _ => {}
                    }
                    group_start = false;
                    starred = false;
                    if r.to_skip > 0 {
                        r.to_skip -= 1;
                        continue;
                    }
                    if st.hidden() {
                        continue;
                    }
                    match next {
                        b'\\' | b'{' | b'}' => r.text(&st, next),
                        b'~' if html => r.push(&st, "\u{a0}"),
                        b'_' if html => r.push(&st, "\u{ad}"),
                        b'~' => r.text(&st, b' '),
                        b'_' => r.text(&st, b'-'),
                        // An end of line after a backslash is a paragraph.
                        b'\n' | b'\r' => r.push(&st, "\n"),
                        _ => {}
                    }
                }
            }
            b'\r' | b'\n' => i += 1,
            _ => {
                group_start = false;
                starred = false;
                if r.to_skip > 0 {
                    r.to_skip -= 1;
                    i += 1;
                    continue;
                }
                if st.hidden() {
                    // A font table without groups: its fonts end at `;`.
                    if st.fonts
                        && c == b';'
                        && let Some((font, charset)) = r.font.take()
                        && r.font_charsets.len() < MAX_FONTS
                    {
                        r.font_charsets.insert(font, charset);
                    }
                    i += 1;
                    continue;
                }
                if c < 0x80 {
                    r.text(&st, c);
                    i += 1;
                } else {
                    // Not allowed in RTF, yet written: UTF-8 where it is,
                    // a byte in the code page otherwise.
                    let len = match c {
                        0xC2..=0xDF => 2,
                        0xE0..=0xEF => 3,
                        0xF0..=0xF4 => 4,
                        _ => 1,
                    };
                    match rtf.get(i..i + len).map(std::str::from_utf8) {
                        Some(Ok(s)) if len > 1 => {
                            r.flush(&st);
                            r.out.push_str(s);
                            i += len;
                        }
                        _ => {
                            r.bytes.push(c);
                            i += 1;
                        }
                    }
                }
            }
        }
    }
    r.flush(&st);
    super::truncate(&mut r.out, limit);
    r.out
}

struct Reader {
    /// Reading the HTML kept in the RTF rather than its text.
    html: bool,
    out: String,
    /// Bytes in the code page not yet decoded (`\'hh`): a character of a
    /// double-byte code page comes as two.
    bytes: Vec<u8>,
    /// The high surrogate of a `\u` pair, waiting for its low one.
    high: Option<u16>,
    limit: usize,
    /// The document's code page (`\ansicpg`).
    default: &'static Encoding,
    /// Each font's charset (`\fcharset`), from the font table.
    font_charsets: std::collections::HashMap<i64, i64>,
    /// The font table entry being read: its number and charset.
    font: Option<(i64, i64)>,
    /// Characters still to drop after a `\u` (`\uc`).
    to_skip: usize,
}

impl Reader {
    fn flush(&mut self, st: &State) {
        if !self.bytes.is_empty() {
            let (text, _) = st.encoding.decode_without_bom_handling(&self.bytes);
            self.out.push_str(&text);
            self.bytes.clear();
        }
    }
    /// An ASCII character of the text.
    fn text(&mut self, st: &State, byte: u8) {
        self.flush(st);
        self.high = None;
        self.out.push(char::from(byte));
    }
    fn push(&mut self, st: &State, s: &str) {
        self.flush(st);
        self.high = None;
        if self.out.len() < self.limit {
            self.out.push_str(s);
        }
    }
    fn control(&mut self, word: &str, param: Option<i64>, st: &mut State) {
        match word {
            "ansicpg" => {
                if let Some(e) = param.and_then(code_page) {
                    self.default = e;
                    st.encoding = e;
                }
            }
            "mac" => {
                self.default = encoding_rs::MACINTOSH;
                st.encoding = encoding_rs::MACINTOSH;
            }
            "uc" => st.uc = param.unwrap_or(1).clamp(0, 8) as usize,
            "f" if st.fonts => {
                if let Some(n) = param {
                    self.font = Some((n, 0));
                }
            }
            "fcharset" if st.fonts => {
                if let (Some((_, charset)), Some(n)) = (self.font.as_mut(), param) {
                    *charset = n;
                }
            }
            "htmlrtf" if self.html => {
                self.flush(st);
                st.rtf_only = param != Some(0);
            }
            // The HTML's own pieces are in the document's code page.
            "f" if st.tag => {}
            // Kept track of in what's for RTF readers alone too.
            "f" => {
                self.flush(st);
                let charset = param.and_then(|f| self.font_charsets.get(&f).copied());
                st.encoding = charset.and_then(charset_encoding).unwrap_or(self.default);
            }
            _ if st.hidden() => {}
            "u" => {
                self.flush(st);
                let n = param.unwrap_or(0);
                // Signed 16-bit: negative numbers are the upper half.
                let unit = if n < 0 { n + 65_536 } else { n } as u32;
                let unit = (unit & 0xFFFF) as u16;
                match (self.high.take(), unit) {
                    (Some(hi), 0xDC00..=0xDFFF) => {
                        self.out
                            .extend(char::decode_utf16([hi, unit]).filter_map(Result::ok));
                    }
                    (_, 0xD800..=0xDBFF) => self.high = Some(unit),
                    (_, 0xDC00..=0xDFFF) => {}
                    (_, u) => {
                        if let Some(c) = char::from_u32(u32::from(u)) {
                            self.out.push(c);
                        }
                    }
                }
                self.to_skip = st.uc;
            }
            "par" | "line" if self.html => self.push(st, "\n"),
            "sect" | "page" | "row" | "outlinelevel" | "cell" | "nestcell" if self.html => {}
            "par" | "line" | "sect" | "page" | "row" | "outlinelevel" => self.push(st, "\n"),
            "tab" | "cell" | "nestcell" => self.push(st, "\t"),
            "emdash" => self.push(st, "\u{2014}"),
            "endash" => self.push(st, "\u{2013}"),
            "bullet" => self.push(st, "\u{2022}"),
            "lquote" => self.push(st, "\u{2018}"),
            "rquote" => self.push(st, "\u{2019}"),
            "ldblquote" => self.push(st, "\u{201C}"),
            "rdblquote" => self.push(st, "\u{201D}"),
            "emspace" | "enspace" | "qmspace" => self.push(st, " "),
            _ => {}
        }
    }
}

/// The encoding of Windows code page `cp`, where encoding_rs has it.
pub(crate) fn code_page(cp: i64) -> Option<&'static Encoding> {
    Some(match cp {
        866 => encoding_rs::IBM866,
        874 => encoding_rs::WINDOWS_874,
        932 => encoding_rs::SHIFT_JIS,
        936 => encoding_rs::GBK,
        949 => encoding_rs::EUC_KR,
        950 => encoding_rs::BIG5,
        1250 => encoding_rs::WINDOWS_1250,
        1251 => encoding_rs::WINDOWS_1251,
        1252 => encoding_rs::WINDOWS_1252,
        1253 => encoding_rs::WINDOWS_1253,
        1254 => encoding_rs::WINDOWS_1254,
        1255 => encoding_rs::WINDOWS_1255,
        1256 => encoding_rs::WINDOWS_1256,
        1257 => encoding_rs::WINDOWS_1257,
        1258 => encoding_rs::WINDOWS_1258,
        10000 => encoding_rs::MACINTOSH,
        20866 => encoding_rs::KOI8_R,
        20932 | 51932 => encoding_rs::EUC_JP,
        21866 => encoding_rs::KOI8_U,
        20127 | 28591 | 28605 => encoding_rs::WINDOWS_1252,
        28592 => encoding_rs::ISO_8859_2,
        28594 => encoding_rs::ISO_8859_4,
        28595 => encoding_rs::ISO_8859_5,
        28596 => encoding_rs::ISO_8859_6,
        28597 => encoding_rs::ISO_8859_7,
        28598 | 38598 => encoding_rs::ISO_8859_8,
        28599 => encoding_rs::WINDOWS_1254,
        28603 => encoding_rs::ISO_8859_13,
        50220..=50222 => encoding_rs::ISO_2022_JP,
        51949 => encoding_rs::EUC_KR,
        51936 => encoding_rs::GBK,
        54936 => encoding_rs::GB18030,
        65001 => encoding_rs::UTF_8,
        _ => return None,
    })
}

/// The code page of a font's `\fcharset`; None for the document's own
/// (ANSI, default) and those without one.
fn charset_encoding(charset: i64) -> Option<&'static Encoding> {
    code_page(match charset {
        77 => 10000,
        128 => 932,
        129 => 949,
        134 => 936,
        136 => 950,
        161 => 1253,
        162 => 1254,
        163 => 1258,
        177 => 1255,
        178 => 1256,
        186 => 1257,
        204 => 1251,
        222 => 874,
        238 => 1250,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(rtf: &str) -> String {
        rtf_text(rtf.as_bytes(), 1 << 20)
    }

    #[test]
    fn paragraphs_and_tables_skipped() {
        let rtf = r"{\rtf1\ansi\ansicpg1252\deff0{\fonttbl{\f0\fswiss\fcharset0 Arial;}}{\colortbl;\red0\green0\blue0;}{\*\generator Riched20;}{\info{\title Secret title}}\viewkind4\uc1\pard\f0\fs20 Quarterly \b report\b0\par Caf\'e9 na\u239?ve\tab end\par}";
        assert_eq!(text(rtf), "Quarterly report\nCafé naïve\tend\n");
    }

    #[test]
    fn fonts_charsets_and_unicode() {
        // A Cyrillic font's bytes in code page 1251, a Japanese one's in
        // Shift_JIS (two bytes a character), and a surrogate pair.
        let rtf = r"{\rtf1\ansi{\fonttbl{\f0 Arial;}{\f1\fcharset204 Arial Cyr;}{\f2\fcharset128 MS Mincho;}}\f1 \'cf\'f0\'e8\'e2\'e5\'f2 \f2\'93\'fa\'96\'7b \f0\uc0\u-10179\u-8704 ok}";
        assert_eq!(text(rtf), "Привет 日本 😀ok");
    }

    #[test]
    fn fields_objects_and_binary_left_out() {
        let rtf = r"{\rtf1 {\field{\*\fldinst HYPERLINK http://x.example}{\fldrslt Click here}} {\pict\pngblip 89504e47}{\object{\*\objdata 0102}{\result shown}} \bin4 {}}x done}";
        assert_eq!(text(rtf), "Click here shown  done");
    }

    /// The shape of MS-OXRTFEX §3.1's example: what `\htmlrtf` marks is left
    /// out, fonts named there still count, and tags are in the document's
    /// code page.
    #[test]
    fn html_kept_in_rtf_is_read() {
        let rtf = r#"{\rtf1\ANSI\ansicpg1251\fromhtml1 \deff0
{\fonttbl {\f0\fmodern Courier New;}{\f1\fswiss Arial;}{\f2\fswiss\fcharset161 Arial;}}
{\colortbl\red0\green0\blue0;\red0\green0\blue255;}
{\*\htmltag64}
\uc1\pard\plain\deftab360 \f0\fs24
{\*\htmltag <HTML><head>\par
<style>\par
 p.MsoNormal \{font-family:Arial;\}\par
</style>\par
\tab <title>\'cf\'f0</title></head>\par
<p class="MsoNormal">}
{\htmlrtf \f1 \htmlrtf0 A line. {\*\htmltag <b>}{\htmlrtf \b
\htmlrtf0 bold \'cf{\*\htmltag </b>}} \htmlrtf\par\htmlrtf0}
{\*\mhtmltag <img src="x">}
{\htmlrtf \f2 \htmlrtf0 {\*\htmltag &nbsp;}\htmlrtf \'a0\htmlrtf0 {\*\htmltag &lt;}\htmlrtf <\htmlrtf0 \'e1\u8364 ?{\*\htmltag <br>\par}\htmlrtf\line\htmlrtf0
\{\}\\\lquote x\~y}
{\*\htmltag </p></HTML>\par }}"#;
        assert_eq!(
            rtf_html(rtf.as_bytes(), 1 << 20).as_deref(),
            Some(
                "<HTML><head>\n<style>\n p.MsoNormal {font-family:Arial;}\n</style>\n\t<title>Пр</title></head>\n<p class=\"MsoNormal\">A line. <b>bold П</b> &nbsp;&lt;α€<br>\n{}\\‘x\u{a0}y</p></HTML>"
            )
        );
        assert_eq!(rtf_html(b"{\\rtf1 plain}", 1 << 20), None);
    }

    #[test]
    fn deep_and_crafted_input_is_bounded() {
        let deep = "{".repeat(100_000) + "deep" + &"}".repeat(100_000);
        assert_eq!(text(&deep), "deep");
        for crafted in [
            "{\\rtf1 \\'",
            "{\\rtf1 \\u",
            "\\bin99999999999 x",
            "{\\*",
            "\\uc999 \\u65 abc",
            "{\\rtf1 caf\\'e9 naïve}",
            "\\",
            "{\\rtf1 \u{20AC}\\'€}",
        ] {
            let _ = text(crafted);
        }
        assert_eq!(text("{\\rtf1 caf\\'e9 naïve}"), "café naïve");
        assert!(rtf_text(&b"{\\rtf1 abc".repeat(100_000), 1000).len() <= 1000);
    }
}
