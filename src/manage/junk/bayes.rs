//! The words of a message and what they say about it: the tokenizer and
//! the arithmetic of the learned filter.
//!
//! Each message is a set of tokens (the subject's words, the sender, its
//! text's words, the sites it links to, a few facts about it), and each
//! token's counts in mail taught as junk and as good give the chance it
//! comes in junk. The strongest of those chances are combined with
//! Robinson's chi-squared method (as SpamBayes and Bogofilter do), which
//! gives a score near 1 only when the evidence for junk is strong and the
//! evidence against it weak, and near 0.5 when the message is unlike
//! either.
//!
//! Tokens are kept only as salted hashes (`hash`), so the database holds
//! no words of anyone's mail, and a sender can't aim tokens at entries
//! they know.
use crate::manage::model::Mail;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use unicode_segmentation::UnicodeSegmentation;

/// The most tokens one message gives: the rest of a long message says
/// little more, and each is a row to read and a word to keep.
pub const MAX_TOKENS: usize = 500;
/// The most of a message's text, and of its HTML, that is read.
const MAX_TEXT: usize = 64 * 1024;
const MAX_HTML: usize = 256 * 1024;
/// Words shorter or longer are summarized rather than kept.
const MIN_WORD: usize = 2;
const MAX_WORD: usize = 24;

/// How strongly an unseen token pulls toward 0.5 (SpamBayes'
/// `unknown_word_strength`), and toward which chance (`unknown_word_prob`).
const STRENGTH: f64 = 0.45;
const UNKNOWN: f64 = 0.5;
/// Tokens whose chance is within this of 0.5 say nothing and are left out.
const MIN_DISTANCE: f64 = 0.1;
/// The most tokens a score is made from: the strongest each way.
const MAX_CLUES: usize = 150;

/// The text up to `max` bytes, cut at a character boundary.
fn bounded(text: &str, max: usize) -> &str {
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// Whether `c` is from a script written without spaces between words,
/// whose single characters are words.
fn ideographic(c: char) -> bool {
    matches!(c as u32,
        0x3040..=0x30FF   // Hiragana, Katakana
        | 0x3400..=0x4DBF // CJK Extension A
        | 0x4E00..=0x9FFF // CJK Unified Ideographs
        | 0xAC00..=0xD7AF // Hangul syllables
        | 0xF900..=0xFAFF // CJK Compatibility Ideographs
        | 0x0E00..=0x0E7F // Thai
    )
}

/// Collects a message's tokens: unique, in order, at most `MAX_TOKENS`.
struct Tokens {
    seen: HashSet<String>,
    list: Vec<String>,
}

impl Tokens {
    fn new() -> Self {
        Self {
            seen: HashSet::new(),
            list: Vec::new(),
        }
    }
    fn full(&self) -> bool {
        self.list.len() >= MAX_TOKENS
    }
    fn push(&mut self, token: String) {
        if !self.full() && !token.is_empty() && self.seen.insert(token.clone()) {
            self.list.push(token);
        }
    }
    /// The words of `text`, each with `prefix`. Numbers alone are left
    /// out (dates, amounts, ids: unlike each time); words too long are
    /// kept as their first character and length, as SpamBayes does.
    fn words(&mut self, prefix: &str, text: &str) {
        for word in text.unicode_words() {
            if self.full() {
                return;
            }
            if word.chars().all(|c| c.is_numeric() || c == '.' || c == ',') {
                continue;
            }
            let lower = word.to_lowercase();
            let count = lower.chars().count();
            let single_ideograph = count == 1 && lower.chars().next().is_some_and(ideographic);
            if count < MIN_WORD && !single_ideograph {
                continue;
            }
            if count > MAX_WORD {
                let first = lower.chars().next().unwrap_or('?');
                self.push(format!("{prefix}skip:{first}:{}", count / 10 * 10));
                continue;
            }
            self.push(format!("{prefix}{lower}"));
        }
    }
    /// The sites `text` links to (`http://` and `https://` addresses):
    /// each host, and the domain it belongs to.
    fn links(&mut self, text: &str) {
        let lower = text.to_ascii_lowercase();
        let mut from = 0;
        while let Some(at) = lower[from..].find("http") {
            if self.full() {
                return;
            }
            let start = from + at;
            from = start + 4;
            let rest = &lower[start..];
            let Some(after) = rest
                .strip_prefix("https://")
                .or_else(|| rest.strip_prefix("http://"))
            else {
                continue;
            };
            let host: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-'))
                .take(253)
                .collect();
            let host = host.trim_matches('.');
            if host.is_empty() || !host.contains('.') {
                continue;
            }
            self.push(format!("url:{host}"));
            if let Some(domain) = psl::domain_str(host)
                && domain != host
            {
                self.push(format!("url:{domain}"));
            }
        }
    }
}

/// The address in a From or Reply-To value, lowercase.
fn address(value: &str) -> Option<String> {
    crate::manage::categories::addresses_in(value)
        .next()
        .map(|a| a.to_lowercase())
}

/// The domain of an address, lowercase.
fn domain_of(address: &str) -> Option<&str> {
    address
        .rsplit_once('@')
        .map(|(_, d)| d)
        .filter(|d| !d.is_empty())
}

/// A message's tokens, at most `MAX_TOKENS`, unique: those about who sent
/// it and its subject first, its text's last.
pub fn tokens(m: &Mail) -> Vec<String> {
    let mut t = Tokens::new();
    // Who sent it: the address, its domain and the domains it is under,
    // and the words of the name shown.
    let from = address(&m.from);
    if let Some(from) = &from {
        t.push(format!("from:{from}"));
        if let Some(domain) = domain_of(from) {
            let mut d = domain;
            loop {
                t.push(format!("fromdomain:{d}"));
                match d.split_once('.') {
                    Some((_, rest)) if rest.contains('.') => d = rest,
                    _ => break,
                }
            }
        }
    } else {
        t.push("meta:from-none".into());
    }
    let name = m.sender.split('<').next().unwrap_or("");
    t.words("fromname:", bounded(name, 512));
    // Replies asked to go somewhere other than where it came from.
    if let (Some(from), Some(reply)) = (&from, address(&m.reply_to))
        && domain_of(from) != domain_of(&reply)
    {
        t.push("meta:reply-elsewhere".into());
    }
    if m.to.trim().is_empty() {
        t.push("meta:to-none".into());
    }
    // The subject's words, and whether it shouts.
    let subject = bounded(&m.subject, 2048);
    t.words("subject:", subject);
    let letters: Vec<char> = subject.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() >= 6 && letters.iter().all(|c| !c.is_lowercase()) {
        t.push("meta:subject-capitals".into());
    }
    if subject.contains("!!") || subject.contains("$$") {
        t.push("meta:subject-marks".into());
    }
    // What kind of message it is.
    if m.has_attachments() {
        t.push("meta:attachment".into());
    }
    if !m.list_id().is_empty() {
        t.push("meta:list".into());
    }
    if !m.list_unsubscribe.is_empty() {
        t.push("meta:unsubscribe".into());
    }
    if m.automatic() {
        t.push("meta:automatic".into());
    }
    if m.size > 0 {
        t.push(format!("meta:size:{}", m.size.ilog2()));
    }
    // The server filter's verdict as evidence (whatever trust says): the
    // filter learns how far each server's verdicts go with what it's taught.
    if let Some(v) = m.spam_report() {
        let side = if v.says_spam() { "yes" } else { "no" };
        t.push(format!("server:{}:{side}", v.engine.key()));
        if let Some(score) = v.score {
            t.push(format!(
                "server:{}:score:{}",
                v.engine.key(),
                score.clamp(-10.0, 30.0).floor() as i32
            ));
        }
    }
    // The text, or its preview where it isn't downloaded, and the sites
    // it links to (from the HTML too, whose links the text leaves out).
    let text = m.body.as_deref().unwrap_or(&m.snippet);
    let text = bounded(text, MAX_TEXT);
    t.links(text);
    if let Some(html) = m.html.as_deref() {
        t.links(bounded(html, MAX_HTML));
        t.push("meta:html".into());
    }
    t.words("", text);
    t.list
}

/// A token's hash, salted with this computer's own salt: the first eight
/// bytes of SHA-256(salt, token).
pub fn hash(salt: &[u8], token: &str) -> i64 {
    let mut h = Sha256::new();
    h.update((salt.len() as u32).to_le_bytes());
    h.update(salt);
    h.update(token.as_bytes());
    let digest = h.finalize();
    let mut first = [0u8; 8];
    first.copy_from_slice(&digest[..8]);
    i64::from_le_bytes(first)
}

/// A message's token hashes, unique.
pub fn hashes(salt: &[u8], m: &Mail) -> Vec<i64> {
    let mut seen = HashSet::new();
    tokens(m)
        .iter()
        .map(|t| hash(salt, t))
        .filter(|h| seen.insert(*h))
        .collect()
}

/// How many messages were taught as junk and as good.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub spam: u64,
    pub ham: u64,
}

/// One token's chance of coming in junk, pulled toward 0.5 the less it
/// was seen (Robinson's f(w)); `None` for a token never seen.
pub fn token_chance(totals: Totals, spam: u64, ham: u64) -> Option<f64> {
    if spam == 0 && ham == 0 || totals.spam == 0 || totals.ham == 0 {
        return None;
    }
    // Counts past the totals (left by pruning or forgetting) count as all.
    let spam = spam.min(totals.spam) as f64;
    let ham = ham.min(totals.ham) as f64;
    let spam_ratio = spam / totals.spam as f64;
    let ham_ratio = ham / totals.ham as f64;
    let p = spam_ratio / (spam_ratio + ham_ratio);
    let n = spam + ham;
    Some((STRENGTH * UNKNOWN + n * p) / (STRENGTH + n))
}

/// The chance that a chi-squared value `x2` with `v` (even) degrees of
/// freedom is this large or larger.
fn chi2q(x2: f64, v: usize) -> f64 {
    let m = x2 / 2.0;
    let mut term = (-m).exp();
    let mut sum = term;
    for i in 1..v / 2 {
        term *= m / i as f64;
        sum += term;
    }
    sum.min(1.0)
}

/// A message's junk score from its tokens' counts (`(spam, ham)` each):
/// 0 good, 1 junk, 0.5 unsure. `None` where no token says anything.
pub fn score(totals: Totals, counts: &[(u64, u64)]) -> Option<f64> {
    let mut clues: Vec<f64> = counts
        .iter()
        .filter_map(|(s, h)| token_chance(totals, *s, *h))
        .filter(|p| (p - 0.5).abs() >= MIN_DISTANCE)
        .collect();
    if clues.is_empty() {
        return None;
    }
    // The strongest, either way.
    clues.sort_by(|a, b| {
        (b - 0.5)
            .abs()
            .partial_cmp(&(a - 0.5).abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    clues.truncate(MAX_CLUES);
    let n = clues.len();
    // Sums of logarithms rather than products, which underflow.
    let (mut ln_spam, mut ln_ham) = (0.0f64, 0.0f64);
    for p in &clues {
        let p = p.clamp(1e-6, 1.0 - 1e-6);
        ln_ham += p.ln();
        ln_spam += (1.0 - p).ln();
    }
    let s = 1.0 - chi2q(-2.0 * ln_spam, 2 * n);
    let h = 1.0 - chi2q(-2.0 * ln_ham, 2 * n);
    let score = (s - h + 1.0) / 2.0;
    score.is_finite().then(|| score.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mail(from: &str, subject: &str, body: &str) -> Mail {
        Mail {
            id: subject.into(),
            from: from.into(),
            sender: from.into(),
            to: "me@example.com".into(),
            subject: subject.into(),
            body: Some(body.into()),
            ..Mail::default()
        }
    }

    #[test]
    fn tokens_of_a_message() {
        let m = mail(
            "Prize Desk <win@promo.lottery.example>",
            "YOU HAVE WON!!",
            "Claim at https://claim.lottery.example/x now 12345 averyveryveryverylongwordthatgoesonandon",
        );
        let t = tokens(&m);
        for want in [
            "from:win@promo.lottery.example",
            "fromdomain:promo.lottery.example",
            "fromdomain:lottery.example",
            "subject:won",
            "meta:subject-capitals",
            "meta:subject-marks",
            "url:claim.lottery.example",
            "url:lottery.example",
            "claim",
            "skip:a:40",
        ] {
            assert!(t.iter().any(|x| x == want), "{want} in {t:?}");
        }
        assert!(!t.iter().any(|x| x == "12345"));
        let unique: HashSet<&String> = t.iter().collect();
        assert_eq!(unique.len(), t.len());
    }

    #[test]
    fn tokens_are_bounded() {
        let body: String = (0..20_000).map(|i| format!("word{i} ")).collect();
        let m = mail("a@b.example", "s", &body);
        assert_eq!(tokens(&m).len(), MAX_TOKENS);
    }

    #[test]
    fn ideographs_are_words() {
        let m = mail("a@b.example", "", "限定セール 今すぐ");
        let t = tokens(&m);
        assert!(t.iter().any(|x| x == "限" || x == "限定"), "{t:?}");
    }

    #[test]
    fn hashes_depend_on_the_salt() {
        assert_eq!(hash(b"a", "x"), hash(b"a", "x"));
        assert_ne!(hash(b"a", "x"), hash(b"b", "x"));
        assert_ne!(hash(b"a", "x"), hash(b"a", "y"));
        // The salt's length is part of what's hashed: no sliding between them.
        assert_ne!(hash(b"ab", "c"), hash(b"a", "bc"));
    }

    #[test]
    fn scores() {
        let totals = Totals {
            spam: 100,
            ham: 100,
        };
        // Tokens seen only in junk.
        let junk = vec![(40, 0); 20];
        assert!(score(totals, &junk).unwrap() > 0.99);
        // Only in good mail.
        let good = vec![(0, 40); 20];
        assert!(score(totals, &good).unwrap() < 0.01);
        // Both ways at once: unsure.
        let mixed: Vec<(u64, u64)> = junk.iter().chain(good.iter()).copied().collect();
        let s = score(totals, &mixed).unwrap();
        assert!((0.3..0.7).contains(&s), "{s}");
        // Never seen, or seen equally: nothing to say.
        assert_eq!(score(totals, &[(0, 0), (5, 5)]), None);
        assert_eq!(score(Totals { spam: 0, ham: 3 }, &junk), None);
    }

    #[test]
    fn many_clues_do_not_underflow() {
        let totals = Totals {
            spam: 1000,
            ham: 1000,
        };
        let s = score(totals, &vec![(1000, 0); 5000]).unwrap();
        assert!(s.is_finite() && s > 0.99);
        let s = score(totals, &vec![(0, 1000); 5000]).unwrap();
        assert!(s.is_finite() && s < 0.01);
    }

    #[test]
    fn counts_past_the_totals_are_capped() {
        let totals = Totals { spam: 2, ham: 2 };
        let p = token_chance(totals, 50, 0).unwrap();
        assert!(p > 0.5 && p < 1.0);
    }
}
