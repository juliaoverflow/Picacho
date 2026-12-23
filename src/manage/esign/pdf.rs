//! Signatures in PDFs (ISO 32000-1 §12.8, PAdES in ETSI EN 319 142-1): each
//! signature dictionary, and the bytes of the file its ByteRange names.
//!
//! The file is read as bytes, not as a document: a signature is over bytes,
//! and which of them it leaves out is all that can be said of it for sure.
//! A ByteRange must name the file from its start and leave out its own
//! dictionary's Contents and nothing else. One that leaves out more (how
//! signatures are wrapped around other content) isn't checked at all, and
//! what follows the last byte named was added after signing.

use crate::manage::smime::budget::Budget;

const KEY: &[u8] = b"/ByteRange";
/// The most signatures looked at, and the largest object one is in: a
/// signature with its certificates and timestamps is some tens of KB.
const MAX_SIGNATURES: usize = 64;
const MAX_OBJECT: usize = 4 << 20;
const MAX_DEPTH: usize = 16;
const MAX_VALUES: usize = 200_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// A CMS signature: PAdES (`ETSI.CAdES.detached`) or the older
    /// `adbe.pkcs7.detached`.
    Cms,
    /// A document timestamp (`ETSI.RFC3161`).
    Timestamp,
    /// Another way of signing, which isn't read here.
    Other,
}

#[derive(Debug, PartialEq)]
pub(super) struct PdfSignature {
    pub kind: Kind,
    /// The CMS or timestamp token, and the zeros after it.
    pub contents: Vec<u8>,
    /// Where the bytes left out begin and end, and where those signed end;
    /// `None` where the ByteRange doesn't frame the signature.
    pub range: Option<(usize, usize, usize)>,
    /// Where its Contents ends.
    pub place: usize,
    /// What the signer allowed later (Reference), as written.
    pub references: Option<Value>,
    /// The dictionary's own date (M): what the signer's computer said.
    pub claimed: Option<i64>,
}

impl PdfSignature {
    /// The bytes signed.
    pub fn signed(&self, file: &[u8]) -> Option<Vec<u8>> {
        let (start, resume, end) = self.range?;
        let mut out = file.get(..start)?.to_vec();
        out.extend_from_slice(file.get(resume..end)?);
        Some(out)
    }
    /// Whether nothing but white space follows what is signed.
    pub fn to_the_end(&self, file: &[u8]) -> bool {
        self.range
            .and_then(|(_, _, end)| file.get(end..))
            .is_some_and(|rest| rest.iter().all(|&b| space(b)))
    }
}

pub(super) fn is_pdf(file: &[u8]) -> bool {
    // Annex H: readers take one starting within the first kilobyte.
    memchr::memmem::find(&file[..file.len().min(1024)], b"%PDF-").is_some()
}

/// The signatures of a PDF, in the file's order.
pub(super) fn signatures(file: &[u8], budget: &Budget) -> Vec<PdfSignature> {
    memchr::memmem::find_iter(file, KEY)
        .take(MAX_SIGNATURES)
        .filter_map(|at| dictionary(file, at, budget))
        .filter_map(|entries| signature(file, &entries))
        .collect()
}

pub(super) type Entries = Vec<(Vec<u8>, Value)>;

/// The dictionary whose own ByteRange key is at `key`, in the object around
/// it.
fn dictionary(file: &[u8], key: usize, budget: &Budget) -> Option<Entries> {
    let from = key.saturating_sub(MAX_OBJECT);
    let mut before = &file[from..key];
    // The words "obj" before it that begin an object: the nearest, unless
    // that one is inside a string.
    for _ in 0..8 {
        let at = memchr::memmem::rfind(before, b"obj")?;
        before = &before[..at];
        if !numbered(before) {
            continue;
        }
        let start = from + at + 3;
        let mut reader = Reader::new(
            &file[..file.len().min(start + 2 * MAX_OBJECT)],
            start,
            budget,
        );
        if let Some(value) = reader.value(0)
            && let Some(found) = holding(value, key)
        {
            return Some(found);
        }
    }
    None
}

/// Whether `before` ends in an object's two numbers (`12 0 `).
fn numbered(before: &[u8]) -> bool {
    let mut words = before
        .rsplit(|&b| space(b))
        .filter(|w| !w.is_empty())
        .take(2);
    let number = |w: Option<&[u8]>| w.is_some_and(|w| w.last().is_some_and(u8::is_ascii_digit));
    number(words.next()) && number(words.next())
}

/// Of the dictionaries in `value`, the one with a key at `key`.
fn holding(value: Value, key: usize) -> Option<Entries> {
    match value.kind {
        What::Dictionary(entries, keys) => {
            if keys.contains(&key) {
                return Some(entries);
            }
            entries.into_iter().find_map(|(_, v)| holding(v, key))
        }
        What::Array(values) => values.into_iter().find_map(|v| holding(v, key)),
        _ => None,
    }
}

/// The entry `name`, which must be there once.
pub(super) fn entry<'a>(entries: &'a Entries, name: &str) -> Option<&'a Value> {
    let mut found = entries.iter().filter(|(k, _)| k == name.as_bytes());
    let first = found.next()?;
    found.next().is_none().then_some(&first.1)
}

fn signature(file: &[u8], entries: &Entries) -> Option<PdfSignature> {
    let contents = entry(entries, "Contents")?;
    let What::Text(bytes) = &contents.kind else {
        return None;
    };
    // Made ready to be signed, and never was.
    if bytes.iter().all(|&b| b == 0) {
        return None;
    }
    let name = |key: &str| match entry(entries, key).map(|v| &v.kind) {
        Some(What::Name(name)) => name.as_slice(),
        _ => b"",
    };
    let kind = match name("SubFilter") {
        b"ETSI.CAdES.detached" | b"adbe.pkcs7.detached" => Kind::Cms,
        b"ETSI.RFC3161" => Kind::Timestamp,
        b"" if name("Filter").is_empty() => return None,
        _ => Kind::Other,
    };
    let numbers = match entry(entries, "ByteRange").map(|v| &v.kind) {
        Some(What::Array(values)) => values
            .iter()
            .map(|v| match v.kind {
                What::Number(n) => Some(n),
                _ => None,
            })
            .collect::<Option<Vec<usize>>>(),
        _ => None,
    };
    let mut range = None;
    if let Some(&[start, before, resume, after]) = numbers.as_deref()
        && let Some(end) = resume.checked_add(after)
    {
        let (open, close) = (contents.start, contents.end);
        let frames = |shift: usize| {
            // The brackets around the value are left out with it, though a
            // few signers sign them.
            before
                .checked_add(shift)
                .zip(resume.checked_add(shift))
                .is_some_and(|gap| gap == (open, close) || gap == (open + 1, close - 1))
        };
        if start == 0 && file[open] == b'<' && end <= file.len() && frames(0) {
            range = Some((before, resume, end));
        } else if start == 0
            && before < open
            && file[open - before..].starts_with(b"%PDF-")
            && frames(open - before)
        {
            // Another PDF attached inside this one: its signature is its own.
            return None;
        }
    }
    Some(PdfSignature {
        kind,
        contents: bytes.clone(),
        range,
        place: contents.end,
        references: entry(entries, "Reference").cloned(),
        claimed: match entry(entries, "M").map(|v| &v.kind) {
            Some(What::Text(date)) => pdf_date(date),
            _ => None,
        },
    })
}

/// §7.9.4: `D:YYYYMMDDHHmmSSOHH'mm`. One without its seconds or zone isn't
/// told to be any moment.
fn pdf_date(bytes: &[u8]) -> Option<i64> {
    let text = std::str::from_utf8(bytes).ok()?.trim();
    let text = text.strip_prefix("D:").unwrap_or(text);
    let (date, zone) = text.split_at_checked(14)?;
    let at = chrono::NaiveDateTime::parse_from_str(date, "%Y%m%d%H%M%S").ok()?;
    let zone = zone.replace('\'', "");
    let offset = match zone.split_at_checked(1)? {
        ("Z", _) => 0,
        (sign @ ("+" | "-"), hhmm) => {
            let hours: i64 = hhmm.get(..2)?.parse().ok()?;
            let minutes: i64 = hhmm.get(2..4).map_or(Some(0), |m| m.parse().ok())?;
            let seconds = hours * 3600 + minutes * 60;
            if sign == "+" { seconds } else { -seconds }
        }
        _ => return None,
    };
    Some(at.and_utc().timestamp() - offset)
}

/// One value, and where it is in the file.
#[derive(Clone, Debug)]
pub(super) struct Value {
    pub start: usize,
    pub end: usize,
    pub kind: What,
}

#[derive(Clone, Debug)]
pub(super) enum What {
    /// Its entries, and where each of its keys is.
    Dictionary(Entries, Vec<usize>),
    Array(Vec<Value>),
    /// A string, `(…)` or `<…>`, decoded.
    Text(Vec<u8>),
    Name(Vec<u8>),
    Number(usize),
    /// Another object, by its number and generation: `12 0 R`.
    Reference(u32, u16),
    /// Any other word: a real number, `true`.
    Word(Vec<u8>),
}

/// The same value, wherever each is: written another way or not.
impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (&self.kind, &other.kind) {
            (What::Dictionary(a, _), What::Dictionary(b, _)) => a == b,
            (What::Array(a), What::Array(b)) => a == b,
            (What::Text(a), What::Text(b)) | (What::Name(a), What::Name(b)) => a == b,
            (What::Number(a), What::Number(b)) => a == b,
            (What::Word(a), What::Word(b)) if a == b => true,
            // The same number as `612` and as `612.0`.
            (What::Word(_) | What::Number(_), What::Word(_) | What::Number(_)) => {
                self.decimal().is_some() && self.decimal() == other.decimal()
            }
            (What::Reference(a, x), What::Reference(b, y)) => (a, x) == (b, y),
            _ => false,
        }
    }
}

impl Value {
    pub fn decimal(&self) -> Option<f64> {
        match &self.kind {
            What::Number(n) => Some(*n as f64),
            What::Word(word) => {
                let digits = |b: &u8| b.is_ascii_digit() || matches!(b, b'.' | b'-' | b'+');
                let text = std::str::from_utf8(word).ok()?;
                word.iter().all(digits).then(|| text.parse().ok())?
            }
            _ => None,
        }
    }
}

/// §7.2.2: white space, and §7.2.3: the characters that end a word.
pub(super) fn space(b: u8) -> bool {
    matches!(b, 0 | 9 | 10 | 12 | 13 | 32)
}
fn delimiter(b: u8) -> bool {
    matches!(
        b,
        b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%'
    )
}

pub(super) struct Reader<'a> {
    file: &'a [u8],
    pub at: usize,
    values: usize,
    strict: bool,
    budget: &'a Budget,
    /// Up to where reading is paid for.
    paid: usize,
}

impl<'a> Reader<'a> {
    pub fn new(file: &'a [u8], at: usize, budget: &'a Budget) -> Self {
        let at = at.min(file.len());
        Self {
            file,
            at,
            values: 0,
            strict: false,
            budget,
            paid: at,
        }
    }
    /// Pays for what was gone over since the last time.
    pub fn pay(&mut self) -> Option<()> {
        let since = self.at.abs_diff(self.paid);
        self.paid = self.at;
        self.budget.step()?;
        self.budget.read(since)
    }
    /// One that reads nothing that isn't written as it must be.
    pub fn strict(file: &'a [u8], at: usize, budget: &'a Budget) -> Self {
        Self {
            strict: true,
            ..Self::new(file, at, budget)
        }
    }
    fn peek(&self) -> Option<u8> {
        self.file.get(self.at).copied()
    }
    pub fn starts_with(&self, what: &[u8]) -> bool {
        self.file
            .get(self.at..)
            .is_some_and(|rest| rest.starts_with(what))
    }
    pub fn skip_space(&mut self) {
        while let Some(b) = self.peek() {
            if b == b'%' {
                while self.peek().is_some_and(|b| !matches!(b, b'\r' | b'\n')) {
                    self.at += 1;
                }
            } else if space(b) {
                self.at += 1;
            } else {
                return;
            }
        }
    }
    pub fn skip_white(&mut self) {
        while self.peek().is_some_and(space) {
            self.at += 1;
        }
    }
    /// The rest of a reference whose number was just read.
    fn reference(&mut self) -> Option<u16> {
        let start = self.at;
        self.skip_space();
        let generation = std::str::from_utf8(self.word())
            .ok()
            .and_then(|w| w.parse().ok());
        self.skip_space();
        let found = generation.filter(|_| self.word() == b"R");
        if found.is_none() {
            self.at = start;
        }
        found
    }
    pub fn word(&mut self) -> &'a [u8] {
        let start = self.at;
        while self.peek().is_some_and(|b| !space(b) && !delimiter(b)) {
            self.at += 1;
        }
        &self.file[start..self.at]
    }
    fn name(&mut self) -> Vec<u8> {
        self.at += 1;
        let raw = self.word().to_vec();
        let mut out = Vec::with_capacity(raw.len());
        let mut i = 0;
        while i < raw.len() {
            let escaped = (raw[i] == b'#')
                .then(|| raw.get(i + 1..i + 3))
                .flatten()
                .and_then(|h| std::str::from_utf8(h).ok())
                .and_then(|h| u8::from_str_radix(h, 16).ok());
            out.push(escaped.unwrap_or(raw[i]));
            i += if escaped.is_some() { 3 } else { 1 };
        }
        out
    }
    pub fn value(&mut self, depth: usize) -> Option<Value> {
        self.pay()?;
        self.values += 1;
        if depth > MAX_DEPTH || self.values > MAX_VALUES {
            return None;
        }
        self.skip_space();
        let start = self.at;
        let kind = match self.peek()? {
            b'<' if self.starts_with(b"<<") => {
                self.at += 2;
                let (mut entries, mut keys) = (Vec::new(), Vec::new());
                loop {
                    self.skip_space();
                    if self.starts_with(b">>") {
                        self.at += 2;
                        break;
                    }
                    if self.peek()? != b'/' {
                        // A word that belongs to no key: passed over to find
                        // the signature, but no file it is in is relied on.
                        self.value(depth + 1).filter(|v| {
                            !self.strict && matches!(v.kind, What::Number(_) | What::Word(_))
                        })?;
                        continue;
                    }
                    keys.push(self.at);
                    let key = self.name();
                    entries.push((key, self.value(depth + 1)?));
                }
                What::Dictionary(entries, keys)
            }
            b'<' => What::Text(self.hex()?),
            b'(' => What::Text(self.literal()?),
            b'[' => {
                self.at += 1;
                let mut values = Vec::new();
                loop {
                    self.skip_space();
                    if self.peek()? == b']' {
                        self.at += 1;
                        break;
                    }
                    values.push(self.value(depth + 1)?);
                }
                What::Array(values)
            }
            b'/' => What::Name(self.name()),
            _ => match self.word() {
                b"" => return None,
                word => {
                    let number: Option<usize> =
                        std::str::from_utf8(word).ok().and_then(|w| w.parse().ok());
                    match number {
                        Some(n) => match u32::try_from(n).ok().zip(self.reference()) {
                            Some((object, generation)) => What::Reference(object, generation),
                            None => What::Number(n),
                        },
                        None => What::Word(word.to_vec()),
                    }
                }
            },
        };
        Some(Value {
            start,
            end: self.at,
            kind,
        })
    }
    fn hex(&mut self) -> Option<Vec<u8>> {
        self.at += 1;
        let length = memchr::memchr(b'>', self.file.get(self.at..)?)?;
        let digits = &self.file[self.at..self.at + length];
        self.at += length + 1;
        let mut out = Vec::with_capacity(length / 2);
        let mut high = None;
        for &b in digits.iter().filter(|b| !space(**b)) {
            let digit = (b as char).to_digit(16)? as u8;
            match high.take() {
                Some(h) => out.push(h << 4 | digit),
                None => high = Some(digit),
            }
        }
        // §7.3.4.3: a last digit alone has a zero after it.
        out.extend(high.map(|h| h << 4));
        Some(out)
    }
    /// §7.3.4.2: parentheses nest, and a backslash escapes.
    fn literal(&mut self) -> Option<Vec<u8>> {
        self.at += 1;
        let mut out = Vec::new();
        let mut open = 1;
        loop {
            let b = self.peek()?;
            self.at += 1;
            match b {
                b'(' => open += 1,
                b')' => {
                    open -= 1;
                    if open == 0 {
                        return Some(out);
                    }
                }
                b'\\' => {
                    let escaped = self.peek()?;
                    self.at += 1;
                    match escaped {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'\r' | b'\n' => {}
                        b'0'..=b'7' => {
                            let mut code = u32::from(escaped - b'0');
                            for _ in 0..2 {
                                match self.peek() {
                                    Some(d @ b'0'..=b'7') => {
                                        code = code * 8 + u32::from(d - b'0');
                                        self.at += 1;
                                    }
                                    _ => break,
                                }
                            }
                            out.push(code as u8);
                        }
                        other => out.push(other),
                    }
                    continue;
                }
                _ => {}
            }
            out.push(b);
        }
    }
}

#[cfg(test)]
#[path = "pdf_tests.rs"]
mod tests;
