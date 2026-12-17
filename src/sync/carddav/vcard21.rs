//! vCard 2.1 (the Internet Mail Consortium's 1996 format), as phones,
//! Outlook and older address books write it. Read by turning each 2.1 card
//! into vCard 3.0 (RFC 2426) before `parse_vcards` reads it, so what is
//! saved to a server is 3.0; written from 3.0 or 4.0 for devices that read
//! nothing newer.
//!
//! What differs from 3.0 and is turned: parameters without a name
//! (`TEL;HOME;VOICE`, `PHOTO;BASE64;JPEG`, `EMAIL;INTERNET;PREF`);
//! quoted-printable values with soft line breaks; CHARSET on any value,
//! quoted-printable or 8-bit; base64 data whose lines aren't indented,
//! ended by a blank line; only `\;` escaped; GEO's comma; AGENT's card
//! nested in the card, kept as 3.0's escaped AGENT value and nested again
//! on writing.
use super::{components, escape, split_content, text_list, unescape};
use encoding_rs::Encoding;

/// The longest line written, as RFC 2425 and vCard 2.1 §2.1.3 ask.
const LINE: usize = 75;

/// Properties 2.1 defines (with NICKNAME and CATEGORIES, which 2.1
/// readers take from 3.0): written under their own name. Others are
/// written as `X-` properties.
const KNOWN: &[&str] = &[
    "BEGIN",
    "END",
    "VERSION",
    "FN",
    "N",
    "PHOTO",
    "BDAY",
    "ADR",
    "LABEL",
    "TEL",
    "EMAIL",
    "MAILER",
    "TZ",
    "GEO",
    "TITLE",
    "ROLE",
    "LOGO",
    "AGENT",
    "ORG",
    "NOTE",
    "REV",
    "SOUND",
    "URL",
    "UID",
    "KEY",
    "NICKNAME",
    "CATEGORIES",
];

/// Properties of vCard 3.0 and 4.0 (RFC 2426, 6350, 6474, 6715, 8605,
/// 9554) that 2.1 lacks, written as `X-NAME` and read back as `NAME`.
const EXTENDED: &[&str] = &[
    "IMPP",
    "RELATED",
    "GENDER",
    "GRAMGENDER",
    "PRONOUNS",
    "LANGUAGE",
    "CREATED",
    "BIRTHPLACE",
    "DEATHPLACE",
    "DEATHDATE",
    "CONTACT-URI",
    "CLIENTPIDMAP",
    "PRODID",
    "SORT-STRING",
    "SOURCE",
    "NAME",
    "CLASS",
    "FBURL",
    "CALURI",
    "CALADRURI",
    "LANG",
    "XML",
    "HOBBY",
    "INTEREST",
    "EXPERTISE",
    "ORG-DIRECTORY",
];

/// Parameter values 2.1 defines (§2.4, §2.5): written without a name.
const TYPES: &[&str] = &[
    "DOM",
    "INTL",
    "POSTAL",
    "PARCEL",
    "HOME",
    "WORK",
    "PREF",
    "VOICE",
    "FAX",
    "MSG",
    "CELL",
    "PAGER",
    "BBS",
    "MODEM",
    "CAR",
    "ISDN",
    "VIDEO",
    "INTERNET",
    "AOL",
    "APPLELINK",
    "ATTMAIL",
    "CIS",
    "EWORLD",
    "IBMMAIL",
    "MCIMAIL",
    "POWERSHARE",
    "PRODIGY",
    "TLX",
    "X400",
];

/// Values that are binary data when base64: a picture, a sound, a key.
const BINARY: &[&str] = &["PHOTO", "LOGO", "SOUND", "KEY"];
/// Values with `;`-separated components.
const STRUCTURED: &[&str] = &["N", "ADR", "ORG"];
/// Text values, escaped as 3.0 escapes text.
const TEXT: &[&str] = &[
    "FN", "NOTE", "TITLE", "ROLE", "LABEL", "MAILER", "EMAIL", "TEL", "UID",
];
/// Values written as they are: dates, addresses, offsets.
const RAW: &[&str] = &["BDAY", "REV", "TZ", "URL"];

/// Whether `text` holds a vCard 2.1 card: a VERSION line of `2.1`.
pub fn is_vcard21(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim_end_matches('\r');
        line.len() >= 8
            && line.as_bytes()[..7].eq_ignore_ascii_case(b"VERSION")
            && split_content(line).is_some_and(|(head, value)| {
                head.trim().eq_ignore_ascii_case("VERSION") && value.trim() == "2.1"
            })
    })
}

/// A vCard file's bytes as text, each 2.1 card in it as 3.0. Values are
/// read in the CHARSET they name, quoted-printable or not, else as UTF-8
/// where they are that, else as Windows-1252; cards of other versions are
/// read so too, line by line. UTF-16 files by their byte order mark.
pub fn decode(bytes: &[u8]) -> String {
    let utf16 = if bytes.starts_with(b"\xFF\xFE") {
        Some(encoding_rs::UTF_16LE)
    } else if bytes.starts_with(b"\xFE\xFF") {
        Some(encoding_rs::UTF_16BE)
    } else {
        None
    };
    if let Some(encoding) = utf16 {
        return from_text(&encoding.decode(bytes).0);
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    convert(bytes, false)
}

/// Text read already (its values in UTF-8, as a String has them), each
/// 2.1 card in it as 3.0. CHARSET only says how quoted-printable values
/// are read.
pub fn from_text(text: &str) -> String {
    convert(text.as_bytes(), true)
}

/// Where a line's name and parameters end: its first `:` outside quotes.
fn head_end(line: &[u8]) -> Option<usize> {
    let mut quoted = false;
    for (i, &b) in line.iter().enumerate() {
        match b {
            b'"' => quoted = !quoted,
            b':' if !quoted => return Some(i),
            _ => {}
        }
    }
    None
}

/// How a line's value is encoded, by its head.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Transfer {
    Plain,
    QuotedPrintable,
    Base64,
}

fn transfer_of(head: &[u8]) -> Transfer {
    let head = String::from_utf8_lossy(head);
    for p in head.split(';').skip(1) {
        let value = p.split_once('=').map_or(p, |(k, v)| {
            if k.trim().eq_ignore_ascii_case("ENCODING") {
                v
            } else {
                ""
            }
        });
        match value.trim().trim_matches('"').to_ascii_uppercase().as_str() {
            "QUOTED-PRINTABLE" | "Q" => return Transfer::QuotedPrintable,
            "BASE64" | "B" => return Transfer::Base64,
            _ => {}
        }
    }
    Transfer::Plain
}

/// A line of base64 data only (2.1 writers fold it without indenting).
fn base64_line(line: &[u8]) -> bool {
    !line.is_empty()
        && line
            .iter()
            .all(|b| b.is_ascii_alphanumeric() || b"+/= \t".contains(b))
}

/// Logical lines: a line starting with a space or tab continues the one
/// before (that character dropped), a quoted-printable value ending in `=`
/// (a soft break) goes on in the next, and base64 data goes on over lines
/// of base64 until a blank line. A line's encoding is decided once its
/// head is whole, and its head searched only in what each piece adds, so
/// a long folded value isn't searched again for every piece.
fn unfold(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut lines: Vec<Vec<u8>> = Vec::new();
    let mut transfer: Option<Transfer> = None;
    let (mut scanned, mut quoted) = (0usize, false);
    let mut soft = false;
    for raw in bytes.split(|&b| b == b'\n') {
        let raw = raw.strip_suffix(b"\r").unwrap_or(raw);
        if soft && let Some(last) = lines.last_mut() {
            last.pop();
            last.extend_from_slice(raw);
        } else if let [b' ' | b'\t', rest @ ..] = raw
            && let Some(last) = lines.last_mut()
        {
            last.extend_from_slice(rest);
        } else if raw.trim_ascii().is_empty() {
            soft = false;
            if transfer == Some(Transfer::Base64) {
                transfer = Some(Transfer::Plain);
            }
            continue;
        } else if transfer == Some(Transfer::Base64)
            && base64_line(raw)
            && let Some(last) = lines.last_mut()
        {
            last.extend_from_slice(raw.trim_ascii());
        } else {
            lines.push(raw.to_vec());
            transfer = None;
            (scanned, quoted) = (0, false);
        }
        let Some(last) = lines.last() else { continue };
        if transfer.is_none() {
            for (i, &b) in last.iter().enumerate().skip(scanned) {
                match b {
                    b'"' => quoted = !quoted,
                    b':' if !quoted => {
                        transfer = Some(transfer_of(&last[..i]));
                        break;
                    }
                    _ => {}
                }
            }
            scanned = last.len();
        }
        soft = transfer == Some(Transfer::QuotedPrintable) && last.ends_with(b"=");
    }
    lines
}

/// A content line: its group, name (uppercase), parameters (uppercase
/// names; bare ones given the name 2.1 implies) and value as bytes.
struct Prop<'a> {
    group: Option<String>,
    name: String,
    params: Vec<(String, String)>,
    value: &'a [u8],
}

impl Prop<'_> {
    fn param(&self, key: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// Splits a head at the `;`s outside quotes.
fn head_parts(head: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let (mut quoted, mut start) = (false, 0);
    for (i, c) in head.char_indices() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => {
                parts.push(&head[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&head[start..]);
    parts
}

/// A head's parameters, each (NAME, value): a bare one given the name
/// 2.1 implies (§2.4: `QUOTED-PRINTABLE` is an ENCODING, `URL` a VALUE,
/// `HOME` a TYPE).
pub(super) fn params_of(head: &str) -> Vec<(String, String)> {
    head_parts(head)
        .into_iter()
        .skip(1)
        .filter(|p| !p.trim().is_empty())
        .map(|p| match p.split_once('=') {
            Some((k, v)) => (
                k.trim().to_ascii_uppercase(),
                v.trim().trim_matches('"').to_owned(),
            ),
            None => bare_param(p),
        })
        .collect()
}

fn bare_param(p: &str) -> (String, String) {
    let value = p.trim().trim_matches('"').to_owned();
    let key = match value.to_ascii_uppercase().as_str() {
        "QUOTED-PRINTABLE" | "BASE64" | "8BIT" | "7BIT" => "ENCODING",
        "INLINE" | "URL" | "CONTENT-ID" | "CID" => "VALUE",
        _ => "TYPE",
    };
    (key.to_owned(), value)
}

fn read_prop(line: &[u8]) -> Option<Prop<'_>> {
    let end = head_end(line)?;
    let head = String::from_utf8_lossy(&line[..end]);
    let full = head_parts(&head).first()?.trim().to_owned();
    let (group, name) = match full.rsplit_once('.') {
        Some((g, n)) => (Some(g.to_owned()), n),
        None => (None, full.as_str()),
    };
    let name = name.to_ascii_uppercase();
    let token =
        |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    if !token(&name) || group.as_deref().is_some_and(|g| !token(g)) {
        return None;
    }
    Some(Prop {
        group,
        name,
        params: params_of(&head),
        value: &line[end + 1..],
    })
}

/// Quoted-printable undone (soft breaks were joined by `unfold`); an `=`
/// not followed by two hex digits stays as it is.
fn quoted_printable(raw: &[u8]) -> Vec<u8> {
    let hex = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == b'='
            && let (Some(h), Some(l)) = (
                raw.get(i + 1).copied().and_then(hex),
                raw.get(i + 2).copied().and_then(hex),
            )
        {
            out.push(h << 4 | l);
            i += 3;
        } else {
            out.push(raw[i]);
            i += 1;
        }
    }
    out
}

/// Bytes as text in `charset`, else UTF-8 where they are that, else
/// Windows-1252.
fn text_in(bytes: &[u8], charset: Option<&str>) -> String {
    if let Some(e) = charset.and_then(|c| Encoding::for_label(c.trim().as_bytes())) {
        return e.decode_without_bom_handling(bytes).0.into_owned();
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),
    }
}

/// A property's value as text: quoted-printable or base64 text undone and
/// read in its CHARSET (`utf8`: read from a String already, where only
/// what was quoted-printable or base64 is read in it).
fn value_text(p: &Prop, utf8: bool) -> String {
    let encoding = p.param("ENCODING").unwrap_or_default().to_ascii_uppercase();
    let bytes = match encoding.as_str() {
        "QUOTED-PRINTABLE" | "Q" => quoted_printable(p.value),
        "BASE64" | "B" => {
            use base64::Engine as _;
            let clean: Vec<u8> = p
                .value
                .iter()
                .copied()
                .filter(|b| !b.is_ascii_whitespace())
                .collect();
            base64::engine::general_purpose::STANDARD
                .decode(&clean)
                .unwrap_or(clean)
        }
        _ if utf8 => return String::from_utf8_lossy(p.value).into_owned(),
        _ => p.value.to_vec(),
    };
    text_in(&bytes, p.param("CHARSET"))
}

/// A 2.1 text value's escapes undone: `\;` (§2.1.3), and the `\,`, `\\`
/// and `\n` some writers add. Another backslash is a backslash. Line
/// breaks become `\n`.
fn unescape21(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        match (c, chars.peek()) {
            ('\\', Some(';' | ',' | '\\')) => out.extend(chars.next()),
            ('\\', Some('n' | 'N')) => {
                chars.next();
                out.push('\n');
            }
            ('\r', Some('\n')) => {}
            ('\r', _) => out.push('\n'),
            _ => out.push(c),
        }
    }
    out
}

/// A list value (NICKNAME, CATEGORIES) escaped for 3.0, its commas left
/// as the separators they are.
fn escape_list(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace("\r\n", "\\n")
        .replace(['\r', '\n'], "\\n")
}

/// A parameter value safe to write unquoted: no quotes, line breaks or
/// separators of the line.
fn plain_param(v: &str) -> Option<String> {
    let clean: String = v.chars().filter(|c| !c.is_control()).collect();
    (!clean.is_empty() && !clean.contains(['"', ';', ':'])).then_some(clean)
}

/// The value of a URI-valued 2.1 line, as 3.0 has it: `cid:` named.
fn uri_value(v: &str, cid: bool) -> String {
    let v = v.trim();
    if cid && !v.to_ascii_lowercase().starts_with("cid:") {
        format!("cid:{}", v.trim_matches(['<', '>']))
    } else {
        v.to_owned()
    }
}

/// One 2.1 line as 3.0, or none where it has no place there (VERSION,
/// written once; an AGENT without its card or address).
fn line_as_v3(p: &Prop, utf8: bool) -> Option<String> {
    let mut name = p.name.clone();
    if matches!(name.as_str(), "VERSION" | "BEGIN" | "END")
        || (name == "AGENT" && p.value.trim_ascii().is_empty())
    {
        return None;
    }
    if let Some(base) = name.strip_prefix("X-")
        && EXTENDED.contains(&base)
    {
        name = base.to_owned();
    }
    let encoding = p.param("ENCODING").unwrap_or_default().to_ascii_uppercase();
    let base64 = matches!(encoding.as_str(), "BASE64" | "B");
    let binary = base64 && BINARY.contains(&name.as_str());
    let mut types: Vec<String> = Vec::new();
    let mut params: Vec<String> = Vec::new();
    let (mut uri, mut cid) = (false, false);
    for (k, v) in &p.params {
        match k.as_str() {
            "ENCODING" | "CHARSET" => {}
            "TYPE" => {
                for t in v.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                    if let Some(t) = plain_param(t)
                        && !types.iter().any(|have| have.eq_ignore_ascii_case(&t))
                    {
                        types.push(t);
                    }
                }
            }
            "VALUE" => match v.to_ascii_uppercase().as_str() {
                "URL" | "URI" => uri = true,
                "CONTENT-ID" | "CID" => (uri, cid) = (true, true),
                "INLINE" => {}
                other => {
                    if let Some(v) = plain_param(&other.to_ascii_lowercase()) {
                        params.push(format!("VALUE={v}"));
                    }
                }
            },
            k => {
                if let Some(v) = plain_param(v) {
                    params.push(format!("{k}={v}"));
                }
            }
        }
    }
    if binary {
        params.insert(0, "ENCODING=b".into());
    }
    if uri {
        params.push("VALUE=uri".into());
    }
    let value = if binary {
        p.value
            .iter()
            .filter(|b| !b.is_ascii_whitespace())
            .map(|&b| b as char)
            .collect()
    } else {
        let text = value_text(p, utf8);
        if uri {
            uri_value(&text, cid)
        } else if STRUCTURED.contains(&name.as_str()) {
            components(&text)
                .into_iter()
                .map(|c| escape(&unescape21(c)))
                .collect::<Vec<_>>()
                .join(";")
        } else if name == "GEO" {
            let t = text.trim();
            if t.contains(';') {
                t.to_owned()
            } else {
                t.replacen(',', ";", 1)
            }
        } else if matches!(name.as_str(), "NICKNAME" | "CATEGORIES") {
            escape_list(&unescape21(&text))
        } else if TEXT.contains(&name.as_str()) {
            escape(&unescape21(&text))
        } else if RAW.contains(&name.as_str()) {
            text.trim().replace(['\r', '\n'], "")
        } else {
            // Another's own property: its structure isn't known, so only
            // what would end the line is escaped.
            text.replace("\r\n", "\\n").replace(['\r', '\n'], "\\n")
        }
    };
    let mut head = String::new();
    if let Some(g) = &p.group {
        head.push_str(g);
        head.push('.');
    }
    head.push_str(&name);
    if !types.is_empty() {
        head.push_str(";TYPE=");
        head.push_str(&types.join(","));
    }
    for param in params {
        head.push(';');
        head.push_str(&param);
    }
    Some(format!("{head}:{value}"))
}

/// A line of a card of another version than 2.1, as text: its value read
/// in its CHARSET (where it isn't quoted-printable, which `parse_vcards`
/// reads in it), which is then left out.
fn line_as_is(line: &[u8], utf8: bool) -> String {
    if utf8 {
        return String::from_utf8_lossy(line).into_owned();
    }
    let Some(end) = head_end(line) else {
        return text_in(line, None);
    };
    let head = String::from_utf8_lossy(&line[..end]);
    let value = &line[end + 1..];
    let charset = params_of(&head)
        .into_iter()
        .find(|(k, _)| k == "CHARSET")
        .map(|(_, v)| v);
    match charset {
        Some(charset) if transfer_of(head.as_bytes()) != Transfer::QuotedPrintable => {
            let kept: Vec<&str> = head_parts(&head)
                .into_iter()
                .enumerate()
                .filter(|(i, p)| {
                    *i == 0
                        || !p
                            .split_once('=')
                            .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case("CHARSET"))
                })
                .map(|(_, p)| p)
                .collect();
            format!("{}:{}", kept.join(";"), text_in(value, Some(&charset)))
        }
        _ => format!("{head}:{}", text_in(value, None)),
    }
}

fn is_marker(line: &[u8], marker: &[u8]) -> bool {
    let Some(end) = head_end(line) else {
        return false;
    };
    line[..end].trim_ascii().eq_ignore_ascii_case(marker)
        && line[end + 1..].trim_ascii().eq_ignore_ascii_case(b"VCARD")
}

/// Every card in `bytes`, those of 2.1 as 3.0; what's outside a card is
/// left out.
fn convert(bytes: &[u8], utf8: bool) -> String {
    convert_lines(&unfold(bytes), utf8, 0)
}

/// How deep agents' cards nested in one another are read (§2.6.4: a
/// person's assistant, whose card may name theirs); deeper ones are left
/// out.
const MAX_AGENT_DEPTH: usize = 4;

fn convert_lines(lines: &[Vec<u8>], utf8: bool, depth: usize) -> String {
    let mut out = String::new();
    let mut i = 0;
    while i < lines.len() {
        if !is_marker(&lines[i], b"BEGIN") {
            i += 1;
            continue;
        }
        let mut body: Vec<&[u8]> = Vec::new();
        // An AGENT's card (§2.6.4), nested in this one from BEGIN to its
        // END: read as a card of its own and kept as the AGENT line's
        // value (by the AGENT line's index in `body`). Another BEGIN, not
        // after AGENT, starts the next card (this one lacked its END).
        let mut agents: Vec<(usize, Vec<Vec<u8>>)> = Vec::new();
        let mut nested = 0usize;
        let mut after_agent = false;
        let mut j = i + 1;
        while j < lines.len() {
            let line = lines[j].as_slice();
            j += 1;
            if nested > 0 {
                if is_marker(line, b"BEGIN") {
                    nested += 1;
                } else if is_marker(line, b"END") {
                    nested -= 1;
                }
                if let Some((_, agent)) = agents.last_mut() {
                    agent.push(line.to_vec());
                }
                continue;
            }
            if is_marker(line, b"BEGIN") {
                if !after_agent {
                    j -= 1;
                    break;
                }
                nested = 1;
                after_agent = false;
                if let Some((_, agent)) = agents.last_mut() {
                    agent.push(line.to_vec());
                }
                continue;
            }
            if is_marker(line, b"END") {
                break;
            }
            let agent = mentions_agent(line)
                .then(|| read_prop(line))
                .flatten()
                .filter(|p| p.name == "AGENT");
            after_agent = false;
            if let Some(p) = &agent {
                let value = p.value.trim_ascii();
                if value.eq_ignore_ascii_case(b"BEGIN:VCARD") {
                    nested = 1;
                    agents.push((body.len(), vec![b"BEGIN:VCARD".to_vec()]));
                } else if value.is_empty() {
                    after_agent = true;
                    agents.push((body.len(), Vec::new()));
                }
            }
            body.push(line);
        }
        let agents: Vec<(usize, String)> = agents
            .into_iter()
            .filter(|(_, lines)| !lines.is_empty() && depth < MAX_AGENT_DEPTH)
            .map(|(at, lines)| (at, convert_lines(&lines, utf8, depth + 1)))
            .filter(|(_, text)| !text.is_empty())
            .collect();
        card(&body, &agents, utf8, &mut out);
        i = j;
    }
    out
}

/// Whether a line may be an AGENT line, looked for in its first bytes
/// only, so other lines aren't read twice.
fn mentions_agent(line: &[u8]) -> bool {
    line[..line.len().min(80)]
        .windows(5)
        .any(|w| w.eq_ignore_ascii_case(b"AGENT"))
}

/// An agent's card (vCard 3.0 text) as an AGENT line's value, escaped as
/// RFC 2426 §3.5.4 has it.
fn agent_line(text: &str) -> String {
    format!("AGENT:{}", escape(text.trim_end()))
}

fn card(body: &[&[u8]], agents: &[(usize, String)], utf8: bool, out: &mut String) {
    let agent_at = |i: usize| {
        agents
            .iter()
            .find(|(at, _)| *at == i)
            .map(|(_, text)| text.as_str())
    };
    let props: Vec<Option<Prop>> = body.iter().map(|l| read_prop(l)).collect();
    let v21 = props
        .iter()
        .flatten()
        .any(|p| p.name == "VERSION" && p.group.is_none() && p.value.trim_ascii() == b"2.1");
    out.push_str("BEGIN:VCARD\r\n");
    if v21 {
        out.push_str("VERSION:3.0\r\n");
        for (i, p) in props.iter().enumerate() {
            let Some(p) = p else { continue };
            let line = match agent_at(i) {
                Some(text) => Some(agent_line(text)),
                None => line_as_v3(p, utf8),
            };
            if let Some(line) = line {
                out.push_str(&line);
                out.push_str("\r\n");
            }
        }
    } else {
        for (i, line) in body.iter().enumerate() {
            match agent_at(i) {
                Some(text) => out.push_str(&agent_line(text)),
                None => out.push_str(&line_as_is(line, utf8)),
            }
            out.push_str("\r\n");
        }
    }
    out.push_str("END:VCARD\r\n");
}

// Writing.

/// A chat address's scheme and the 2.1-era property that holds it, as
/// `impp_uri` reads them back.
const CHAT: &[(&str, &str)] = &[
    ("xmpp", "X-JABBER"),
    ("skype", "X-SKYPE"),
    ("icq", "X-ICQ"),
    ("aim", "X-AIM"),
    ("msnim", "X-MSN"),
    ("ymsgr", "X-YAHOO"),
];

/// Cards written by `write_vcard` (vCard 3.0, or 4.0 for a book that took
/// only that) as vCard 2.1: VERSION 2.1, types as bare parameters
/// (`TEL;WORK;VOICE`, `EMAIL;INTERNET;PREF`), text that isn't short
/// ASCII quoted-printable in UTF-8 (`CHARSET=UTF-8;ENCODING=QUOTED-PRINTABLE`,
/// line breaks as `=0D=0A`), pictures as `PHOTO;ENCODING=BASE64;JPEG`
/// folded and ended by a blank line, and the properties 2.1 lacks as
/// `X-` ones.
pub fn from_v3(text: &str) -> String {
    from_v3_at(text, 0)
}

/// `from_v3` for a card `depth` agents deep.
fn from_v3_at(text: &str, depth: usize) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 4);
    for line in super::unfold(text) {
        let Some((head, value)) = split_content(&line) else {
            continue;
        };
        write_line(head, value, depth, &mut out);
    }
    out
}

/// The image or data format a binary line has, as 2.1 names it (`JPEG`):
/// from a data URI's media type, else its TYPE or MEDIATYPE.
fn format_name(kind: &str) -> Option<String> {
    let kind = kind.trim();
    let kind = kind.rsplit('/').next().unwrap_or(kind).to_ascii_uppercase();
    let kind = match kind.as_str() {
        "JPG" | "PJPEG" => "JPEG".to_owned(),
        "SVG+XML" => "SVG".to_owned(),
        _ => kind,
    };
    (!kind.is_empty() && kind.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        .then_some(kind)
}

fn write_line(head: &str, value: &str, depth: usize, out: &mut String) {
    let parts = head_parts(head);
    let full = parts.first().copied().unwrap_or("").trim();
    let (group, name) = match full.rsplit_once('.') {
        Some((g, n)) => (Some(g), n.to_ascii_uppercase()),
        None => (None, full.to_ascii_uppercase()),
    };
    let params = params_of(head);
    let param = |key: &str| {
        params
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    };
    match name.as_str() {
        "BEGIN" | "END" => {
            out.push_str(&format!("{name}:VCARD\r\n"));
            return;
        }
        "VERSION" => {
            out.push_str("VERSION:2.1\r\n");
            return;
        }
        // How another line is said (RFC 9554 §4.6): a second N or FN
        // would be read as the name itself.
        _ if param("PHONETIC").is_some() => return,
        _ => {}
    }
    let prefix = group.map(|g| format!("{g}.")).unwrap_or_default();
    if name == "AGENT" {
        write_agent(&prefix, param("VALUE"), value, depth, out);
        return;
    }
    if BINARY.contains(&name.as_str()) {
        write_binary(&prefix, &name, &params, value, out);
        return;
    }
    let (name, chat_value) = match name.as_str() {
        "IMPP" => {
            let v = value.trim();
            match v.split_once(':').and_then(|(scheme, rest)| {
                CHAT.iter()
                    .find(|(s, _)| s.eq_ignore_ascii_case(scheme))
                    .map(|(_, p)| (*p, rest))
            }) {
                Some((property, rest)) => (property.to_owned(), Some(rest.to_owned())),
                None => ("X-IMPP".to_owned(), None),
            }
        }
        "KIND" => ("X-ADDRESSBOOKSERVER-KIND".to_owned(), None),
        "MEMBER" => ("X-ADDRESSBOOKSERVER-MEMBER".to_owned(), None),
        "ANNIVERSARY" => ("X-ANNIVERSARY".to_owned(), None),
        n if KNOWN.contains(&n) || n.starts_with("X-") => (n.to_owned(), None),
        n => (format!("X-{n}"), None),
    };
    // A 2.1 property has 2.1's parameters; another keeps its own, those
    // 2.1 can carry.
    let own = KNOWN.contains(&name.as_str());
    let mut written: Vec<String> = Vec::new();
    let mut add = |p: String| {
        if !written.iter().any(|w| w.eq_ignore_ascii_case(&p)) {
            written.push(p);
        }
    };
    for (k, v) in &params {
        match k.as_str() {
            "ENCODING" | "CHARSET" | "VALUE" | "LABEL" => {}
            "TYPE" if own => {
                for t in v.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                    let upper = t.to_ascii_uppercase();
                    if TYPES.contains(&upper.as_str()) || upper.starts_with("X-") {
                        add(upper);
                    } else if let Some(t) = plain_param(&upper) {
                        add(format!("X-{t}"));
                    }
                }
            }
            "PREF" if own => add("PREF".into()),
            "LANGUAGE" => {
                if let Some(v) = plain_param(v) {
                    add(format!("LANGUAGE={v}"));
                }
            }
            k if !own || k.starts_with("X-") => {
                if let Some(v) = plain_param(v) {
                    add(format!("{k}={v}"));
                }
            }
            _ => {}
        }
    }
    let text = match name.as_str() {
        "N" | "ADR" | "ORG" => components(value)
            .into_iter()
            .map(|c| unescape(c).replace(';', "\\;"))
            .collect::<Vec<_>>()
            .join(";"),
        "NICKNAME" | "CATEGORIES" => text_list(value).join(","),
        "TEL" => unescape(value).trim().trim_start_matches("tel:").to_owned(),
        "EMAIL" => unescape(value)
            .trim()
            .trim_start_matches("mailto:")
            .to_owned(),
        "GEO" => {
            let v = value.trim().trim_start_matches("geo:");
            v.replacen(';', ",", 1)
        }
        "FN" | "NOTE" | "TITLE" | "ROLE" | "LABEL" | "MAILER" | "UID" => unescape(value),
        _ => chat_value.unwrap_or_else(|| value.to_owned()),
    };
    let head = std::iter::once(format!("{prefix}{name}"))
        .chain(written.iter().cloned())
        .collect::<Vec<_>>()
        .join(";");
    write_value(&head, &text, out);
    // RFC 6350 §6.3.1's formatted address is 2.1's own LABEL line.
    if name == "ADR"
        && let Some(label) = param("LABEL")
    {
        let label = label
            .replace("^n", "\n")
            .replace("^N", "\n")
            .replace("^'", "\"")
            .replace("^^", "^")
            .replace("\\n", "\n");
        if !label.trim().is_empty() {
            let types: Vec<&String> = written.iter().filter(|w| !w.contains('=')).collect();
            let head = std::iter::once(format!("{prefix}LABEL"))
                .chain(types.into_iter().cloned())
                .collect::<Vec<_>>()
                .join(";");
            write_value(&head, &label, out);
        }
    }
}

/// An AGENT (RFC 2426 §3.5.4): its card, escaped in the value, written
/// as 2.1 nests it (§2.6.4: `AGENT:` and the card on the lines after), or
/// its address.
fn write_agent(
    prefix: &str,
    value_type: Option<&str>,
    value: &str,
    depth: usize,
    out: &mut String,
) {
    if value_type.is_some_and(|v| v.eq_ignore_ascii_case("uri") || v.eq_ignore_ascii_case("url")) {
        write_value(&format!("{prefix}AGENT;VALUE=URL"), value.trim(), out);
        return;
    }
    let inner = unescape(value);
    let is_card = inner
        .trim_start()
        .get(..11)
        .is_some_and(|b| b.eq_ignore_ascii_case("BEGIN:VCARD"));
    if !is_card {
        write_value(&format!("{prefix}AGENT"), &inner, out);
        return;
    }
    if depth >= MAX_AGENT_DEPTH {
        return;
    }
    out.push_str(prefix);
    out.push_str("AGENT:\r\n");
    let nested = from_v3_at(&inner, depth + 1);
    // One card only, and whole: a value holding more, or less, mustn't end
    // the person's card early.
    let mut cards = 0usize;
    let mut open = false;
    for line in nested.split_inclusive("\r\n") {
        let marker = line.trim_end();
        if marker.eq_ignore_ascii_case("BEGIN:VCARD") {
            if open || cards > 0 {
                break;
            }
            open = true;
        } else if marker.eq_ignore_ascii_case("END:VCARD") {
            if !open {
                break;
            }
            open = false;
            cards += 1;
        } else if !open {
            break;
        }
        out.push_str(line);
    }
    if open {
        out.push_str("END:VCARD\r\n");
    }
}

/// A picture, sound or key: base64 data folded under its head and ended
/// by a blank line (§2.1.3), or an address.
fn write_binary(
    prefix: &str,
    name: &str,
    params: &[(String, String)],
    value: &str,
    out: &mut String,
) {
    let param = |key: &str| {
        params
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    };
    let value = value.trim();
    let encoding = param("ENCODING").unwrap_or_default().to_ascii_uppercase();
    let (format, data) = if matches!(encoding.as_str(), "B" | "BASE64") {
        (param("TYPE").or(param("MEDIATYPE")), Some(value))
    } else if let Some((head, data)) = value
        .strip_prefix("data:")
        .and_then(|d| d.split_once(";base64,"))
    {
        (Some(head.split(';').next().unwrap_or(head)), Some(data))
    } else {
        (param("TYPE").or(param("MEDIATYPE")), None)
    };
    let format = format.and_then(|f| f.split(',').find_map(format_name));
    let mut head = format!("{prefix}{name}");
    match data {
        Some(data) => {
            head.push_str(";ENCODING=BASE64");
            if let Some(f) = &format {
                head.push(';');
                head.push_str(f);
            }
            head.push(':');
            // Only base64's alphabet, so the lines are ASCII to cut anywhere.
            let data: String = data
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='))
                .collect();
            let first = LINE.saturating_sub(head.len()).max(1).min(data.len());
            out.push_str(&head);
            out.push_str(&data[..first]);
            out.push_str("\r\n");
            for chunk in data.as_bytes()[first..].chunks(LINE - 1) {
                out.push(' ');
                out.push_str(std::str::from_utf8(chunk).unwrap_or_default());
                out.push_str("\r\n");
            }
            out.push_str("\r\n");
        }
        None => {
            head.push_str(";VALUE=URL");
            if let Some(f) = &format {
                head.push(';');
                head.push_str(f);
            }
            write_value(&head, value, out);
        }
    }
}

/// `head:text` as one line where it is ASCII and fits; else
/// quoted-printable (in UTF-8 where it isn't ASCII) with soft breaks.
fn write_value(head: &str, text: &str, out: &mut String) {
    let ascii = text.bytes().all(|b| (b' '..=b'~').contains(&b));
    if ascii && head.len() + 1 + text.len() <= LINE && !text.ends_with([' ', '\t']) {
        out.push_str(head);
        out.push(':');
        out.push_str(text);
        out.push_str("\r\n");
        return;
    }
    let mut line = String::from(head);
    if !text.is_ascii() {
        line.push_str(";CHARSET=UTF-8");
    }
    line.push_str(";ENCODING=QUOTED-PRINTABLE:");
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let bytes = text.as_bytes();
    out.reserve(line.len() + bytes.len() * 3 + bytes.len() / 24 + 2);
    out.push_str(&line);
    let mut width = line.len();
    for (i, &b) in bytes.iter().enumerate() {
        let last = i + 1 == bytes.len();
        let mut token = [0u8; 6];
        let n = match b {
            b'\n' => {
                token.copy_from_slice(b"=0D=0A");
                6
            }
            b' ' | b'\t' if !last => {
                token[0] = b;
                1
            }
            b'!'..=b'~' if b != b'=' => {
                token[0] = b;
                1
            }
            _ => {
                token[..3].copy_from_slice(&[
                    b'=',
                    HEX[usize::from(b >> 4)],
                    HEX[usize::from(b & 15)],
                ]);
                3
            }
        };
        // Room for the soft break's `=` within the line.
        if width + n > LINE && width > 0 {
            out.push_str("=\r\n");
            width = 0;
        }
        width += n;
        out.push_str(std::str::from_utf8(&token[..n]).unwrap_or_default());
    }
    out.push_str("\r\n");
}

#[cfg(test)]
#[path = "vcard21_tests.rs"]
mod tests;
