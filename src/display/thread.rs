//! Reading conversations: which messages belong together, where the quoted
//! history in a reply begins, and short recipient lists. Which messages
//! belong together is `manage::conversation`'s, shared with summaries
//! written as mail arrives.

pub(super) use crate::manage::conversation::{
    TreeRow, conversation, conversation_subject, reply_tree,
};
use crate::manage::conversation::{belongs, referenced};
use crate::manage::model::Mail;
use crate::manage::threading::ThreadOverrides;
use std::collections::{HashMap, HashSet};

/// Messages with one conversation subject: all of them, and those that
/// are replies.
type SubjectRows = (Vec<usize>, Vec<usize>);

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
pub(super) fn group(
    messages: &[Mail],
    rows: &[usize],
    ov: &ThreadOverrides,
    marked: impl Fn(&Mail) -> bool,
) -> Grouped {
    let trim = |id: &str| id.trim().trim_matches(|c| c == '<' || c == '>').to_owned();
    // Each message's thread, as overrides make it, worked out once.
    let threads: Vec<&str> = messages.iter().map(|x| ov.thread_of(x)).collect();
    let mut by_thread: HashMap<(&str, &str), Vec<usize>> = HashMap::new();
    let mut by_id: HashMap<(&str, String), Vec<usize>> = HashMap::new();
    let mut referring: HashMap<(&str, String), Vec<usize>> = HashMap::new();
    // By subject: every message with it, and those that are replies; and
    // the same without messages a permanent thread id places (Gmail's,
    // JMAP's), which `belongs` settles by their thread alone: a message in
    // such a thread looks only at the others by subject, rather than going
    // through (and sorting) every message of a common subject for each row.
    let mut by_subject: HashMap<(&str, String), SubjectRows> = HashMap::new();
    let mut by_subject_loose: HashMap<(&str, String), SubjectRows> = HashMap::new();
    let permanent = |t: &str| !t.is_empty() && !t.starts_with("t:");
    let mut subjects: Vec<String> = Vec::with_capacity(messages.len());
    for (i, x) in messages.iter().enumerate() {
        let key = conversation_subject(&x.subject);
        if x.pending {
            subjects.push(key);
            continue;
        }
        let account = x.account.as_str();
        let thread = threads[i];
        if !thread.is_empty() {
            by_thread.entry((account, thread)).or_default().push(i);
        }
        if !x.message_id.is_empty() {
            by_id
                .entry((account, trim(&x.message_id)))
                .or_default()
                .push(i);
        }
        for r in referenced(x.references()) {
            referring
                .entry((account, r.to_owned()))
                .or_default()
                .push(i);
        }
        if key.chars().count() > 2 {
            let reply = !x.references().is_empty() || x.subject.trim().to_lowercase() != key;
            let entry = by_subject.entry((account, key.clone())).or_default();
            entry.0.push(i);
            if reply {
                entry.1.push(i);
            }
            if !permanent(thread) {
                let entry = by_subject_loose.entry((account, key.clone())).or_default();
                entry.0.push(i);
                if reply {
                    entry.1.push(i);
                }
            }
        }
        subjects.push(key);
    }
    let mut taken: HashSet<usize> = HashSet::new();
    let mut kept = Vec::new();
    let mut counts = HashMap::new();
    let mut lifted = HashSet::new();
    let mut candidates: Vec<usize> = Vec::new();
    // Which messages are already candidates for the row being grouped:
    // the row's number, so nothing needs clearing (nor sorting, to drop
    // a message named twice).
    let mut listed: Vec<usize> = vec![usize::MAX; messages.len()];
    let mut seen_ids: HashSet<&str> = HashSet::new();
    for &row in rows {
        if taken.contains(&row) {
            continue;
        }
        kept.push(row);
        let m = &messages[row];
        if m.pending {
            continue;
        }
        let account = m.account.as_str();
        let key = &subjects[row];
        let thread = threads[row];
        candidates.clear();
        candidates.push(row);
        if !thread.is_empty()
            && let Some(v) = by_thread.get(&(account, thread))
        {
            candidates.extend(v);
        }
        if !m.message_id.is_empty()
            && let Some(v) = referring.get(&(account, trim(&m.message_id)))
        {
            candidates.extend(v);
        }
        for r in referenced(m.references()) {
            if let Some(v) = by_id.get(&(account, r.to_owned())) {
                candidates.extend(v);
            }
        }
        let subject_rows = if permanent(thread) {
            &by_subject_loose
        } else {
            &by_subject
        };
        if let Some((all, replies)) = subject_rows.get(&(account, key.clone())) {
            let replyish = !m.references().is_empty() || m.subject.trim().to_lowercase() != *key;
            candidates.extend(if replyish { all } else { replies });
        }
        // Each candidate once, checked once: in the conversation, it is
        // taken (other copies of a member, under labels or folders, go
        // with it), and counted once per Message-ID, as `members` does.
        seen_ids.clear();
        let mut found = 0;
        for &i in &candidates {
            if listed[i] == row {
                continue;
            }
            listed[i] = row;
            let x = &messages[i];
            if !belongs(m, thread, key, x, threads[i]) {
                continue;
            }
            taken.insert(i);
            if x.message_id.is_empty() || seen_ids.insert(x.message_id.as_str()) {
                found += 1;
            }
            if marked(x) {
                lifted.insert(row);
            }
        }
        if found > 1 {
            counts.insert(row, found);
        }
    }
    Grouped {
        kept,
        counts,
        marked: lifted,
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
