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
pub const DIM: usize = 1 << 16;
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
    "cap",
    "郵便番号",
    "邮编",
    "邮政编码",
    "郵遞區號",
    "우편번호",
    "postnummer",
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
    "invite code",
    "invitation code",
    "booking code",
    "reservation code",
    "pickup code",
    "pick-up code",
    "locker code",
    "door code",
    "gate code",
    "wifi code",
    "wi-fi code",
    "class code",
    "classroom code",
    "game pin",
    "game code",
    "parking code",
    "approval code",
    "claim code",
    "warranty code",
    "member code",
    "loyalty code",
    "short code",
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
    "código de cupom",
    "código de desconto",
    "código de reserva",
    "code promo",
    "code de réservation",
    "codice di prenotazione",
    "gutscheincode",
    "rabattcode",
    "buchungscode",
    "abholcode",
    "промокод",
    "код ошибки",
    "код заказа",
    "код бронирования",
    "クーポンコード",
    "予約確認コード",
    "优惠码",
    "优惠代码",
    "折扣码",
    "할인코드",
    "할인 코드",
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

const FOOTER_MARKERS: &[&str] = &[
    "unsubscribe",
    "manage preferences",
    "email preferences",
    "privacy policy",
    "all rights reserved",
    "this email was sent by",
    "you are receiving this email",
    "abmelden",
    "désabonner",
    "cancelar suscripción",
    "darse de baja",
    "配信停止",
    "退订",
    "구독 취소",
    "отписаться",
];

const STREET_SUFFIXES: &[&str] = &[
    "street",
    "st",
    "ave",
    "avenue",
    "blvd",
    "boulevard",
    "rd",
    "road",
    "dr",
    "drive",
    "ln",
    "lane",
    "way",
    "pkwy",
    "parkway",
    "plaza",
    "terrace",
    "hwy",
    "highway",
    "strasse",
    "straße",
    "rue",
    "calle",
    "via",
];

const LOC_PREFIX_WORDS: &[&str] = &[
    "pmb",
    "suite",
    "ste",
    "apt",
    "room",
    "hall",
    "ext",
    "extension",
    "port",
    "pid",
    "terminal",
    "gate",
    "line",
    "block",
    "nonce",
];

const POSTCODE_SHAPES: &[&str] = &[
    "A9A 9A9", "AA9A 9AA", "A9A 9AA", "AA9 9AA", "AA99 9AA", "A99 9AA", "A99 A999",
];

const UNIT_SUFFIXES: &[&str] = &[
    "GB", "MB", "KB", "TB", "PB", "GHZ", "MHZ", "KHZ", "HZ", "MM", "CM", "KM", "ML", "MG", "KG",
    "LB", "LBS", "OZ", "FT", "PX", "DPI", "FPS", "RPM", "MAH", "WH", "KW", "MW", "P",
];

const NEG_CONCEPTS: &[&str] = &[
    "order",
    "money",
    "shipping",
    "contact",
    "promo",
    "reference",
    "address",
    "digest",
    "stats",
    "tech",
    "travel_event",
    "physical_access",
];

const OTP_SUPPORT_CONCEPTS: &[&str] = &["verify", "signin", "once", "expire", "share", "enter"];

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

fn is_email_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '+' | '-' | '%')
}

fn is_monotonic_digits(core: &str) -> bool {
    if core.len() < 4 || !core.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let bytes = core.as_bytes();
    bytes.windows(2).all(|w| w[1] == w[0] + 1) || bytes.windows(2).all(|w| w[0] == w[1] + 1)
}

fn alpha_then_digits_kind(core: &str) -> Option<(usize, usize)> {
    if !core.is_ascii() {
        return None;
    }
    let bytes = core.as_bytes();
    let i = bytes.iter().take_while(|b| b.is_ascii_uppercase()).count();
    if i == 0 || i == bytes.len() {
        return None;
    }
    if bytes[i..].iter().all(|b| b.is_ascii_digit()) {
        Some((i, bytes.len() - i))
    } else {
        None
    }
}

fn is_digits_unit(core: &str) -> bool {
    if !core.is_ascii() {
        return false;
    }
    let bytes = core.as_bytes();
    let i = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    if i < 2 || i == bytes.len() {
        return false;
    }
    UNIT_SUFFIXES.contains(&&core[i..])
}

fn is_word_digit_word(core: &str) -> bool {
    if core.len() < 6 || !core.is_ascii() {
        return false;
    }
    let bytes = core.as_bytes();
    let i = bytes.iter().take_while(|b| b.is_ascii_uppercase()).count();
    if i < 3 || i + 3 > bytes.len() {
        return false;
    }
    bytes[i].is_ascii_digit() && bytes[i + 1..].iter().all(|b| b.is_ascii_uppercase())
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
            // US/NANP phone numbers formatted as "(415) 555-0199" or "(415)555-0199".
            if core.chars().count() == 8 {
                let cvec: Vec<char> = core.chars().collect();
                if cvec[3] == '-'
                    && cvec[..3].iter().all(|c| c.is_numeric())
                    && cvec[4..].iter().all(|c| c.is_numeric())
                {
                    let mut k = s;
                    while k > 0 && matches!(self.chars[k - 1], ' ' | '\u{00a0}') {
                        k -= 1;
                    }
                    if k >= 5
                        && self.chars[k - 1] == ')'
                        && self.chars[k - 5] == '('
                        && self.chars[k - 4..k - 1].iter().all(|c| c.is_numeric())
                    {
                        continue;
                    }
                }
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
        if i >= 3
            && self.chars[i - 3..i] == ['U', 'S', 'A']
            && (i == 3 || !self.chars[i - 4].is_ascii_alphabetic())
        {
            let mut j = i - 3;
            while j > 0 && matches!(self.chars[j - 1], ' ' | '\u{00a0}' | ',') {
                j -= 1;
            }
            i = j;
        } else if i >= 2
            && self.chars[i - 2..i] == ['U', 'S']
            && (i == 2 || !self.chars[i - 3].is_ascii_alphabetic())
        {
            let mut j = i - 2;
            while j > 0 && matches!(self.chars[j - 1], ' ' | '\u{00a0}' | ',') {
                j -= 1;
            }
            i = j;
        }
        if i < 2 {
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

    fn is_in_email(&self, start: usize, end: usize) -> bool {
        let mut j = end;
        let rlim = self.chars.len().min(end + 40);
        while j < rlim && is_email_char(self.chars[j]) {
            j += 1;
        }
        if j < self.chars.len() && self.chars[j] == '@' {
            let mut k = j + 1;
            let dlim = self.chars.len().min(k + 60);
            let mut has_dot = false;
            while k < dlim {
                let c = self.chars[k];
                if c.is_whitespace()
                    || matches!(
                        c,
                        '<' | '>' | '"' | '\'' | '(' | ')' | '[' | ']' | ',' | ';' | ':'
                    )
                {
                    break;
                }
                if c == '.' {
                    has_dot = true;
                }
                k += 1;
            }
            if has_dot && k > j + 3 {
                return true;
            }
        }
        let mut i = start;
        let llim = start.saturating_sub(40);
        while i > llim && is_email_char(self.chars[i - 1]) {
            i -= 1;
        }
        i > 1 && self.chars[i - 1] == '@' && is_email_char(self.chars[i - 2])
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
        cand_idx: usize,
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
        let sh = shape(&code);
        f.push(format!("shape:{sh}"));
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
        let mut is_split_chars = false;
        if has_sep {
            f.push("sep".into());
            let parts: Vec<&str> = code
                .split(|c: char| c.is_whitespace() || c == '-')
                .filter(|p| !p.is_empty())
                .collect();
            if parts.len() >= 4 && parts.iter().all(|p| p.chars().count() == 1) {
                f.push("split:chars".into());
                is_split_chars = true;
            } else if parts.len() >= 2 {
                f.push("split:groups".into());
            }
        }
        if code.contains('\n') {
            f.push("split:lines".into());
        }
        let has_prefix = code.find('-').is_some_and(|p| {
            (1..=3).contains(&p) && code[..p].bytes().all(|b| b.is_ascii_uppercase())
        });
        if has_prefix {
            f.push("has_prefix".into());
        }
        let mut is_monotonic = false;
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
            if is_monotonic_digits(&core) {
                f.push("seq:monotonic".into());
                is_monotonic = true;
            }
        }
        if core.chars().count() >= 4 {
            let mut distinct = Vec::new();
            for c in core.chars() {
                if !distinct.contains(&c) {
                    distinct.push(c);
                    if distinct.len() > 2 {
                        break;
                    }
                }
            }
            if distinct.len() <= 2 {
                f.push("seq:repeat".into());
            }
        }
        let mut is_word_digits = false;
        if !all_digits
            && !has_prefix
            && !code.contains('-')
            && !code.chars().any(char::is_whitespace)
        {
            if let Some((nl, nd)) = alpha_then_digits_kind(&core) {
                if nl >= 3 && nd >= 2 {
                    f.push("shape:word_digits".into());
                    is_word_digits = true;
                } else if nl == 2 && nd >= 3 {
                    f.push("shape:alpha2_digits".into());
                    is_word_digits = true;
                }
            } else if is_digits_unit(&core) {
                f.push("shape:digits_unit".into());
            } else if is_word_digit_word(&core) {
                f.push("shape:word_digit_word".into());
                is_word_digits = true;
            }
        }
        if POSTCODE_SHAPES.contains(&sh.as_str()) {
            f.push("ctx:postcode_shape".into());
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
        let is_ownline = line == code;
        if is_ownline {
            f.push("ownline".into());
        }
        f.push(format!("line:{}", (line.chars().count() / 10).min(10)));

        let subj_len = self.subject_len;
        let body_start = self.chars.len().min(subj_len + 1);
        let body_len = self.chars.len() - body_start;
        let in_subject = start < subj_len;
        if in_subject {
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
        f.push(
            match cand_idx {
                0 => "cand_idx:0",
                1 => "cand_idx:1",
                2..=3 => "cand_idx:2-3",
                _ => "cand_idx:4+",
            }
            .into(),
        );
        if num_cands > 1 {
            if cand_idx == 0 {
                f.push("cand_first".into());
            }
            if cand_idx + 1 == num_cands {
                f.push("cand_last".into());
            }
        }

        let sw = words(subject, true);
        let sw = &sw[..sw.len().min(SUBJECT_WORDS)];
        for w in sw {
            f.push(format!("S:{w}"));
            f.push(format!("SP:{}", prefix(w)));
        }
        for pair in sw[..sw.len().min(8)].windows(2) {
            f.push(format!("SB:{}_{}", pair[0], pair[1]));
        }

        let mut local_c: Vec<&'static str> = Vec::new();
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
                if matches!(region, "CNL" | "CNR") && !local_c.contains(&name) {
                    local_c.push(name);
                }
            }
        }

        let line_left = self.slice(line_start, start);
        let line_right = self.slice(end, line_end);
        let sent_left = self.sentence_left(start);
        let sent_right = self.sentence_right(end);
        let llw_whole = words(&line_left, false);
        let lrw_whole = words(&line_right, false);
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
        let mut regions: Vec<(&str, Vec<String>)> = vec![
            ("CWL", words(&left, false)),
            ("CWR", words(&right, false)),
            ("CWS", words(subject, false)),
            ("CLL", llw_whole.clone()),
            ("CLR", lrw_whole.clone()),
            ("CSL", words(&sent_left, false)),
            ("CSR", words(&sent_right, false)),
        ];
        if !prev_line.is_empty() {
            regions.push(("CPL", words(&prev_line, false)));
        }
        let mut cpl_c: Vec<&'static str> = Vec::new();
        let mut subj_c: Vec<&'static str> = Vec::new();
        let mut win_c: Vec<&'static str> = Vec::new();
        for (region, ws) in &regions {
            for name in concepts_v2(ws) {
                f.push(format!("{region}:{name}"));
                if matches!(*region, "CLL" | "CLR" | "CSL" | "CSR" | "CPL")
                    && !local_c.contains(&name)
                {
                    local_c.push(name);
                }
                if matches!(*region, "CWL" | "CWR") && !win_c.contains(&name) {
                    win_c.push(name);
                }
                if *region == "CPL" && !cpl_c.contains(&name) {
                    cpl_c.push(name);
                }
                if *region == "CWS" && !subj_c.contains(&name) {
                    subj_c.push(name);
                }
            }
        }

        if self.is_us_state_zip(start, &code) {
            f.push("ctx:us_state_zip".into());
        }
        let near_left_text = self.slice(start.saturating_sub(45), start).to_lowercase();
        let near_left_tail6 = self.slice(start.saturating_sub(6), start);
        if near_left_tail6.contains('〒')
            || words(&near_left_text, false)
                .iter()
                .any(|w| ZIP_LABEL_WORDS.contains(&w.as_str()))
        {
            f.push("ctx:zip_label".into());
        }
        let is_non_otp_code = NON_OTP_CODE_PHRASES
            .iter()
            .any(|phrase| near_left_text.contains(phrase));
        if is_non_otp_code {
            f.push("ctx:non_otp_code".into());
        }
        if self.is_in_url(start) {
            f.push("ctx:in_url".into());
        }
        if self.is_in_email(start, end) {
            f.push("ctx:in_email".into());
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

        let mut in_footer = false;
        if !in_subject && start > body_start {
            let pre_footer = self
                .slice(body_start.max(start.saturating_sub(500)), start)
                .to_lowercase();
            if FOOTER_MARKERS.iter().any(|m| pre_footer.contains(m)) {
                f.push("ctx:in_footer".into());
                in_footer = true;
            }
        }

        let mut is_street_addr = false;
        if all_digits
            && core.is_ascii()
            && (4..=5).contains(&core.len())
            && lrw_whole
                .iter()
                .take(4)
                .any(|w| STREET_SUFFIXES.contains(&w.as_str()))
        {
            is_street_addr = true;
        }
        if !is_street_addr
            && let Some(last) = llw_whole.last()
            && (LOC_PREFIX_WORDS.contains(&last.as_str())
                || (llw_whole.len() >= 2
                    && last == "box"
                    && matches!(llw_whole[llw_whole.len() - 2].as_str(), "po" | "o")))
        {
            is_street_addr = true;
        }
        if is_street_addr {
            f.push("ctx:street_addr".into());
        }

        let body_head_c = if body_len > 0 {
            concepts_v2(&words(&self.slice(body_start, body_start + 2000), false))
        } else {
            Vec::new()
        };
        let has_local_code = local_c.contains(&"code");
        let has_local_otp = local_c.iter().any(|c| OTP_SUPPORT_CONCEPTS.contains(c));
        let has_local_neg = local_c.iter().any(|c| NEG_CONCEPTS.contains(c));
        let has_win_neg = win_c.iter().any(|c| NEG_CONCEPTS.contains(c));
        let has_subj_code = subj_c.contains(&"code");
        let has_subj_otp = has_subj_code
            || subj_c
                .iter()
                .any(|c| matches!(*c, "verify" | "signin" | "once"));
        let has_subj_neg = subj_c.iter().any(|c| NEG_CONCEPTS.contains(c));

        f.push(if has_local_code {
            "sum:local_code".into()
        } else {
            "sum:no_local_code".into()
        });
        f.push(if has_local_otp {
            "sum:local_otp".into()
        } else {
            "sum:no_local_otp".into()
        });
        f.push(if has_local_neg {
            "sum:local_neg".into()
        } else {
            "sum:no_local_neg".into()
        });
        if has_win_neg {
            f.push("sum:win_neg".into());
        }
        if body_len > 0 {
            f.push(if body_head_c.contains(&"code") {
                "sum:body_code".into()
            } else {
                "sum:no_body_code".into()
            });
            if body_head_c.contains(&"linkonly") {
                f.push("sum:body_linkonly".into());
            }
        }
        f.push(if has_subj_code {
            "sum:subj_code".into()
        } else {
            "sum:no_subj_code".into()
        });
        if has_subj_otp {
            f.push("sum:subj_otp".into());
        }
        if has_subj_neg {
            f.push("sum:subj_neg".into());
        }

        if has_local_code && is_non_otp_code {
            f.push("x:code+non_otp".into());
        }
        if has_local_code && has_local_neg {
            f.push("x:code+local_neg".into());
        }
        if has_local_code && has_win_neg {
            f.push("x:code+win_neg".into());
        }
        if has_local_code && has_subj_neg {
            f.push("x:code+subj_neg".into());
        }
        if has_local_code && !has_local_neg && !has_subj_neg && !is_non_otp_code {
            f.push("x:code+clean".into());
        }
        if is_ownline {
            if cpl_c.contains(&"code") {
                f.push("x:ownline+cpl_code".into());
            }
            if cpl_c.iter().any(|c| NEG_CONCEPTS.contains(c)) {
                f.push("x:ownline+cpl_neg".into());
            }
            if !cpl_c.contains(&"code")
                && !cpl_c
                    .iter()
                    .any(|c| matches!(*c, "verify" | "signin" | "once" | "enter"))
            {
                f.push("x:ownline+no_cpl_otp".into());
            }
        }
        if body_len > 0 && !body_head_c.contains(&"code") && body_head_c.contains(&"linkonly") {
            f.push("x:no_code+linkonly".into());
        }
        if in_footer && !has_local_code {
            f.push("x:footer+no_code".into());
        }
        if in_subject && has_subj_neg {
            f.push("x:subj+neg".into());
        }
        if in_subject && has_subj_code && !has_subj_neg && !is_non_otp_code {
            f.push("x:subj+clean_code".into());
        }
        if is_split_chars && is_monotonic {
            f.push("x:split+monotonic".into());
        }
        if is_word_digits && (has_local_neg || has_subj_neg) {
            f.push("x:word_digits+neg".into());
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
            .enumerate()
            .filter_map(|(ci, (s, e))| {
                let x = vector(&text.features(subject, s, e, nc, ci));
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
            serde_json::from_str(&crate::sys::fs::read_to_string(path).unwrap()).unwrap();
        let model = model();
        for case in cases.as_array().unwrap() {
            let subject = case["subject"].as_str().unwrap();
            let body = case["body"].as_str().unwrap();
            let text = Text::new(subject, body);
            let found = text.candidates();
            let want = case["candidates"].as_array().unwrap();
            assert_eq!(found.len(), want.len(), "candidates in {subject:?}");
            let nc = found.len();
            for (ci, ((s, e), w)) in found.into_iter().zip(want).enumerate() {
                assert_eq!(s as u64, w["start"].as_u64().unwrap(), "{subject:?}");
                assert_eq!(e as u64, w["end"].as_u64().unwrap(), "{subject:?}");
                let features = text.features(subject, s, e, nc, ci);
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
                "Hi Sam,\nTo verify your billing address, please confirm your ZIP code: 62701.",
            ),
            (
                "Your location",
                "Enter your ZIP code:\n94041\nTo find stores near you.",
            ),
            ("Update for zip code 62701", ""),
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

        let hard_negatives = [
            (
                "Reservation confirmed",
                "Your Airbnb stay in Austin is confirmed!\n\nConfirmation code\nHM4K9X2P\n\nCheck-in: Friday, Mar 14.",
            ),
            (
                "Your Delta flight is confirmed",
                "Confirmation code: K9M2X4\nFlight DL1284 from SFO to JFK.",
            ),
            (
                "Your exclusive code is ready",
                "Use the code below at checkout to save 25%:\n\nSAVE2026\n\nValid through Friday.",
            ),
            ("Free Delivery | Use Code: TIME2EAT", ""),
            (
                "Your Amazon Hub Locker pickup code",
                "Your package is ready for pickup at Locker Willow.\n\nPickup code: 482913\n\nPick up within 3 days.",
            ),
            (
                "Payment approved at Whole Foods",
                "Amount: $84.20\nCard ending in 4829\nApproval code: 084921\nDate: 2026-03-14",
            ),
            (
                "You are invited to Bluesky!",
                "Here is your invite code to join the waitlist:\n\nBSKY-4829-1307\n\nShare it with a friend!",
            ),
            ("SanDisk Ultra 128GB microSDXC...", ""),
            (
                "Your Mobile eSIM Activation Code for line (415) 555-0199 is here",
                "",
            ),
            ("Re: [AB-CDE-1234] Deleting Example account", ""),
            (
                "[AppProject] [AB1-T13 Pin Groups] Task marked \"Closed\"",
                "",
            ),
            (
                "Your shipment is on the way 123456789012",
                "To Sam Example 548 Market Rd Phoenix, AZ, US 85001 Ship date Mon 03/14/2026",
            ),
        ];
        for (subject, body) in hard_negatives {
            let found = detector.codes(subject, body);
            assert!(found.is_empty(), "false positive in {subject:?}: {found:?}");
        }

        // Dual magic-link + OTP email veils ONLY the OTP, not the URL ID or address.
        assert_eq!(
            detector.codes(
                "Sign in to Notion",
                "Click the link below to sign in to Notion:\nhttps://notion.so/login?token=918273\n\nOr enter this temporary login code:\n\n482913\n\nExpires in 10 minutes.\n\nNotion Labs, Inc., 2300 Harrison Street, San Francisco, CA 94110",
            ),
            ["482913"]
        );
        assert_eq!(
            detector.codes("Your authentication token is 482913", ""),
            ["482913"]
        );
        assert_eq!(
            detector.codes("Example email verification C7Z8", ""),
            ["C7Z8"]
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

    #[test]
    #[ignore]
    fn otp_in_a_real_cache() {
        let Some(dir) = std::env::var_os("PICACHO_DIAG_DIR") else {
            return;
        };
        let model_path = std::env::var_os("PICACHO_DIAG_MODEL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| super::super::test_model(super::super::OTP.file));
        let loaded = NativeModel::load(&model_path).expect("load model");
        let th = loaded.threshold;
        let detector = Detector::new(Box::new(loaded), th);
        let store = crate::manage::store::Store::open(std::path::Path::new(&dir)).unwrap();
        let redact = |s: &str| -> String {
            let mut out = String::with_capacity(s.len().min(200));
            let mut in_url = false;
            for tok in s.split_whitespace() {
                if tok.contains("://") || tok.starts_with("www.") {
                    out.push_str("<url> ");
                    in_url = true;
                    continue;
                }
                let _ = in_url;
                in_url = false;
                if tok.contains('@') && tok.contains('.') {
                    out.push_str("<email> ");
                    continue;
                }
                let digits = tok.chars().filter(|c| c.is_numeric()).count();
                if digits >= 4 {
                    for c in tok.chars() {
                        if c.is_numeric() {
                            out.push('9');
                        } else if c.is_ascii_uppercase() {
                            out.push('A');
                        } else {
                            out.push(c);
                        }
                    }
                    out.push(' ');
                } else {
                    out.push_str(tok);
                    out.push(' ');
                }
                if out.len() >= 180 {
                    break;
                }
            }
            out.trim().to_owned()
        };
        let mut total_msgs = 0usize;
        let mut msgs_with_cands = 0usize;
        let mut total_cands = 0usize;
        let mut pos_hits: Vec<(f32, String, String, String)> = Vec::new();
        let mut borderline: Vec<(f32, String, String, String)> = Vec::new();
        let mut low_otp_like: Vec<(f32, String, String, String)> = Vec::new();
        store
            .for_each_diag_text(|subject, body| {
                total_msgs += 1;
                let text = Text::new(subject, body);
                let cands = text.candidates();
                if cands.is_empty() {
                    return;
                }
                msgs_with_cands += 1;
                total_cands += cands.len();
                let nc = cands.len();
                for (ci, (s, e)) in cands.into_iter().enumerate() {
                    let x = vector(&text.features(subject, s, e, nc, ci));
                    let Ok(score) = detector.scorer.score(&x) else {
                        continue;
                    };
                    let code = text.slice(s, e);
                    let sh = shape(&code);
                    let ctx_l = text.slice(s.saturating_sub(70), s);
                    let ctx_r = text.slice(e, (e + 70).min(text.chars.len()));
                    let snippet = format!("{} [{}] {}", redact(&ctx_l), sh, redact(&ctx_r));
                    let rsubj = redact(subject);
                    if score >= th {
                        pos_hits.push((score, sh, rsubj, snippet));
                    } else if score >= 0.15 {
                        borderline.push((score, sh, rsubj, snippet));
                    } else if score >= 0.02
                        && (rsubj.to_lowercase().contains("code")
                            || rsubj.to_lowercase().contains("verif")
                            || rsubj.to_lowercase().contains("otp")
                            || rsubj.to_lowercase().contains("sign")
                            || rsubj.to_lowercase().contains("login"))
                    {
                        low_otp_like.push((score, sh, rsubj, snippet));
                    }
                }
            })
            .unwrap();
        println!(
            "SCANNED {total_msgs} msgs ({msgs_with_cands} with cands, {total_cands} total cands), \
             hits(>={th:.2})={}, borderline(0.15..{th:.2})={}, low_otp_like={}",
            pos_hits.len(),
            borderline.len(),
            low_otp_like.len()
        );
        pos_hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("\n=== POSITIVE HITS (lowest score first, up to 120) ===");
        for (sc, sh, subj, snip) in pos_hits.iter().take(120) {
            println!("  POS {sc:.3} [{sh:12}] subj={subj:?} | {snip}");
        }
        borderline.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("\n=== BORDERLINE NEGATIVES (highest score first, up to 80) ===");
        for (sc, sh, subj, snip) in borderline.iter().take(80) {
            println!("  BRD {sc:.3} [{sh:12}] subj={subj:?} | {snip}");
        }
        low_otp_like.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("\n=== LOW OTP-LIKE (up to 40) ===");
        for (sc, sh, subj, snip) in low_otp_like.iter().take(40) {
            println!("  LOW {sc:.3} [{sh:12}] subj={subj:?} | {snip}");
        }
    }
}
