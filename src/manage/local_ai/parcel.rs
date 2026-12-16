//! Tracking number confirmation, with Vast Parcel: a number that has a
//! carrier's format and check digit (see `manage::parcels`) can still be an
//! order, invoice, SKU, phone or company-registration number. About one random
//! 10- or 12-digit number in ten passes some carrier's check. The model decides
//! from the context around each candidate whether the message gives it as a
//! tracking number.
//!
//! Features are built exactly as `models/parcel/features.py` builds them for
//! training (`lexicon_v2.json` compiled in); `models/parcel/parity.json` checks
//! that Rust and Python agree. `concepts` still uses v1 `lexicon.json` for
//! `manage::parcels::{text, words}` heuristics.
use super::otp::{self, CONTEXT, NEAR, SUBJECT_WORDS, Text, WINDOW, vector_in, words};
use super::runtime::Scorer;
use std::sync::LazyLock;

/// The hashed feature space for Vast Parcel v2 (32,768 slots).
pub const DIM: usize = otp::DIM;
const CLOSE: usize = 60;
const LINE_CAP: usize = 120;
const CLAUSE_CAP: usize = 80;

/// v1 parcel concepts kept intact for `manage::parcels::{text, words}`.
static LEXICON: LazyLock<Vec<(String, Vec<String>)>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../models/parcel/lexicon.json")).expect("lexicon")
});

/// v2 parcel concepts used by Vast Parcel v2 features.
static LEXICON_V2: LazyLock<Vec<(String, Vec<String>)>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../models/parcel/lexicon_v2.json"))
        .expect("lexicon_v2")
});

const CLAUSE_BREAKS: &str = "\n|,;•·—–.!?。，；！？()[]";
const OPEN_BRACKETS: &str = "([（「【";

const FOOTER_MARKERS: &[&str] = &[
    "unsubscribe",
    "privacy policy",
    "terms of service",
    "terms and conditions",
    "all rights reserved",
    "©",
    "this email was sent",
    "you are receiving this email",
    "abmelden",
    "datenschutz",
    "impressum",
    "désinscrire",
    "se désabonner",
    "dar de baja",
    "配信停止",
    "退订",
    "수신거부",
];

const PROMO_SHIP_PHRASES: &[&str] = &[
    "free shipping",
    "free delivery",
    "free express",
    "free standard",
    "kostenloser versand",
    "versandkostenfrei",
    "envío gratis",
    "envío gratuito",
    "livraison gratuite",
    "spedizione gratuita",
    "gratis verzending",
    "darmowa dostawa",
    "送料無料",
    "免运费",
    "無料配送",
    "무료배송",
    "ücretsiz kargo",
];

const TRACK_URL_MARKERS: &[&str] = &[
    "track",
    "parcel",
    "ship",
    "deliver",
    "colis",
    "suivi",
    "sendung",
    "paket",
    "rastre",
    "seguimiento",
    "waybill",
    "ups.com",
    "fedex.com",
    "usps.com",
    "dhl.",
    "dpd.",
    "royalmail",
    "postnl",
    "inpost",
    "chronopost",
    "correos",
    "yamato",
    "canadapost",
    "purolator",
    "evri",
    "hermes",
    "gls-",
    "17track",
    "aftership",
    "narvar",
    "parcelapp",
    "shop.app",
    "postnord",
    "bpost",
    "auspost",
];

const NONTRACK_URL_MARKERS: &[&str] = &[
    "unsubscribe",
    "optout",
    "opt-out",
    "click",
    "pixel",
    "order",
    "invoice",
    "receipt",
    "account",
    "profile",
    "product",
    "item",
    "review",
    "survey",
    "cancel",
    "support",
    "ticket",
    "activate",
    "billing",
    "payment",
    "claim",
    "booking",
    "checkin",
    "login",
    "verify",
    "reset",
    "zoom.us",
    "teams.microsoft",
    "webex",
    "mailto:",
    "tel:",
];

const CURRENCY_CODES: &[&str] = &[
    "usd", "eur", "gbp", "cad", "aud", "chf", "jpy", "cny", "inr", "krw", "pln", "sek", "nok",
    "dkk", "brl", "mxn",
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

/// The v1 parcel concepts named by any of the words, in lexicon order.
pub(crate) fn concepts(words: &[String]) -> Vec<&'static str> {
    concepts_from(words, &LEXICON)
}

fn concepts_v2(words: &[String]) -> Vec<&'static str> {
    concepts_from(words, &LEXICON_V2)
}

fn prefix(w: &str) -> String {
    w.chars().take(4).collect()
}

fn pattern(core: &str) -> &'static str {
    let chars: Vec<char> = core.chars().collect();
    if !chars.is_empty() && chars.iter().all(|c| c.is_numeric()) {
        return "digits";
    }
    if core.starts_with("1Z") && chars.len() >= 10 {
        return "1z";
    }
    if chars.len() == 13
        && chars[..2].iter().all(char::is_ascii_alphabetic)
        && chars[2..11].iter().all(char::is_ascii_digit)
        && chars[11..].iter().all(char::is_ascii_alphabetic)
    {
        return "s10";
    }
    let mut i = 0;
    while i < chars.len() && chars[i].is_ascii_alphabetic() {
        i += 1;
    }
    if (1..=4).contains(&i) && i < chars.len() && chars[i..].iter().all(char::is_ascii_digit) {
        return "prefix_digits";
    }
    let mut j = chars.len();
    while j > 0 && chars[j - 1].is_ascii_alphabetic() {
        j -= 1;
    }
    if j > 0
        && j < chars.len()
        && chars.len() - j <= 4
        && chars[..j].iter().all(char::is_ascii_digit)
    {
        return "digits_suffix";
    }
    "mixed"
}

fn is_clause_break(chars: &[char], pos: usize) -> bool {
    let c = chars[pos];
    if CLAUSE_BREAKS.contains(c) {
        return true;
    }
    if c == '/' {
        let prev_ws = pos == 0 || chars[pos - 1].is_whitespace();
        let next_ws = pos + 1 >= chars.len() || chars[pos + 1].is_whitespace();
        return prev_ws || next_ws;
    }
    false
}

fn clause_left(text: &Text, start: usize) -> String {
    let start = start.min(text.chars.len());
    let lo = start.saturating_sub(CLAUSE_CAP);
    let mut i = start;
    while i > lo && matches!(text.chars[i - 1], ' ' | '\t' | '\u{00a0}') {
        i -= 1;
    }
    if i > lo && OPEN_BRACKETS.contains(text.chars[i - 1]) {
        i -= 1;
    }
    while i > lo && !is_clause_break(&text.chars, i - 1) {
        i -= 1;
    }
    text.slice(i, start)
}

fn clause_right(text: &Text, end: usize) -> String {
    let end = end.min(text.chars.len());
    let hi = text.chars.len().min(end + CLAUSE_CAP);
    let mut i = end;
    while i < hi && !is_clause_break(&text.chars, i) {
        i += 1;
    }
    text.slice(end, i)
}

fn prev_nonempty_line(text: &Text, before: usize) -> Option<(String, usize)> {
    let mut p_end = before.min(text.chars.len());
    while p_end > 0 && matches!(text.chars[p_end - 1], ' ' | '\t' | '\r' | '\n' | '\u{00a0}') {
        p_end -= 1;
    }
    if p_end == 0 {
        return None;
    }
    let p_start = text.chars[..p_end]
        .iter()
        .rposition(|&c| c == '\n')
        .map_or(0, |i| i + 1);
    let line = text.slice(p_start.max(p_end.saturating_sub(LINE_CAP)), p_end);
    Some((line, p_start))
}

fn url_token(text: &Text, start: usize, end: usize) -> Option<String> {
    let start = start.min(text.chars.len());
    let end = end.min(text.chars.len());
    let lo = start.saturating_sub(160);
    let mut i = start;
    while i > lo {
        let c = text.chars[i - 1];
        if c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | '(' | ')' | '[' | ']') {
            break;
        }
        i -= 1;
    }
    let hi = text.chars.len().min(end + 80);
    let mut j = end;
    while j < hi {
        let c = text.chars[j];
        if c.is_whitespace() || matches!(c, '<' | '>' | '"' | '\'' | '(' | ')' | '[' | ']') {
            break;
        }
        j += 1;
    }
    let prefix = text.slice(i, start).to_lowercase();
    if prefix.is_empty() {
        return None;
    }
    if prefix.contains("http://")
        || prefix.contains("https://")
        || prefix.contains("www.")
        || prefix.starts_with("mailto:")
        || prefix.starts_with("tel:")
        || (prefix.contains('/') && prefix.contains(['?', '=', '&', '.']))
    {
        return Some(text.slice(i, j).to_lowercase());
    }
    None
}

fn is_currency_symbol(c: char) -> bool {
    matches!(
        c,
        '$' | '€' | '£' | '¥' | '₹' | '₩' | '₽' | '฿' | '₫' | '₱' | '₺' | '₴'
    )
}

fn is_currency(text: &Text, start: usize, end: usize) -> bool {
    let mut i = start.min(text.chars.len());
    if i > 0 && matches!(text.chars[i - 1], ' ' | '\u{00a0}') {
        i -= 1;
    }
    if i > 0 && is_currency_symbol(text.chars[i - 1]) {
        return true;
    }
    if i >= 3 {
        let w = text.slice(i - 3, i).to_lowercase();
        if CURRENCY_CODES.contains(&w.as_str()) && (i == 3 || !text.chars[i - 4].is_alphabetic()) {
            return true;
        }
    }
    let mut j = end.min(text.chars.len());
    if j < text.chars.len() && matches!(text.chars[j], ' ' | '\u{00a0}') {
        j += 1;
    }
    if j < text.chars.len() && (text.chars[j] == '%' || is_currency_symbol(text.chars[j])) {
        return true;
    }
    if j + 3 <= text.chars.len() {
        let w = text.slice(j, j + 3).to_lowercase();
        if CURRENCY_CODES.contains(&w.as_str())
            && (j + 3 == text.chars.len() || !text.chars[j + 3].is_alphabetic())
        {
            return true;
        }
    }
    false
}

/// The v2 feature strings of the candidate at `start..end` (in characters of `text`).
pub(crate) fn features(
    text: &Text,
    subject: &str,
    start: usize,
    end: usize,
    num_cands: usize,
) -> Vec<String> {
    let code = text.slice(start, end);
    let left = text.slice(start.saturating_sub(WINDOW), start);
    let right = text.slice(end, end + WINDOW);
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

    let lower =
        |c: Option<char>| -> String { c.map(|c| c.to_lowercase().collect()).unwrap_or_default() };
    f.push(format!("P:{}", lower(left.trim_end().chars().last())));
    f.push(format!("N:{}", lower(right.trim_start().chars().next())));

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
    f.push(format!("pat:{}", pattern(&core)));
    let n = core.chars().count();
    f.push(match n {
        0..=15 => format!("len:{n}"),
        16..=18 => "len:16-18".into(),
        19..=24 => "len:19-24".into(),
        _ => "len:25+".into(),
    });
    if code.contains([' ', '-']) {
        f.push("sep".into());
    }

    let line_start = text.chars[..start.min(text.chars.len())]
        .iter()
        .rposition(|&c| c == '\n')
        .map_or(0, |i| i + 1);
    let line_end = text.chars[end.min(text.chars.len())..]
        .iter()
        .position(|&c| c == '\n')
        .map_or(text.chars.len(), |i| end + i);
    let raw_line = text.slice(line_start, line_end);
    let line = raw_line.trim();
    if line == code {
        f.push("ownline".into());
    }
    f.push(format!("line:{}", (line.chars().count() / 10).min(10)));
    if line.starts_with('>') {
        f.push("ctx:quoted_line".into());
    }

    let subj_len = subject.chars().count();
    let body_start = text.chars.len().min(subj_len + 1);
    let body_len = text.chars.len().saturating_sub(body_start);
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
        if let Some(rel) = (off * 5).checked_div(body_len) {
            f.push(format!("pos_rel:{}", rel.min(4)));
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
    let sw_head = &sw[..sw.len().min(8)];
    for pair in sw_head.windows(2) {
        f.push(format!("SB:{}_{}", pair[0], pair[1]));
    }

    for (region, ws) in [
        ("QL", lw),
        ("QR", rw),
        ("QNL", &lw[lw.len().saturating_sub(NEAR)..]),
        ("QNR", &rw[..rw.len().min(NEAR)]),
        ("QS", sw),
    ] {
        for name in concepts_v2(ws) {
            f.push(format!("{region}:{name}"));
        }
    }

    let line_left = text.slice(line_start.max(start.saturating_sub(LINE_CAP)), start);
    let line_right = text.slice(end, line_end.min(end + LINE_CAP));
    let c_left = clause_left(text, start);
    let c_right = clause_right(text, end);
    let close_left = text.slice(start.saturating_sub(CLOSE), start);
    let close_right = text.slice(end, end + CLOSE);

    let mut prev_line_owned = None;
    let mut prev2_line_owned = None;
    if line_left.trim().is_empty()
        && line_start > 0
        && let Some((prev_line, p_start)) = prev_nonempty_line(text, line_start - 1)
    {
        let pw = words(&prev_line, true);
        for w in &pw[pw.len().saturating_sub(4)..] {
            f.push(format!("PL:{w}"));
        }
        if p_start > 0
            && let Some((prev2_line, _)) = prev_nonempty_line(text, p_start - 1)
        {
            prev2_line_owned = Some(prev2_line);
        }
        prev_line_owned = Some(prev_line);
    }

    let mut regions: Vec<(&str, &str)> = vec![
        ("QWL", close_left.as_str()),
        ("QWR", close_right.as_str()),
        ("QLL", line_left.as_str()),
        ("QLR", line_right.as_str()),
        ("QCL", c_left.as_str()),
        ("QCR", c_right.as_str()),
        ("QWS", subject),
    ];
    if let Some(ref pl) = prev_line_owned {
        regions.push(("QPL", pl.as_str()));
    }
    if let Some(ref pl2) = prev2_line_owned {
        regions.push(("QPL2", pl2.as_str()));
    }
    for (region, t) in regions {
        for name in concepts_v2(&words(t, false)) {
            f.push(format!("{region}:{name}"));
        }
    }

    if let Some(url) = url_token(text, start, end) {
        f.push("ctx:in_url".into());
        if TRACK_URL_MARKERS.iter().any(|m| url.contains(m)) {
            f.push("ctx:in_track_url".into());
        }
        if NONTRACK_URL_MARKERS.iter().any(|m| url.contains(m)) {
            f.push("ctx:in_nontrack_url".into());
        }
    }

    if start >= body_start {
        let before_body = text.slice(body_start, start).to_lowercase();
        if FOOTER_MARKERS.iter().any(|m| before_body.contains(m)) {
            f.push("ctx:footer_zone".into());
        }
    }

    if is_currency(text, start, end) {
        f.push("ctx:currency".into());
    }

    let promo_scope = format!(
        "{subject}\n{}\n{}",
        text.slice(start.saturating_sub(80), start),
        text.slice(end, end + 80)
    )
    .to_lowercase();
    if PROMO_SHIP_PHRASES.iter().any(|p| promo_scope.contains(p)) {
        f.push("ctx:promo_ship".into());
    }

    f
}

/// Scores tracking number candidates with a loaded model.
pub struct Confirmer {
    scorer: Box<dyn Scorer>,
    pub threshold: f32,
}

impl Confirmer {
    pub fn new(scorer: Box<dyn Scorer>, threshold: f32) -> Self {
        Self { scorer, threshold }
    }

    /// The model's probability that the candidate at `start..end` (in
    /// characters of `text`) is a tracking number. None if scoring fails.
    pub(crate) fn score(
        &self,
        text: &Text,
        subject: &str,
        start: usize,
        end: usize,
        num_cands: usize,
    ) -> Option<f32> {
        let x = vector_in(&features(text, subject, start, end, num_cands), DIM);
        self.scorer.score(&x).ok()
    }

    /// Whether the candidate is a tracking number.
    pub(crate) fn confirms(
        &self,
        text: &Text,
        subject: &str,
        start: usize,
        end: usize,
        num_cands: usize,
    ) -> bool {
        self.score(text, subject, start, end, num_cands)
            .is_some_and(|p| p >= self.threshold)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::manage::local_ai::runtime::NativeModel;

    pub(crate) fn confirmer() -> Confirmer {
        // The native model, which these tests run on every system (macOS's
        // own `PARCEL` is the Core ML one).
        let model = NativeModel::load(&super::super::test_model(super::super::PARCEL_NATIVE.file))
            .expect("the published parcel model");
        Confirmer::new(Box::new(model), super::super::PARCEL_NATIVE.threshold)
    }

    /// The candidates, features, vectors and scores the training code
    /// computed for its examples come out the same here.
    #[test]
    fn matches_the_training_code() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("models/parcel/parity.json");
        let cases: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let confirmer = confirmer();
        for case in cases.as_array().unwrap() {
            let subject = case["subject"].as_str().unwrap();
            let body = case["body"].as_str().unwrap();
            let text = Text::new(subject, body);
            let found: Vec<(usize, usize)> = crate::manage::parcels::candidates(&text)
                .into_iter()
                .map(|c| (c.start, c.end))
                .collect();
            let nc = found.len();
            for w in case["candidates"].as_array().unwrap() {
                let (s, e) = (
                    w["start"].as_u64().unwrap() as usize,
                    w["end"].as_u64().unwrap() as usize,
                );
                assert!(
                    found.contains(&(s, e)),
                    "{:?} isn't found as a candidate in {subject:?}: {found:?}",
                    w["number"]
                );
                let features = super::features(&text, subject, s, e, nc);
                let expected: Vec<String> = w["features"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|f| f.as_str().unwrap().to_owned())
                    .collect();
                assert_eq!(features, expected, "features of {:?}", w["number"]);
                let x = vector_in(&features, DIM);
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
                let score = confirmer.score(&text, subject, s, e, nc).unwrap();
                let want = w["score"].as_f64().unwrap() as f32;
                assert!(
                    (score - want).abs() < 1e-4,
                    "{:?}: {score} vs {want}",
                    w["number"]
                );
            }
        }
    }
}
