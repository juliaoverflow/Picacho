//! Reading conversations: which messages belong together, where the quoted
//! history in a reply begins, and short recipient lists. Which messages
//! belong together is `manage::conversation`'s, shared with summaries
//! written as mail arrives.

pub(super) use crate::manage::conversation::{TreeRow, conversation, reply_tree};
use crate::manage::conversation::{belongs, referenced, subject_stem};
use crate::manage::model::Mail;
use crate::manage::threading::ThreadOverrides;
use std::collections::{HashMap, HashSet};

/// The list's rows grouped by conversation (`group`).
#[derive(Debug, Default)]
pub(super) struct Grouped {
    /// Of the rows, the first of each conversation, in their order.
    pub(super) kept: Vec<usize>,
    /// How many messages each kept row's conversation holds, where more
    /// than one.
    pub(super) counts: HashMap<usize, usize>,
    /// The kept rows whose conversation holds a message `group`'s `marked`
    /// picked (a pinned one, which lifts the whole conversation).
    pub(super) marked: HashSet<usize>,
    /// Each kept row's conversation, where it holds more than one message:
    /// its messages (once each, however many copies), oldest first.
    pub(super) members: HashMap<usize, Vec<usize>>,
}

/// Rows of the list under a key, found by binary search: (key, row)
/// pairs sorted, rows in order under each key. Keys are hashes, 32 bits:
/// one that collides only adds a candidate `belongs` then turns away.
#[derive(Debug, Default)]
struct Multi {
    keys: Vec<u32>,
    rows: Vec<u32>,
}

impl Multi {
    fn new(mut pairs: Vec<(u32, u32)>) -> Self {
        pairs.sort_unstable();
        let (keys, rows) = pairs.into_iter().unzip();
        Self { keys, rows }
    }
    fn get(&self, key: u32) -> &[u32] {
        let from = self.keys.partition_point(|&k| k < key);
        let to = self.keys.partition_point(|&k| k <= key);
        &self.rows[from..to]
    }
}

/// Marks a row of a subject index as a reply (`ConversationIndex`).
const REPLY: u32 = 1 << 31;

/// A key of `account`'s `value`.
fn key(account: &str, value: &str) -> u32 {
    use std::hash::Hasher as _;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    h.write(account.as_bytes());
    h.write_u8(0xff);
    h.write(value.as_bytes());
    h.finish() as u32
}

/// `key` of a conversation subject compared in any case: an ASCII
/// `subject_stem` as written, or a subject already lowercased (whose ASCII
/// letters then hash as themselves), so ASCII subjects need no lowercased
/// copy to be looked up.
fn folded_key(account: &str, subject: &str) -> u32 {
    use std::hash::Hasher as _;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    h.write(account.as_bytes());
    h.write_u8(0xff);
    let mut buf = [0u8; 64];
    for chunk in subject.as_bytes().chunks(buf.len()) {
        let buf = &mut buf[..chunk.len()];
        buf.copy_from_slice(chunk);
        buf.make_ascii_lowercase();
        h.write(buf);
    }
    h.finish() as u32
}

fn trim(id: &str) -> &str {
    id.trim().trim_matches(|c| c == '<' || c == '>')
}

/// A permanent server thread id (Gmail's, JMAP's), which `belongs`
/// settles a message's conversation by alone; IMAP THREAD's (`t:`) only
/// cover one mailbox.
fn permanent(thread: &str) -> bool {
    !thread.is_empty() && !thread.starts_with("t:")
}

/// What `group` looks a list's messages up by: thread ids, Message-IDs,
/// references and subjects, by account. Made once for a list (and its
/// conversations split or merged by hand), it's kept while neither
/// changes (`MailApp::conversation_index`): grouping again on every
/// keystroke of a search builds nothing.
#[derive(Debug, Default)]
pub(super) struct ConversationIndex {
    /// How many messages it was made of.
    len: usize,
    by_thread: Multi,
    by_id: Multi,
    referring: Multi,
    /// By subject, replies marked (`REPLY`): every message with it, and
    /// the same without messages a permanent thread id places, which
    /// `belongs` settles by their thread alone: a message in such a thread
    /// looks only at the others by subject, rather than going through
    /// every message of a common subject for each row.
    by_subject: Multi,
    by_subject_loose: Multi,
    /// Subjects not in ASCII, lowercased; ASCII ones are compared in any
    /// case as they are.
    lowered: HashMap<u32, Box<str>>,
}

impl ConversationIndex {
    pub(super) fn new(messages: &[Mail], ov: &ThreadOverrides) -> Self {
        let n = messages.len();
        let mut by_thread = Vec::with_capacity(n);
        let mut by_id = Vec::with_capacity(n);
        let mut referring = Vec::with_capacity(n);
        let mut by_subject = Vec::with_capacity(n);
        let mut by_subject_loose = Vec::new();
        let mut lowered = HashMap::new();
        for (i, x) in messages.iter().enumerate() {
            if x.pending {
                continue;
            }
            let row = i as u32;
            let account = x.account.as_str();
            let thread = ov.thread_of(x);
            if !thread.is_empty() {
                by_thread.push((key(account, thread), row));
            }
            if !x.message_id.is_empty() {
                by_id.push((key(account, trim(&x.message_id)), row));
            }
            for r in referenced(x.references()) {
                referring.push((key(account, r), row));
            }
            let stem = subject_stem(&x.subject);
            if stem.chars().nth(2).is_none() {
                continue;
            }
            let subject = if stem.is_ascii() {
                folded_key(account, stem)
            } else {
                let low = stem.to_lowercase().into_boxed_str();
                let k = folded_key(account, &low);
                lowered.insert(row, low);
                k
            };
            let entry = (subject, if replyish(x) { row | REPLY } else { row });
            by_subject.push(entry);
            if !permanent(thread) {
                by_subject_loose.push(entry);
            }
        }
        lowered.shrink_to_fit();
        Self {
            len: n,
            by_thread: Multi::new(by_thread),
            by_id: Multi::new(by_id),
            referring: Multi::new(referring),
            by_subject: Multi::new(by_subject),
            by_subject_loose: Multi::new(by_subject_loose),
            lowered,
        }
    }

    /// Whether it was made of a list this long.
    pub(super) fn fits(&self, messages: &[Mail]) -> bool {
        self.len == messages.len()
    }

    /// Message `i`'s conversation subject, as `belongs` takes it.
    fn subject<'a>(&'a self, messages: &'a [Mail], i: usize) -> &'a str {
        match self.lowered.get(&(i as u32)) {
            Some(low) => low,
            None => subject_stem(&messages[i].subject),
        }
    }
}

/// A reply: it references another, or its subject had a prefix.
fn replyish(x: &Mail) -> bool {
    !x.references().is_empty() || subject_stem(&x.subject).len() != x.subject.trim().len()
}

/// The list's rows grouped by conversation, as the reader gathers them:
/// of `rows` (indexes into `messages`, in the order shown), the first of
/// each conversation, how many messages each kept row's conversation
/// holds (among all of `messages`, which is what opening it shows), and
/// which hold a message `marked` picks. Conversations split or merged by
/// hand (`ov`) count as they're shown.
///
/// Each kept row's conversation is `conversation`'s for it, found through
/// indexes of thread ids, Message-IDs, references and subjects rather
/// than by going through every message for every row.
#[cfg(test)]
pub(super) fn group(
    messages: &[Mail],
    rows: &[usize],
    ov: &ThreadOverrides,
    marked: impl Fn(&Mail) -> bool,
) -> Grouped {
    let index = ConversationIndex::new(messages, ov);
    group_with(messages, rows, ov, &index, marked)
}

/// `group`, with the list's `index` made already (`ConversationIndex`:
/// of these `messages` and `ov`).
pub(super) fn group_with(
    messages: &[Mail],
    rows: &[usize],
    ov: &ThreadOverrides,
    index: &ConversationIndex,
    marked: impl Fn(&Mail) -> bool,
) -> Grouped {
    debug_assert!(index.fits(messages));
    let n = messages.len();
    let mut taken = vec![false; n];
    let mut kept = Vec::new();
    let mut counts = HashMap::new();
    let mut lifted = HashSet::new();
    let mut members: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut found_rows: Vec<usize> = Vec::new();
    let mut candidates: Vec<usize> = Vec::new();
    // Which messages are already candidates for the row being grouped:
    // the row's number, so nothing needs clearing (nor sorting, to drop
    // a message named twice).
    let mut listed: Vec<usize> = vec![usize::MAX; n];
    let mut seen_ids: HashSet<&str> = HashSet::new();
    fn rows_of(v: &[u32], n: usize) -> impl Iterator<Item = usize> + '_ {
        v.iter()
            .map(|&i| (i & !REPLY) as usize)
            .filter(move |&i| i < n)
    }
    for &row in rows {
        if taken[row] {
            continue;
        }
        kept.push(row);
        let m = &messages[row];
        if m.pending {
            continue;
        }
        let account = m.account.as_str();
        let subject = index.subject(messages, row);
        let thread = ov.thread_of(m);
        candidates.clear();
        candidates.push(row);
        if !thread.is_empty() {
            candidates.extend(rows_of(index.by_thread.get(key(account, thread)), n));
        }
        if !m.message_id.is_empty() {
            candidates.extend(rows_of(
                index.referring.get(key(account, trim(&m.message_id))),
                n,
            ));
        }
        for r in referenced(m.references()) {
            candidates.extend(rows_of(index.by_id.get(key(account, r)), n));
        }
        if subject.chars().nth(2).is_some() {
            let by_subject = if permanent(thread) {
                &index.by_subject_loose
            } else {
                &index.by_subject
            };
            let all = replyish(m);
            let found = by_subject.get(folded_key(account, subject));
            candidates.extend(
                found
                    .iter()
                    .filter(|&&i| all || i & REPLY != 0)
                    .map(|&i| (i & !REPLY) as usize)
                    .filter(|&i| i < n),
            );
        }
        // Each candidate once, checked once: in the conversation, it is
        // taken (other copies of a member, under labels or folders, go
        // with it), and counted once per Message-ID, as `members` does.
        seen_ids.clear();
        found_rows.clear();
        for &i in &candidates {
            if listed[i] == row {
                continue;
            }
            listed[i] = row;
            let x = &messages[i];
            if !belongs(m, thread, subject, x, ov.thread_of(x)) {
                continue;
            }
            taken[i] = true;
            if x.message_id.is_empty() || seen_ids.insert(x.message_id.as_str()) {
                found_rows.push(i);
            }
            if marked(x) {
                lifted.insert(row);
            }
        }
        if found_rows.len() > 1 {
            counts.insert(row, found_rows.len());
            let mut rows = found_rows.clone();
            rows.sort_by_key(|&i| messages[i].date);
            members.insert(row, rows);
        }
    }
    Grouped {
        kept,
        counts,
        marked: lifted,
        members,
    }
}

/// A conversation shown as a tree folds once it has more messages than this.
pub(super) const TREE_FOLDS_AT: usize = 10;

/// A row of a conversation's tree as the reader lists it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TreeItem {
    Message(TreeRow),
    /// Messages left out, `hidden` of them, the first `depth` replies deep.
    More {
        hidden: usize,
        depth: usize,
    },
}

/// A conversation's tree (`reply_tree`) as listed around the open message
/// (`current`, an index into the messages): whole when `open` or short;
/// otherwise its first message, the open message's ancestors, the open
/// message and its replies, with each run of others left out as one row.
pub(super) fn fold_tree(tree: &[TreeRow], current: usize, open: bool) -> Vec<TreeItem> {
    if open || tree.len() <= TREE_FOLDS_AT {
        return tree.iter().copied().map(TreeItem::Message).collect();
    }
    let parents: HashMap<usize, Option<usize>> = tree.iter().map(|r| (r.index, r.parent)).collect();
    let mut keep: HashSet<usize> = HashSet::new();
    keep.insert(tree[0].index);
    // The open message and what it answers, up to the first message; the
    // walk stops at a message already kept (references never loop here).
    let mut at = Some(current);
    while let Some(i) = at {
        if !keep.insert(i) && i != tree[0].index {
            break;
        }
        at = parents.get(&i).copied().flatten();
    }
    keep.extend(
        tree.iter()
            .filter(|r| r.parent == Some(current))
            .map(|r| r.index),
    );
    let mut out: Vec<TreeItem> = Vec::new();
    for r in tree {
        if keep.contains(&r.index) {
            out.push(TreeItem::Message(*r));
        } else if let Some(TreeItem::More { hidden, .. }) = out.last_mut() {
            *hidden += 1;
        } else {
            out.push(TreeItem::More {
                hidden: 1,
                depth: r.depth,
            });
        }
    }
    out
}

/// Where a row of the message list sits in a conversation's tree (Group
/// by Conversation, with conversations shown as trees).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ListTree {
    /// How many replies deep the message is; 0 for a conversation's row.
    pub(super) depth: usize,
    /// For the row that opens and closes its conversation: whether it's open.
    pub(super) head: Option<bool>,
}

/// The list's rows (`rows`, after grouping) with the open conversations
/// listed whole as trees: each open conversation's row (its newest
/// message) becomes its messages in reply order (`reply_tree`), its first
/// heading it; closed ones keep their row, as a head that opens. Also
/// where each row sits, and the counts moved to each open conversation's
/// first message. `open` says whether a conversation (its messages) is.
pub(super) fn tree_rows(
    messages: &[Mail],
    rows: &[usize],
    members: &HashMap<usize, Vec<usize>>,
    counts: &mut HashMap<usize, usize>,
    open: impl Fn(&[usize]) -> bool,
) -> (Vec<usize>, HashMap<usize, ListTree>) {
    let mut out = Vec::with_capacity(rows.len());
    let mut marks = HashMap::new();
    for &row in rows {
        let Some(conversation) = members.get(&row) else {
            out.push(row);
            continue;
        };
        if !open(conversation) {
            out.push(row);
            marks.insert(
                row,
                ListTree {
                    depth: 0,
                    head: Some(false),
                },
            );
            continue;
        }
        let tree = reply_tree(messages, conversation);
        if let (Some(first), Some(count)) = (tree.first(), counts.remove(&row)) {
            counts.insert(first.index, count);
        }
        for (k, r) in tree.iter().enumerate() {
            out.push(r.index);
            marks.insert(
                r.index,
                ListTree {
                    // The first heads the conversation; the rest under it,
                    // one level in at least.
                    depth: if k == 0 { 0 } else { r.depth.max(1) },
                    head: (k == 0).then_some(true),
                },
            );
        }
    }
    (out, marks)
}

/// The preference that keeps which conversations are open as trees in
/// the list, on this computer (not shared by Settings Sync).
pub(super) const OPEN_THREADS_PREFERENCE: &str = "open_threads";
/// The most conversations kept open as trees; past it, the one opened
/// longest ago closes.
pub(super) const MAX_OPEN_THREADS: usize = 512;
/// The longest message id kept for an open conversation.
const MAX_OPEN_ID: usize = 512;

/// The conversations open as trees in the list: a message of each, by id,
/// in the order they were opened, so the oldest goes first when there are
/// too many. Kept as a preference, so they're still open next time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct OpenThreads {
    order: std::collections::VecDeque<String>,
    set: HashSet<String>,
}

impl OpenThreads {
    /// As kept (`to_preference`): a JSON list of message ids. Anything
    /// else, ids too long, empty or repeated, and those past
    /// `MAX_OPEN_THREADS` (the newest kept) are left out.
    pub(super) fn from_preference(value: Option<&str>) -> Self {
        let ids: Vec<String> = value
            .and_then(|v| serde_json::from_str(v).ok())
            .unwrap_or_default();
        let skip = ids.len().saturating_sub(MAX_OPEN_THREADS);
        let mut out = Self::default();
        for id in ids.into_iter().skip(skip) {
            out.insert(id);
        }
        out
    }

    pub(super) fn to_preference(&self) -> String {
        serde_json::to_string(&self.order).unwrap_or_else(|_| "[]".into())
    }

    pub(super) fn contains(&self, id: &str) -> bool {
        self.set.contains(id)
    }

    /// Opens the conversation `id` is in; past `MAX_OPEN_THREADS`, the one
    /// opened longest ago closes.
    pub(super) fn insert(&mut self, id: String) {
        if id.is_empty() || id.len() > MAX_OPEN_ID || self.set.contains(&id) {
            return;
        }
        while self.order.len() >= MAX_OPEN_THREADS {
            if let Some(old) = self.order.pop_front() {
                self.set.remove(&old);
            }
        }
        self.set.insert(id.clone());
        self.order.push_back(id);
    }

    /// Closes the conversations these messages open; whether any was.
    pub(super) fn remove_all<'a>(&mut self, ids: impl IntoIterator<Item = &'a str>) -> bool {
        let mut removed = false;
        for id in ids {
            removed |= self.set.remove(id);
        }
        if removed {
            let set = &self.set;
            self.order.retain(|id| set.contains(id));
        }
        removed
    }

    #[cfg(test)]
    pub(super) fn len(&self) -> usize {
        self.order.len()
    }
}

/// Splits a plain-text reply into what was written now and the quoted
/// history below it, when there is one worth hiding.
pub(super) fn split_quoted(body: &str) -> (&str, Option<&str>) {
    let mut offset = 0;
    let lines: Vec<&str> = body.split_inclusive('\n').collect();
    // For each line, whether every line from it to the end (or to a "-- "
    // signature) that isn't blank is quoted: one pass from the end, not a
    // pass over the rest for each line (L² on a long quoted message).
    let mut quoted_to_end = vec![true; lines.len() + 1];
    for i in (0..lines.len()).rev() {
        let l = lines[i];
        quoted_to_end[i] = if l.trim().is_empty() {
            quoted_to_end[i + 1]
        } else if l.trim_start().starts_with("-- ") {
            true
        } else {
            l.trim_start().starts_with('>') && quoted_to_end[i + 1]
        };
    }
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim();
        let attribution = crate::manage::composing::introduces_quote(t)
            || (t.starts_with("Le ") && t.ends_with("a écrit :"))
            || (t.starts_with("Am ") && t.ends_with("schrieb:"))
            || t.starts_with("-----Original Message-----")
            || crate::manage::composing::starts_forward(t)
            || t.starts_with("________________________________")
            // Outlook: "From: …" followed by "Sent:" within two lines.
            || (t.starts_with("From:")
                && lines[i + 1..]
                    .iter()
                    .take(2)
                    .any(|l| l.trim_start().starts_with("Sent:")));
        // A run of quoted lines that continues to the end (ignoring a
        // trailing signature) also counts.
        let quoted_tail = t.starts_with('>') && quoted_to_end[i];
        if (attribution || quoted_tail) && i > 0 {
            let written = body[..offset].trim_end();
            if written.is_empty() {
                return (body, None);
            }
            return (written, Some(&body[offset..]));
        }
        offset += line.len();
    }
    (body, None)
}

/// CSS that hides the quoted history of an HTML reply, for the common ways
/// mail programs mark it. `None` when the email has none.
pub(super) fn hide_html_quotes(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let markers = [
        "gmail_quote",
        "type=\"cite\"",
        "type=cite",
        "moz-cite-prefix",
        "divrplyfwdmsg",
        "appendonsend",
        "yahoo_quoted",
        "protonmail_quote",
    ];
    if !markers.iter().any(|m| lower.contains(m)) {
        return None;
    }
    let style = "<style>\
        .gmail_quote,.gmail_extra,blockquote[type=cite],.moz-cite-prefix,\
        #divRplyFwdMsg,#divRplyFwdMsg~*,#appendonsend~*,.yahoo_quoted,\
        .protonmail_quote{display:none!important}\
        </style>";
    // Before </head> if there is one, else first: either way it applies.
    Some(match lower.find("</head>") {
        Some(i) => format!("{}{style}{}", &html[..i], &html[i..]),
        None => format!("{style}{html}"),
    })
}

/// Short names for a recipient list: display names (first names when
/// several), "me" for the reader's own address.
pub(super) fn short_names(list: &str, own: &[String]) -> Vec<String> {
    let parsed = crate::sync::smtp::recipients(list).unwrap_or_default();
    let several = parsed.len() > 1;
    parsed
        .into_iter()
        .map(|(name, email)| {
            if own.iter().any(|o| o.eq_ignore_ascii_case(&email)) {
                return t!("reader-me").to_owned();
            }
            match name.filter(|n| !n.trim().is_empty()) {
                Some(n) if several => n.split_whitespace().next().unwrap_or(&n).to_string(),
                Some(n) => n,
                None => email.split('@').next().unwrap_or(&email).to_string(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn quoted_history_is_split_from_the_reply() {
        let (written, quoted) =
            split_quoted("Sounds good!\n\nOn Mon, Ana wrote:\n> Lunch?\n> Bo\n");
        assert_eq!(written, "Sounds good!");
        assert!(quoted.unwrap().starts_with("On Mon"));
        let (written, quoted) = split_quoted("Yes\n> Lunch?\n>\n> Ana\n-- \nBo");
        assert_eq!(written, "Yes");
        assert!(quoted.is_some());
        // Inline answers between quotes are not hidden.
        let (_, quoted) = split_quoted("> Lunch?\nYes\n> Where?\nThe usual\n");
        assert!(quoted.is_none());
        // Long quoted mail ending in a line that isn't quoted: one pass,
        // not a pass over the rest for every line.
        let long = format!("Reply\n{}footer\n", "> quoted line\n".repeat(200_000));
        let started = std::time::Instant::now();
        assert_eq!(split_quoted(&long).1, None);
        assert!(started.elapsed() < std::time::Duration::from_secs(5));
        let (_, quoted) = split_quoted("Hi\nFrom: Ana\nSent: Monday\nTo: Bo\n\nOld");
        assert!(quoted.is_some());
    }

    #[test]
    fn html_quotes_are_hidden_only_when_present() {
        assert!(hide_html_quotes("<p>Hi</p>").is_none());
        let html = hide_html_quotes("<html><head></head><body><div class=\"gmail_quote\">x</div>")
            .unwrap();
        assert!(html.contains("<style>") && html.find("<style>") < html.find("</head>"));
    }

    #[test]
    fn recipient_names_are_short() {
        let own = vec!["me@example.com".to_string()];
        assert_eq!(
            short_names("Ana Diaz <ana@x.com>, me@example.com, bo@x.com", &own),
            ["Ana", "me", "bo"]
        );
        assert_eq!(short_names("Ana Diaz <ana@x.com>", &own), ["Ana Diaz"]);
    }

    fn mail(id: &str, subject: &str, refs: &str, date: i64) -> Mail {
        let mut m = Mail {
            id: id.into(),
            account: "a".into(),
            subject: subject.into(),
            message_id: format!("<{id}@x>"),
            date,
            ..Mail::default()
        };
        m.set_references(refs);
        m
    }

    /// One index serves every filter of its list: grouping some rows with
    /// it gives what grouping them afresh gives.
    #[test]
    fn a_kept_index_groups_any_rows_of_its_list() {
        let messages = vec![
            mail("3", "Re: Lunch", "<1@x> <2@x>", 9),
            mail("2", "Re: Lunch", "<1@x>", 8),
            mail("4", "Weekly digest", "", 4),
            mail("1", "Lunch", "", 1),
        ];
        let none = ThreadOverrides::default();
        let index = ConversationIndex::new(&messages, &none);
        for rows in [vec![0, 1, 2, 3], vec![1, 3], vec![2], vec![]] {
            let kept = group_with(&messages, &rows, &none, &index, |_| false);
            let fresh = group(&messages, &rows, &none, |_| false);
            assert_eq!((kept.kept, kept.counts), (fresh.kept, fresh.counts));
        }
    }

    /// Subjects group in any case, in ASCII or not, as the reader gathers
    /// them; newsletters reusing a subject stay apart.
    #[test]
    fn subjects_group_in_any_case() {
        let messages = vec![
            mail("1", "RE: PLANS for Q3", "", 5),
            mail("2", "plans FOR q3", "", 4),
            mail("3", "AW: ÉQUIPE Été", "", 3),
            mail("4", "équipe été", "", 2),
            mail("5", "News", "", 1),
            mail("6", "NEWS", "", 0),
        ];
        let rows: Vec<usize> = (0..messages.len()).collect();
        let none = ThreadOverrides::default();
        let Grouped { kept, counts, .. } = group(&messages, &rows, &none, |_| false);
        assert_eq!(kept, vec![0, 2, 4, 5]);
        for &row in &kept {
            let whole = conversation(&messages, &messages[row], &none).len();
            assert_eq!(counts.get(&row).copied().unwrap_or(1), whole, "row {row}");
        }
        assert_eq!((counts.get(&0), counts.get(&2)), (Some(&2), Some(&2)));
    }

    /// The list groups as the reader gathers: each kept row stands for its
    /// own conversation, counted as opening it shows.
    #[test]
    fn the_list_groups_conversations_as_the_reader_does() {
        let mut gmail = mail("g2", "Trip", "", 7);
        gmail.set_thread_id("gm:1");
        let mut gmail_start = mail("g1", "Plans", "", 6);
        gmail_start.set_thread_id("gm:1");
        let mut other_thread = mail("g3", "Re: Trip", "", 5);
        other_thread.set_thread_id("gm:2");
        let messages = vec![
            mail("3", "Re: Lunch", "<1@x> <2@x>", 9),
            mail("2", "Re: Lunch", "<1@x>", 8),
            gmail,
            gmail_start,
            other_thread,
            mail("4", "Weekly digest", "", 4),
            mail("5", "Weekly digest", "", 3),
            mail("6", "Re: Lunch", "", 2),
            mail("1", "Lunch", "", 1),
        ];
        let rows: Vec<usize> = (0..messages.len()).collect();
        let none = ThreadOverrides::default();
        let Grouped { kept, counts, .. } = group(&messages, &rows, &none, |_| false);
        assert_eq!(kept, vec![0, 2, 4, 5, 6]);
        for &row in &kept {
            let whole = conversation(&messages, &messages[row], &none).len();
            assert_eq!(counts.get(&row).copied().unwrap_or(1), whole, "row {row}");
        }
        assert_eq!(
            counts.get(&0),
            Some(&4),
            "by References and by a reply's subject"
        );
        assert_eq!(
            counts.get(&2),
            Some(&2),
            "by Gmail's thread, whatever the subjects"
        );
        assert_eq!(
            counts.get(&5),
            None,
            "newsletters reusing a subject stay apart"
        );
        // The same message under two labels counts once, and is one row.
        let mut copy = mail("2", "Re: Lunch", "<1@x>", 8);
        copy.id = "2-label".into();
        let mut with_copy = messages.clone();
        with_copy.insert(2, copy);
        let rows: Vec<usize> = (0..with_copy.len()).collect();
        let Grouped { kept, counts, .. } = group(&with_copy, &rows, &none, |_| false);
        assert!(!kept.contains(&2));
        assert_eq!(counts.get(&0), Some(&4));
    }

    /// A long conversation's tree keeps the way from its first message to
    /// the open one, and the open one's replies; the rest folds into rows.
    #[test]
    fn a_long_tree_folds_around_the_open_message() {
        let row = |index, depth, parent| TreeRow {
            index,
            depth,
            parent,
        };
        // 0 ─ 1 ─ 2 ─ 3, with 4..=11 answering 0, and 12 answering 2.
        let mut tree = vec![row(0, 0, None), row(1, 1, Some(0)), row(2, 2, Some(1))];
        tree.push(row(3, 3, Some(2)));
        tree.push(row(12, 3, Some(2)));
        tree.extend((4..=11).map(|i| row(i, 1, Some(0))));
        let folded = fold_tree(&tree, 2, false);
        let shown: Vec<String> = folded
            .iter()
            .map(|t| match t {
                TreeItem::Message(r) => r.index.to_string(),
                TreeItem::More { hidden, depth } => format!("+{hidden}@{depth}"),
            })
            .collect();
        assert_eq!(shown, ["0", "1", "2", "3", "12", "+8@1"]);
        assert_eq!(fold_tree(&tree, 2, true).len(), tree.len());
        assert_eq!(fold_tree(&tree[..5], 2, false).len(), 5, "short: whole");
    }

    /// Open conversations are listed whole in reply order, closed ones as
    /// one row that opens.
    #[test]
    fn the_list_lists_open_conversations_as_trees() {
        let messages = vec![
            mail("3", "Re: Lunch", "<1@x> <2@x>", 9),
            mail("news", "Weekly digest", "", 5),
            mail("2", "Re: Lunch", "<1@x>", 8),
            mail("1", "Lunch", "", 1),
            mail("b", "Re: Trip", "<a@x>", 7),
            mail("a", "Trip", "", 6),
        ];
        let rows: Vec<usize> = (0..messages.len()).collect();
        let none = ThreadOverrides::default();
        let mut g = group(&messages, &rows, &none, |_| false);
        assert_eq!(g.kept, vec![0, 1, 4]);
        assert_eq!(g.members.get(&0), Some(&vec![3, 2, 0]), "oldest first");
        // Lunch open, Trip closed.
        let (listed, marks) = tree_rows(&messages, &g.kept, &g.members, &mut g.counts, |c| {
            c.contains(&3)
        });
        assert_eq!(listed, vec![3, 2, 0, 1, 4]);
        let depth = |i: usize| marks.get(&i).map(|t| (t.depth, t.head));
        assert_eq!(depth(3), Some((0, Some(true))));
        assert_eq!(depth(2), Some((1, None)));
        assert_eq!(depth(0), Some((2, None)));
        assert_eq!(depth(1), None, "alone: no tree");
        assert_eq!(depth(4), Some((0, Some(false))));
        assert_eq!(g.counts.get(&3), Some(&3), "counted on its first row");
        assert_eq!(g.counts.get(&0), None);
    }

    /// Open conversations are kept in the order opened, the oldest closing
    /// past the limit, and read back as kept, whatever was written.
    #[test]
    fn open_conversations_are_kept_within_bounds() {
        let mut open = OpenThreads::default();
        for i in 0..MAX_OPEN_THREADS + 3 {
            open.insert(format!("m{i}"));
        }
        assert_eq!(open.len(), MAX_OPEN_THREADS);
        assert!(!open.contains("m0") && !open.contains("m2"));
        assert!(open.contains("m3") && open.contains(&format!("m{}", MAX_OPEN_THREADS + 2)));
        let kept = OpenThreads::from_preference(Some(&open.to_preference()));
        assert_eq!(kept, open);
        assert!(open.remove_all(["m3", "nope"]));
        assert!(!open.remove_all(["nope"]));
        assert_eq!(open.len(), MAX_OPEN_THREADS - 1);
        // Whatever the preference holds, only sound ids, within bounds.
        assert_eq!(OpenThreads::from_preference(Some("{not json")).len(), 0);
        assert_eq!(OpenThreads::from_preference(None).len(), 0);
        let long = "x".repeat(MAX_OPEN_ID + 1);
        let odd = serde_json::to_string(&["a", "", "a", long.as_str(), "b"]).unwrap();
        let read = OpenThreads::from_preference(Some(&odd));
        assert_eq!(read.to_preference(), r#"["a","b"]"#);
        let many: Vec<String> = (0..MAX_OPEN_THREADS * 2).map(|i| format!("n{i}")).collect();
        let read = OpenThreads::from_preference(Some(&serde_json::to_string(&many).unwrap()));
        assert_eq!(read.len(), MAX_OPEN_THREADS);
        assert!(
            read.contains(&format!("n{}", MAX_OPEN_THREADS * 2 - 1)),
            "the newest"
        );
    }

    /// Conversations split or merged by hand are grouped as the reader
    /// gathers them; a conversation holding a marked (pinned) message is
    /// marked by its first row, whichever message is marked.
    #[test]
    fn the_list_groups_split_and_merged_conversations() {
        use crate::manage::threading::{plan_merge, plan_split};
        let mut alerts: Vec<Mail> = (1..=3)
            .map(|i| {
                let mut m = mail(&format!("a{i}"), "Disk almost full", "", 10 - i);
                m.set_thread_id("gm:7");
                m
            })
            .collect();
        alerts.push(mail("1", "Lunch", "", 3));
        alerts.push(mail("2", "lunch, at noon", "", 2));
        let rows: Vec<usize> = (0..alerts.len()).collect();
        let mut ov = ThreadOverrides::default();
        let g = group(&alerts, &rows, &ov, |_| false);
        assert_eq!(g.kept, vec![0, 3, 4]);
        // The second alert split off; the lunch messages merged.
        ov.apply(&plan_split(&alerts, 1, &ov).unwrap());
        ov.apply(&plan_merge(&alerts, &[3, 4], &ov).unwrap());
        let g = group(&alerts, &rows, &ov, |m| m.id == "2");
        assert_eq!(g.kept, vec![0, 1, 3]);
        assert_eq!(g.counts.get(&0), Some(&2));
        assert_eq!(g.counts.get(&1), None);
        assert_eq!(g.counts.get(&3), Some(&2));
        for &row in &g.kept {
            let whole = conversation(&alerts, &alerts[row], &ov).len();
            assert_eq!(g.counts.get(&row).copied().unwrap_or(1), whole, "row {row}");
        }
        assert_eq!(g.marked, HashSet::from([3]), "by its older message");
    }
}
