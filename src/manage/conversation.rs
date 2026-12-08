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

/// What a message's conversation is worked out from, as keys: hashes of
/// its Message-ID, References, subject and server thread. A list holds
/// these for every message (rather than the headers they're of), and
/// every rule here compares them alone.
///
/// The hashes are keyed afresh in each process (`hash_key`), so no sender
/// can make up a Message-ID or subject that passes for another's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ThreadFacts {
    /// Its Message-ID's (`message_key`); 0 where it has none.
    pub message: u64,
    /// The Message-IDs of its References (or In-Reply-To), oldest first:
    /// at most `MAX_ANCESTORS`, the newest.
    pub references: Box<[u64]>,
    /// Its conversation subject's key (`subject`), and in its low bit
    /// whether it's a reply (`replyish`): one word.
    subject_reply: u64,
    /// The server's thread id (`Mail::thread_id`).
    pub server: ThreadKey,
}

impl ThreadFacts {
    pub fn of(m: &Mail) -> Self {
        let mut references: Vec<u64> = referenced(m.references()).map(hash_key).collect();
        if references.len() > MAX_ANCESTORS {
            references.drain(..references.len() - MAX_ANCESTORS);
        }
        let replyish = !m.references().is_empty() || has_reply_prefix(&m.subject);
        let subject = match subject_key(&m.subject) {
            0 => 0,
            // Its low bit is `replyish`'s; never 0 without it.
            key => (key & !1).max(2),
        };
        Self {
            message: message_key(&m.message_id),
            subject_reply: subject | u64::from(replyish),
            references: references.into_boxed_slice(),
            server: ThreadKey::of(m.thread_id()),
        }
    }
    /// Its conversation subject's key (`subject_key`, less its low bit); 0
    /// where that is too short (two characters or fewer) to join messages
    /// by.
    pub fn subject(&self) -> u64 {
        self.subject_reply & !1
    }
    /// It references another, or its subject had a reply prefix.
    pub fn replyish(&self) -> bool {
        self.subject_reply & 1 != 0
    }
    /// Whether it references the message `message` (a `message_key`).
    fn refers_to(&self, message: u64) -> bool {
        message != 0 && self.references.contains(&message)
    }
}

/// A thread a message is in, as a key: a server's thread id or a manual
/// conversation's name (`ThreadOverrides::thread_key`), hashed, and what
/// kind it is (in the hash's two low bits, so it takes one word). The
/// default is none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ThreadKey(u64);

/// `ThreadKey`'s kinds, in its two low bits.
const KIND: u64 = 3;
/// IMAP THREAD's (`t:`), which only covers one mailbox.
const MAILBOX_THREAD: u64 = 1;
/// A server's that holds across its mailboxes (Gmail's, JMAP's…).
const PERMANENT_THREAD: u64 = 2;
/// Split or merged by hand (`threading::MANUAL`).
const MANUAL_THREAD: u64 = 3;

impl ThreadKey {
    pub fn of(thread: &str) -> Self {
        let kind = if thread.is_empty() {
            return Self::default();
        } else if is_manual(thread) {
            MANUAL_THREAD
        } else if thread.starts_with("t:") {
            MAILBOX_THREAD
        } else {
            PERMANENT_THREAD
        };
        Self((hash_key(thread) & !KIND) | kind)
    }
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
    pub fn is_manual(self) -> bool {
        self.0 & KIND == MANUAL_THREAD
    }
    /// One that settles a message's conversation alone: not IMAP
    /// THREAD's, which only covers one mailbox.
    pub fn permanent(self) -> bool {
        matches!(self.0 & KIND, PERMANENT_THREAD | MANUAL_THREAD)
    }
    /// The hash alone, for indexes.
    pub fn hash(self) -> u64 {
        self.0
    }
}

/// `value`'s hash for `ThreadFacts`: keyed afresh in each process; never 0,
/// which says "none".
pub fn hash_key(value: &str) -> u64 {
    use std::hash::BuildHasher;
    static KEY: std::sync::LazyLock<std::hash::RandomState> =
        std::sync::LazyLock::new(std::hash::RandomState::new);
    KEY.hash_one(value).max(1)
}

/// A Message-ID's key: trimmed, without angle brackets (as `referenced`
/// gives References' ids), hashed; 0 for none.
pub fn message_key(message_id: &str) -> u64 {
    let id = message_id.trim().trim_matches(|c| c == '<' || c == '>');
    if id.is_empty() { 0 } else { hash_key(id) }
}

/// A subject's conversation key: its `subject_stem` compared in any case,
/// hashed; 0 where the stem is two characters or fewer.
pub fn subject_key(subject: &str) -> u64 {
    let stem = subject_stem(subject);
    if stem.chars().nth(2).is_none() {
        return 0;
    }
    if stem.is_ascii() {
        hash_key(&stem.to_ascii_lowercase())
    } else {
        // Lowercased as `same_subject` compares, final sigma and all.
        hash_key(&stem.to_lowercase().replace('ς', "σ"))
    }
}

/// What a list holds of a message for working out its conversation.
pub trait Threaded {
    fn thread_account(&self) -> &str;
    /// Its row's id (`Mail::id`).
    fn thread_row(&self) -> &str;
    /// A placeholder, not listed yet: in no conversation.
    fn thread_pending(&self) -> bool;
    fn thread_date(&self) -> i64;
    fn thread_facts(&self) -> &ThreadFacts;
}

/// A message with its `ThreadFacts`, for working out conversations among
/// messages held whole.
pub struct Facted<'a> {
    pub mail: &'a Mail,
    facts: ThreadFacts,
}

impl<'a> Facted<'a> {
    pub fn new(mail: &'a Mail) -> Self {
        Self {
            facts: ThreadFacts::of(mail),
            mail,
        }
    }
    /// Each of `messages`, with its facts.
    pub fn all(messages: &'a [impl crate::manage::model::Listing]) -> Vec<Self> {
        messages.iter().map(|m| Self::new(m)).collect()
    }
}

impl Threaded for Facted<'_> {
    fn thread_account(&self) -> &str {
        &self.mail.account
    }
    fn thread_row(&self) -> &str {
        &self.mail.id
    }
    fn thread_pending(&self) -> bool {
        self.mail.pending
    }
    fn thread_date(&self) -> i64 {
        self.mail.date
    }
    fn thread_facts(&self) -> &ThreadFacts {
        &self.facts
    }
}

/// `m`'s conversation among `messages`, as indexes, oldest first,
/// including `m` itself. A conversation split or merged by hand (`ov`)
/// holds just the messages put in it; otherwise the server's thread ids
/// decide where both messages have one (Gmail's X-GM-THRID, OBJECTID's
/// THREADID, or IMAP THREAD within a mailbox); otherwise messages join by
/// References, or by subject when at least one is a reply (so newsletters
/// that reuse a subject stay apart).
pub fn conversation(
    messages: &[impl crate::manage::model::Listing],
    m: &Mail,
    ov: &ThreadOverrides,
) -> Vec<usize> {
    conversation_of(&Facted::all(messages), &Facted::new(m), ov)
}

/// `conversation`, among messages as a list holds them.
pub fn conversation_of<T: Threaded>(
    messages: &[T],
    m: &impl Threaded,
    ov: &ThreadOverrides,
) -> Vec<usize> {
    let mut rows = members(messages, m, 0..messages.len(), ov);
    rows.sort_by_key(|i| messages[*i].thread_date());
    rows
}

/// `x`'s thread as `ThreadOverrides::thread_key` has it.
pub fn thread_of(ov: &ThreadOverrides, x: &impl Threaded) -> ThreadKey {
    ov.thread_key(x.thread_account(), x.thread_row(), x.thread_facts())
}

/// Of `candidates` (indexes into `messages`, in order), those in `m`'s
/// conversation, each message once however many labels or folders it's
/// under: `conversation`'s rule, which grouping the list (`group`) shares.
pub(crate) fn members<T: Threaded>(
    messages: &[T],
    m: &impl Threaded,
    candidates: impl Iterator<Item = usize>,
    ov: &ThreadOverrides,
) -> Vec<usize> {
    let mut seen = HashSet::new();
    let thread = thread_of(ov, m);
    candidates
        .filter(|&i| {
            let x = &messages[i];
            belongs(m, thread, x, thread_of(ov, x))
        })
        // The same message under several labels or folders shows once.
        .filter(|&i| {
            let key = messages[i].thread_facts().message;
            key == 0 || seen.insert(key)
        })
        .collect()
}

/// Whether `x` is in `m`'s conversation, each with its thread as
/// `ThreadOverrides::thread_key` has it (`m_thread`, `x_thread`): a
/// conversation split or merged by hand (`threading::MANUAL`) holds only
/// the messages put in it and their replies, whatever their headers or
/// server say.
pub(crate) fn belongs(
    m: &impl Threaded,
    m_thread: ThreadKey,
    x: &impl Threaded,
    x_thread: ThreadKey,
) -> bool {
    if x.thread_account() != m.thread_account() || x.thread_pending() {
        return false;
    }
    if x.thread_row() == m.thread_row() {
        return true;
    }
    if m_thread.is_manual() || x_thread.is_manual() {
        return m_thread == x_thread;
    }
    // Permanent server thread ids (not IMAP THREAD's, which only cover
    // one mailbox) settle it either way.
    if !x_thread.is_empty() && !m_thread.is_empty() {
        if x_thread == m_thread {
            return true;
        }
        if x_thread.permanent() && m_thread.permanent() {
            return false;
        }
    }
    let (mf, xf) = (m.thread_facts(), x.thread_facts());
    xf.refers_to(mf.message)
        || mf.refers_to(xf.message)
        // By subject, where one of them is a reply (newsletters that reuse
        // a subject stay apart).
        || (mf.subject() != 0 && xf.subject() == mf.subject() && (xf.replyish() || mf.replyish()))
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
#[cfg(test)]
pub fn reply_tree(messages: &[impl crate::manage::model::Listing], rows: &[usize]) -> Vec<TreeRow> {
    reply_tree_of(&Facted::all(messages), rows)
}

/// `reply_tree`, among messages as a list holds them.
pub fn reply_tree_of<T: Threaded>(messages: &[T], rows: &[usize]) -> Vec<TreeRow> {
    // Each Message-ID's position in `rows`; a copy (under another label)
    // is found by its first.
    let mut by_id: HashMap<u64, usize> = HashMap::with_capacity(rows.len());
    for (p, &i) in rows.iter().enumerate() {
        let id = messages[i].thread_facts().message;
        if id != 0 {
            by_id.entry(id).or_insert(p);
        }
    }
    let mut parent: Vec<Option<usize>> = rows
        .iter()
        .enumerate()
        .map(|(p, &i)| {
            messages[i]
                .thread_facts()
                .references
                .iter()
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
