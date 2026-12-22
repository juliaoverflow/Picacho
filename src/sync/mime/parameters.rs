//! Header parameters as RFC 2231 writes them (`name=value; name="value"`):
//! values in pieces (`name*0`, `name*1`), in a character set of their own
//! (`name*=utf-8'en'…`), quoted, with spaces and comments around them. For
//! fields that are all parameters, as SIO-Label is (RFC 7444 §4).
use std::collections::BTreeMap;

/// The longest field value read; one longer is taken as holding nothing.
pub const MAX_VALUE: usize = 32 * 1024;
/// The most parameters read from a field, each piece of one counted.
pub const MAX_PARAMETERS: usize = 1024;
/// RFC 5322 §2.1.1: lines are kept to 78 characters, the folding space and
/// final semicolon counted.
const LINE: usize = 76;

/// What was given for one parameter name.
#[derive(Default)]
struct Given {
    plain: Option<Vec<u8>>,
    extended: Option<Vec<u8>>,
    /// Pieces by number, with whether each is percent-encoded.
    pieces: BTreeMap<u32, (bool, Vec<u8>)>,
}

/// The parameters in `value`, their names lowercase, in alphabetical
/// order. The first of a repeated one counts; what isn't a parameter is
/// passed over.
pub fn read(value: &[u8]) -> Vec<(String, String)> {
    if value.len() > MAX_VALUE {
        return Vec::new();
    }
    let mut given: BTreeMap<String, Given> = BTreeMap::new();
    let mut at = 0;
    for _ in 0..MAX_PARAMETERS {
        if at >= value.len() {
            break;
        }
        if let Some((name, text)) = parameter(value, &mut at) {
            keep(&mut given, &name, text);
        }
    }
    given
        .into_iter()
        .filter_map(|(name, g)| Some((name, g.value()?)))
        .collect()
}

/// The next parameter from `at` on, which moves past its semicolon.
fn parameter(value: &[u8], at: &mut usize) -> Option<(String, Vec<u8>)> {
    skip_space(value, at);
    let start = *at;
    while *at < value.len()
        && !matches!(value[*at], b'=' | b';' | b'(' | b'"')
        && !space(value[*at])
    {
        *at += 1;
    }
    let name = String::from_utf8_lossy(&value[start..*at]).to_ascii_lowercase();
    skip_space(value, at);
    if value.get(*at) != Some(&b'=') {
        to_semicolon(value, at);
        return None;
    }
    *at += 1;
    skip_space(value, at);
    let text = if value.get(*at) == Some(&b'"') {
        quoted(value, at)
    } else {
        let start = *at;
        while *at < value.len() && value[*at] != b';' && !space(value[*at]) {
            *at += 1;
        }
        value[start..*at].to_vec()
    };
    to_semicolon(value, at);
    (!name.is_empty()).then_some((name, text))
}

fn space(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\r' | b'\n')
}

/// Past white space and comments.
fn skip_space(value: &[u8], at: &mut usize) {
    while *at < value.len() {
        if space(value[*at]) {
            *at += 1;
        } else if value[*at] == b'(' {
            let mut depth = 0;
            while *at < value.len() {
                match value[*at] {
                    b'\\' => *at += 1,
                    b'(' => depth += 1,
                    b')' => depth -= 1,
                    _ => {}
                }
                *at += 1;
                if depth == 0 {
                    break;
                }
            }
        } else {
            break;
        }
    }
    *at = (*at).min(value.len());
}

/// Past the next semicolon outside quotes.
fn to_semicolon(value: &[u8], at: &mut usize) {
    while *at < value.len() {
        match value[*at] {
            b';' => {
                *at += 1;
                return;
            }
            b'"' => {
                quoted(value, at);
            }
            _ => *at += 1,
        }
    }
}

/// The quoted string opening at `at`, which moves past it. One never
/// closed runs to the end.
fn quoted(value: &[u8], at: &mut usize) -> Vec<u8> {
    let mut out = Vec::new();
    *at += 1;
    while *at < value.len() {
        match value[*at] {
            b'"' => {
                *at += 1;
                return out;
            }
            b'\\' if *at + 1 < value.len() => {
                *at += 1;
                out.push(value[*at]);
            }
            // A folded line's break isn't part of the value.
            b'\r' | b'\n' => {}
            b => out.push(b),
        }
        *at += 1;
    }
    out
}

/// Notes `text` under `name`, which may say it is a piece (`name*2`),
/// percent-encoded (`name*`) or both (`name*2*`).
fn keep(given: &mut BTreeMap<String, Given>, name: &str, text: Vec<u8>) {
    let (base, extended) = match name.strip_suffix('*') {
        Some(rest) => (rest, true),
        None => (name, false),
    };
    let (base, piece) = match base.rsplit_once('*') {
        // RFC 2231 §3: numbered from 0, without leading zeros.
        Some((base, n))
            if n.bytes().all(|b| b.is_ascii_digit()) && (n == "0" || !n.starts_with('0')) =>
        {
            match n.parse::<u32>() {
                Ok(n) => (base, Some(n)),
                Err(_) => return,
            }
        }
        Some(_) => return,
        None => (base, None),
    };
    if base.is_empty() {
        return;
    }
    let g = given.entry(base.to_owned()).or_default();
    match piece {
        Some(n) => {
            g.pieces.entry(n).or_insert((extended, text));
        }
        None if extended => {
            g.extended.get_or_insert(text);
        }
        None => {
            g.plain.get_or_insert(text);
        }
    }
}

impl Given {
    /// The value: the encoded form over the pieces, over the plain one.
    fn value(self) -> Option<String> {
        if let Some(text) = self.extended {
            let (charset, text) = split_charset(&text);
            return Some(decode(&percent_decoded(text), charset));
        }
        if let Some((extended, first)) = self.pieces.get(&0) {
            let (charset, start) = if *extended {
                split_charset(first)
            } else {
                (None, first.as_slice())
            };
            let mut bytes = Vec::new();
            for (n, (i, (extended, text))) in self.pieces.iter().enumerate() {
                // A piece missing: what follows it isn't the value's.
                if n as u32 != *i {
                    break;
                }
                let text = if n == 0 { start } else { text.as_slice() };
                if *extended {
                    bytes.extend(percent_decoded(text));
                } else {
                    bytes.extend_from_slice(text);
                }
            }
            return Some(decode(&bytes, charset));
        }
        self.plain.map(|text| decode(&text, None))
    }
}

/// `charset'language'text` as its character set and text.
fn split_charset(text: &[u8]) -> (Option<&'static encoding_rs::Encoding>, &[u8]) {
    let mut parts = text.splitn(3, |b| *b == b'\'');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(charset), Some(_), Some(rest)) => (encoding_rs::Encoding::for_label(charset), rest),
        _ => (None, text),
    }
}

fn decode(bytes: &[u8], charset: Option<&'static encoding_rs::Encoding>) -> String {
    match charset {
        Some(charset) => charset.decode_without_bom_handling(bytes).0.into_owned(),
        None => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn percent_decoded(text: &[u8]) -> Vec<u8> {
    let hex = |b: Option<&u8>| b.and_then(|b| (*b as char).to_digit(16));
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        if text[i] == b'%'
            && let (Some(high), Some(low)) = (hex(text.get(i + 1)), hex(text.get(i + 2)))
        {
            out.push((high * 16 + low) as u8);
            i += 3;
        } else {
            out.push(text[i]);
            i += 1;
        }
    }
    out
}

/// A field's value from `parameters`, each on a line of its own and long
/// ones in pieces. `name` is the field's, whose first line it shares.
/// Anything but printable ASCII is percent-encoded in UTF-8, so no value
/// can end the field.
pub fn write(name: &str, parameters: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (i, (key, value)) in parameters.iter().enumerate() {
        if i > 0 {
            out.push_str(";\r\n ");
        }
        let lead = if i == 0 { name.len() + 2 } else { 1 };
        write_one(&mut out, key, value, lead);
    }
    out
}

fn write_one(out: &mut String, key: &str, value: &str, lead: usize) {
    let plain = value.bytes().all(|b| (b' '..=b'~').contains(&b));
    // Each character as written: never split between two pieces.
    let units: Vec<String> = value
        .chars()
        .map(|c| match c {
            '"' | '\\' if plain => format!("\\{c}"),
            c if plain || c.is_ascii_alphanumeric() => c.to_string(),
            c => {
                let mut bytes = [0; 4];
                c.encode_utf8(&mut bytes)
                    .bytes()
                    .map(|b| format!("%{b:02X}"))
                    .collect()
            }
        })
        .collect();
    let whole: String = units.concat();
    let single = if plain && token(value) {
        format!("{key}={value}")
    } else if plain {
        format!("{key}=\"{whole}\"")
    } else {
        format!("{key}*=utf-8''{whole}")
    };
    if lead + single.len() <= LINE {
        out.push_str(&single);
        return;
    }
    let open = |n: usize| match (plain, n) {
        (true, _) => format!("{key}*{n}=\""),
        (false, 0) => format!("{key}*0*=utf-8''"),
        (false, _) => format!("{key}*{n}*="),
    };
    let mut n = 0;
    let mut line = open(0);
    let mut lead = lead;
    let mut empty = true;
    for unit in units {
        if !empty && lead + line.len() + unit.len() + usize::from(plain) > LINE {
            if plain {
                line.push('"');
            }
            out.push_str(&line);
            out.push_str(";\r\n ");
            n += 1;
            line = open(n);
            lead = 1;
        }
        line.push_str(&unit);
        empty = false;
    }
    if plain {
        line.push('"');
    }
    out.push_str(&line);
}

/// Whether `value` may go without quotes (RFC 2045 §5.1).
fn token(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|b| b.is_ascii_graphic() && !b"()<>@,;:\\\"/[]?=*'%".contains(&b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value<'a>(read: &'a [(String, String)], name: &str) -> Option<&'a str> {
        read.iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    #[test]
    fn plain_quoted_spaced_and_commented_values() {
        let p = read(
            b"a=1; B = \"two; \\\"x\\\"\" ; (note (nested) ; =) c=#ff0000 ;; d ; =e; f=\"never closed",
        );
        assert_eq!(value(&p, "a"), Some("1"));
        assert_eq!(value(&p, "b"), Some("two; \"x\""));
        assert_eq!(value(&p, "c"), Some("#ff0000"));
        assert_eq!(value(&p, "d"), None);
        assert_eq!(value(&p, "f"), Some("never closed"));
        assert_eq!(p.len(), 4);
        // Folded, and the first of a repeated one.
        let p = read(b"a=\"one\r\n two\";\r\n a=three");
        assert_eq!(value(&p, "a"), Some("one two"));
    }

    #[test]
    fn pieces_and_character_sets() {
        let p = read(
            b"m*=us-ascii'en'EXAMPLE%20CONFIDENTIAL; l*1=\"ASkCAQM=\"; l*0=\"MQYG\"; n*0*=iso-8859-1''caf%E9; n*1=\" 100%25\"; g*0=a; g*2=c; z*1=late; w*01=x; q*=bare%20text",
        );
        assert_eq!(value(&p, "m"), Some("EXAMPLE CONFIDENTIAL"));
        assert_eq!(value(&p, "l"), Some("MQYGASkCAQM="));
        // Only the starred piece is percent-encoded.
        assert_eq!(value(&p, "n"), Some("café 100%25"));
        assert_eq!(value(&p, "g"), Some("a"));
        assert_eq!(value(&p, "z"), None);
        assert_eq!(value(&p, "w"), None);
        assert_eq!(value(&p, "q"), Some("bare text"));
        // The encoded form counts over the plain one, whichever is first.
        assert_eq!(
            value(&read(b"t=\"plain\"; t*=utf-8''%C3%A9"), "t"),
            Some("é")
        );
    }

    #[test]
    fn hostile_values_are_bounded() {
        assert!(read(&vec![b'a'; MAX_VALUE + 1]).is_empty());
        let many: String = (0..5000).map(|i| format!("p{i}=1;")).collect();
        assert!(read(many.as_bytes()).len() <= MAX_PARAMETERS);
        for odd in [
            &b"\"\"\"\""[..],
            b"(((((",
            b"a=\\",
            b"a=\"\\",
            b"*=1; *0=2; **=3; a*99999999999=4",
            b"a*=%; b*=%f; c*='",
            b"\xff\xfe=\xff",
        ] {
            let _ = read(odd);
        }
    }

    #[test]
    fn what_is_written_reads_back() {
        let long = "x\"\\y ".repeat(80);
        let wide = "Straße 機密 🔒 ".repeat(20);
        let parameters = [
            ("marking", "TOP SECRET"),
            ("fgcolor", "#ff0000"),
            ("long", long.as_str()),
            ("wide", wide.as_str()),
            ("breaks", "one\r\nBcc: evil@example.com\0"),
            ("empty", ""),
        ];
        let written = write("SIO-Label", &parameters);
        assert!(
            written.starts_with("marking=\"TOP SECRET\";\r\n fgcolor=#ff0000;\r\n long*0=\""),
            "{written}"
        );
        assert!(written.is_ascii());
        for line in format!("SIO-Label: {written}").split("\r\n") {
            assert!(line.len() <= 78, "{line}");
            assert!(!line.contains(['\r', '\n', '\0']), "{line}");
        }
        for line in written.split("\r\n").skip(1) {
            assert!(line.starts_with(' '), "{line}");
        }
        let p = read(written.as_bytes());
        for (name, v) in parameters {
            assert_eq!(value(&p, name), Some(v), "{name}");
        }
    }
}
