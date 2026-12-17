//! vCalendar 1.0 (the Internet Mail Consortium's 1996 format: `.vcs`
//! files, `text/x-vcalendar` parts), as phones, Palm, Lotus Notes and
//! older Outlook write it, turned into iCalendar 2.0 so the rest of `ical`
//! reads it, and so what is saved to a calendar server is iCalendar.
//!
//! What differs from RFC 5545 and is turned: quoted-printable values with
//! soft line breaks and a CHARSET each; bare parameters (`;QUOTED-PRINTABLE`);
//! `;`-separated lists; the calendar's TZ and DAYLIGHT rules for times
//! without a Z; DCREATED; AALARM, DALARM and MALARM; ATTENDEE's ROLE,
//! STATUS, EXPECT and RSVP; TRANSP as a number; and the RRULE grammar of
//! §3.2 (`W1 MO TH #10`, `MP1 1+ 2- FR`, `MD1 1 LD`, `YM1 6 7`, `YD3 1 100`,
//! `D2 0800 1200 19971224T000000Z`). A file may mix VCALENDARs of both
//! versions; each is read by its own.
use chrono::{Duration, NaiveDate, NaiveDateTime, NaiveTime, Offset, TimeZone, Timelike};
use encoding_rs::Encoding;
use sha2::Digest;

/// DAYLIGHT rules kept per calendar; more add nothing a file of today's
/// events needs, and each is checked against every time zone.
const MAX_DAYLIGHT: usize = 64;
/// Words of an RRULE read; a real one has a dozen.
const MAX_RULE_TOKENS: usize = 400;
/// Times in one EXDATE or RDATE.
const MAX_LIST: usize = 1_000;
/// Reminders (AALARM, DALARM, MALARM) per event or task.
const MAX_ALARMS: usize = 16;
/// A sound sent inside an AALARM, base64 as written: past this it's
/// left out (the reminder still sounds, with the app's own sound).
const MAX_INLINE_SOUND: usize = 1 << 20;
/// A reminder's repeats (its third part).
const MAX_ALARM_REPEAT: u32 = 100;
/// Times of a rule with both a count and an end date walked to see
/// which it reaches first.
const MAX_COUNT_WALK: usize = 100_000;
/// The length of a date or time value read; longer isn't one.
const MAX_TIME_LEN: usize = 32;

/// Whether `text` holds a vCalendar 1.0 object: a VCALENDAR that says
/// VERSION:1.0 before any component.
pub fn is_vcal(text: &str) -> bool {
    is_vcal_bytes(text.as_bytes())
}

/// `is_vcal` for a file's or a MIME part's bytes, UTF-16 too.
pub fn is_vcal_bytes(bytes: &[u8]) -> bool {
    if let Some(text) = utf16(bytes) {
        return is_vcal(&text);
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let lines: Vec<&[u8]> = bytes.split(|&b| b == b'\n').collect();
    blocks(&lines).iter().any(|b| b.version_one)
}

/// A top-level VCALENDAR of a text: its lines (BEGIN and END included)
/// and whether it is vCalendar 1.0.
#[derive(Debug, PartialEq, Eq)]
struct Block {
    start: usize,
    end: usize,
    version_one: bool,
}

/// The top-level VCALENDARs of `lines`. A file may hold several, of both
/// versions; each is read by its own VERSION, the first one it gives
/// before any component (one after is a component's, or a mistake).
fn blocks<L: AsRef<[u8]>>(lines: &[L]) -> Vec<Block> {
    let mut out = Vec::new();
    let mut depth = 0usize;
    // The block being read: where it starts, whether its header is still
    // being read, and its version once given.
    let mut current: Option<(usize, bool, Option<bool>)> = None;
    for (i, line) in lines.iter().enumerate() {
        let line = line.as_ref().trim_ascii();
        if starts_with_ci(line, b"BEGIN:") {
            if depth == 0 {
                if line[6..].trim_ascii().eq_ignore_ascii_case(b"VCALENDAR") {
                    current = Some((i, true, None));
                    depth = 1;
                }
                continue;
            }
            if let Some(c) = current.as_mut() {
                c.1 = false;
            }
            depth += 1;
        } else if starts_with_ci(line, b"END:") {
            if depth == 0 {
                continue;
            }
            depth -= 1;
            if depth == 0
                && let Some((start, _, version)) = current.take()
            {
                out.push(Block {
                    start,
                    end: i,
                    version_one: version == Some(true),
                });
            }
        } else if depth == 1
            && let Some((_, true, version @ None)) = current.as_mut()
            && starts_with_ci(line, b"VERSION")
            && matches!(line.get(7), Some(b':' | b';'))
            && let Some(colon) = head_end(line)
        {
            *version = Some(line[colon + 1..].trim_ascii() == b"1.0");
        }
    }
    // One cut short (no END:VCALENDAR) is read to the end.
    if let Some((start, _, version)) = current {
        out.push(Block {
            start,
            end: lines.len().saturating_sub(1),
            version_one: version == Some(true),
        });
    }
    out
}

/// A text read already (its values in UTF-8, as a String has them) with
/// its vCalendar 1.0 objects as iCalendar 2.0, its iCalendar ones as
/// they were.
pub fn from_text(text: &str) -> String {
    convert(text.as_bytes(), None, true)
}

/// A file's or MIME part's bytes as iCalendar 2.0: its vCalendar 1.0
/// objects turned, its iCalendar ones kept. A vCalendar value is read in
/// the CHARSET it names, else in `charset` (its MIME part's), else as
/// UTF-8 where it is that, else as Windows-1252.
pub fn to_icalendar(bytes: &[u8], charset: Option<&str>) -> String {
    if let Some(text) = utf16(bytes) {
        return from_text(&text);
    }
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let container = charset.and_then(|c| Encoding::for_label(c.trim().as_bytes()));
    convert(bytes, container, false)
}

fn utf16(bytes: &[u8]) -> Option<String> {
    let encoding = if bytes.starts_with(b"\xFF\xFE") {
        encoding_rs::UTF_16LE
    } else if bytes.starts_with(b"\xFE\xFF") {
        encoding_rs::UTF_16BE
    } else {
        return None;
    };
    Some(encoding.decode(bytes).0.into_owned())
}

fn starts_with_ci(line: &[u8], prefix: &[u8]) -> bool {
    line.len() >= prefix.len() && line[..prefix.len()].eq_ignore_ascii_case(prefix)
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

/// Logical lines: a line starting with a space or tab continues the one
/// before (that one character dropped, as RFC 5545 unfolds), and a
/// quoted-printable value ending in `=` (a soft break) goes on in the
/// next. Whether a line is quoted-printable is decided once its head is
/// whole, so a long soft-broken value isn't searched again for each piece.
fn unfold(bytes: &[u8]) -> Vec<Vec<u8>> {
    let mut lines: Vec<Vec<u8>> = Vec::new();
    // The last line's head: unknown until its `:` is seen, then whether
    // it says quoted-printable.
    let mut qp: Option<bool> = None;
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
            continue;
        } else {
            lines.push(raw.to_vec());
            qp = None;
        }
        let Some(last) = lines.last() else { continue };
        if qp.is_none()
            && let Some(end) = head_end(last)
        {
            let head = &last[..end];
            qp = Some(
                head.windows(16)
                    .any(|w| w.eq_ignore_ascii_case(b"QUOTED-PRINTABLE"))
                    || head
                        .split(|&b| b == b';')
                        .skip(1)
                        .any(|p| p.trim_ascii().eq_ignore_ascii_case(b"ENCODING=Q")),
            );
        }
        soft = qp == Some(true) && last.ends_with(b"=");
    }
    lines
}

/// A property: its name (uppercase, without a group), parameters
/// (uppercase names; bare ones given the name vCalendar implies) and its
/// value decoded to text.
#[derive(Clone, Debug, Default)]
struct Prop {
    name: String,
    params: Vec<(String, String)>,
    value: String,
}

impl Prop {
    fn param(&self, key: &str) -> Option<&str> {
        self.params
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

/// The properties whose values are text, where a BASE64 encoding is of
/// the text rather than of a file.
const TEXT: &[&str] = &[
    "SUMMARY",
    "DESCRIPTION",
    "LOCATION",
    "COMMENT",
    "CATEGORIES",
];

fn read_prop(line: &[u8], container: Option<&'static Encoding>, utf8: bool) -> Option<Prop> {
    let end = head_end(line)?;
    let head = String::from_utf8_lossy(&line[..end]);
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
    let mut parts = parts.into_iter();
    let full = parts.next()?.trim();
    let name = full.rsplit('.').next().unwrap_or(full).to_ascii_uppercase();
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return None;
    }
    let params: Vec<(String, String)> = parts
        .filter(|p| !p.trim().is_empty())
        .map(|p| match p.split_once('=') {
            Some((k, v)) => (
                k.trim().to_ascii_uppercase(),
                v.trim().trim_matches('"').to_owned(),
            ),
            None => bare_param(p),
        })
        .collect();
    let mut prop = Prop {
        name,
        params,
        value: String::new(),
    };
    prop.value = decode_value(&line[end + 1..], &prop, container, utf8);
    Some(prop)
}

/// A parameter written without a name (`;QUOTED-PRINTABLE`, `;WAVE`), as
/// vCalendar 1.0 §2.1.3 allows: the parameter its value belongs to.
fn bare_param(p: &str) -> (String, String) {
    let value = p.trim().trim_matches('"').to_ascii_uppercase();
    let key = match value.as_str() {
        "QUOTED-PRINTABLE" | "BASE64" | "8BIT" | "7BIT" => "ENCODING",
        "INLINE" | "URL" | "CONTENT-ID" | "CID" => "VALUE",
        _ => "TYPE",
    };
    (key.to_owned(), value)
}

fn decode_value(
    raw: &[u8],
    prop: &Prop,
    container: Option<&'static Encoding>,
    utf8: bool,
) -> String {
    let encoding = prop
        .param("ENCODING")
        .unwrap_or_default()
        .to_ascii_uppercase();
    let transfer: Option<Vec<u8>> = match encoding.as_str() {
        "QUOTED-PRINTABLE" | "Q" => Some(quoted_printable(raw)),
        "BASE64" | "B" if TEXT.contains(&prop.name.as_str()) => {
            use base64::Engine;
            let clean: Vec<u8> = raw
                .iter()
                .copied()
                .filter(|b| !b.is_ascii_whitespace())
                .collect();
            base64::engine::general_purpose::STANDARD
                .decode(&clean)
                .ok()
        }
        _ => None,
    };
    let charset = prop
        .param("CHARSET")
        .and_then(|c| Encoding::for_label(c.as_bytes()));
    match &transfer {
        Some(b) => text_of(b, charset.or(container), false),
        // Read from a String: already UTF-8, whatever CHARSET says.
        None => text_of(raw, charset.or(container), utf8),
    }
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

/// A text value with vCalendar's escapes undone: `\;` (§2.1.3), and the
/// `\,`, `\\` and `\n` some writers add. Another backslash is a backslash
/// (a Windows path in a place). Line breaks become `\n`.
fn unescape(value: &str) -> String {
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

/// A compound value (`;`-separated, `\;` inside a part) as its parts,
/// each unescaped.
fn parts(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                current.push(c);
                current.extend(chars.next());
            }
            ';' => out.push(unescape(std::mem::take(&mut current).trim())),
            c => current.push(c),
        }
    }
    out.push(unescape(current.trim()));
    out
}

/// A date or time as written: a date, a time in UTC (a trailing Z), or a
/// local one (in the calendar's TZ where it has one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum When {
    Date(NaiveDate),
    Utc(NaiveDateTime),
    Local(NaiveDateTime),
}

impl When {
    fn date(self) -> NaiveDate {
        match self {
            Self::Date(d) => d,
            Self::Utc(t) | Self::Local(t) => t.date(),
        }
    }
}

const STAMP: &str = "%Y%m%dT%H%M%S";

/// ISO 8601 in its basic or extended form (`19960415T133000Z`,
/// `1996-04-15T13:30:00`, `19960415`), seconds optional.
fn when(value: &str) -> Option<When> {
    let value = value.trim();
    if value.is_empty() || value.len() > MAX_TIME_LEN {
        return None;
    }
    let mut basic: String = value.chars().filter(|c| !matches!(c, '-' | ':')).collect();
    let utc = basic.ends_with(['Z', 'z']);
    if utc {
        basic.pop();
    }
    // Fractions of a second: dropped.
    if let Some(dot) = basic.find(['.', ',']) {
        basic.truncate(dot);
    }
    if !basic.contains(['T', 't']) {
        return NaiveDate::parse_from_str(&basic, "%Y%m%d")
            .ok()
            .map(When::Date);
    }
    let basic = basic.to_ascii_uppercase();
    let t = NaiveDateTime::parse_from_str(&basic, STAMP)
        .or_else(|_| NaiveDateTime::parse_from_str(&basic, "%Y%m%dT%H%M"))
        .ok()?;
    Some(if utc { When::Utc(t) } else { When::Local(t) })
}

/// A UTC offset as TZ and DAYLIGHT write it (`-05`, `-0500`, `+05:30`,
/// `-5`), in seconds east of UTC.
fn offset(value: &str) -> Option<i32> {
    let value = value.trim();
    let (sign, rest) = match value.as_bytes().first()? {
        b'-' => (-1, &value[1..]),
        b'+' => (1, &value[1..]),
        _ => (1, value),
    };
    let digits: String = rest.chars().filter(|c| *c != ':').collect();
    if digits.is_empty() || digits.len() > 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (h, m) = if rest.contains(':') {
        let (h, m) = rest.split_once(':')?;
        (h.parse::<i32>().ok()?, m.parse::<i32>().ok()?)
    } else if digits.len() <= 2 {
        (digits.parse().ok()?, 0)
    } else {
        let split = digits.len() - 2;
        (digits[..split].parse().ok()?, digits[split..].parse().ok()?)
    };
    (h <= 14 && m < 60).then_some(sign * (h * 3600 + m * 60))
}

/// A calendar's TZ and DAYLIGHT: what its local times mean.
#[derive(Clone, Debug, Default)]
struct Zone {
    /// TZ: the standard offset, seconds east of UTC.
    standard: Option<i32>,
    /// DAYLIGHT:TRUE rules: the offset from one local time to another.
    daylight: Vec<(i32, NaiveDateTime, NaiveDateTime)>,
    /// The time zone keeping those rules, so a repeat keeps its local
    /// time across daylight saving changes after them too.
    iana: Option<chrono_tz::Tz>,
}

impl Zone {
    fn read(props: &[Prop]) -> Self {
        let mut zone = Zone {
            standard: props
                .iter()
                .find(|p| p.name == "TZ")
                .and_then(|p| offset(&p.value)),
            ..Default::default()
        };
        let standard = zone.standard.unwrap_or(0);
        // A DAYLIGHT bound in UTC (a Z) is put in standard time, as the
        // local ones are.
        let local = |w: When| match w {
            When::Date(d) => d.and_time(NaiveTime::MIN),
            When::Local(t) => t,
            When::Utc(t) => t + Duration::seconds(standard.into()),
        };
        for p in props.iter().filter(|p| p.name == "DAYLIGHT") {
            if zone.daylight.len() >= MAX_DAYLIGHT {
                break;
            }
            let fields: Vec<&str> = p.value.split(';').map(str::trim).collect();
            if !fields
                .first()
                .is_some_and(|f| f.eq_ignore_ascii_case("TRUE"))
            {
                continue;
            }
            if let (Some(dst), Some(from), Some(to)) = (
                fields.get(1).and_then(|v| offset(v)),
                fields.get(2).and_then(|v| when(v)),
                fields.get(3).and_then(|v| when(v)),
            ) && local(from) < local(to)
            {
                zone.daylight.push((dst, local(from), local(to)));
            }
        }
        if let Some(standard) = zone.standard {
            zone.iana = matching_zone(standard, &zone.daylight);
        }
        zone
    }

    /// A local time in UTC, by the calendar's rules; `None` without TZ.
    fn to_utc(&self, local: NaiveDateTime) -> Option<NaiveDateTime> {
        if let Some(z) = self.iana {
            return z
                .from_local_datetime(&local)
                .earliest()
                .map(|t| t.naive_utc());
        }
        let standard = self.standard?;
        let offset = self
            .daylight
            .iter()
            .find(|(_, from, to)| *from <= local && local < *to)
            .map_or(standard, |r| r.0);
        Some(local - Duration::seconds(offset.into()))
    }

    /// A time in UTC: by the calendar's rules, or (a floating time, a
    /// date's midnight) in the reader's zone, as `ical::parse_time` reads
    /// floating times.
    fn utc(&self, w: When) -> Option<NaiveDateTime> {
        let local = match w {
            When::Utc(t) => return Some(t),
            When::Local(t) => t,
            When::Date(d) => d.and_time(NaiveTime::MIN),
        };
        self.to_utc(local).or_else(|| {
            chrono::Local
                .from_local_datetime(&local)
                .earliest()
                .map(|t| t.naive_utc())
        })
    }

    /// A time as the reader's wall clock would show it in floating terms:
    /// local and date times as written, UTC ones in the calendar's zone
    /// or the reader's.
    fn wall(&self, w: When) -> NaiveDateTime {
        match w {
            When::Date(d) => d.and_time(NaiveTime::MIN),
            When::Local(t) => t,
            When::Utc(t) => match (self.iana, self.standard) {
                (Some(z), _) => z.from_utc_datetime(&t).naive_local(),
                (None, Some(s)) => t + Duration::seconds(s.into()),
                (None, None) => chrono::Local.from_utc_datetime(&t).naive_local(),
            },
        }
    }

    /// Whether local times are floating (no TZ to put them in UTC).
    fn floating(&self) -> bool {
        self.standard.is_none()
    }

    /// A content line for a time property: a date, a time in UTC, in the
    /// zone matched, or floating where the calendar has no TZ.
    fn line(&self, name: &str, w: When) -> String {
        match w {
            When::Date(d) => format!("{name};VALUE=DATE:{}", d.format("%Y%m%d")),
            When::Utc(t) => format!("{name}:{}Z", t.format(STAMP)),
            When::Local(t) => match (self.iana, self.to_utc(t)) {
                (Some(z), _) => format!("{name};TZID={}:{}", z.name(), t.format(STAMP)),
                (None, Some(u)) => format!("{name}:{}Z", u.format(STAMP)),
                (None, None) => format!("{name}:{}", t.format(STAMP)),
            },
        }
    }

    /// A content line for a property that is always in UTC (CREATED,
    /// LAST-MODIFIED, COMPLETED, DTSTAMP).
    fn utc_line(&self, name: &str, w: When) -> Option<String> {
        self.utc(w).map(|t| format!("{name}:{}Z", t.format(STAMP)))
    }
}

/// The reader's time zone, as the system names it.
fn reader_zone() -> Option<chrono_tz::Tz> {
    std::env::var("TZ")
        .ok()
        .and_then(|z| z.trim_start_matches(':').parse().ok())
        .or_else(|| iana_time_zone::get_timezone().ok()?.parse().ok())
}

/// The time zone whose offsets are `standard` outside every DAYLIGHT rule
/// and the rule's within it (a day either side of each change), the
/// reader's own first, then a region's (not `Etc/`, `US/`…). `None` where
/// there are no rules (a TZ alone is a fixed offset for the file's dates)
/// or no zone keeps them.
fn matching_zone(
    standard: i32,
    rules: &[(i32, NaiveDateTime, NaiveDateTime)],
) -> Option<chrono_tz::Tz> {
    if rules.is_empty() {
        return None;
    }
    let day = Duration::days(1);
    let fits = |z: &chrono_tz::Tz| {
        let at = |local: NaiveDateTime, assumed: i32| {
            let utc = local - Duration::seconds(assumed.into());
            z.offset_from_utc_datetime(&utc).fix().local_minus_utc() == assumed
        };
        rules.iter().all(|&(dst, from, to)| {
            at(from - day, standard)
                && at(from + day, dst)
                && at(to - day, dst)
                && at(to + day, standard)
        })
    };
    const REGIONS: &[&str] = &[
        "Africa/",
        "America/",
        "Antarctica/",
        "Asia/",
        "Atlantic/",
        "Australia/",
        "Europe/",
        "Indian/",
        "Pacific/",
    ];
    reader_zone().filter(fits).or_else(|| {
        chrono_tz::TZ_VARIANTS
            .iter()
            .filter(|z| REGIONS.iter().any(|r| z.name().starts_with(r)))
            .find(|z| fits(z))
            .copied()
    })
}

/// Each VCALENDAR in turn: vCalendar 1.0 as iCalendar 2.0, iCalendar
/// as it was (decoded as a whole value would be).
fn convert(bytes: &[u8], container: Option<&'static Encoding>, utf8: bool) -> String {
    let lines = unfold(bytes);
    let mut out: Vec<String> = Vec::new();
    for block in blocks(&lines) {
        let lines = &lines[block.start..=block.end];
        if block.version_one {
            let props: Vec<Prop> = lines
                .iter()
                .filter_map(|l| read_prop(l, container, utf8))
                .collect();
            let end = matching_end(&props, 0);
            calendar(
                &props[1.min(props.len())..end.max(1).min(props.len())],
                &mut out,
            );
        } else {
            out.extend(lines.iter().map(|l| text_of(l, container, utf8)));
        }
    }
    out.iter().map(|l| super::fold(l)).collect()
}

/// Bytes as text: already UTF-8 where read from a String, else in the
/// container's charset, else UTF-8 where they are that, else Windows-1252.
fn text_of(bytes: &[u8], container: Option<&'static Encoding>, utf8: bool) -> String {
    if utf8 {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    if let Some(e) = container {
        return e.decode_without_bom_handling(bytes).0.into_owned();
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),
    }
}

/// The index of the END matching the BEGIN at `begin` (or the last line
/// where it's missing).
fn matching_end(props: &[Prop], begin: usize) -> usize {
    let mut depth = 0usize;
    for (i, p) in props.iter().enumerate().skip(begin) {
        match p.name.as_str() {
            "BEGIN" => depth += 1,
            "END" => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return i;
                }
            }
            _ => {}
        }
    }
    props.len()
}

fn calendar(props: &[Prop], out: &mut Vec<String>) {
    // The calendar's own properties, wherever among its components.
    let mut own = Vec::new();
    let mut components = Vec::new();
    let mut i = 0;
    while i < props.len() {
        if props[i].name == "BEGIN" {
            let end = matching_end(props, i).min(props.len());
            components.push((
                props[i].value.trim().to_ascii_uppercase(),
                &props[i + 1..end.max(i + 1)],
            ));
            i = end + 1;
        } else {
            own.push(props[i].clone());
            i += 1;
        }
    }
    let zone = Zone::read(&own);
    out.push("BEGIN:VCALENDAR".into());
    out.push("VERSION:2.0".into());
    let prodid = own
        .iter()
        .find(|p| p.name == "PRODID")
        .map(|p| p.value.trim().to_owned())
        .filter(|p| !p.is_empty());
    out.push(format!(
        "PRODID:{}",
        prodid.unwrap_or_else(|| "-//Pinal Technologies//Picacho vCalendar 1.0//EN".into())
    ));
    if let Some(method) = own.iter().find(|p| p.name == "METHOD") {
        let method = method.value.trim().to_ascii_uppercase();
        if !method.is_empty()
            && method
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            out.push(format!("METHOD:{method}"));
        }
    }
    for (kind, props) in components {
        if kind == "VEVENT" || kind == "VTODO" {
            component(&kind, props, &zone, out);
        }
    }
    out.push("END:VCALENDAR".into());
}

fn truthy(value: &str) -> bool {
    matches!(
        value.trim().to_ascii_uppercase().as_str(),
        "1" | "TRUE" | "YES"
    )
}

/// The all-day flags other apps add to vCalendar 1.0, which has none.
const ALL_DAY_FLAGS: &[&str] = &[
    "X-FUNAMBOL-ALLDAY",
    "X-MICROSOFT-CDO-ALLDAYEVENT",
    "X-MICROSOFT-MSNCALENDAR-ALLDAYEVENT",
];

/// An event or task: its lines, in iCalendar.
fn component(kind: &str, props: &[Prop], zone: &Zone, out: &mut Vec<String>) {
    // A component inside it (none in vCalendar 1.0) isn't its.
    let mut own = Vec::new();
    let mut i = 0;
    while i < props.len() {
        if props[i].name == "BEGIN" {
            i = matching_end(props, i) + 1;
        } else {
            own.push(&props[i]);
            i += 1;
        }
    }
    let get = |name: &str| own.iter().find(|p| p.name == name).copied();
    let time = |name: &str| get(name).and_then(|p| when(&p.value));
    let todo = kind == "VTODO";
    let start = time("DTSTART");
    let end = if todo { time("DUE") } else { time("DTEND") };
    let flagged = own
        .iter()
        .any(|p| ALL_DAY_FLAGS.contains(&p.name.as_str()) && truthy(&p.value));
    // vCalendar has no dates of their own: a whole day is a date, a flag,
    // or midnight to 23:59 as Nokia, Palm and Outlook write it.
    let all_day = !todo
        && match start {
            Some(When::Date(_)) => true,
            Some(When::Local(s)) => {
                flagged
                    || (s.time() == NaiveTime::MIN
                        && matches!(end, Some(When::Local(e)) if e.hour() == 23 && e.minute() == 59))
            }
            Some(When::Utc(_)) => flagged,
            None => false,
        };
    let mut lines = vec![format!("BEGIN:{kind}")];
    let uid = get("UID")
        .map(|p| p.value.trim().to_owned())
        .filter(|u| !u.is_empty())
        .unwrap_or_else(|| stable_uid(&own));
    lines.push(format!("UID:{uid}"));
    let stamp = ["DTSTAMP", "LAST-MODIFIED", "DCREATED", "CREATED"]
        .iter()
        .find_map(|n| time(n))
        .and_then(|w| zone.utc_line("DTSTAMP", w))
        .unwrap_or_else(|| format!("DTSTAMP:{}", super::stamp(chrono::Utc::now().timestamp())));
    lines.push(stamp);
    if all_day && let Some(s) = start {
        let first = s.date();
        lines.push(zone.line("DTSTART", When::Date(first)));
        if let Some(e) = end {
            // vCalendar's end is the last day (a date, or 23:59 on it);
            // iCalendar's the day after.
            let last = match e {
                When::Date(d) => d.succ_opt(),
                When::Utc(t) | When::Local(t) if t.time() != NaiveTime::MIN => t.date().succ_opt(),
                _ => Some(e.date()),
            }
            .filter(|d| *d > first)
            .or_else(|| first.succ_opt());
            if let Some(d) = last {
                lines.push(zone.line("DTEND", When::Date(d)));
            }
        }
    } else {
        if let Some(s) = start {
            lines.push(zone.line("DTSTART", s));
        }
        if let Some(e) = end {
            lines.push(zone.line(if todo { "DUE" } else { "DTEND" }, e));
        }
    }
    let summary = get("SUMMARY")
        .map(|p| unescape(&p.value))
        .unwrap_or_default();
    let mut organizer = false;
    let mut alarms = 0;
    for p in &own {
        let name = p.name.as_str();
        match name {
            "BEGIN" | "END" | "UID" | "DTSTAMP" | "DTSTART" | "DTEND" | "DUE" | "VERSION"
            | "RNUM" | "PALARM" => {}
            _ if ALL_DAY_FLAGS.contains(&name) => {}
            "SUMMARY" | "DESCRIPTION" | "LOCATION" | "COMMENT" | "CONTACT" => {
                lines.push(format!(
                    "{name}{}:{}",
                    kept_params(p, &["LANGUAGE", "ALTREP"]),
                    super::escape(&unescape(&p.value))
                ));
            }
            "CATEGORIES" | "RESOURCES" => {
                let list: Vec<String> = p
                    .value
                    .split([';', ','])
                    .map(|c| super::escape(&unescape(c.trim())))
                    .filter(|c| !c.is_empty())
                    .take(MAX_LIST)
                    .collect();
                if !list.is_empty() {
                    lines.push(format!("{name}:{}", list.join(",")));
                }
            }
            "CLASS" => {
                let class = p.value.trim().to_ascii_uppercase();
                if is_token(&class) {
                    lines.push(format!("CLASS:{class}"));
                }
            }
            "DCREATED" | "CREATED" | "LAST-MODIFIED" | "COMPLETED" => {
                let out_name = if name == "DCREATED" { "CREATED" } else { name };
                if let Some(l) = when(&p.value).and_then(|w| zone.utc_line(out_name, w)) {
                    lines.push(l);
                }
            }
            "PRIORITY" => {
                if let Ok(n) = p.value.trim().parse::<u8>() {
                    lines.push(format!("PRIORITY:{}", n.min(9)));
                }
            }
            "SEQUENCE" => {
                if let Ok(n) = p.value.trim().parse::<u32>() {
                    lines.push(format!("SEQUENCE:{n}"));
                }
            }
            "PERCENT-COMPLETE" => {
                if let Ok(n) = p.value.trim().parse::<u8>() {
                    lines.push(format!("PERCENT-COMPLETE:{}", n.min(100)));
                }
            }
            "STATUS" => {
                if let Some(s) = status(&p.value, todo) {
                    lines.push(format!("STATUS:{s}"));
                }
            }
            "TRANSP" => {
                let t = match p.value.trim().to_ascii_uppercase().as_str() {
                    "0" | "OPAQUE" => Some("OPAQUE"),
                    "1" | "TRANSPARENT" => Some("TRANSPARENT"),
                    _ => None,
                };
                if let Some(t) = t {
                    lines.push(format!("TRANSP:{t}"));
                }
            }
            "URL" | "RELATED-TO" | "GEO" => {
                let v = p.value.trim();
                if !v.is_empty() {
                    let v = if name == "GEO" {
                        v.replace(',', ";")
                    } else {
                        v.to_owned()
                    };
                    lines.push(format!("{name}:{v}"));
                }
            }
            "ATTENDEE" | "ORGANIZER" => {
                if let Some((is_organizer, line)) = attendee(p, organizer) {
                    organizer |= is_organizer;
                    lines.push(line);
                }
            }
            "RRULE" | "EXRULE" => {
                let value = if p.value.to_ascii_uppercase().contains("FREQ=") {
                    Some(p.value.trim().to_owned())
                } else {
                    rule(&p.value, start, all_day, zone)
                };
                if let Some(v) = value {
                    lines.push(format!("{name}:{v}"));
                }
            }
            "EXDATE" | "RDATE" => {
                for w in p.value.split([';', ',']).take(MAX_LIST).filter_map(when) {
                    let w = if all_day { When::Date(w.date()) } else { w };
                    lines.push(zone.line(name, w));
                }
            }
            "AALARM" | "DALARM" | "MALARM" => {
                if alarms < MAX_ALARMS {
                    let anchor = match (start, end) {
                        (Some(s), _) => Some((s, false)),
                        (None, Some(e)) if todo => Some((e, true)),
                        _ => None,
                    };
                    let anchor = anchor.map(|(w, related_end)| {
                        (if all_day { When::Date(w.date()) } else { w }, related_end)
                    });
                    if let Some(block) = alarm(p, anchor, zone, &summary) {
                        alarms += 1;
                        lines.extend(block);
                    }
                }
            }
            "ATTACH" => {
                if let Some(l) = attach(p) {
                    lines.push(l);
                }
            }
            _ => lines.push(format!(
                "{name}{}:{}",
                kept_params(p, &[]),
                p.value.replace("\r\n", "\\n").replace(['\r', '\n'], "\\n")
            )),
        }
    }
    lines.push(format!("END:{kind}"));
    out.extend(lines);
}

fn is_token(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

/// A property's parameters to keep: vCalendar's encoding ones dropped,
/// and where `only` names some, only those.
fn kept_params(p: &Prop, only: &[&str]) -> String {
    let mut out = String::new();
    for (k, v) in &p.params {
        let vcal_only = matches!(k.as_str(), "ENCODING" | "CHARSET" | "TYPE")
            || (k == "VALUE"
                && matches!(
                    v.to_ascii_uppercase().as_str(),
                    "INLINE" | "URL" | "CONTENT-ID" | "CID"
                ));
        if vcal_only || !is_token(k) || (!only.is_empty() && !only.contains(&k.as_str())) {
            continue;
        }
        out.push_str(&format!(";{k}={}", super::param_value(v)));
    }
    out
}

/// A name for a component without a UID, the same each time it's read,
/// so an invitation answered or a file imported again finds it.
fn stable_uid(props: &[&Prop]) -> String {
    let mut hash = sha2::Sha256::new();
    for p in props {
        hash.update(p.name.as_bytes());
        hash.update([0]);
        hash.update(p.value.as_bytes());
        hash.update([0]);
    }
    let hex: String = hash.finalize()[..16]
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    format!("vcal-{hex}@picacho")
}

/// vCalendar's STATUS (§2.1.14: ACCEPTED, NEEDS ACTION, SENT, TENTATIVE,
/// CONFIRMED, DECLINED, COMPLETED, DELEGATED) as iCalendar's for an
/// event or a task.
fn status(value: &str, todo: bool) -> Option<&'static str> {
    let v = value.trim().to_ascii_uppercase().replace(' ', "-");
    Some(match (v.as_str(), todo) {
        ("TENTATIVE", false) => "TENTATIVE",
        ("CONFIRMED" | "ACCEPTED", false) => "CONFIRMED",
        ("CANCELLED" | "CANCELED", _) => "CANCELLED",
        ("COMPLETED", true) => "COMPLETED",
        ("IN-PROCESS", true) => "IN-PROCESS",
        ("DECLINED", true) => "CANCELLED",
        ("NEEDS-ACTION" | "SENT" | "ACCEPTED" | "CONFIRMED" | "TENTATIVE" | "DELEGATED", true) => {
            "NEEDS-ACTION"
        }
        _ => return None,
    })
}

/// An ATTENDEE (`ROLE=ORGANIZER;STATUS=CONFIRMED:Ana <ana@example.org>`)
/// as iCalendar's: the organizer (the first ROLE=ORGANIZER or OWNER, an
/// ORGANIZER line) as ORGANIZER, the rest as attendees with PARTSTAT,
/// ROLE and RSVP. `None` without an address.
fn attendee(p: &Prop, have_organizer: bool) -> Option<(bool, String)> {
    let value = p.value.trim();
    let (name, address) = match (value.rfind('<'), value.rfind('>')) {
        (Some(open), Some(close)) if open < close => (
            value[..open].trim().trim_matches('"').trim().to_owned(),
            value[open + 1..close].trim(),
        ),
        _ => (String::new(), value),
    };
    let address = address
        .get(..7)
        .filter(|s| s.eq_ignore_ascii_case("mailto:"))
        .map_or(address, |_| &address[7..])
        .trim();
    if address.is_empty() || address.contains(char::is_whitespace) {
        return None;
    }
    let name = p
        .param("CN")
        .map(str::to_owned)
        .filter(|n| !n.is_empty())
        .unwrap_or(name);
    let role = p.param("ROLE").unwrap_or_default().to_ascii_uppercase();
    let organizer = p.name == "ORGANIZER"
        || (!have_organizer && matches!(role.as_str(), "ORGANIZER" | "OWNER"));
    let mut line = String::from(if organizer { "ORGANIZER" } else { "ATTENDEE" });
    if !name.is_empty() {
        line.push_str(&format!(";CN={}", super::param_value(&name)));
    }
    if !organizer {
        let expect = p.param("EXPECT").unwrap_or_default().to_ascii_uppercase();
        let ical_role = match (expect.as_str(), role.as_str()) {
            ("FYI", _) => Some("NON-PARTICIPANT"),
            ("REQUEST", _) => Some("OPT-PARTICIPANT"),
            ("REQUIRE" | "IMMEDIATE", _) => Some("REQ-PARTICIPANT"),
            (_, r @ ("CHAIR" | "REQ-PARTICIPANT" | "OPT-PARTICIPANT" | "NON-PARTICIPANT")) => {
                Some(r)
            }
            _ => None,
        };
        if let Some(r) = ical_role {
            line.push_str(&format!(";ROLE={r}"));
        }
        let status = p
            .param("STATUS")
            .or_else(|| p.param("PARTSTAT"))
            .unwrap_or_default()
            .to_ascii_uppercase()
            .replace(' ', "-");
        let partstat = match status.as_str() {
            "ACCEPTED" | "CONFIRMED" => Some("ACCEPTED"),
            "DECLINED" => Some("DECLINED"),
            "TENTATIVE" => Some("TENTATIVE"),
            "DELEGATED" => Some("DELEGATED"),
            "COMPLETED" => Some("COMPLETED"),
            "IN-PROCESS" => Some("IN-PROCESS"),
            "NEEDS-ACTION" | "SENT" => Some("NEEDS-ACTION"),
            _ => None,
        };
        if let Some(s) = partstat {
            line.push_str(&format!(";PARTSTAT={s}"));
        }
        match p.param("RSVP").map(str::to_ascii_uppercase).as_deref() {
            Some("YES" | "TRUE") => line.push_str(";RSVP=TRUE"),
            Some("NO" | "FALSE") => line.push_str(";RSVP=FALSE"),
            _ => {}
        }
    }
    line.push_str(&format!(":mailto:{address}"));
    Some((organizer, line))
}

/// ATTACH: a link (VALUE=URL, a CONTENT-ID as `cid:`), or a file inline
/// (BASE64) as iCalendar's binary value. Other inline values are left out.
fn attach(p: &Prop) -> Option<String> {
    let value = p.value.trim();
    if value.is_empty() {
        return None;
    }
    let kind = p.param("VALUE").unwrap_or_default().to_ascii_uppercase();
    let encoding = p.param("ENCODING").unwrap_or_default().to_ascii_uppercase();
    if matches!(encoding.as_str(), "BASE64" | "B") {
        let data: String = value.chars().filter(|c| !c.is_whitespace()).collect();
        return Some(format!("ATTACH;ENCODING=BASE64;VALUE=BINARY:{data}"));
    }
    match kind.as_str() {
        "CONTENT-ID" | "CID" => Some(format!(
            "ATTACH:cid:{}",
            value.trim_start_matches("cid:").trim_matches(['<', '>'])
        )),
        "URL" => Some(format!("ATTACH:{value}")),
        _ if value.contains("://") || value.starts_with("cid:") => Some(format!("ATTACH:{value}")),
        _ => None,
    }
}

/// A reminder (AALARM, DALARM or MALARM: run time; snooze; repeats;
/// then the sound, the text, or the address and note) as a VALARM.
/// Its trigger is made relative to `anchor` (the start, or a task's due
/// time with RELATED=END), so it follows the event when it moves.
fn alarm(
    p: &Prop,
    anchor: Option<(When, bool)>,
    zone: &Zone,
    summary: &str,
) -> Option<Vec<String>> {
    let fields = parts(&p.value);
    let run = when(fields.first()?)?;
    let snooze = fields
        .get(1)
        .and_then(|v| super::parse_duration(v))
        .filter(|d| *d > 0);
    let repeat = fields
        .get(2)
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|n| *n > 0)
        .map(|n| n.min(MAX_ALARM_REPEAT));
    let field = |i: usize| fields.get(i).map(|s| s.trim()).filter(|s| !s.is_empty());
    let mut lines = vec!["BEGIN:VALARM".to_owned()];
    match p.name.as_str() {
        "AALARM" => {
            lines.push("ACTION:AUDIO".into());
            lines.extend(field(3).and_then(|sound| alarm_sound(p, sound)));
        }
        "DALARM" => {
            lines.push("ACTION:DISPLAY".into());
            let text = field(3).unwrap_or(summary);
            if !text.is_empty() {
                lines.push(format!("DESCRIPTION:{}", super::escape(text)));
            }
        }
        _ => {
            let address = field(3)?;
            let address = address
                .get(..7)
                .filter(|s| s.eq_ignore_ascii_case("mailto:"))
                .map_or(address, |_| &address[7..]);
            if address.contains(char::is_whitespace) {
                return None;
            }
            lines.push("ACTION:EMAIL".into());
            lines.push(format!("SUMMARY:{}", super::escape(summary)));
            lines.push(format!(
                "DESCRIPTION:{}",
                super::escape(field(4).unwrap_or(summary))
            ));
            lines.push(format!("ATTENDEE:mailto:{address}"));
        }
    }
    let trigger = match anchor {
        Some((at, related_end)) => {
            let after = match at {
                // Against a floating or all-day time, in wall-clock terms.
                When::Date(_) => (zone.wall(run) - zone.wall(at)).num_seconds(),
                When::Local(_) if zone.floating() => (zone.wall(run) - zone.wall(at)).num_seconds(),
                _ => (zone.utc(run)? - zone.utc(at)?).num_seconds(),
            };
            let related = if related_end { ";RELATED=END" } else { "" };
            format!("TRIGGER{related}:{}", super::trigger(-after))
        }
        None => format!("TRIGGER;VALUE=DATE-TIME:{}Z", zone.utc(run)?.format(STAMP)),
    };
    lines.insert(2, trigger);
    if let (Some(d), Some(n)) = (snooze, repeat) {
        lines.push(format!("REPEAT:{n}"));
        lines.push(format!("DURATION:{}", super::trigger(-d)));
    }
    lines.push("END:VALARM".into());
    Some(lines)
}

/// An AALARM's sound as ATTACH: a link (VALUE=URL), a part of the
/// message (VALUE=CONTENT-ID), or the sound itself (ENCODING=BASE64),
/// its TYPE (PCM, WAVE, AIFF or a media type) as FMTTYPE.
fn alarm_sound(p: &Prop, sound: &str) -> Option<String> {
    let kind = p.param("VALUE").unwrap_or_default().to_ascii_uppercase();
    let encoding = p.param("ENCODING").unwrap_or_default().to_ascii_uppercase();
    if matches!(kind.as_str(), "CONTENT-ID" | "CID") || sound.starts_with("cid:") {
        let id = sound.trim_start_matches("cid:").trim_matches(['<', '>']);
        return (!id.is_empty() && !id.contains(char::is_whitespace))
            .then(|| format!("ATTACH:cid:{id}"));
    }
    if kind == "URL" || sound.contains("://") {
        return (!sound.contains(char::is_whitespace)).then(|| format!("ATTACH:{sound}"));
    }
    if !matches!(encoding.as_str(), "BASE64" | "B") {
        return None;
    }
    let data: String = sound.chars().filter(|c| !c.is_whitespace()).collect();
    use base64::Engine;
    if data.is_empty()
        || data.len() > MAX_INLINE_SOUND
        || base64::engine::general_purpose::STANDARD
            .decode(&data)
            .is_err()
    {
        return None;
    }
    let media = match p.param("TYPE").map(str::to_ascii_lowercase).as_deref() {
        Some("wave" | "wav") => Some("audio/wav".to_owned()),
        Some("aiff") => Some("audio/aiff".to_owned()),
        Some("pcm") => Some("audio/basic".to_owned()),
        Some(m)
            if m.split_once('/')
                .is_some_and(|(a, b)| is_token(a) && is_token(&b.replace(['.', '+'], "-"))) =>
        {
            Some(m.to_owned())
        }
        _ => None,
    };
    let fmt = media.map(|m| format!(";FMTTYPE={m}")).unwrap_or_default();
    Some(format!("ATTACH{fmt};ENCODING=BASE64;VALUE=BINARY:{data}"))
}

fn weekday_code(day: chrono::Weekday) -> &'static str {
    use chrono::Weekday::*;
    match day {
        Mon => "MO",
        Tue => "TU",
        Wed => "WE",
        Thu => "TH",
        Fri => "FR",
        Sat => "SA",
        Sun => "SU",
    }
}

/// A number with vCalendar's sign after it (`1+`, `2-`) or before it, or
/// `LD` (the last day), within `1..=most`; negative counts from the end.
fn signed(token: &str, most: i32) -> Option<i32> {
    if token == "LD" {
        return Some(-1);
    }
    let (negative, digits) = if let Some(d) = token.strip_suffix('-').or(token.strip_prefix('-')) {
        (true, d)
    } else {
        (false, token.trim_end_matches('+').trim_start_matches('+'))
    };
    let n: i32 = digits.parse().ok()?;
    (1..=most)
        .contains(&n)
        .then_some(if negative { -n } else { n })
}

/// A vCalendar 1.0 RRULE (§3.2's grammar) as an RFC 5545 one. Without a
/// count (`#n`, `#0` for ever) or an end date it happens twice, as the
/// grammar's default says. With both, whichever it reaches first.
fn rule(text: &str, start: Option<When>, all_day: bool, zone: &Zone) -> Option<String> {
    let mut tokens = text.split_whitespace();
    let first = tokens.next()?.to_ascii_uppercase();
    let (kind, digits) = ["MP", "MD", "YM", "YD", "D", "W", "M"]
        .iter()
        .find_map(|k| {
            first
                .strip_prefix(k)
                .filter(|r| r.bytes().all(|b| b.is_ascii_digit()))
                .map(|r| (*k, r))
        })?;
    let interval: u32 = if digits.is_empty() {
        1
    } else {
        digits.parse::<u32>().ok()?.max(1)
    };
    let mut count: Option<u32> = None;
    let mut until: Option<When> = None;
    let mut days: Vec<(i32, chrono::Weekday)> = Vec::new();
    let mut numbers: Vec<i32> = Vec::new();
    let mut times: Vec<(u32, u32)> = Vec::new();
    // MP: the occurrences the weekdays after them take.
    let mut occurrences: Vec<i32> = Vec::new();
    let mut after_day = false;
    for token in tokens.take(MAX_RULE_TOKENS) {
        let token = token.to_ascii_uppercase();
        if let Some(n) = token.strip_prefix('#') {
            count = n.parse().ok();
            continue;
        }
        if token.len() >= 8 && token.as_bytes()[..8].iter().all(u8::is_ascii_digit) {
            until = when(&token);
            continue;
        }
        let day = super::weekday(token.trim_end_matches('$'));
        match kind {
            "D" if token.len() == 4 && token.bytes().all(|b| b.is_ascii_digit()) => {
                let (h, m): (u32, u32) = (token[..2].parse().ok()?, token[2..].parse().ok()?);
                if h < 24 && m < 60 {
                    times.push((h, m));
                }
            }
            "W" => days.extend(day.map(|d| (0, d))),
            "MP" => match day {
                Some(d) => {
                    after_day = true;
                    if occurrences.is_empty() {
                        days.push((0, d));
                    } else {
                        days.extend(occurrences.iter().map(|&n| (n, d)));
                    }
                }
                None => {
                    if let Some(n) = signed(&token, 5) {
                        if after_day {
                            occurrences.clear();
                            after_day = false;
                        }
                        occurrences.push(n);
                    }
                }
            },
            "MD" => numbers.extend(signed(&token, 31)),
            "YD" => numbers.extend(signed(&token, 366)),
            "YM" => numbers.extend(token.parse::<i32>().ok().filter(|m| (1..=12).contains(m))),
            _ => {}
        }
    }
    // MP without weekdays: the start's, in the week of the month it's in.
    if kind == "MP"
        && let Some(s) = start.map(When::date)
    {
        use chrono::Datelike;
        if !after_day && !occurrences.is_empty() {
            days.extend(occurrences.iter().map(|&n| (n, s.weekday())));
        }
        if days.is_empty() {
            days.push((((s.day() - 1) / 7 + 1) as i32, s.weekday()));
        }
    }
    let mut parts = vec![format!(
        "FREQ={}",
        match kind {
            "D" => "DAILY",
            "W" => "WEEKLY",
            "MP" | "MD" => "MONTHLY",
            "YM" | "YD" => "YEARLY",
            _ => "MINUTELY",
        }
    )];
    if interval > 1 {
        parts.push(format!("INTERVAL={interval}"));
    }
    let list = |v: Vec<String>| {
        let mut seen = Vec::new();
        for x in v {
            if !seen.contains(&x) {
                seen.push(x);
            }
        }
        seen.join(",")
    };
    if !days.is_empty() {
        parts.push(format!(
            "BYDAY={}",
            list(
                days.iter()
                    .map(|(n, d)| match n {
                        0 => weekday_code(*d).to_owned(),
                        n => format!("{n}{}", weekday_code(*d)),
                    })
                    .collect()
            )
        ));
    }
    if !numbers.is_empty() {
        let key = match kind {
            "MD" => "BYMONTHDAY",
            "YD" => "BYYEARDAY",
            _ => "BYMONTH",
        };
        parts.push(format!(
            "{key}={}",
            list(numbers.iter().map(i32::to_string).collect())
        ));
    }
    // A day's times as BYHOUR and BYMINUTE: every hour with every minute,
    // and where that grid has times not asked for, BYSETPOS picking those
    // asked for out of each day's grid (in time order).
    if !times.is_empty() {
        times.sort_unstable();
        times.dedup();
        let mut hours: Vec<u32> = times.iter().map(|t| t.0).collect();
        let mut minutes: Vec<u32> = times.iter().map(|t| t.1).collect();
        hours.dedup();
        minutes.sort_unstable();
        minutes.dedup();
        parts.push(format!(
            "BYHOUR={}",
            list(hours.iter().map(u32::to_string).collect())
        ));
        parts.push(format!(
            "BYMINUTE={}",
            list(minutes.iter().map(u32::to_string).collect())
        ));
        if hours.len() * minutes.len() != times.len() {
            let position = |(h, m): &(u32, u32)| {
                let hi = hours.iter().position(|x| x == h).unwrap_or_default();
                let mi = minutes.iter().position(|x| x == m).unwrap_or_default();
                hi * minutes.len() + mi + 1
            };
            parts.push(format!(
                "BYSETPOS={}",
                list(times.iter().map(|t| position(t).to_string()).collect())
            ));
        }
    }
    let base = parts.join(";");
    // RFC 5545 takes a count or an end, not both: the one reached first.
    let forever = count == Some(0);
    let count = count.filter(|&n| n > 0);
    let until = until
        .filter(|&u| count.is_none_or(|n| !count_ends_first(&base, n, start, u, all_day, zone)));
    match (
        until.and_then(|u| until_value(u, start, all_day, zone)),
        count,
    ) {
        (Some(u), _) => parts.push(format!("UNTIL={u}")),
        (None, Some(n)) => parts.push(format!("COUNT={n}")),
        // `#0`: for ever.
        (None, None) if forever => {}
        (None, None) => parts.push("COUNT=2".into()),
    }
    Some(parts.join(";"))
}

/// Whether `rule` (without an end) happens `count` times before `until`,
/// walking at most `MAX_COUNT_WALK` of its times: a count past that ends
/// later than any end date worth keeping, so the end date is.
fn count_ends_first(
    rule: &str,
    count: u32,
    start: Option<When>,
    until: When,
    all_day: bool,
    zone: &Zone,
) -> bool {
    let Some(start) = start else { return false };
    let day_end = |w: When| match w {
        When::Date(d) => d.and_hms_opt(23, 59, 59).map(When::Local),
        other => Some(other),
    };
    let (dtstart, limit) = if all_day || matches!(start, When::Date(_)) {
        let first = start.date().and_time(NaiveTime::MIN).and_utc();
        let Some(last) = until.date().and_hms_opt(23, 59, 59) else {
            return false;
        };
        (
            first.with_timezone(&rrule::Tz::UTC),
            last.and_utc().timestamp(),
        )
    } else {
        let Some(limit) = day_end(until).and_then(|u| zone.utc(u)) else {
            return false;
        };
        let dtstart = match (start, zone.iana) {
            (When::Local(t), Some(z)) => rrule::Tz::from(z).from_local_datetime(&t).earliest(),
            (When::Local(t), None) if zone.floating() => {
                rrule::Tz::LOCAL.from_local_datetime(&t).earliest()
            }
            _ => zone
                .utc(start)
                .map(|t| t.and_utc().with_timezone(&rrule::Tz::UTC)),
        };
        let Some(dtstart) = dtstart else { return false };
        (dtstart, limit.and_utc().timestamp())
    };
    let Ok(parsed) = format!("{rule};COUNT={count}").parse::<rrule::RRule<rrule::Unvalidated>>()
    else {
        return false;
    };
    let Ok(valid) = parsed.validate(dtstart) else {
        return false;
    };
    if count as usize > MAX_COUNT_WALK {
        return false;
    }
    rrule::RRuleSet::new(dtstart)
        .rrule(valid)
        .limit()
        .into_iter()
        .take(count as usize)
        .all(|t| t.timestamp() <= limit)
}

/// An RRULE's end as UNTIL must be (RFC 5545 §3.3.10): a date for an
/// all-day start, floating for a floating one, else UTC. An end given as
/// a date lasts to the end of that day.
fn until_value(end: When, start: Option<When>, all_day: bool, zone: &Zone) -> Option<String> {
    if all_day || matches!(start, Some(When::Date(_))) {
        // The date as written: writers put a whole day's end at midnight
        // UTC as often as local.
        return Some(end.date().format("%Y%m%d").to_string());
    }
    let end = match end {
        When::Date(d) => When::Local(d.and_hms_opt(23, 59, 59)?),
        other => other,
    };
    if matches!(start, Some(When::Local(_))) && zone.floating() {
        return Some(zone.wall(end).format(STAMP).to_string());
    }
    Some(format!("{}Z", zone.utc(end)?.format(STAMP)))
}

#[cfg(test)]
#[path = "vcal_tests.rs"]
mod tests;
