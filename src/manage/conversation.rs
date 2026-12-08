//! Which messages belong together in a conversation, worked out from the
//! messages, and conversations split or merged by hand
//! (`manage::threading`): the reader gathers a conversation with it
//! (`display/thread.rs`), and summaries written as mail arrives
//! (`summarize::ahead`) gather the same messages.
use crate::manage::model::Mail;
use crate::manage::threading::{ThreadOverrides, is_manual};
use std::collections::{HashMap, HashSet};

/// Reply and forward prefixes a conversation's subject is compared without,
/// lowercase.
const PREFIXES: [&str; 10] = [
    "re:", "fwd:", "fw:", "aw:", "wg:", "sv:", "vs:", "tr:", "rv:", "réf:",
];

/// `s` past `prefix` (lowercase), its characters matched case-insensitively
/// a character at a time, without allocating.
fn strip_prefix_folded<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let mut chars = s.chars();
    for p in prefix.chars() {
        let c = chars.next()?;
        if c != p {
            let mut lower = c.to_lowercase();
            if lower.next() != Some(p) || lower.next().is_some() {
                return None;
            }
        }
    }
    Some(chars.as_str())
}

/// A subject without reply and forward prefixes ("Re:", "Fwd:", "AW:"…),
/// any number of them, trimmed but as written: `conversation_subject`
/// before lowercasing, borrowed from `subject`.
pub fn subject_stem(subject: &str) -> &str {
    let mut s = subject.trim();
    loop {
        if let Some(rest) = PREFIXES.iter().find_map(|p| strip_prefix_folded(s, p)) {
            s = rest.trim_start();
            continue;
        }
        // "Re[2]:" and "Re (2):" as some clients write them.
        let numbered =
            strip_prefix_folded(s, "re[").is_some() || strip_prefix_folded(s, "re (").is_some();
        if !numbered {
            break;
        }
        match s.find(':') {
            Some(i) if i < 8 => s = s[i + 1..].trim_start(),
            _ => break,
        }
    }
    s
}

/// A subject without reply and forward prefixes ("Re:", "Fwd:", "AW:"…),
/// any number of them, compared case-insensitively.
pub fn conversation_subject(subject: &str) -> String {
    let s = subject_stem(subject);
    if s.is_ascii() {
        s.to_ascii_lowercase()
    } else {
        s.to_lowercase()
    }
}

/// Whether `subject` has a reply or forward prefix: its trimmed form isn't
/// its own `conversation_subject`.
pub fn has_reply_prefix(subject: &str) -> bool {
    subject_stem(subject).len() != subject.trim().len()
}

/// Whether two conversation subjects (`subject_stem`s or
/// `conversation_subject`s) are the same, compared case-insensitively;
/// without allocating where both are ASCII.
pub fn same_subject(a: &str, b: &str) -> bool {
    if a.is_ascii() && b.is_ascii() {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b || a.to_lowercase() == b.to_lowercase()
    }
}

/// Whether `subject` can have `key` as its `conversation_subject` (or
/// `key`, in any case, as its `subject_stem`), decided without allocating:
/// that is a suffix of the trimmed subject, so the subject must end in
/// `key` (in any case). Run over every listed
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
    key.chars()
        .rev()
        .flat_map(|c| c.to_lowercase().rev())
        .map(fold)
        .all(|k| tail.next() == Some(k))
}

/// `m`'s conversation among `messages`, as indexes, oldest first,
/// including `m` itself. A conversation split or merged by hand (`ov`)
/// holds just the messages put in it; otherwise the server's thread ids
/// decide where both messages have one (Gmail's X-GM-THRID, OBJECTID's
/// THREADID, or IMAP THREAD within a mailbox); otherwise messages join by
/// References, or by subject when at least one is a reply (so newsletters
/// that reuse a subject stay apart).
pub fn conversation(messages: &[Mail], m: &Mail, ov: &ThreadOverrides) -> Vec<usize> {
    let key = conversation_subject(&m.subject);
    let mut rows = members(messages, m, &key, 0..messages.len(), ov);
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
    ov: &ThreadOverrides,
) -> Vec<usize> {
    let mut seen = HashSet::new();
    let thread = ov.thread_of(m);
    candidates
        .filter(|&i| {
            let x = &messages[i];
            belongs(m, thread, key, x, ov.thread_of(x))
        })
        // The same message under several labels or folders shows once.
        .filter(|&i| {
            let x = &messages[i];
            x.message_id.is_empty() || seen.insert(x.message_id.as_str())
        })
        .collect()
}

/// Whether `x` is in `m`'s conversation (`key` being `m`'s
/// `conversation_subject`, or its `subject_stem`: compared in any case), each with its thread as `ThreadOverrides::
/// thread_of` has it (`m_thread`, `x_thread`): a conversation split or
/// merged by hand (`threading::MANUAL`) holds only the messages put in it
/// and their replies, whatever their headers or server say.
pub(crate) fn belongs(m: &Mail, m_thread: &str, key: &str, x: &Mail, x_thread: &str) -> bool {
    if x.account != m.account || x.pending {
        return false;
    }
    if x.id == m.id {
        return true;
    }
    if is_manual(m_thread) || is_manual(x_thread) {
        return m_thread == x_thread;
    }
    // Asked only of messages whose conversation subject is `key`: then
    // one is a reply where its subject had a prefix taken off.
    let replyish = |x: &Mail| !x.references().is_empty() || has_reply_prefix(&x.subject);
    let linked = |a: &Mail, b: &Mail| {
        !b.message_id.is_empty() && a.references().contains(b.message_id.as_str())
    };
    // Permanent server thread ids (not IMAP THREAD's, which only cover
    // one mailbox) settle it either way.
    let permanent = |t: &str| !t.is_empty() && !t.starts_with("t:");
    if !x_thread.is_empty() && !m_thread.is_empty() {
        if x_thread == m_thread {
            return true;
        }
        if permanent(x_thread) && permanent(m_thread) {
            return false;
        }
    }
    linked(x, m)
        || linked(m, x)
        || (key.chars().count() > 2
            && may_be_conversation(&x.subject, key)
            && same_subject(subject_stem(&x.subject), key)
            && (replyish(x) || replyish(m)))
}

/// The most Message-IDs of a message's References looked through for
/// its parent, from the newest: a header naming thousands (a loop of
/// mailing lists, or a crafted message) costs no more than this.
const MAX_ANCESTORS: usize = 256;

/// One message of a conversation arranged by who replied to whom
/// (`reply_tree`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeRow {
    /// The message, an index into the messages.
    pub index: usize,
    /// How many replies deep it is: 0 for a message that answers none of
    /// the conversation's.
    pub depth: usize,
    /// The message it answers (an index into the messages), where that is
    /// in the conversation.
    pub parent: Option<usize>,
}

/// A conversation's messages (`rows`, indexes into `messages`, oldest
/// first, as `conversation` gives them) arranged by who replied to whom,
/// depth first: each message followed by its replies (oldest first), each
/// with theirs. A message answers the newest message it references
/// (In-Reply-To, the last of References) that is in the conversation, so
/// a reply whose parent wasn't loaded hangs from the nearest ancestor that
/// was; a message that references none of them (it joined by subject, or
/// by the server's thread) starts a branch of its own.
///
/// References that loop (a message naming its own reply, or itself) are
/// broken at the oldest message caught in the loop, so every message is
/// listed exactly once. The walk keeps its own stack: a chain of
/// thousands of replies doesn't recurse.
pub fn reply_tree(messages: &[Mail], rows: &[usize]) -> Vec<TreeRow> {
    fn trim(id: &str) -> &str {
        id.trim().trim_matches(|c| c == '<' || c == '>')
    }
    // Each Message-ID's position in `rows`; a copy (under another label)
    // is found by its first.
    let mut by_id: HashMap<&str, usize> = HashMap::with_capacity(rows.len());
    for (p, &i) in rows.iter().enumerate() {
        let id = trim(&messages[i].message_id);
        if !id.is_empty() {
            by_id.entry(id).or_insert(p);
        }
    }
    let mut parent: Vec<Option<usize>> = rows
        .iter()
        .enumerate()
        .map(|(p, &i)| {
            referenced(messages[i].references())
                .rev()
                .take(MAX_ANCESTORS)
                .find_map(|r| by_id.get(r).copied().filter(|&q| q != p))
        })
        .collect();
    let mut children: Vec<Vec<usize>> = vec![Vec::new(); rows.len()];
    for (p, up) in parent.iter().enumerate() {
        if let Some(q) = up {
            children[*q].push(p);
        }
    }
    let mut out = Vec::with_capacity(rows.len());
    let mut placed = vec![false; rows.len()];
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut walk =
        |root: usize, parent: &[Option<usize>], placed: &mut Vec<bool>, out: &mut Vec<TreeRow>| {
            stack.push((root, 0));
            while let Some((p, depth)) = stack.pop() {
                if std::mem::replace(&mut placed[p], true) {
                    continue;
                }
                out.push(TreeRow {
                    index: rows[p],
                    depth,
                    parent: parent[p].map(|q| rows[q]),
                });
                // Pushed newest first, so the oldest reply comes out next.
                for &child in children[p].iter().rev() {
                    if !placed[child] {
                        stack.push((child, depth + 1));
                    }
                }
            }
        };
    for p in 0..rows.len() {
        if parent[p].is_none() {
            walk(p, &parent, &mut placed, &mut out);
        }
    }
    // What's left loops: each loop starts again at its oldest message.
    for p in 0..rows.len() {
        if !placed[p] {
            parent[p] = None;
            walk(p, &parent, &mut placed, &mut out);
        }
    }
    out
}

/// The Message-IDs a References (or In-Reply-To) header names, without
/// their angle brackets, oldest first (the last is the one replied to).
pub(crate) fn referenced(references: &str) -> impl DoubleEndedIterator<Item = &str> {
    references
        .split(|c: char| c.is_whitespace() || c == '<' || c == '>' || c == ',')
        .filter(|r| !r.is_empty())
}

#[cfg(test)]
#[path = "conversation_tests.rs"]
mod tests;
