//! What the receiving server's spam filter wrote into a message's headers:
//! SpamAssassin's `X-Spam-Status`/`X-Spam-Flag`/`X-Spam-Score`/`X-Spam-Level`,
//! Rspamd's `X-Spamd-Result`/`X-Rspamd-Score`/`X-Rspamd-Action`/`X-Spam`,
//! and Microsoft's spam confidence level (`X-MS-Exchange-Organization-SCL`,
//! `X-Forefront-Antispam-Report`).
//!
//! Only the first (topmost) instance of each header is read: the one the
//! last server to handle the message, the person's own, added. Anything
//! below it may have come with the message from its sender.
//!
//! A sender can write these headers too. Picacho only acts on them for
//! servers the person trusts (`HeaderTrust`), and only ever to junk mail,
//! never to spare it, so a forged "not spam" changes nothing and a
//! forged "spam" only junks the forger's own message.
use serde::{Deserialize, Serialize};

/// The headers read: what the IMAP listing asks for (checked by its tests).
#[cfg(test)]
pub const NAMES: [&str; 11] = [
    "X-Spam-Status",
    "X-Spam-Flag",
    "X-Spam-Score",
    "X-Spam-Level",
    "X-Spam",
    "X-Spamd-Result",
    "X-Rspamd-Score",
    "X-Rspamd-Action",
    "X-MS-Exchange-Organization-SCL",
    "X-Forefront-Antispam-Report",
    "X-Spam-Verdict",
];

/// The longest header value looked at: anything past it is a list of
/// rules matched, never the verdict.
const MAX_VALUE: usize = 4096;

/// The filter a verdict came from.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Engine {
    SpamAssassin,
    Rspamd,
    /// Exchange and Microsoft 365 (the spam confidence level, 0–9).
    Microsoft,
    /// A bare `X-Spam-Flag`, `X-Spam-Score` or `X-Spam` that doesn't say
    /// which filter wrote it.
    #[default]
    Other,
}

impl Engine {
    pub const ALL: [Self; 4] = [
        Self::SpamAssassin,
        Self::Rspamd,
        Self::Microsoft,
        Self::Other,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::SpamAssassin => t!("junk-engine-spamassassin"),
            Self::Rspamd => t!("junk-engine-rspamd"),
            Self::Microsoft => t!("junk-engine-microsoft"),
            Self::Other => t!("junk-engine-other"),
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Self::SpamAssassin => "spamassassin",
            Self::Rspamd => "rspamd",
            Self::Microsoft => "microsoft",
            Self::Other => "other",
        }
    }
}

/// A server filter's verdict on a message, as its headers say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ServerVerdict {
    pub engine: Engine,
    /// Spam (`true`) or not, where it says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spam: Option<bool>,
    /// Its score (Microsoft's: the spam confidence level).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<f32>,
    /// The score at which it calls mail spam, where it says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<f32>,
}

impl ServerVerdict {
    /// Whether the server called it spam: as it said, or else from its
    /// score and the score it calls spam at.
    pub fn says_spam(&self) -> bool {
        match (self.spam, self.score, self.required) {
            (Some(spam), ..) => spam,
            (None, Some(score), Some(required)) => score >= required,
            _ => false,
        }
    }
    /// Its score as a short text ("7.2 / 5.0", "SCL 6"), if it has one.
    pub fn describe_score(&self) -> Option<String> {
        let score = self.score?;
        Some(match (self.engine, self.required) {
            (Engine::Microsoft, _) => format!("SCL {score:.0}"),
            (_, Some(required)) => format!("{score:.1} / {required:.1}"),
            (_, None) => format!("{score:.1}"),
        })
    }
    /// Keeps only what is plausible: finite scores, within bounds no filter
    /// goes past. Saved verdicts are read back through this.
    pub fn sanitized(mut self) -> Option<Self> {
        let sane = |v: Option<f32>| v.filter(|v| v.is_finite() && v.abs() <= 10_000.0);
        self.score = sane(self.score);
        self.required = sane(self.required);
        (self.spam.is_some() || self.score.is_some()).then_some(self)
    }
}

/// The value, cut to `MAX_VALUE` bytes at a character boundary.
fn bounded(v: &str) -> &str {
    if v.len() <= MAX_VALUE {
        return v;
    }
    let mut end = MAX_VALUE;
    while !v.is_char_boundary(end) {
        end -= 1;
    }
    &v[..end]
}

/// A number at the start of `text` (after spaces): `-1`, `7.25`, `+3`.
fn leading_number(text: &str) -> Option<f32> {
    let text = text.trim_start();
    let end = text
        .char_indices()
        .find(|(i, c)| !(c.is_ascii_digit() || *c == '.' || (*i == 0 && matches!(*c, '-' | '+'))))
        .map_or(text.len(), |(i, _)| i);
    let n: f32 = text[..end].parse().ok()?;
    n.is_finite().then_some(n)
}

/// The number after `key` (matched without regard to case) in `text`,
/// where the key starts a word: `score=` in "Yes, score=7.2 required=5.0".
fn number_after(text: &str, key: &str) -> Option<f32> {
    let lower = text.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(key) {
        let start = from + at;
        let starts_word = start == 0
            || !lower.as_bytes()[start - 1].is_ascii_alphanumeric()
                && lower.as_bytes()[start - 1] != b'_';
        if starts_word && let Some(n) = leading_number(&text[start + key.len()..]) {
            return Some(n);
        }
        from = start + key.len();
    }
    None
}

/// "yes" / "no" (and "true" / "false") at the start of a value.
fn leading_yes_no(v: &str) -> Option<bool> {
    let word: String = v
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_alphabetic())
        .collect::<String>()
        .to_ascii_lowercase();
    match word.as_str() {
        "yes" | "true" | "spam" => Some(true),
        "no" | "false" | "ham" | "clean" => Some(false),
        _ => None,
    }
}

/// SpamAssassin: `X-Spam-Status: Yes, score=7.2 required=5.0 tests=…`
/// (`hits=` in older versions), with `X-Spam-Flag`, `X-Spam-Score` and
/// `X-Spam-Level` (a star a point) beside it.
fn spamassassin(header: &dyn Fn(&str) -> Option<String>) -> Option<ServerVerdict> {
    let status = header("X-Spam-Status")?;
    let status = bounded(&status);
    let spam = leading_yes_no(status);
    let score = number_after(status, "score=")
        .or_else(|| number_after(status, "hits="))
        .or_else(|| header("X-Spam-Score").and_then(|s| leading_number(bounded(&s))))
        .or_else(|| {
            header("X-Spam-Level")
                .map(|l| l.trim().chars().take_while(|c| *c == '*').count() as f32)
        });
    let required = number_after(status, "required=");
    let spam = spam.or_else(|| header("X-Spam-Flag").and_then(|f| leading_yes_no(&f)));
    ServerVerdict {
        engine: Engine::SpamAssassin,
        spam,
        score,
        required,
    }
    .sanitized()
}

/// Rspamd: `X-Spamd-Result: default: True [12.30 / 15.00]; …`, or its
/// milter's `X-Rspamd-Score`, `X-Rspamd-Action` and `X-Spam: Yes`.
fn rspamd(header: &dyn Fn(&str) -> Option<String>) -> Option<ServerVerdict> {
    let result = header("X-Spamd-Result");
    let score_header = header("X-Rspamd-Score");
    let action = header("X-Rspamd-Action");
    if result.is_none() && score_header.is_none() && action.is_none() {
        return None;
    }
    let mut verdict = ServerVerdict {
        engine: Engine::Rspamd,
        ..ServerVerdict::default()
    };
    if let Some(result) = result.as_deref().map(bounded) {
        // "default: True [12.30 / 15.00]": the default settings' result.
        let rest = result
            .trim_start()
            .split_once(':')
            .map_or(result, |(_, rest)| rest);
        verdict.spam = leading_yes_no(rest);
        if let Some((_, bracket)) = rest.split_once('[') {
            let inside = bracket.split(']').next().unwrap_or("");
            let mut parts = inside.split('/');
            verdict.score = parts.next().and_then(leading_number);
            verdict.required = parts.next().and_then(leading_number);
        }
    }
    if verdict.score.is_none() {
        verdict.score = score_header.as_deref().and_then(leading_number);
    }
    if let Some(action) = action {
        let action = action.trim().to_ascii_lowercase();
        let spam = match action.as_str() {
            "no action" | "greylist" | "soft reject" => Some(false),
            "add header" | "rewrite subject" | "reject" | "discard" | "quarantine" => Some(true),
            _ => None,
        };
        // The action decides where the result line doesn't (a greylisted
        // message is not yet a verdict either way).
        if verdict.spam.is_none() || spam == Some(true) {
            verdict.spam = spam.or(verdict.spam);
        }
    }
    if verdict.spam.is_none() {
        verdict.spam = header("X-Spam").and_then(|s| leading_yes_no(&s));
    }
    verdict.sanitized()
}

/// Microsoft's spam confidence level: 5 and above is spam, -1 is mail its
/// organization trusts. `X-MS-Exchange-Organization-SCL: 6`, or
/// `SCL:6;` within `X-Forefront-Antispam-Report`.
fn microsoft(header: &dyn Fn(&str) -> Option<String>) -> Option<ServerVerdict> {
    let scl = header("X-MS-Exchange-Organization-SCL")
        .and_then(|s| leading_number(bounded(&s)))
        .or_else(|| {
            let report = header("X-Forefront-Antispam-Report")?;
            bounded(&report).split(';').find_map(|part| {
                let (k, v) = part.split_once(':')?;
                k.trim()
                    .eq_ignore_ascii_case("SCL")
                    .then(|| leading_number(v))?
            })
        })?;
    if !(-1.0..=9.0).contains(&scl) {
        return None;
    }
    ServerVerdict {
        engine: Engine::Microsoft,
        spam: Some(scl >= 5.0),
        score: Some(scl),
        required: Some(5.0),
    }
    .sanitized()
}

/// A bare flag or score that names no filter: `X-Spam-Flag: YES`,
/// `X-Spam: Yes`, `X-Spam-Verdict: spam`, `X-Spam-Score: 8.1`.
fn other(header: &dyn Fn(&str) -> Option<String>) -> Option<ServerVerdict> {
    let spam = header("X-Spam-Flag")
        .and_then(|f| leading_yes_no(&f))
        .or_else(|| header("X-Spam").and_then(|s| leading_yes_no(&s)))
        .or_else(|| header("X-Spam-Verdict").and_then(|s| leading_yes_no(&s)));
    let score = header("X-Spam-Score").and_then(|s| leading_number(bounded(&s)));
    ServerVerdict {
        engine: Engine::Other,
        spam,
        score,
        required: None,
    }
    .sanitized()
}

/// The server's verdict, from the message's headers (`header` gives a
/// header's first value by name, `None` where there is none). Of several
/// filters' verdicts, the first that calls the message spam, else the
/// first there is, in the order SpamAssassin, Rspamd, Microsoft, others.
pub fn from_headers(header: &dyn Fn(&str) -> Option<String>) -> Option<ServerVerdict> {
    let header = |name: &str| header(name).filter(|v| !v.trim().is_empty());
    let found: Vec<ServerVerdict> = [spamassassin, rspamd, microsoft, other]
        .iter()
        .filter_map(|read| read(&header))
        .collect();
    found
        .iter()
        .find(|v| v.says_spam())
        .or(found.first())
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn verdict(headers: &[(&str, &str)]) -> Option<ServerVerdict> {
        let map: HashMap<String, String> = headers
            .iter()
            .map(|(k, v)| (k.to_ascii_lowercase(), v.to_string()))
            .collect();
        from_headers(&|name| map.get(&name.to_ascii_lowercase()).cloned())
    }

    #[test]
    fn spamassassin_status() {
        let v = verdict(&[(
            "X-Spam-Status",
            "Yes, score=7.2 required=5.0 tests=BAYES_99,HTML_MESSAGE autolearn=no",
        )])
        .unwrap();
        assert_eq!(v.engine, Engine::SpamAssassin);
        assert_eq!(v.spam, Some(true));
        assert_eq!(v.score, Some(7.2));
        assert_eq!(v.required, Some(5.0));
        assert!(v.says_spam());
        assert_eq!(v.describe_score().unwrap(), "7.2 / 5.0");

        let v = verdict(&[("X-Spam-Status", "No, hits=-1.9 required=5.0")]).unwrap();
        assert_eq!(v.spam, Some(false));
        assert_eq!(v.score, Some(-1.9));
        assert!(!v.says_spam());
    }

    #[test]
    fn spamassassin_level_when_no_score() {
        let v = verdict(&[("X-Spam-Status", "Yes"), ("X-Spam-Level", "********")]).unwrap();
        assert_eq!(v.score, Some(8.0));
    }

    #[test]
    fn rspamd_result_and_action() {
        let v = verdict(&[(
            "X-Spamd-Result",
            "default: True [12.30 / 15.00]; BAYES_SPAM(5.10)[99.99%]",
        )])
        .unwrap();
        assert_eq!(v.engine, Engine::Rspamd);
        assert_eq!(v.spam, Some(true));
        assert_eq!(v.score, Some(12.3));
        assert_eq!(v.required, Some(15.0));

        let v = verdict(&[("X-Rspamd-Score", "6.5"), ("X-Rspamd-Action", "add header")]).unwrap();
        assert_eq!(v.spam, Some(true));
        assert_eq!(v.score, Some(6.5));

        let v = verdict(&[("X-Rspamd-Score", "-0.1"), ("X-Rspamd-Action", "no action")]).unwrap();
        assert_eq!(v.spam, Some(false));
    }

    #[test]
    fn microsoft_scl() {
        let v = verdict(&[("X-MS-Exchange-Organization-SCL", "6")]).unwrap();
        assert_eq!(v.engine, Engine::Microsoft);
        assert!(v.says_spam());
        assert_eq!(v.describe_score().unwrap(), "SCL 6");
        let v = verdict(&[(
            "X-Forefront-Antispam-Report",
            "CIP:1.2.3.4;CTRY:US;LANG:en;SCL:1;SRV:;IPV:NLI;SFV:NSPM;",
        )])
        .unwrap();
        assert!(!v.says_spam());
        assert!(verdict(&[("X-MS-Exchange-Organization-SCL", "42")]).is_none());
    }

    #[test]
    fn bare_flags() {
        let v = verdict(&[("X-Spam-Flag", "YES")]).unwrap();
        assert_eq!(v.engine, Engine::Other);
        assert!(v.says_spam());
        assert!(verdict(&[("X-Spam-Flag", "maybe")]).is_none());
        assert!(verdict(&[]).is_none());
    }

    #[test]
    fn prefers_a_spam_verdict() {
        let v = verdict(&[
            ("X-Spam-Status", "No, score=0.1 required=5.0"),
            ("X-MS-Exchange-Organization-SCL", "9"),
        ])
        .unwrap();
        assert_eq!(v.engine, Engine::Microsoft);
    }

    #[test]
    fn hostile_values_are_bounded() {
        let long = format!("Yes, {} score=9", "x".repeat(100_000));
        // The score is past what is read; the flag still counts.
        let v = verdict(&[("X-Spam-Status", &long)]).unwrap();
        assert_eq!(v.spam, Some(true));
        assert_eq!(v.score, None);
        assert!(verdict(&[("X-Spam-Score", "NaN")]).is_none());
        assert!(verdict(&[("X-Spam-Score", "inf")]).is_none());
        assert!(
            verdict(&[("X-Spam-Status", "No, score=99999999")])
                .unwrap()
                .score
                .is_none()
        );
    }

    #[test]
    fn keys_start_words() {
        // "xscore=" isn't "score=".
        let v = verdict(&[("X-Spam-Status", "No, xscore=9 score=1.5")]).unwrap();
        assert_eq!(v.score, Some(1.5));
    }
}
