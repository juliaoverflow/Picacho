//! The index sealed with each message of a zero-access mailbox: what
//! Picacho Server's `mime::summarize` makes of it when it arrives (its
//! IMAP envelope and body structure, and decoded header facts), wrapped
//! with the message's content key. Opened here, it becomes the message's
//! row; made here (`Index::of`), it goes with the messages Picacho seals
//! itself, so the server, in Open mode, and other apps read them as they
//! read mail the server sealed.
//!
//! Opened indexes are untrusted input: anyone who knows the public key can
//! seal one. Sizes are bounded and fields are cut to what a row shows.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

/// The most bytes an opened index may have.
pub const MOST_INDEX: usize = 1024 * 1024;
/// The most characters kept of a header shown in the list.
const MOST_FIELD: usize = 4096;
/// The most addresses kept of one header.
const MOST_ADDRESSES: usize = 500;

/// The sealed index, as Picacho Server writes it (its `za::Index`).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Index {
    pub envelope: String,
    pub bodystructure: String,
    pub body: String,
    pub subject: String,
    pub from: String,
    /// JSON of `Meta`.
    pub meta: String,
    pub msgid: String,
}

/// An address in `Meta`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Address {
    pub name: Option<String>,
    pub email: String,
}
impl Address {
    /// As a header shows it: `Name <address>`, or the address alone.
    pub fn shown(&self) -> String {
        match self.name.as_deref().map(str::trim) {
            Some(n) if !n.is_empty() => {
                if n.contains([',', ';', '"', '<', '>', '@', ':']) {
                    format!("\"{}\" <{}>", n.replace(['"', '\\'], ""), self.email)
                } else {
                    format!("{n} <{}>", self.email)
                }
            }
            _ => self.email.clone(),
        }
    }
}

/// The decoded header facts in an index (the server's `mime::Meta`).
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Meta {
    pub sent: Option<i64>,
    pub subject: String,
    pub from: Vec<Address>,
    pub sender: Vec<Address>,
    pub reply_to: Vec<Address>,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    pub bcc: Vec<Address>,
    /// Without its angle brackets.
    pub msgid: Option<String>,
    pub in_reply_to: Vec<String>,
    pub references: Vec<String>,
    pub preview: String,
    pub has_attachment: bool,
}

fn cut(s: &str, most: usize) -> String {
    match s.char_indices().nth(most) {
        Some((at, _)) => s[..at].to_owned(),
        None => s.to_owned(),
    }
}
fn cut_list(list: &mut Vec<Address>) {
    list.truncate(MOST_ADDRESSES);
    for a in list.iter_mut() {
        a.email = cut(&a.email, 320);
        a.name = a.name.as_deref().map(|n| cut(n, 256));
    }
}

impl Index {
    /// An opened index's JSON, read within bounds.
    pub fn parse(json: &[u8]) -> Result<Self> {
        ensure!(json.len() <= MOST_INDEX, t!("zero-access-index-too-large"));
        Ok(serde_json::from_slice(json)?)
    }
    /// The index Picacho Server would seal with `raw`.
    pub fn of(raw: &[u8]) -> Self {
        let s = super::summary::summarize(raw);
        Self {
            envelope: s.envelope,
            bodystructure: s.bodystructure,
            body: s.body,
            subject: s.subject,
            from: s.from,
            meta: s.meta,
            msgid: s.msgid,
        }
    }
    pub fn to_json(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("strings serialize")
    }
    /// Its header facts, bounded. An index without them (an app that
    /// sealed only a subject) gives what it has.
    pub fn meta(&self) -> Meta {
        let mut m: Meta = if self.meta.len() <= MOST_INDEX {
            serde_json::from_str(&self.meta).unwrap_or_default()
        } else {
            Meta::default()
        };
        if m.subject.is_empty() {
            m.subject.clone_from(&self.subject);
        }
        if m.msgid.as_deref().is_none_or(str::is_empty) && !self.msgid.is_empty() {
            m.msgid = Some(self.msgid.clone());
        }
        m.subject = cut(&m.subject, MOST_FIELD);
        m.preview = cut(&m.preview, 512);
        for list in [
            &mut m.from,
            &mut m.sender,
            &mut m.reply_to,
            &mut m.to,
            &mut m.cc,
            &mut m.bcc,
        ] {
            cut_list(list);
        }
        m.msgid = m.msgid.map(|id| cut(id.trim_matches(['<', '>']), 998));
        m.in_reply_to.truncate(100);
        m.references.truncate(100);
        m
    }
    /// The Message-ID and the ones it refers to, as the server keeps them
    /// for threading (`hash_msgid`), for storing a message sealed here.
    pub fn hashes(&self, account: i64) -> (String, Vec<String>) {
        let meta = self.meta();
        let msgid = super::crypto::hash_msgid(account, meta.msgid.as_deref().unwrap_or(""));
        let refs = meta
            .references
            .iter()
            .chain(meta.in_reply_to.iter())
            .map(|r| super::crypto::hash_msgid(account, r))
            .filter(|h| !h.is_empty())
            .collect();
        (msgid, refs)
    }
}

/// The addresses as one header shows them.
pub fn shown(list: &[Address]) -> String {
    list.iter()
        .map(Address::shown)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Flags on a message as the server keeps them, and what they say.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Flags(pub Vec<String>);
impl Flags {
    pub fn has(&self, flag: &str) -> bool {
        self.0.iter().any(|f| f.eq_ignore_ascii_case(flag))
    }
    /// With `flag` set (or cleared).
    pub fn set(&mut self, flag: &str, on: bool) {
        self.0.retain(|f| !f.eq_ignore_ascii_case(flag));
        if on {
            self.0.push(flag.to_owned());
        }
    }
    /// The labels a person set: keywords that aren't system flags.
    pub fn labels(&self) -> Vec<String> {
        let mut labels: Vec<String> = self
            .0
            .iter()
            .filter(|f| !f.starts_with('\\') && crate::sync::imap::label_keyword(f))
            .cloned()
            .collect();
        labels.sort();
        labels.dedup();
        labels
    }
    /// As kept here: space-separated.
    pub fn joined(&self) -> String {
        self.0.join(" ")
    }
    pub fn parse(joined: &str) -> Self {
        Self(joined.split_whitespace().map(str::to_owned).collect())
    }
}

/// Whether `label` can be a flag at the server: an IMAP atom (no spaces,
/// brackets, quotes, wildcards or controls), not a system flag.
pub fn valid_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= 200
        && !label.starts_with('\\')
        && label.bytes().all(|b| {
            b.is_ascii_graphic()
                && !matches!(b, b'(' | b')' | b'{' | b'%' | b'*' | b'"' | b'\\' | b']')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn made_here_as_the_server_makes_it() {
        let v: serde_json::Value =
            serde_json::from_str(include_str!("../../../tests/fixtures/za-vectors.json")).unwrap();
        let raw = b"From: Amy <amy@example.test>\r\nTo: bob@example.test\r\nSubject: Vector test\r\nMessage-ID: <v1@example.test>\r\nDate: Mon, 30 Nov 2026 10:00:00 +0000\r\n\r\nHello vectors.\r\n";
        let made = Index::of(raw);
        let theirs: Index = serde_json::from_value(v["summary"].clone()).unwrap();
        assert_eq!(made, theirs);
        let meta = made.meta();
        assert_eq!(meta.subject, "Vector test");
        assert_eq!(shown(&meta.from), "Amy <amy@example.test>");
        assert_eq!(meta.msgid.as_deref(), Some("v1@example.test"));
        assert_eq!(meta.sent, Some(1_796_032_800));
        let (msgid, refs) = made.hashes(42);
        assert_eq!(msgid, v["msgid"].as_str().unwrap());
        assert!(refs.is_empty());
    }

    #[test]
    fn untrusted_indexes_are_bounded() {
        assert!(Index::parse(&vec![b' '; MOST_INDEX + 1]).is_err());
        let huge = Index {
            subject: "x".repeat(100_000),
            meta: serde_json::json!({"to": (0..2000).map(|i| serde_json::json!({"email": format!("a{i}@b")})).collect::<Vec<_>>()}).to_string(),
            ..Default::default()
        };
        let m = huge.meta();
        assert_eq!(m.subject.chars().count(), MOST_FIELD);
        assert_eq!(m.to.len(), MOST_ADDRESSES);
        // Not JSON at all: what the index says outside it.
        let odd = Index {
            subject: "s".into(),
            meta: "not json".into(),
            msgid: "<m@x>".into(),
            ..Default::default()
        };
        assert_eq!(odd.meta().subject, "s");
        assert_eq!(odd.meta().msgid.as_deref(), Some("m@x"));
    }

    #[test]
    fn flags_and_labels() {
        let mut f = Flags::parse("\\Seen $Forwarded Work \\Flagged $label1");
        assert!(f.has("\\seen"));
        assert_eq!(f.labels(), vec!["$label1".to_owned(), "Work".to_owned()]);
        f.set("\\Seen", false);
        f.set("\\Answered", true);
        assert_eq!(f.joined(), "$Forwarded Work \\Flagged $label1 \\Answered");
        assert!(valid_label("Work"));
        assert!(!valid_label("Two words"));
        assert!(!valid_label("\\Seen"));
        assert!(!valid_label("a\"b"));
        let a = Address {
            name: Some("Doe, John".into()),
            email: "j@x".into(),
        };
        assert_eq!(a.shown(), "\"Doe, John\" <j@x>");
    }
}
