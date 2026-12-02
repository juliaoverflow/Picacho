//! Which messages belong together in a conversation, worked out from the
//! messages alone: the reader gathers a conversation with it
//! (`display/thread.rs`), and summaries written as mail arrives
//! (`summarize::ahead`) gather the same messages.
use crate::manage::model::Mail;
use std::collections::HashSet;

/// A subject without reply and forward prefixes ("Re:", "Fwd:", "AW:"…),
/// any number of them, compared case-insensitively.
pub fn conversation_subject(subject: &str) -> String {
    let mut s = subject.trim();
    loop {
        let lower = s.to_lowercase();
        let prefix = [
            "re:", "fwd:", "fw:", "aw:", "wg:", "sv:", "vs:", "tr:", "rv:", "réf:",
        ]
        .iter()
        .find(|p| lower.starts_with(*p));
        // "Re[2]:" and "Re (2):" as some clients write them.
        let numbered = lower.starts_with("re[") || lower.starts_with("re (");
        match (prefix, numbered) {
            (Some(p), _) => s = s[p.len()..].trim_start(),
            (None, true) => match s.find(':') {
                Some(i) if i < 8 => s = s[i + 1..].trim_start(),
                _ => break,
            },
            _ => break,
        }
    }
    s.to_lowercase()
}

/// Whether `subject` can have `key` as its `conversation_subject`, decided
/// without allocating: that is a suffix of the trimmed subject, lowercased,
/// so the subject must end in `key` (in any case). Run over every listed
/// message when a conversation is gathered, this rules most out at once.
pub fn may_be_conversation(subject: &str, key: &str) -> bool {
    let subject = subject.trim();
    if subject.is_ascii() && key.is_ascii() {
        return subject.len() >= key.len()
            && subject.as_bytes()[subject.len() - key.len()..]
                .eq_ignore_ascii_case(key.as_bytes());
    }
    // Lowercased a character at a time, from the end. Lowercasing a whole
    // string turns a final Σ into ς, one character alone into σ: they count
    // as the same, so that a subject that matches is never ruled out.
    let fold = |c: char| if c == 'ς' { 'σ' } else { c };
    let mut tail = subject
        .chars()
        .rev()
        .flat_map(|c| c.to_lowercase().rev())
        .map(fold);
    key.chars().rev().map(fold).all(|k| tail.next() == Some(k))
}

/// `m`'s conversation among `messages`, as indexes, oldest first,
/// including `m` itself. The server's thread ids decide where both
/// messages have one (Gmail's X-GM-THRID, OBJECTID's THREADID, or IMAP
/// THREAD within a mailbox); otherwise messages join by References, or by
/// subject when at least one is a reply (so newsletters that reuse a
/// subject stay apart).
pub fn conversation(messages: &[Mail], m: &Mail) -> Vec<usize> {
    let key = conversation_subject(&m.subject);
    let mut rows = members(messages, m, &key, 0..messages.len());
    rows.sort_by_key(|i| messages[*i].date);
    rows
}

/// Of `candidates` (indexes into `messages`, in order), those in `m`'s
/// conversation (`key` being its `conversation_subject`), each message
/// once however many labels or folders it's under: `conversation`'s rule,
/// which grouping the list (`group`) shares.
pub(crate) fn members(
    messages: &[Mail],
    m: &Mail,
    key: &str,
    candidates: impl Iterator<Item = usize>,
) -> Vec<usize> {
    let mut seen = HashSet::new();
    candidates
        .filter(|&i| belongs(m, key, &messages[i]))
        // The same message under several labels or folders shows once.
        .filter(|&i| {
            let x = &messages[i];
            x.message_id.is_empty() || seen.insert(x.message_id.as_str())
        })
        .collect()
}

/// Whether `x` is in `m`'s conversation (`key` being `m`'s
/// `conversation_subject`).
pub(crate) fn belongs(m: &Mail, key: &str, x: &Mail) -> bool {
    if x.account != m.account || x.pending {
        return false;
    }
    let replyish = |x: &Mail| !x.references().is_empty() || x.subject.trim().to_lowercase() != key;
    let linked = |a: &Mail, b: &Mail| {
        !b.message_id.is_empty() && a.references().contains(b.message_id.as_str())
    };
    // Permanent server thread ids (not IMAP THREAD's, which only cover
    // one mailbox) settle it either way.
    let permanent = |x: &Mail| !x.thread_id().is_empty() && !x.thread_id().starts_with("t:");
    if !x.thread_id().is_empty() && !m.thread_id().is_empty() {
        if x.thread_id() == m.thread_id() {
            return true;
        }
        if permanent(x) && permanent(m) {
            return x.id == m.id;
        }
    }
    x.id == m.id
        || linked(x, m)
        || linked(m, x)
        || (key.chars().count() > 2
            && may_be_conversation(&x.subject, key)
            && conversation_subject(&x.subject) == key
            && (replyish(x) || replyish(m)))
}

/// The Message-IDs a References (or In-Reply-To) header names, without
/// their angle brackets.
pub(crate) fn referenced(references: &str) -> impl Iterator<Item = &str> {
    references
        .split(|c: char| c.is_whitespace() || c == '<' || c == '>' || c == ',')
        .filter(|r| !r.is_empty())
}

#[cfg(test)]
#[path = "conversation_tests.rs"]
mod tests;
