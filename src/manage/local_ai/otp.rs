//! Sign-in code detection: numbers that look like a code are found with a
//! pattern, and the local model decides from the words around each whether
//! it is the sign-in, verification or one-time code of the message.
//!
//! Candidates and features are built exactly as `models/otp/features.py`
//! builds them for training; `models/otp/parity.json` checks the two agree.
use super::runtime::Scorer;
use regex::Regex;
use std::borrow::Cow;
use std::sync::LazyLock;

/// The hashed feature space for Veil OTP v2 (a power of two).
pub const DIM: usize = 1 << 15;
pub(crate) const WINDOW: usize = 200;
pub(crate) const CONTEXT: usize = 8;
pub(crate) const NEAR: usize = 3;
pub(crate) const SUBJECT_WORDS: usize = 16;
const MAX_CANDIDATES: usize = 40;
const MAX_TEXT: usize = 20_000;
/// What a hidden code's letters and digits are shown as: the light bullet
/// password fields use, which sits in text like a lowercase letter rather
/// than standing out as a large black circle (●) does.
pub const BULLET: char = '•';

/// Standard and grouped candidates: hyphenated alphanumeric groups, three
/// 2-digit groups, two 3-4 digit or alphanumeric groups, or 4-10 uppercase
/// letters/digits in any script, with an optional short uppercase prefix.
static CANDIDATE: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || {
        Regex::new(
            r"(?:^|[^A-Za-z0-9])((?:[A-Z]{1,3}-)?(?:[A-Z0-9]{3,6}(?:-[A-Z0-9]{3,6}){1,3}|\d{2}[ \u{00a0}]\d{2}[ \u{00a0}]\d{2}|\d{3,4}[ \-\u{00a0}]\d{3,4}|(?:\d[A-Z0-9]{2,3}|[A-Z]\d[A-Z0-9]{1,2}|[A-Z]{2}\d[A-Z0-9]?|[A-Z]{3}\d)[ \u{00a0}](?:\d[A-Z0-9]{2,3}|[A-Z]\d[A-Z0-9]{1,2}|[A-Z]{2}\d[A-Z0-9]?|[A-Z]{3}\d)|[A-Z0-9]{4,10}|\d{4,10}))",
        )
        .expect("pattern")
    },
    crate::manage::memory::REGEX_IDLE,
);
/// The two digit groups a code may be split into.
static DIGIT_GROUPS: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"^\d{3,4}[ \-\u{00a0}]\d{3,4}$").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);
/// Letters, marks, digits and underscores make words.
static WORD: crate::manage::memory::IdleRegex = crate::manage::memory::IdleRegex::new(
    || Regex::new(r"[\p{L}\p{N}\p{M}_]+").expect("pattern"),
    crate::manage::memory::REGEX_IDLE,
);

/// v1 concept lexicon kept intact for `mail_kinds` and `parcels` rules.
static LEXICON: LazyLock<Vec<(String, Vec<String>)>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../models/otp/lexicon.json")).expect("lexicon")
});
/// v2 concept lexicon for Veil OTP v2.
static LEXICON_V2: LazyLock<Vec<(String, Vec<String>)>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../models/otp/lexicon_v2.json")).expect("lexicon_v2")
});

const US_STATES: &[&str] = &[
    "AL", "AK", "AZ", "AR", "CA", "CO", "CT", "DE", "FL", "GA", "HI", "ID", "IL", "IN", "IA", "KS",
    "KY", "LA", "ME", "MD", "MA", "MI", "MN", "MS", "MO", "MT", "NE", "NV", "NH", "NJ", "NM", "NY",
    "NC", "ND", "OH", "OK", "OR", "PA", "RI", "SC", "SD", "TN", "TX", "UT", "VT", "VA", "WA", "WV",
    "WI", "WY", "DC", "PR",
];

const ZIP_LABEL_WORDS: &[&str] = &[
    "zip",
    "zipcode",
    "postcode",
    "postal",
    "plz",
    "postleitzahl",
    "cep",
    "郵便番号",
    "邮编",
    "邮政编码",
    "郵遞區號",
    "우편번호",
];

const NON_OTP_CODE_PHRASES: &[&str] = &[
    "zip code",
    "postal code",
    "post code",
    "area code",
    "country code",
    "promo code",
    "promotional code",
    "coupon code",
    "discount code",
    "voucher code",
    "gift code",
    "offer code",
    "referral code",
    "error code",
    "status code",
    "exit code",
    "http code",
    "source code",
    "dress code",
    "color code",
    "colour code",
    "product code",
    "item code",
    "tracking code",
    "qr code",
    "bar code",
    "swift code",
    "bic code",
    "sort code",
    "routing code",
    "branch code",
    "bank code",
    "airport code",
    "course code",
    "tax code",
    "building code",
    "redeem code",
    "partner code",
    "código postal",
    "code postal",
    "codice postale",
    "código promocional",
    "código de descuento",
    "code promo",
    "gutscheincode",
    "rabattcode",
    "промокод",
    "код ошибки",
    "クーポンコード",
    "优惠码",
    "할인코드",
    "kode pos",
];

const CURRENCY_CODES: &[&str] = &[
    "usd", "eur", "gbp", "cad", "aud", "chf", "jpy", "cny", "inr", "krw", "pln", "sek", "nok",
    "dkk", "brl", "mxn",
];

const DIGEST_DOC_MARKERS: &[&str] = &[
    "digest",
    "quora",
    "newsletter",
    "substack",
    "roundup",
    "daily brief",
    "weekly summary",
    "weekly recap",
    "daily recap",
    "дайджест",
    "ダイジェスト",
];

fn concepts_from(words: &[String], lexicon: &'static [(String, Vec<String>)]) -> Vec<&'static str> {
    lexicon
        .iter()
        .filter(|(_, stems)| {
            stems.iter().any(|st| {
                if let Some(whole) = st.strip_prefix('=') {
                    words.iter().any(|w| w == whole)
                } else if let Some(start) = st.strip_prefix('^') {
                    words.iter().any(|w| w.starts_with(start))
                } else {
                    words.iter().any(|w| w.contains(st.as_str()))
                }
            })
        })
        .map(|(name, _)| name.as_str())
        .collect()
}

/// The v1 concepts named by any of the words, in lexicon order.
pub(crate) fn concepts(words: &[String]) -> Vec<&'static str> {
    concepts_from(words, &LEXICON)
}

fn concepts_v2(words: &[String]) -> Vec<&'static str> {
    concepts_from(words, &LEXICON_V2)
}

/// Whether any of the words names the v1 concept `name`.
pub(crate) fn names(words: &[String], name: &str) -> bool {
    LEXICON
        .iter()
        .filter(|(concept, _)| concept == name)
        .any(|(_, stems)| {
            stems.iter().any(|st| {
                if let Some(whole) = st.strip_prefix('=') {
                    words.iter().any(|w| w == whole)
                } else if let Some(start) = st.strip_prefix('^') {
                    words.iter().any(|w| w.starts_with(start))
                } else {
                    words.iter().any(|w| w.contains(st.as_str()))
                }
            })
        })
}

/// Scripts written without spaces between words: Hiragana, Katakana, CJK
/// ideographs, Thai, Lao, Khmer and Myanmar.
fn dense(c: char) -> bool {
    matches!(
        u32::from(c),
        0x0E00..=0x0EFF
            | 0x1000..=0x109F
            | 0x1780..=0x17FF
            | 0x3040..=0x30FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xF900..=0xFAFF
            | 0xFF66..=0xFF9F
    )
}

fn is_hsep(c: char) -> bool {
    matches!(
        c,
        ' ' | '\t' | '\u{00a0}' | '\u{2009}' | '\u{200a}' | '\u{202f}'
    )
}

fn is_split_char(c: char) -> bool {
    c.is_ascii_uppercase() || c.is_numeric()
}

fn is_joined(c: char) -> bool {
    let o = u32::from(c);
    c.is_ascii_alphanumeric()
        || c.is_numeric()
        || ((0x00C0..=0x024F).contains(&o) && c.is_alphabetic())
        || ((0x1E00..=0x1EFF).contains(&o) && c.is_alphabetic())
}

fn is_currency_symbol(c: char) -> bool {
    matches!(
        c,
        '$' | '€' | '£' | '¥' | '₹' | '₩' | '₽' | '฿' | '₫' | '₱' | '₺' | '₴'
    )
}

/// A message's text as the model sees it (the subject, a newline and the
/// body), and its candidates' places. The parcel model reads the same text.
pub(crate) struct Text {
    subject_len: usize,
    pub(crate) chars: Vec<char>,
}

impl Text {
    pub(crate) fn new(subject: &str, body: &str) -> Self {
        let chars: Vec<char> = subject
            .chars()
            .chain(std::iter::once('\n'))
            .chain(body.chars())
            .take(MAX_TEXT)
            .collect();
        Self {
            subject_len: subject.chars().count(),
            chars,
        }
    }
    pub(crate) fn slice(&self, from: usize, to: usize) -> String {
        self.chars[from.min(self.chars.len())..to.min(self.chars.len())]
            .iter()
            .collect()
    }
    pub(crate) fn at(&self, i: usize) -> Option<char> {
        self.chars.get(i).copied()
    }

    fn is_long_number_boundary(&self, s: usize, e: usize) -> bool {
        let digit = |c: Option<char>| c.is_some_and(char::is_numeric);
        let before = s.checked_sub(1).and_then(|i| self.at(i));
        let before2 = s.checked_sub(2).and_then(|i| self.at(i));
        let after = self.at(e);
        let after2 = self.at(e + 1);
        if before.is_some_and(|c| "-./:,+".contains(c)) && digit(before2) {
            return true;
        }
        if after.is_some_and(|c| "-./:,".contains(c)) && digit(after2) {
            return true;
        }
        before == Some('+')
    }

    fn scan_horiz_split(&self) -> Vec<(usize, usize)> {
        let n = self.chars.len();
        let mut out = Vec::new();
        let mut i = 0;
        while i < n {
            let c = self.chars[i];
            if !is_split_char(c)
                || (i > 0 && is_joined(self.chars[i - 1]))
                || (i + 1 < n && is_joined(self.chars[i + 1]))
            {
                i += 1;
                continue;
            }
            let mut positions = vec![i];
            let mut cur = i + 1;
            while cur < n {
                let mut j = cur;
                let mut hcount = 0;
                while j < n && is_hsep(self.chars[j]) && hcount < 4 {
                    j += 1;
                    hcount += 1;
                }
                if j < n && self.chars[j] == '-' && hcount <= 2 {
                    j += 1;
                    let mut h2 = 0;
                    while j < n && is_hsep(self.chars[j]) && h2 < 2 {
                        j += 1;
                        h2 += 1;
                    }
                } else if hcount == 0 {
                    break;
                }
                if j < n
                    && is_split_char(self.chars[j])
                    && (j + 1 == n || !is_joined(self.chars[j + 1]))
                {
                    positions.push(j);
                    cur = j + 1;
                } else {
                    break;
                }
            }
            if (4..=8).contains(&positions.len()) {
                let s = positions[0];
                let e = *positions.last().unwrap() + 1;
                if positions.iter().any(|&p| self.chars[p].is_numeric())
                    && !self.is_long_number_boundary(s, e)
                {
                    out.push((s, e));
                }
            }
            i = *positions.last().unwrap() + 1;
        }
        out
    }

    fn scan_vert_split(&self) -> Vec<(usize, usize)> {
        let n = self.chars.len();
        let mut out = Vec::new();
        let mut run: Vec<usize> = Vec::new();
        let mut blanks = 0usize;
        let mut flush = |run: &mut Vec<usize>| {
            if (4..=8).contains(&run.len()) && run.iter().any(|&p| self.chars[p].is_numeric()) {
                out.push((run[0], *run.last().unwrap() + 1));
            }
            run.clear();
        };

        let mut pos = 0;
        while pos <= n {
            let line_end = self.chars[pos..]
                .iter()
                .position(|&c| c == '\n')
                .map_or(n, |off| pos + off);
            let mut l = pos;
            let mut r = line_end;
            while l < r && (is_hsep(self.chars[l]) || self.chars[l] == '\r') {
                l += 1;
            }
            while r > l && (is_hsep(self.chars[r - 1]) || self.chars[r - 1] == '\r') {
                r -= 1;
            }
            if l == r {
                if !run.is_empty() {
                    blanks += 1;
                    if blanks > 1 {
                        flush(&mut run);
                        blanks = 0;
                    }
                }
            } else if r - l == 1 && is_split_char(self.chars[l]) {
                run.push(l);
                blanks = 0;
            } else {
                if !run.is_empty() {
                    flush(&mut run);
                }
                blanks = 0;
            }
            if line_end == n {
                break;
            }
            pos = line_end + 1;
        }
        if !run.is_empty() {
            flush(&mut run);
        }
        out
    }

    /// (start, end) of each candidate, in characters: the first
    /// `MAX_CANDIDATES`, which is what the model scores.
    fn candidates(&self) -> Vec<(usize, usize)> {
        self.candidates_within(MAX_CANDIDATES)
    }
    /// (start, end) of each candidate, in characters, the first `most`.
    fn candidates_within(&self, most: usize) -> Vec<(usize, usize)> {
        let text: String = self.chars.iter().collect();
        let starts: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
        let char_at = |byte: usize| starts.partition_point(|&b| b < byte);
        let mut out = Vec::new();
        for caps in CANDIDATE.get().captures_iter(&text) {
            let Some(m) = caps.get(1) else { continue };
            let (s, e) = (char_at(m.start()), char_at(m.end()));
            let code = m.as_str();
            if self.at(e).is_some_and(|c| c.is_ascii_alphanumeric()) {
                continue;
            }
            let core = match code.find('-') {
                Some(p)
                    if (1..=3).contains(&p)
                        && code[..p].bytes().all(|b| b.is_ascii_uppercase()) =>
                {
                    &code[p + 1..]
                }
                _ => code,
            };
            if !core.chars().any(char::is_numeric) {
                continue;
            }
            // Hyphenated groups need a letter, unless they are two digit
            // groups: "94043-1351" or "12345-678" are a postcode or part of
            // a number.
            if core.contains('-')
                && !core.bytes().any(|b| b.is_ascii_uppercase())
                && !DIGIT_GROUPS.get().is_match(core)
            {
                continue;
            }
            if core.contains([' ', '\u{00a0}'])
                && core.bytes().any(|b| b.is_ascii_uppercase())
                && !core
                    .split([' ', '\u{00a0}'])
                    .all(|part| part.chars().any(char::is_numeric))
            {
                continue;
            }
            if self.is_long_number_boundary(s, e) {
                continue;
            }
            if core.contains([' ', '\u{00a0}']) {
                let digit = |c: Option<char>| c.is_some_and(char::is_numeric);
                let before = s.checked_sub(1).and_then(|i| self.at(i));
                let before2 = s.checked_sub(2).and_then(|i| self.at(i));
                let after = self.at(e);
                let after2 = self.at(e + 1);
                if matches!(before, Some(' ' | '\u{00a0}')) && digit(before2) {
                    continue;
                }
                if matches!(after, Some(' ' | '\u{00a0}')) && digit(after2) {
                    continue;
                }
            }
            out.push((s, e));
        }

        for (s, e) in self
            .scan_horiz_split()
            .into_iter()
            .chain(self.scan_vert_split())
        {
            if !out.iter().any(|&(ps, pe)| s < pe && ps < e) {
                out.push((s, e));
            }
        }
        out.sort_by_key(|&(s, _)| s);
        out.truncate(most);
        out
    }

    fn is_us_state_zip(&self, start: usize, code: &str) -> bool {
        if code.len() != 5 || !code.bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        let mut i = start;
        let mut spaces = 0usize;
        while i > 0 && matches!(self.chars[i - 1], ' ' | '\u{00a0}') && spaces < 2 {
            i -= 1;
            spaces += 1;
        }
        if spaces == 0 || i < 2 {
            return false;
        }
        let st: String = self.chars[i - 2..i].iter().collect();
        if !US_STATES.contains(&st.as_str()) {
            return false;
        }
        if i > 2 && self.chars[i - 3].is_ascii_alphabetic() {
            return false;
        }
        true
    }

    fn is_in_url(&self, start: usize) -> bool {
        let limit = start.saturating_sub(120);
        let mut i = start;
        while i > limit {
            let c = self.chars[i - 1];
            if c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | '(' | ')' | '[' | ']') {
                break;
            }
            i -= 1;
        }
        if i == start {
            return false;
        }
        let tok = self.slice(i, start).to_lowercase();
        if tok.contains("http://") || tok.contains("https://") || tok.contains("www.") {
            return true;
        }
        tok.contains('/') && tok.contains(['?', '=', '&', '.'])
    }

    fn is_currency(&self, start: usize, end: usize) -> bool {
        let mut i = start;
        if i > 0 && matches!(self.chars[i - 1], ' ' | '\u{00a0}') {
            i -= 1;
        }
        if i > 0 && is_currency_symbol(self.chars[i - 1]) {
            return true;
        }
        if i >= 3 {
            let w = self.slice(i - 3, i).to_lowercase();
            if CURRENCY_CODES.contains(&w.as_str())
                && (i == 3 || !self.chars[i - 4].is_alphabetic())
            {
                return true;
            }
        }
        let mut j = end;
        if j < self.chars.len() && matches!(self.chars[j], ' ' | '\u{00a0}') {
            j += 1;
        }
        if j < self.chars.len() && (self.chars[j] == '%' || is_currency_symbol(self.chars[j])) {
            return true;
        }
        if j + 3 <= self.chars.len() {
            let w = self.slice(j, j + 3).to_lowercase();
            if CURRENCY_CODES.contains(&w.as_str())
                && (j + 3 == self.chars.len() || !self.chars[j + 3].is_alphabetic())
            {
                return true;
            }
        }
        false
    }

    fn sentence_left(&self, start: usize) -> String {
        let lo = start.saturating_sub(WINDOW);
        let mut i = start;
        while i > lo {
            if matches!(
                self.chars[i - 1],
                '\n' | '.' | '!' | '?' | '。' | '！' | '？'
            ) {
                break;
            }
            i -= 1;
        }
        self.slice(i, start)
    }

    fn sentence_right(&self, end: usize) -> String {
        let hi = self.chars.len().min(end + WINDOW);
        let mut i = end;
        while i < hi {
            if matches!(self.chars[i], '\n' | '.' | '!' | '?' | '。' | '！' | '？') {
                break;
            }
            i += 1;
        }
        self.slice(end, i)
    }

    /// v2 feature strings of the candidate at `(start, end)`.
    pub(crate) fn features(
        &self,
        subject: &str,
        start: usize,
        end: usize,
        num_cands: usize,
    ) -> Vec<String> {
        let code = self.slice(start, end);
        let left = self.slice(start.saturating_sub(WINDOW), start);
        let right = self.slice(end, end + WINDOW);
        let lw = words(&left, true);
        let lw = &lw[lw.len().saturating_sub(CONTEXT)..];
        let rw = words(&right, true);
        let rw = &rw[..rw.len().min(CONTEXT)];
        let mut f = Vec::new();
        for w in lw {
            f.push(format!("L:{w}"));
            f.push(format!("LP:{}", prefix(w)));
        }
        for w in rw {
            f.push(format!("R:{w}"));
            f.push(format!("RP:{}", prefix(w)));
        }
        for (i, w) in lw[lw.len().saturating_sub(NEAR)..].iter().rev().enumerate() {
            f.push(format!("L{i}:{w}"));
        }
        for (i, w) in rw.iter().take(NEAR).enumerate() {
            f.push(format!("R{i}:{w}"));
        }
        let lw_tail = &lw[lw.len().saturating_sub(4)..];
        for pair in lw_tail.windows(2) {
            f.push(format!("LB:{}_{}", pair[0], pair[1]));
        }
        if lw.len() >= 2 {
            f.push(format!("LB0:{}_{}", lw[lw.len() - 2], lw[lw.len() - 1]));
        }
        let rw_head = &rw[..rw.len().min(4)];
        for pair in rw_head.windows(2) {
            f.push(format!("RB:{}_{}", pair[0], pair[1]));
        }
        if rw.len() >= 2 {
            f.push(format!("RB0:{}_{}", rw[0], rw[1]));
        }
        let lower = |c: Option<char>| -> String {
            c.map(|c| c.to_lowercase().collect()).unwrap_or_default()
        };
        f.push(format!("P:{}", lower(left.trim_end().chars().last())));
        f.push(format!("N:{}", lower(right.trim_start().chars().next())));
        f.push(format!("shape:{}", shape(&code)));
        f.push(format!(
            "len:{}",
            code.chars().filter(|c| c.is_alphanumeric()).count()
        ));
        let core: String = code
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .collect();
        let all_digits = !core.is_empty() && core.chars().all(char::is_numeric);
        f.push(if all_digits {
            "kind:digits".into()
        } else {
            "kind:mixed".into()
        });
        let has_sep = code.chars().any(|c| c.is_whitespace() || c == '-');
        if has_sep {
            f.push("sep".into());
            let parts: Vec<&str> = code
                .split(|c: char| c.is_whitespace() || c == '-')
                .filter(|p| !p.is_empty())
                .collect();
            if parts.len() >= 4 && parts.iter().all(|p| p.chars().count() == 1) {
                f.push("split:chars".into());
            } else if parts.len() >= 2 {
                f.push("split:groups".into());
            }
        }
        if code.contains('\n') {
            f.push("split:lines".into());
        }
        if let Some(p) = code.find('-')
            && (1..=3).contains(&p)
            && code[..p].bytes().all(|b| b.is_ascii_uppercase())
        {
            f.push("has_prefix".into());
        }
        if all_digits && core.is_ascii() {
            if core.len() == 4
                && let Ok(yr) = core.parse::<u32>()
                && (1900..=2099).contains(&yr)
            {
                f.push("is_year".into());
            }
            if core.len() >= 4 && core.ends_with("000") {
                f.push("round:000".into());
            } else if core.len() >= 4 && core.ends_with("00") {
                f.push("round:00".into());
            }
            if core.starts_with('0') {
                f.push("leading_zero".into());
            }
        }

        let line_start = self.chars[..start]
            .iter()
            .rposition(|&c| c == '\n')
            .map_or(0, |i| i + 1);
        let line_end = self.chars[end..]
            .iter()
            .position(|&c| c == '\n')
            .map_or(self.chars.len(), |i| end + i);
        let line = self.slice(line_start, line_end);
        let line = line.trim();
        if line == code {
            f.push("ownline".into());
        }
        f.push(format!("line:{}", (line.chars().count() / 10).min(10)));

        let subj_len = self.subject_len;
        let body_start = self.chars.len().min(subj_len + 1);
        let body_len = self.chars.len() - body_start;
        if start < subj_len {
            f.push("insubject".into());
            f.push("pos_abs:0".into());
        } else {
            let off = start - body_start;
            f.push(
                match off {
                    0..100 => "pos_abs:1",
                    100..300 => "pos_abs:2",
                    300..700 => "pos_abs:3",
                    700..1500 => "pos_abs:4",
                    _ => "pos_abs:5",
                }
                .into(),
            );
            if let Some(q) = (off * 5).checked_div(body_len) {
                f.push(format!("pos_rel:{}", q.min(4)));
            }
        }

        f.push(
            match body_len {
                0 => "body_len:0",
                1..250 => "body_len:1",
                250..700 => "body_len:2",
                700..1800 => "body_len:3",
                _ => "body_len:4",
            }
            .into(),
        );
        f.push(
            match num_cands {
                0..=1 => "ncands:1",
                2..=3 => "ncands:2-3",
                4..=7 => "ncands:4-7",
                _ => "ncands:8+",
            }
            .into(),
        );

        let sw = words(subject, true);
        let sw = &sw[..sw.len().min(SUBJECT_WORDS)];
        for w in sw {
            f.push(format!("S:{w}"));
            f.push(format!("SP:{}", prefix(w)));
        }
        for pair in sw[..sw.len().min(8)].windows(2) {
            f.push(format!("SB:{}_{}", pair[0], pair[1]));
        }

        let near_left = &lw[lw.len().saturating_sub(NEAR)..];
        let near_right = &rw[..rw.len().min(NEAR)];
        for (region, ws) in [
            ("CL", lw),
            ("CR", rw),
            ("CS", sw),
            ("CNL", near_left),
            ("CNR", near_right),
        ] {
            for name in concepts_v2(ws) {
                f.push(format!("{region}:{name}"));
            }
        }

        let line_left = self.slice(line_start, start);
        let line_right = self.slice(end, line_end);
        let sent_left = self.sentence_left(start);
        let sent_right = self.sentence_right(end);
        let mut prev_line = String::new();
        if line_left.trim().is_empty() && line_start > 0 {
            let mut p_end = line_start - 1;
            while p_end > 0
                && matches!(self.chars[p_end - 1], ' ' | '\t' | '\r' | '\n' | '\u{00a0}')
            {
                p_end -= 1;
            }
            let p_start = self.chars[..p_end]
                .iter()
                .rposition(|&c| c == '\n')
                .map_or(0, |i| i + 1);
            prev_line = self.slice(p_start.max(p_end.saturating_sub(120)), p_end);
        }
        let mut regions: Vec<(&str, &str)> = vec![
            ("CWL", left.as_str()),
            ("CWR", right.as_str()),
            ("CWS", subject),
            ("CLL", line_left.as_str()),
            ("CLR", line_right.as_str()),
            ("CSL", sent_left.as_str()),
            ("CSR", sent_right.as_str()),
        ];
        if !prev_line.is_empty() {
            regions.push(("CPL", prev_line.as_str()));
        }
        for (region, t) in regions {
            for name in concepts_v2(&words(t, false)) {
                f.push(format!("{region}:{name}"));
            }
        }

        if self.is_us_state_zip(start, &code) {
            f.push("ctx:us_state_zip".into());
        }
        let near_left_text = self.slice(start.saturating_sub(45), start).to_lowercase();
        if words(&near_left_text, false)
            .iter()
            .any(|w| ZIP_LABEL_WORDS.contains(&w.as_str()))
        {
            f.push("ctx:zip_label".into());
        }
        if NON_OTP_CODE_PHRASES
            .iter()
            .any(|phrase| near_left_text.contains(phrase))
        {
            f.push("ctx:non_otp_code".into());
        }
        if self.is_in_url(start) {
            f.push("ctx:in_url".into());
        }
        let near_copy = self.slice(start.saturating_sub(14), start).to_lowercase();
        if near_copy.contains('©') || near_copy.contains("(c)") || near_copy.contains("copyright")
        {
            f.push("ctx:copyright".into());
        }
        if self.is_currency(start, end) {
            f.push("ctx:currency".into());
        }
        let doc_head =
            format!("{subject}\n{}", self.slice(body_start, body_start + 300)).to_lowercase();
        if DIGEST_DOC_MARKERS.iter().any(|m| doc_head.contains(m)) {
            f.push("ctx:digest_doc".into());
        }
        f
    }
}

/// Whether a message has anything shaped like a code at all (see
/// `Text::candidates`), for telling code mail apart without the model.
pub(crate) fn has_candidate(subject: &str, body: &str) -> bool {
    !Text::new(subject, body).candidates().is_empty()
}

/// Lowercase words: runs of letters, marks, digits and underscores, with
/// runs in scripts written without spaces split into pairs of characters
/// (or, without `pairs`, kept whole, so that concepts can be looked for in
/// them: "ワンタイムコード" names *once* and *code*).
pub(crate) fn words(text: &str, pairs: bool) -> Vec<String> {
    let lower = text.to_lowercase();
    let mut out = Vec::new();
    for run in WORD.get().find_iter(&lower) {
        let chars: Vec<char> = run.as_str().chars().collect();
        let mut start = 0;
        for i in 1..=chars.len() {
            if i < chars.len() && dense(chars[i]) == dense(chars[start]) {
                continue;
            }
            let seg = &chars[start..i];
            if pairs && dense(seg[0]) && seg.len() > 1 {
                out.extend(seg.windows(2).map(|w| w.iter().collect::<String>()));
            } else {
                out.push(seg.iter().collect());
            }
            start = i;
        }
    }
    out
}

fn prefix(w: &str) -> String {
    w.chars().take(4).collect()
}

fn shape(code: &str) -> String {
    let mut out = String::new();
    let mut in_ws = false;
    for c in code.chars() {
        if c.is_numeric() {
            out.push('9');
            in_ws = false;
        } else if c.is_ascii_uppercase() {
            out.push('A');
            in_ws = false;
        } else if c.is_whitespace() {
            if !in_ws {
                out.push(' ');
                in_ws = true;
            }
        } else {
            out.push(c);
            in_ws = false;
        }
    }
    out
}

fn fnv1a(s: &str) -> u32 {
    let mut h: u32 = 0x811C_9DC5;
    for b in s.bytes() {
        h ^= u32::from(b);
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// Sparse, L2-normalized counts of the hashed features: (index, value),
/// by index.
pub(crate) fn vector(features: &[String]) -> Vec<(usize, f32)> {
    vector_in(features, DIM)
}

/// `vector` in a hashed feature space of `dim` slots (a power of two).
pub(crate) fn vector_in(features: &[String], dim: usize) -> Vec<(usize, f32)> {
    let mut counts: std::collections::BTreeMap<usize, f64> = Default::default();
    for f in features {
        *counts.entry(fnv1a(f) as usize & (dim - 1)).or_default() += 1.;
    }
    let norm = counts.values().map(|v| v * v).sum::<f64>().sqrt();
    if norm == 0. {
        return Vec::new();
    }
    counts
        .into_iter()
        .map(|(i, v)| (i, (v / norm) as f32))
        .collect()
}

/// Finds the sign-in codes in mail with a loaded model.
pub struct Detector {
    scorer: Box<dyn Scorer>,
    threshold: f32,
}

impl Detector {
    pub fn new(scorer: Box<dyn Scorer>, threshold: f32) -> Self {
        Self { scorer, threshold }
    }

    /// Each candidate's text and the model's probability that it is the
    /// message's code.
    pub fn scores(&self, subject: &str, body: &str) -> Vec<(String, f32)> {
        let text = Text::new(subject, body);
        let cands = text.candidates();
        let nc = cands.len();
        cands
            .into_iter()
            .filter_map(|(s, e)| {
                let x = vector(&text.features(subject, s, e, nc));
                let score = self.scorer.score(&x).ok()?;
                Some((text.slice(s, e), score))
            })
            .collect()
    }

    /// The distinct sign-in codes in a message, longest first (so a code
    /// isn't left half hidden by a shorter one inside it).
    pub fn codes(&self, subject: &str, body: &str) -> Vec<String> {
        let mut codes: Vec<String> = Vec::new();
        for (code, score) in self.scores(subject, body) {
            if score >= self.threshold && !codes.contains(&code) {
                codes.push(code);
            }
        }
        codes.sort_by_key(|c| std::cmp::Reverse(c.chars().count()));
        codes
    }
}

/// A code as it is typed into a sign-in form: without the whitespace or hyphens
/// that split it for reading, without a prefix before digits (Google's
/// "G-123456" is entered as "123456"), and in ASCII digits (forms take
/// "482913" for "４８２９１３" or "٤٨٢٩١٣").
pub fn copyable(code: &str) -> String {
    let code = code.trim();
    let code = match code.split_once('-') {
        Some((prefix, rest))
            if (1..=3).contains(&prefix.trim().len())
                && prefix.trim().bytes().all(|b| b.is_ascii_uppercase())
                && rest
                    .chars()
                    .all(|c| c.is_numeric() || c.is_whitespace() || c == '-') =>
        {
            rest
        }
        _ => code,
    };
    code.chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(ascii_digit)
        .collect()
}

/// A digit of another script as its ASCII digit; other characters as they are.
fn ascii_digit(c: char) -> char {
    const ZEROS: [u32; 19] = [
        0x0660, 0x06F0, 0x07C0, 0x0966, 0x09E6, 0x0A66, 0x0AE6, 0x0B66, 0x0BE6, 0x0C66, 0x0CE6,
        0x0D66, 0x0E50, 0x0ED0, 0x0F20, 0x1040, 0x17E0, 0x1810, 0xFF10,
    ];
    let code = u32::from(c);
    ZEROS
        .iter()
        .find(|&&zero| (zero..zero + 10).contains(&code))
        .and_then(|zero| char::from_digit(code - zero, 10))
        .unwrap_or(c)
}

/// Every string in `text` shaped like a sign-in code, whether or not the
/// model would take it for one (it only ever scores these), longest first:
/// what is hidden where a code must never show (notifications, widgets) or
/// before the model has read the message. No model is needed.
pub fn candidates(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for piece in pieces(text, MAX_TEXT / 2) {
        let t = Text::new(piece, "");
        for (s, e) in t.candidates_within(usize::MAX) {
            let code = t.slice(s, e);
            if !out.contains(&code) {
                out.push(code);
            }
        }
    }
    out.sort_by_key(|c| std::cmp::Reverse(c.chars().count()));
    out
}

/// `text` cut into pieces of at most about `most` characters, at line
/// breaks, or at spaces within a line longer than that.
fn pieces(text: &str, most: usize) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = text;
    while rest.chars().count() > most {
        let limit = rest.char_indices().nth(most).map_or(rest.len(), |(i, _)| i);
        let cut = rest[..limit]
            .rfind('\n')
            .or_else(|| rest[..limit].rfind(char::is_whitespace))
            .map_or(limit, |i| {
                i + rest[i..].chars().next().map_or(1, char::len_utf8)
            });
        out.push(&rest[..cut]);
        rest = &rest[cut..];
    }
    out.push(rest);
    out
}

/// The codes to hide in a message's `subject` and `body` (its text or
/// preview) where there is no Show code to click (notifications, widgets):
/// those the model finds when it is loaded, else every string shaped like
/// a code in either (`candidates`).
pub fn codes_to_hide(detector: Option<&Detector>, subject: &str, body: &str) -> Vec<String> {
    match detector {
        Some(detector) => detector.codes(subject, body),
        None => {
            let mut codes = candidates(subject);
            for code in candidates(body) {
                if !codes.contains(&code) {
                    codes.push(code);
                }
            }
            codes.sort_by_key(|c| std::cmp::Reverse(c.chars().count()));
            codes
        }
    }
}

/// `text` with every string shaped like a sign-in code hidden (see
/// `candidates`).
pub fn mask_all(text: &str) -> Cow<'_, str> {
    mask(text, &candidates(text))
}

/// `code` with its letters and digits replaced by bullets; separators stay.
fn bullets(code: &str) -> String {
    code.chars()
        .map(|c| if c.is_alphanumeric() { BULLET } else { c })
        .collect()
}

/// `text` with every whole occurrence of each code replaced by bullets.
/// Occurrences inside a longer number or Latin word are left alone.
pub fn mask<'a>(text: &'a str, codes: &[String]) -> Cow<'a, str> {
    let pairs: Vec<(String, String)> = codes.iter().map(|c| (c.clone(), bullets(c))).collect();
    replace_whole(text, &pairs)
}

struct VisChar {
    ch: char,
    start: usize,
    end: usize,
    sep_before: bool,
}

fn is_invisible_html_char(c: char) -> bool {
    matches!(
        c,
        '\u{00ad}'
            | '\u{034f}'
            | '\u{061c}'
            | '\u{200b}'..='\u{200f}'
            | '\u{2060}'..='\u{2064}'
            | '\u{feff}'
    )
}

fn decode_html_entity(ent: &str) -> Option<char> {
    if let Some(num) = ent.strip_prefix('#') {
        let val = if let Some(hex) = num.strip_prefix(['x', 'X']) {
            u32::from_str_radix(hex, 16).ok()?
        } else {
            num.parse::<u32>().ok()?
        };
        return char::from_u32(val);
    }
    match ent.to_ascii_lowercase().as_str() {
        "nbsp" | "ensp" | "emsp" | "thinsp" | "hairsp" | "numsp" | "punctsp" => Some(' '),
        "zwnj" | "zwj" | "shy" => Some('\u{200b}'),
        "hyphen" | "dash" => Some('-'),
        _ => None,
    }
}

/// Collect visible non-whitespace characters and their byte spans in `html`,
/// skipping comments, tags, attributes, and hidden `<style>`/`<script>`/`<head>`
/// blocks so codes split across separate elements (`<span>4</span><span>8</span>...`,
/// `<td>4</td><td width="8">&nbsp;</td><td>8</td>...`) can be veiled in place.
fn visible_html_chars(html: &str) -> Vec<VisChar> {
    const HIDDEN: &[&str] = &["style", "script", "head", "title"];
    let mut vis = Vec::new();
    let mut hidden: Vec<String> = Vec::new();
    let mut sep_before = true;
    let bytes = html.as_bytes();
    let mut i = 0;
    while i < html.len() {
        if bytes[i] == b'<' {
            if html[i..].starts_with("<!--") {
                i = html[i + 4..]
                    .find("-->")
                    .map_or(html.len(), |off| i + 4 + off + 3);
                continue;
            }
            let next_b = bytes.get(i + 1).copied();
            if next_b.is_some_and(|b| b.is_ascii_alphabetic() || matches!(b, b'/' | b'!' | b'?'))
                && let Some(off) = html[i..].find('>')
            {
                let tag = &html[i + 1..i + off];
                let closing = tag.starts_with('/');
                let name: String = tag
                    .trim_start_matches('/')
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == ':' || *c == '-')
                    .collect::<String>()
                    .to_ascii_lowercase();
                let base = name.rsplit(':').next().unwrap_or(&name).to_owned();
                if !closing
                    && base == "body"
                    && let Some(at) = hidden.iter().position(|h| h == "head")
                {
                    hidden.truncate(at);
                }
                if HIDDEN.contains(&base.as_str()) {
                    if closing {
                        if let Some(at) = hidden.iter().rposition(|h| *h == base) {
                            hidden.truncate(at);
                        }
                    } else if !tag.trim_end().ends_with('/') && hidden.len() < 64 {
                        hidden.push(base);
                    }
                } else {
                    sep_before = true;
                }
                i += off + 1;
                continue;
            }
        }
        if !hidden.is_empty() {
            i = bytes[i + 1..]
                .iter()
                .position(|&b| b == b'<')
                .map_or(html.len(), |off| i + 1 + off);
            continue;
        }
        if bytes[i] == b'&'
            && let Some(semi) = bytes[i + 1..html.len().min(i + 16)]
                .iter()
                .position(|&b| b == b';')
        {
            let ent = &html[i + 1..i + 1 + semi];
            if !ent.is_empty() && !ent.contains(['<', '&', ' ', '\n', '\t']) {
                let end = i + 1 + semi + 1;
                match decode_html_entity(ent) {
                    Some(c) if c.is_whitespace() || is_invisible_html_char(c) => {
                        sep_before = true;
                    }
                    Some(c) => {
                        vis.push(VisChar {
                            ch: c,
                            start: i,
                            end,
                            sep_before,
                        });
                        sep_before = false;
                    }
                    None => {
                        // Named entity like `&amp;` or `&copy;`: non-alnum boundary.
                        vis.push(VisChar {
                            ch: '\u{FFFD}',
                            start: i,
                            end,
                            sep_before,
                        });
                        sep_before = false;
                    }
                }
                i = end;
                continue;
            }
        }
        let ch = html[i..].chars().next().unwrap();
        let next = i + ch.len_utf8();
        if ch.is_whitespace() || is_invisible_html_char(ch) {
            sep_before = true;
        } else {
            vis.push(VisChar {
                ch,
                start: i,
                end: next,
                sep_before,
            });
            sep_before = false;
        }
        i = next;
    }
    vis
}

/// HTML with each code hidden in its text, but not in tags, attributes, or
/// `<style>`/`<script>` blocks (link addresses keep working). Handles codes
/// split across whitespace, `&nbsp;`, HTML comments, or separate elements
/// styled with CSS margin/padding (`<span>4</span><span>8</span>...`,
/// `<td>4</td><td>8</td>...`, `<div>4</div><div>8</div>...`).
pub fn mask_html<'a>(html: &'a str, codes: &[String]) -> Cow<'a, str> {
    if codes.is_empty() {
        return html.into();
    }
    let vis = visible_html_chars(html);
    if vis.is_empty() {
        return html.into();
    }
    let mut masked = vec![false; vis.len()];
    let mut any_masked = false;

    let mut patterns: Vec<Vec<char>> = Vec::new();
    for code in codes {
        let pat: Vec<char> = code.chars().filter(|c| !c.is_whitespace()).collect();
        if pat.len() >= 4 && !patterns.contains(&pat) {
            patterns.push(pat);
        }
        // If plain text used a hyphen between digits ("482-913") while HTML
        // split each digit into its own element without the hyphen, match the
        // digit sequence too.
        if code.contains('-') {
            let no_dash: Vec<char> = code
                .chars()
                .filter(|c| !c.is_whitespace() && *c != '-')
                .collect();
            if no_dash.len() >= 4
                && no_dash.iter().all(|c| c.is_numeric())
                && !patterns.contains(&no_dash)
            {
                patterns.push(no_dash);
            }
        }
    }

    const MAX_GAP_BYTES: usize = 2048;
    for pat in &patterns {
        let m = pat.len();
        if vis.len() < m {
            continue;
        }
        for idx in 0..=vis.len() - m {
            if vis[idx].ch != pat[0] {
                continue;
            }
            let left_ok = idx == 0 || vis[idx].sep_before || !is_joined(vis[idx - 1].ch);
            if !left_ok {
                continue;
            }
            let right_ok =
                idx + m == vis.len() || vis[idx + m].sep_before || !is_joined(vis[idx + m].ch);
            if !right_ok {
                continue;
            }
            let mut matched = true;
            for k in 1..m {
                if vis[idx + k].ch != pat[k]
                    || vis[idx + k].start.saturating_sub(vis[idx + k - 1].end) > MAX_GAP_BYTES
                {
                    matched = false;
                    break;
                }
            }
            if matched {
                for k in 0..m {
                    if vis[idx + k].ch.is_alphanumeric() {
                        masked[idx + k] = true;
                        any_masked = true;
                    }
                }
            }
        }
    }

    if !any_masked {
        return html.into();
    }
    let mut out = String::with_capacity(html.len());
    let mut last = 0;
    for (vc, is_masked) in vis.iter().zip(&masked) {
        if *is_masked {
            out.push_str(&html[last..vc.start]);
            out.push(BULLET);
            last = vc.end;
        }
    }
    out.push_str(&html[last..]);
    out.into()
}

fn replace_whole<'a>(text: &'a str, pairs: &[(String, String)]) -> Cow<'a, str> {
    let mut current: Cow<'a, str> = text.into();
    for (from, to) in pairs {
        if from.is_empty() || !current.contains(from.as_str()) {
            continue;
        }
        let mut out = String::with_capacity(current.len());
        let mut last = 0;
        for (at, _) in current.match_indices(from.as_str()) {
            let before = current[..at].chars().next_back();
            let after = current[at + from.len()..].chars().next();
            let whole = !before.is_some_and(is_joined) && !after.is_some_and(is_joined);
            if whole && at >= last {
                out.push_str(&current[last..at]);
                out.push_str(to);
                last = at + from.len();
            }
        }
        if last > 0 {
            out.push_str(&current[last..]);
            current = out.into();
        }
    }
    current
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::local_ai::runtime::NativeModel;

    fn model() -> NativeModel {
        NativeModel::load(&super::super::test_model(super::super::OTP.file)).expect("the OTP model")
    }

    #[test]
    fn codes_to_hide_use_the_model_else_the_pattern() {
        let detector = Detector::new(Box::new(model()), super::super::OTP.threshold);
        let (subject, body) = (
            "Your order #839201 has shipped",
            "Order #839201 is on its way.",
        );
        assert!(codes_to_hide(Some(&detector), subject, body).is_empty());
        assert_eq!(codes_to_hide(None, subject, body), ["839201"]);
        let (subject, body) = (
            "Acme sign-in",
            "Your verification code is 482913. It expires in 10 minutes.",
        );
        assert_eq!(codes_to_hide(Some(&detector), subject, body), ["482913"]);
        assert!(codes_to_hide(None, subject, body).contains(&"482913".to_owned()));
    }

    #[test]
    fn every_code_shaped_string_is_hidden_without_the_model() {
        assert_eq!(
            mask_all("482913 is your Acme verification code"),
            "•••••• is your Acme verification code"
        );
        assert_eq!(
            mask_all("Your order #839201 has shipped"),
            "Your order #•••••• has shipped"
        );
        assert_eq!(mask_all("Lunch on Friday?"), "Lunch on Friday?");
        let mut long = String::new();
        for i in 0..3000u32 {
            long.push_str(&format!("Line {i}\u{a0}code {}\n", 100_000 + i));
        }
        long.push_str(&"word ".repeat(9000));
        long.push_str("last 987654");
        let hidden = mask_all(&long);
        assert!(
            !hidden.contains("100000") && !hidden.contains("102999") && !hidden.contains("987654")
        );
        assert!(candidates(&long).len() > MAX_CANDIDATES);
    }

    #[test]
    fn matches_the_training_code() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("models/otp/parity.json");
        let cases: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let model = model();
        for case in cases.as_array().unwrap() {
            let subject = case["subject"].as_str().unwrap();
            let body = case["body"].as_str().unwrap();
            let text = Text::new(subject, body);
            let found = text.candidates();
            let want = case["candidates"].as_array().unwrap();
            assert_eq!(found.len(), want.len(), "candidates in {subject:?}");
            let nc = found.len();
            for ((s, e), w) in found.into_iter().zip(want) {
                assert_eq!(s as u64, w["start"].as_u64().unwrap(), "{subject:?}");
                assert_eq!(e as u64, w["end"].as_u64().unwrap(), "{subject:?}");
                let features = text.features(subject, s, e, nc);
                let expected: Vec<String> = w["features"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|f| f.as_str().unwrap().to_owned())
                    .collect();
                assert_eq!(features, expected, "features of {:?}", w["code"]);
                let x = vector(&features);
                let expected: Vec<(usize, f32)> = w["vector"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| {
                        (
                            p[0].as_u64().unwrap() as usize,
                            p[1].as_f64().unwrap() as f32,
                        )
                    })
                    .collect();
                assert_eq!(x.len(), expected.len());
                for ((i, v), (j, u)) in x.iter().zip(&expected) {
                    assert_eq!(i, j);
                    assert!((v - u).abs() < 1e-5, "{v} vs {u}");
                }
                let score = model.score(&x).unwrap();
                let want = w["score"].as_f64().unwrap() as f32;
                assert!(
                    (score - want).abs() < 1e-4,
                    "{:?}: {score} vs {want}",
                    w["code"]
                );
            }
        }
    }

    #[test]
    fn finds_the_code_and_not_the_other_numbers() {
        let detector = Detector::new(Box::new(model()), super::super::OTP.threshold);
        let codes = detector.codes(
            "Your Acme sign-in code",
            "Hi Sam,\n\nUse 739204 to sign in. It expires in 10 minutes.\n\nOrder #551920 is unaffected. Call 1-800-555-0199.\n© 2026 Acme, 500 Main St, Springfield, IL 62701",
        );
        assert_eq!(codes, ["739204"]);
        let none = detector.codes(
            "Your order #839201 has shipped",
            "Total: $45.10. Tracking number 9400111899223. Delivery on 2026-03-04.",
        );
        assert!(none.is_empty(), "{none:?}");
    }

    #[test]
    fn ignores_quora_digests_zip_codes_and_codeless_auth_links() {
        let detector = Detector::new(Box::new(model()), super::super::OTP.threshold);
        let negatives = [
            (
                "Quora Digest: Why do programmers write so much boilerplate code?",
                "Top stories for you\n\nWhy do programmers write so much boilerplate code?\nAnswered by Alex Chen · 2024\nIn modern software design, sharing code across teams requires careful verification. 14200 views · 1250 upvotes · Share\n\nThis email was sent by Quora (605 Castro Street, Mountain View, CA 94041).",
            ),
            (
                "Quora Digest",
                "Why does zip code 90210 sound so famous?\nAnswered by Bob\nThe postal code 90210 became iconic in the 1990s.\n\nSent by Quora, Inc., 605 Castro St, Mountain View, CA 94041.",
            ),
            (
                "Verify your address",
                "Hi Sam,\nTo verify your billing address, please confirm your ZIP code: 85140.",
            ),
            (
                "Your location",
                "Enter your ZIP code:\n94041\nTo find stores near you.",
            ),
            ("Update for zip code 85140", ""),
            (
                "Sign in to Notion",
                "Click the link below to sign in to your Notion account. This link is valid for 10 minutes and can only be used once.\n\nhttps://notion.test/auth?uid=482913\n\nNotion Labs, Inc.\n2300 Harrison Street, San Francisco, CA 94110",
            ),
            (
                "Quick feedback survey",
                "How easy was it to sign in today? Pick a rating from 1 to 5:\n\n1 2 3 4 5\n\nThanks!",
            ),
        ];
        for (subject, body) in negatives {
            let found = detector.codes(subject, body);
            assert!(found.is_empty(), "false positive in {subject:?}: {found:?}");
        }
        // Real OTP alongside a US ZIP code: veils ONLY the OTP.
        assert_eq!(
            detector.codes("Sign in code", "Code: 482913\nMesa, AZ 85201"),
            ["482913"]
        );
    }

    #[test]
    fn finds_and_veils_split_codes_across_whitespace_and_html_elements() {
        let detector = Detector::new(Box::new(model()), super::super::OTP.threshold);

        // Plain text with spaces and newlines.
        assert_eq!(
            detector.codes(
                "Your verification code",
                "Enter this code to sign in:\n\n4 8 2 9 1 3\n\nExpires in 10 minutes.",
            ),
            ["4 8 2 9 1 3"]
        );
        assert_eq!(
            detector.codes(
                "Your login code",
                "Use this code to verify your account:\n\nA B 1 2 C D\n\nExpires in 15 minutes.",
            ),
            ["A B 1 2 C D"]
        );

        // Separate <span> elements styled with CSS margin (no whitespace between tags).
        let span_html = r#"<p>Your verification code is:</p><div><span style="margin-right:8px">4</span><span style="margin-right:8px">8</span><span style="margin-right:8px">2</span><span style="margin-right:8px">9</span><span style="margin-right:8px">1</span><span>3</span></div><p>Expires in 10 minutes.</p>"#;
        let span_text = crate::sync::mime::html_to_text(span_html);
        let codes = detector.codes("Your verification code", &span_text);
        assert_eq!(codes, ["482913"]);
        assert_eq!(
            mask_html(span_html, &codes),
            r#"<p>Your verification code is:</p><div><span style="margin-right:8px">•</span><span style="margin-right:8px">•</span><span style="margin-right:8px">•</span><span style="margin-right:8px">•</span><span style="margin-right:8px">•</span><span>•</span></div><p>Expires in 10 minutes.</p>"#
        );

        // Separate <td> cells with spacer cells in between.
        let td_html = r#"<p>Enter this code to sign in:</p><table><tr><td style="padding:8px">A</td><td width="8">&nbsp;</td><td style="padding:8px">B</td><td width="8">&nbsp;</td><td style="padding:8px">1</td><td width="8">&nbsp;</td><td style="padding:8px">2</td><td width="8">&nbsp;</td><td style="padding:8px">C</td><td width="8">&nbsp;</td><td style="padding:8px">D</td></tr></table>"#;
        let td_text = crate::sync::mime::html_to_text(td_html);
        let codes = detector.codes("Your login code", &td_text);
        assert_eq!(codes, ["A B 1 2 C D"]);
        assert_eq!(copyable(&codes[0]), "AB12CD");
        assert_eq!(
            mask_html(td_html, &codes),
            r#"<p>Enter this code to sign in:</p><table><tr><td style="padding:8px">•</td><td width="8">&nbsp;</td><td style="padding:8px">•</td><td width="8">&nbsp;</td><td style="padding:8px">•</td><td width="8">&nbsp;</td><td style="padding:8px">•</td><td width="8">&nbsp;</td><td style="padding:8px">•</td><td width="8">&nbsp;</td><td style="padding:8px">•</td></tr></table>"#
        );

        // Separate inline-block <div> elements (html_to_text puts each digit on its own line).
        let div_html = r#"<p>Use this verification code:</p><div style="display:inline-block;margin:4px">4</div><div style="display:inline-block;margin:4px">8</div><div style="display:inline-block;margin:4px">2</div><div style="display:inline-block;margin:4px">9</div><div style="display:inline-block;margin:4px">1</div><div style="display:inline-block;margin:4px">3</div><p>Valid for 10 minutes.</p>"#;
        let div_text = crate::sync::mime::html_to_text(div_html);
        let codes = detector.codes("Sign in to Stripe", &div_text);
        assert_eq!(codes, ["4\n8\n2\n9\n1\n3"]);
        assert_eq!(copyable(&codes[0]), "482913");
        assert_eq!(
            mask_html(div_html, &codes),
            r#"<p>Use this verification code:</p><div style="display:inline-block;margin:4px">•</div><div style="display:inline-block;margin:4px">•</div><div style="display:inline-block;margin:4px">•</div><div style="display:inline-block;margin:4px">•</div><div style="display:inline-block;margin:4px">•</div><div style="display:inline-block;margin:4px">•</div><p>Valid for 10 minutes.</p>"#
        );

        // Style block untouched and multipart mismatch (contiguous code in plain text, split in HTML).
        let style_html = r#"<style>.c { color: #482913; }</style><p><span>4</span><!-- --><span>8</span><span>2</span><span>9</span><span>1</span><span>3</span></p>"#;
        assert_eq!(
            mask_html(style_html, &["482913".to_owned()]),
            r#"<style>.c { color: #482913; }</style><p><span>•</span><!-- --><span>•</span><span>•</span><span>•</span><span>•</span><span>•</span></p>"#
        );
    }

    #[test]
    fn mask_html_survives_multibyte_text_near_entities_and_hidden_tags() {
        // Marketing mail pads previews with `&zwnj;` runs, putting a multibyte char
        // within the entity lookahead window.
        let html = "<p>a&x\u{200c}\u{200c}\u{200c}\u{200c}\u{200c}\u{200c} 482913</p><style>\u{200c}é</style>";
        let masked = mask_html(html, &["482913".to_owned()]);
        assert!(masked.contains("••••••"));
        assert!(masked.ends_with("<style>\u{200c}é</style>"));
    }

    #[test]
    fn finds_codes_in_many_languages_and_scripts() {
        let detector = Detector::new(Box::new(model()), super::super::OTP.threshold);
        let cases = [
            (
                "登录验证",
                "您的验证码是739204，5分钟内有效。订单号：20260304",
                "739204",
            ),
            (
                "認証コード",
                "ログイン確認コード：４８２９１３\n有効期限：10分",
                "４８２９１３",
            ),
            (
                "인증번호",
                "로그인 인증번호는 [551203] 입니다. 5분 이내에 입력해 주세요.",
                "551203",
            ),
            (
                "رمز التحقق",
                "رمز التحقق الخاص بك هو ٧٣٩٢٠٤ صالح لمدة 10 دقائق",
                "٧٣٩٢٠٤",
            ),
            (
                "Код подтверждения",
                "Ваш код подтверждения: 7731. Заказ №558120 отправлен.",
                "7731",
            ),
            (
                "सत्यापन कोड",
                "आपका सत्यापन कोड 482913 है। इसे किसी के साथ साझा न करें।",
                "482913",
            ),
            (
                "Doğrulama kodu",
                "Doğrulama kodunuz: 615 204. Kodu kimseyle paylaşmayın.",
                "615 204",
            ),
            ("รหัสยืนยัน", "รหัสยืนยันของคุณคือ 902817 ห้ามบอกรหัสนี้กับผู้อื่น", "902817"),
        ];
        for (subject, body, code) in cases {
            assert_eq!(detector.codes(subject, body), [code], "{subject}");
        }
        assert!(
            detector
                .codes("ご注文の確認", "注文番号：58194433\n合計金額：¥4,500")
                .is_empty()
        );
    }

    #[test]
    fn finds_codes_far_from_the_words_naming_them() {
        let detector = Detector::new(Box::new(model()), super::super::OTP.threshold);
        let cases = [
            (
                "こんにちは。\n\n293393は、ご自身またはお子様のアカウントに対してリクエストされたRobloxのワンタイムコードです。ログインするには、このコードをログイン画面に入力してください。このコードは15分で期限切れになります。",
                "293393",
            ),
            (
                "Hallo,\n\ndies ist ein einmaliger Roblox-Code, der für ein Konto angefordert wurde, das dir oder deinem Kind gehört: 456360. Gib ihn im Anmeldebildschirm ein, um dich anzumelden. Der Code ist 15 Minuten lang gültig.",
                "456360",
            ),
        ];
        for (body, code) in cases {
            assert_eq!(detector.codes("", body), [code], "{body}");
            assert_eq!(detector.codes("Roblox", body), [code], "{body}");
        }
    }

    #[test]
    fn finds_codes_in_hyphenated_groups() {
        let detector = Detector::new(Box::new(model()), super::super::OTP.threshold);
        let body = "Sign in to Bluesky\nWe received a sign-in request for the account\n@juliaoverflow.com.\nUse the code below to sign in.\nBAJ6K-654XM\nIf this wasn't you, we recommend taking steps to\nprotect your account by\nchanging your password.\nBluesky, the social internet";
        for subject in ["We received a sign in request for your account", ""] {
            assert_eq!(detector.codes(subject, body), ["BAJ6K-654XM"], "{subject}");
        }
        let text = Text::new("", "Call 800-555-0199, ZIP 94043-1351, on 2026-03-04.");
        assert!(text.candidates().is_empty());
    }

    #[test]
    fn codes_are_copied_as_they_are_typed() {
        assert_eq!(copyable("482913"), "482913");
        assert_eq!(copyable("482 913"), "482913");
        assert_eq!(copyable("482-913"), "482913");
        assert_eq!(copyable("4 8 2 9 1 3"), "482913");
        assert_eq!(copyable("4\n8\n2\n9\n1\n3"), "482913");
        assert_eq!(copyable("A B 1 2 C D"), "AB12CD");
        assert_eq!(copyable("G-551203"), "551203");
        assert_eq!(copyable("G-4 8 2 9 1 3"), "482913");
        assert_eq!(copyable("AB12CD"), "AB12CD");
        assert_eq!(copyable("AB-12CD"), "AB12CD");
        assert_eq!(copyable("４８２９１３"), "482913");
        assert_eq!(copyable("４ ８ ２ ９ １ ３"), "482913");
        assert_eq!(copyable("١٢٣ ٤٥٦"), "123456");
        assert_eq!(copyable("۸۲۵۶"), "8256");
    }

    #[test]
    fn masks_whole_codes_in_text_and_html_text() {
        let codes = vec!["482 913".to_owned(), "G-551203".to_owned()];
        assert_eq!(
            mask("Code 482 913 or G-551203; not 1482 9130.", &codes),
            "Code ••• ••• or •-••••••; not 1482 9130."
        );
        assert!(matches!(mask("nothing", &codes), Cow::Borrowed(_)));
        let cjk = vec!["739204".to_owned(), "４８２９１３".to_owned()];
        assert_eq!(
            mask(
                "您的验证码是739204，请勿泄露。コード：４８２９１３です",
                &cjk
            ),
            "您的验证码是••••••，请勿泄露。コード：••••••です"
        );
        assert_eq!(
            mask_html(
                r#"<a href="https://x.test/?c=G-551203">G-551203</a><td>482&nbsp;913</td>"#,
                &codes
            ),
            r#"<a href="https://x.test/?c=G-551203">•-••••••</a><td>•••&nbsp;•••</td>"#
        );
    }
}
