//! Search Everything: one query over mail, attachments, events, tasks,
//! contacts and notes on this computer, ranked together.
//!
//! Mail and attachments come from the full-text index (`Store::search_texts`,
//! best matches first, and which column matched: `body_text_matches`,
//! `attachment_text_matches`); events, tasks, contacts and notes are read
//! from what's already in memory. Every word typed must be found, at a
//! word's start (anywhere in scripts written without spaces), whatever its
//! case and accents. Each result is scored by where its words were found
//! (a title counting most), how recent or near it is, and for mail its
//! place in the index's order; each shows a stretch of its text around
//! the first word found, with the words marked.
use super::backend::Backend;
use super::backend::calendar::tasks::mail_link;
use super::model::{Folder, Mail, Mailbox};
use super::note_links;
use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;
use unicode_normalization::UnicodeNormalization;

/// The most words of a query looked for.
const MOST_TERMS: usize = 12;
/// The longest word looked for, in characters.
const MOST_TERM: usize = 64;
/// How many of the index's best matches are looked at.
const MAIL_CANDIDATES: usize = 400;
/// The most text read for a stretch around a match.
const MOST_SNIPPET_SOURCE: usize = 64 * 1024;
/// A stretch's length, and how much comes before its first match.
const SNIPPET: usize = 150;
const LEAD: usize = 40;
/// How far events are looked at for their next or last time.
const EVENTS_BACK: i64 = 2 * 365 * 86_400;
const EVENTS_AHEAD: i64 = 2 * 365 * 86_400;

/// What a result is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    Mail,
    Attachment,
    Event,
    Task,
    Contact,
    Note,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Mail,
        Kind::Attachment,
        Kind::Event,
        Kind::Task,
        Kind::Contact,
        Kind::Note,
    ];
    fn at(self) -> usize {
        self as usize
    }
}

/// What opening a result opens.
#[derive(Clone, Debug)]
pub enum Target {
    Message {
        account: String,
        id: String,
        mailbox: Mailbox,
    },
    /// An attachment: its message, without its text, and which of its
    /// attachments.
    Attachment {
        mail: Arc<Mail>,
        index: usize,
    },
    /// An event at the time shown; `occurrence`, for a repeat of a
    /// repeating event, its original start.
    Event {
        uid: String,
        start: i64,
        all_day: bool,
        occurrence: Option<i64>,
    },
    Task {
        uid: String,
    },
    Contact {
        uid: String,
    },
    Note {
        notebook: String,
        uid: String,
    },
}

/// A stretch of text, with where words were found in it (byte ranges).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marked {
    pub text: String,
    pub marks: Vec<Range<usize>>,
}

/// One result.
#[derive(Clone, Debug)]
pub struct Hit {
    pub kind: Kind,
    pub target: Target,
    pub title: Marked,
    /// Who or where: the sender, the calendar, the notebook…
    pub detail: String,
    pub snippet: Marked,
    /// Its address, for a note to link to it (`note_links`); empty for
    /// an email without a Message-ID.
    pub url: String,
    /// When it was sent, happens, is due or changed (Unix seconds; 0:
    /// none).
    pub when: i64,
    pub all_day: bool,
    pub score: f32,
}

/// What a search found: the best of each kind, best first, and how many
/// of each kind matched.
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub query: String,
    pub hits: Vec<Hit>,
    pub counts: [usize; 6],
}

impl Found {
    pub fn count(&self, kind: Kind) -> usize {
        self.counts[kind.at()]
    }
    pub fn total(&self) -> usize {
        self.counts.iter().sum()
    }
}

/// Where to search, and how much to bring back.
pub struct Scope<'a> {
    /// Only these accounts' mail; `None`: every account's.
    pub accounts: Option<HashSet<String>>,
    /// Only the messages this keeps (what programs may read).
    pub messages: Option<&'a (dyn Fn(&Mail) -> bool + Sync)>,
    /// Only events and tasks of these calendars and lists (by href).
    pub calendars: Option<HashSet<String>>,
    /// Only contacts of these sources (`pim_sources`).
    pub contact_sources: Option<HashSet<String>>,
    /// The kinds looked for; empty: every kind.
    pub kinds: Vec<Kind>,
    /// The most results of each kind.
    pub per_kind: usize,
    /// Now (Unix seconds), for what's recent and what's coming up.
    pub now: i64,
}

impl Scope<'_> {
    pub fn new(per_kind: usize) -> Self {
        Scope {
            accounts: None,
            messages: None,
            calendars: None,
            contact_sources: None,
            kinds: Vec::new(),
            per_kind,
            now: chrono::Utc::now().timestamp(),
        }
    }
    fn wants(&self, kind: Kind) -> bool {
        self.kinds.is_empty() || self.kinds.contains(&kind)
    }
}

/// A character as matching sees it: lowercase, without accents.
fn fold(c: char) -> char {
    let base = std::iter::once(c).nfd().next().unwrap_or(c);
    base.to_lowercase().next().unwrap_or(base)
}

/// The words of a query, folded: a quoted phrase is one.
pub fn terms(query: &str) -> Vec<Vec<char>> {
    let mut out: Vec<Vec<char>> = Vec::new();
    let mut quoted = false;
    let mut word = String::new();
    let push = |w: &mut String, out: &mut Vec<Vec<char>>| {
        let t: Vec<char> = w
            .trim()
            .chars()
            .map(fold)
            .take(MOST_TERM)
            .collect::<Vec<char>>();
        if t.iter().any(|c| c.is_alphanumeric()) && !out.contains(&t) && out.len() < MOST_TERMS {
            out.push(t);
        }
        w.clear();
    };
    for ch in query.chars() {
        if ch == '"' {
            push(&mut word, &mut out);
            quoted = !quoted;
        } else if ch.is_whitespace() && !quoted {
            push(&mut word, &mut out);
        } else {
            word.push(ch);
        }
    }
    push(&mut word, &mut out);
    out
}

/// A text as matching reads it: each character folded, with its byte
/// offset, and whether a word starts there.
struct Prepared {
    chars: Vec<char>,
    starts: Vec<bool>,
    bytes: Vec<usize>,
    len: usize,
}

fn prepare(text: &str) -> Prepared {
    let mut chars = Vec::with_capacity(text.len());
    let mut starts = Vec::with_capacity(text.len());
    let mut bytes = Vec::with_capacity(text.len());
    let mut before: Option<char> = None;
    for (at, ch) in text.char_indices() {
        chars.push(fold(ch));
        starts.push(before.is_none_or(|b| !b.is_alphanumeric()));
        bytes.push(at);
        before = Some(ch);
    }
    Prepared {
        chars,
        starts,
        bytes,
        len: text.len(),
    }
}

/// Whether a word may match inside another: in scripts written without
/// spaces between words (CJK and the like).
fn unspaced(c: char) -> bool {
    !c.is_alphanumeric() || (c as u32) >= 0x2E80
}

impl Prepared {
    /// Where `term` is found (character indices), at most `most` times.
    fn find(&self, term: &[char], most: usize) -> Vec<usize> {
        let Some(&first) = term.first() else {
            return Vec::new();
        };
        let anywhere = unspaced(first);
        let mut out = Vec::new();
        let n = term.len();
        if n > self.chars.len() {
            return out;
        }
        let mut i = 0;
        while i + n <= self.chars.len() && out.len() < most {
            if self.chars[i] == first
                && (anywhere || self.starts[i])
                && self.chars[i..i + n] == *term
            {
                out.push(i);
                i += n;
            } else {
                i += 1;
            }
        }
        out
    }
    fn whole(&self, at: usize, n: usize) -> bool {
        self.chars.get(at + n).is_none_or(|c| !c.is_alphanumeric())
    }
    fn range(&self, at: usize, n: usize) -> Range<usize> {
        let end = self.bytes.get(at + n).copied().unwrap_or(self.len);
        self.bytes[at]..end
    }
}

/// Where `terms` are found in `text`, as byte ranges in order.
pub fn marks(text: &str, terms: &[Vec<char>]) -> Vec<Range<usize>> {
    let p = prepare(text);
    let mut out: Vec<Range<usize>> = Vec::new();
    for t in terms {
        for at in p.find(t, 32) {
            out.push(p.range(at, t.len()));
        }
    }
    out.sort_by_key(|r| (r.start, std::cmp::Reverse(r.end)));
    let mut joined: Vec<Range<usize>> = Vec::new();
    for r in out {
        match joined.last_mut() {
            Some(last) if r.start <= last.end => last.end = last.end.max(r.end),
            _ => joined.push(r),
        }
    }
    joined
}

fn marked(text: &str, terms: &[Vec<char>]) -> Marked {
    Marked {
        text: text.to_owned(),
        marks: marks(text, terms),
    }
}

/// A field of an item and how much a word found in it counts.
struct Field<'a>(&'a str, f32);

/// How well `fields` match: every term must be in one of them; each
/// counts its best field's weight, a little more as a whole word. The
/// average over the terms, or `None`.
fn score(terms: &[Vec<char>], fields: &[Field<'_>]) -> Option<f32> {
    if terms.is_empty() {
        return None;
    }
    let prepared: Vec<(Prepared, f32)> = fields
        .iter()
        .filter(|f| !f.0.is_empty())
        .map(|f| (prepare(f.0), f.1))
        .collect();
    let mut total = 0.;
    for t in terms {
        let best = prepared
            .iter()
            .filter_map(|(p, weight)| {
                let at = p.find(t, 4);
                let first = *at.first()?;
                let whole = at.iter().any(|&a| p.whole(a, t.len()));
                Some(weight + if whole { 0.25 } else { 0. } + if first == 0 { 0.1 } else { 0. })
            })
            .fold(None, |best: Option<f32>, s| {
                Some(best.map_or(s, |b| b.max(s)))
            })?;
        total += best;
    }
    Some(total / terms.len() as f32)
}

/// A stretch of `text` around the first of `terms` found, on one line,
/// with the words found marked; the text's start where none is.
pub fn snippet(text: &str, terms: &[Vec<char>]) -> Marked {
    let mut flat = String::with_capacity(text.len().min(MOST_SNIPPET_SOURCE));
    let mut space = false;
    for ch in text.chars() {
        if flat.len() >= MOST_SNIPPET_SOURCE {
            break;
        }
        if ch.is_whitespace() || ch.is_control() {
            space = !flat.is_empty();
        } else {
            if space {
                flat.push(' ');
                space = false;
            }
            flat.push(ch);
        }
    }
    let p = prepare(&flat);
    let first = terms
        .iter()
        .filter_map(|t| p.find(t, 1).first().copied())
        .min();
    let count = p.chars.len();
    let mut start = first.map_or(0, |f| f.saturating_sub(LEAD));
    // From a word's start, where one is near.
    if start > 0
        && let Some(s) = (start..first.unwrap_or(start).min(start + 15))
            .find(|&i| p.starts[i] && p.chars[i].is_alphanumeric())
    {
        start = s;
    }
    let end = (start + SNIPPET).min(count);
    let from = p.bytes.get(start).copied().unwrap_or(flat.len());
    let to = p.bytes.get(end).copied().unwrap_or(flat.len());
    let mut shown = String::new();
    if start > 0 {
        shown.push('…');
    }
    shown.push_str(flat[from..to].trim());
    if end < count {
        shown.push('…');
    }
    marked(&shown, terms)
}

/// How much a time `age` seconds away adds: most when it's now, half at
/// `half` seconds.
fn nearness(age: i64, half: i64) -> f32 {
    let age = age.unsigned_abs() as f32;
    0.5 / (1. + age / half as f32)
}

/// Searches everything on this computer for `query`.
pub fn search(b: &Backend, query: &str, scope: &Scope) -> Result<Found> {
    let terms = terms(query);
    let mut found = Found {
        query: query.to_owned(),
        ..Default::default()
    };
    if terms.is_empty() {
        return Ok(found);
    }
    let mut lists: Vec<Vec<Hit>> = vec![Vec::new(); Kind::ALL.len()];
    if scope.wants(Kind::Mail) || scope.wants(Kind::Attachment) {
        mail(b, query, &terms, scope, &mut lists)?;
    }
    if scope.wants(Kind::Event) || scope.wants(Kind::Task) {
        events(b, &terms, scope, &mut lists);
    }
    if scope.wants(Kind::Contact) {
        let cards = match &scope.contact_sources {
            Some(sources) => b.contacts_in(|id| sources.contains(id)),
            None => b.contacts(),
        };
        contacts(cards, &terms, &mut lists[Kind::Contact.at()]);
    }
    if scope.wants(Kind::Note) {
        notes(b, &terms, scope.now, &mut lists[Kind::Note.at()]);
    }
    for (i, list) in lists.iter_mut().enumerate() {
        found.counts[i] = list.len();
        list.sort_by(|a, b| b.score.total_cmp(&a.score).then(b.when.cmp(&a.when)));
        list.truncate(scope.per_kind);
    }
    found.hits = lists.into_iter().flatten().collect();
    found
        .hits
        .sort_by(|a, b| b.score.total_cmp(&a.score).then(b.when.cmp(&a.when)));
    if scope.wants(Kind::Mail) {
        fill_mail_snippets(b, &terms, &mut found.hits);
    }
    if scope.wants(Kind::Attachment) {
        fill_attachment_snippets(b, &terms, &mut found.hits);
    }
    Ok(found)
}

/// The words as the full-text index takes them: each a phrase.
fn index_words(query: &str) -> Vec<String> {
    terms(query)
        .into_iter()
        .map(|t| t.into_iter().collect::<String>())
        .collect()
}

fn mail(
    b: &Backend,
    query: &str,
    terms: &[Vec<char>],
    scope: &Scope,
    lists: &mut [Vec<Hit>],
) -> Result<()> {
    let words = index_words(query);
    let ids = b.store.search_texts(&words, &[], MAIL_CANDIDATES)?;
    if ids.is_empty() {
        return Ok(());
    }
    let in_body = b.store.body_text_matches(&words, MAIL_CANDIDATES)?;
    let in_attachments = b.store.attachment_text_matches(&words, MAIL_CANDIDATES)?;
    let order: HashMap<&str, usize> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| (id.as_str(), i))
        .collect();
    let mut mails = b.store.summaries_by_ids(&ids)?;
    mails.sort_by_key(|m| order.get(m.id.as_str()).copied().unwrap_or(usize::MAX));
    let count = ids.len().max(1) as f32;
    let mut seen = HashSet::new();
    for (i, m) in mails.into_iter().enumerate() {
        if scope
            .accounts
            .as_ref()
            .is_some_and(|a| !a.contains(m.account.as_str()))
            || scope.messages.is_some_and(|keep| !keep(&m))
        {
            continue;
        }
        // A message kept in several folders (Gmail's labels) once.
        let key = if m.message_id.is_empty() {
            m.id.clone()
        } else {
            format!("{}\u{1f}{}", m.account, m.message_id)
        };
        if !seen.insert(key) {
            continue;
        }
        let place = 1. - i as f32 / count;
        let age = nearness(scope.now - m.date, 30 * 86_400);
        let set_aside = if matches!(m.folder, Folder::Junk | Folder::Trash) {
            1.
        } else {
            0.
        };
        let names: Vec<&str> = m.attachments().iter().map(|a| a.name.as_str()).collect();
        let from = if m.from.is_empty() {
            m.sender.to_string()
        } else {
            m.from.to_string()
        };
        let subject = if m.subject.trim().is_empty() {
            t!("everywhere-no-subject").to_owned()
        } else {
            m.subject.clone()
        };
        // The message itself: its subject, people and preview, or its
        // text where the index says so.
        let fields = score(
            terms,
            &[
                Field(&m.subject, 3.),
                Field(&from, 2.),
                Field(m.to.as_str(), 1.5),
                Field(&m.snippet, 1.),
            ],
        );
        let body = in_body.contains(&m.id);
        if scope.wants(Kind::Mail)
            && let Some(s) = fields.or(body.then_some(1.))
        {
            lists[Kind::Mail.at()].push(Hit {
                kind: Kind::Mail,
                target: Target::Message {
                    account: m.account.to_string(),
                    id: m.id.clone(),
                    mailbox: m.mailbox(),
                },
                title: marked(&subject, terms),
                detail: from.clone(),
                snippet: snippet(&m.snippet, terms),
                url: mail_link(&m.message_id),
                when: m.date,
                all_day: false,
                score: s + place + age - set_aside,
            });
        }
        if !scope.wants(Kind::Attachment) || names.is_empty() {
            continue;
        }
        // An attachment, by its name or its text.
        let named = names
            .iter()
            .enumerate()
            .find_map(|(at, name)| score(terms, &[Field(name, 3.)]).map(|s| (at, s)));
        let hit = named.or_else(|| {
            in_attachments.contains(&m.id).then(|| {
                let at = m
                    .attachments()
                    .iter()
                    .position(|a| super::attachment_text::readable(&a.mime, &a.name))
                    .unwrap_or(0);
                (at, 1.)
            })
        });
        if let Some((at, s)) = hit {
            let name = names[at];
            let mut mail = m.clone();
            mail.body = super::model::OptText::NONE;
            mail.html = super::model::OptText::NONE;
            lists[Kind::Attachment.at()].push(Hit {
                kind: Kind::Attachment,
                target: Target::Attachment {
                    mail: Arc::new(mail),
                    index: at,
                },
                title: marked(name, terms),
                detail: format!("{from} · {subject}"),
                snippet: Marked::default(),
                url: mail_link(&m.message_id),
                when: m.date,
                all_day: false,
                score: s + place + age - set_aside,
            });
        }
    }
    Ok(())
}

/// The text around the words in the messages shown, where their preview
/// doesn't have them: read from their whole text.
fn fill_mail_snippets(b: &Backend, terms: &[Vec<char>], hits: &mut [Hit]) {
    let wanted: Vec<String> = hits
        .iter()
        .filter(|h| h.kind == Kind::Mail && h.snippet.marks.is_empty())
        .filter_map(|h| match &h.target {
            Target::Message { id, .. } => Some(id.clone()),
            _ => None,
        })
        .collect();
    if wanted.is_empty() {
        return;
    }
    let Ok(whole) = b.store.messages_by_ids(&wanted) else {
        return;
    };
    for h in hits.iter_mut().filter(|h| h.kind == Kind::Mail) {
        let Target::Message { id, .. } = &h.target else {
            continue;
        };
        if let Some(text) = whole.get(id).and_then(|m| m.body.as_deref()) {
            let s = snippet(text, terms);
            if !s.marks.is_empty() {
                h.snippet = s;
            }
        }
    }
}

/// The text around the words in the attachments shown.
fn fill_attachment_snippets(b: &Backend, terms: &[Vec<char>], hits: &mut [Hit]) {
    let wanted: Vec<String> = hits
        .iter()
        .filter_map(|h| match &h.target {
            Target::Attachment { mail, .. } => Some(mail.id.clone()),
            _ => None,
        })
        .collect();
    if wanted.is_empty() {
        return;
    }
    let Ok(texts) = b.store.attachment_texts(&wanted) else {
        return;
    };
    for h in hits.iter_mut() {
        let Target::Attachment { mail, .. } = &h.target else {
            continue;
        };
        if let Some(text) = texts.get(&mail.id) {
            let s = snippet(text, terms);
            if !s.marks.is_empty() {
                h.snippet = s;
            }
        }
    }
}

fn events(b: &Backend, terms: &[Vec<char>], scope: &Scope, lists: &mut [Vec<Hit>]) {
    let mut names: HashMap<String, String> = HashMap::new();
    for id in b.calendar_source_ids() {
        for c in b.in_calendar_source(&id, || b.calendars()) {
            names.insert(c.href.clone(), c.name.clone());
        }
        for c in b.in_calendar_source(&id, || b.task_lists()) {
            names.entry(c.href.clone()).or_insert(c.name.clone());
        }
    }
    let now = scope.now;
    let in_calendars = |href: &str| scope.calendars.as_ref().is_none_or(|c| c.contains(href));
    if scope.wants(Kind::Event) {
        let events = b.cached_events();
        let mut seen = HashSet::new();
        for s in events.iter() {
            let e = &s.event;
            if e.task
                || e.cancelled
                || !in_calendars(&s.calendar)
                || (!e.uid.is_empty() && !seen.insert(e.uid.clone()))
            {
                continue;
            }
            let people: Vec<String> = e
                .attendees
                .iter()
                .chain(e.organizer.as_ref())
                .map(|a| format!("{} {}", a.name, a.email))
                .collect();
            let people = people.join(" ");
            let tags = e.categories.join(" ");
            let Some(s_score) = score(
                terms,
                &[
                    Field(&e.summary, 3.),
                    Field(&e.location, 2.),
                    Field(&tags, 2.),
                    Field(&people, 1.5),
                    Field(&e.description, 1.),
                ],
            ) else {
                continue;
            };
            let repeats = !e.recurrence.trim().is_empty() || !e.rdates.is_empty();
            let (start, end, all_day, occurrence) = if repeats {
                let times = crate::sync::ical::occurrences(
                    e,
                    &s.overrides,
                    now - EVENTS_BACK,
                    now + EVENTS_AHEAD,
                );
                match times.iter().find(|o| o.end >= now).or(times.last()) {
                    Some(o) => (o.start, o.end, o.all_day, o.recurrence_id.or(Some(o.start))),
                    None => (e.start, e.end, e.all_day, None),
                }
            } else {
                (e.start, e.end, e.all_day, None)
            };
            let calendar = names.get(&s.calendar).cloned().unwrap_or_default();
            let detail = [calendar, e.location.trim().to_owned()]
                .into_iter()
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
            let text = if e.description.trim().is_empty() {
                people.clone()
            } else {
                e.description.clone()
            };
            let upcoming = if end >= now { 0.2 } else { 0. };
            lists[Kind::Event.at()].push(Hit {
                kind: Kind::Event,
                target: Target::Event {
                    uid: e.uid.clone(),
                    start,
                    all_day,
                    occurrence,
                },
                title: marked(&e.summary, terms),
                detail,
                snippet: snippet(&text, terms),
                url: note_links::event_url(&e.uid, None),
                when: start,
                all_day,
                score: s_score + nearness(start - now, 14 * 86_400) + upcoming,
            });
        }
    }
    if scope.wants(Kind::Task) {
        let tasks = b.cached_tasks();
        for s in tasks.iter().filter(|s| in_calendars(&s.calendar)) {
            let e = &s.event;
            let tags = e.categories.join(" ");
            let Some(s_score) = score(
                terms,
                &[
                    Field(&e.summary, 3.),
                    Field(&tags, 2.),
                    Field(&e.description, 1.),
                ],
            ) else {
                continue;
            };
            let due = if e.start > 0 { e.start } else { 0 };
            let open = if e.completed { 0. } else { 0.2 };
            lists[Kind::Task.at()].push(Hit {
                kind: Kind::Task,
                target: Target::Task { uid: e.uid.clone() },
                title: marked(&e.summary, terms),
                detail: names.get(&s.calendar).cloned().unwrap_or_default(),
                snippet: snippet(&e.description, terms),
                url: note_links::task_url(&e.uid),
                when: due,
                all_day: e.all_day,
                score: s_score
                    + open
                    + if due > 0 {
                        nearness(due - now, 14 * 86_400)
                    } else {
                        0.
                    },
            });
        }
    }
}

fn contacts(cards: Vec<crate::sync::carddav::Card>, terms: &[Vec<char>], out: &mut Vec<Hit>) {
    for c in cards {
        if c.group || c.uid.is_empty() {
            continue;
        }
        let emails = c.emails.join(" ");
        let phones = c.phones.join(" ");
        let addresses = c.addresses.join(" ");
        let Some(s) = score(
            terms,
            &[
                Field(&c.name, 3.),
                Field(&emails, 2.),
                Field(&c.org, 2.),
                Field(&phones, 2.),
                Field(&c.note, 1.),
                Field(&addresses, 1.),
            ],
        ) else {
            continue;
        };
        let title = if c.name.trim().is_empty() {
            c.emails.first().cloned().unwrap_or_default()
        } else {
            c.name.clone()
        };
        let detail = [c.emails.first().cloned().unwrap_or_default(), c.org.clone()]
            .into_iter()
            .filter(|p| !p.trim().is_empty() && *p != title)
            .collect::<Vec<_>>()
            .join(" · ");
        // What matched beyond the name and address: the rest of the card.
        let rest = [phones, c.note.clone(), addresses]
            .into_iter()
            .filter(|p| !p.trim().is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
        let s_text = snippet(&rest, terms);
        out.push(Hit {
            kind: Kind::Contact,
            target: Target::Contact { uid: c.uid.clone() },
            title: marked(&title, terms),
            detail,
            snippet: if s_text.marks.is_empty() {
                Marked::default()
            } else {
                s_text
            },
            url: note_links::contact_url(&c.uid),
            when: 0,
            all_day: false,
            score: s,
        });
    }
}

fn notes(b: &Backend, terms: &[Vec<char>], now: i64, out: &mut Vec<Hit>) {
    let names: HashMap<String, String> = b
        .notebooks()
        .into_iter()
        .map(|nb| (nb.id, nb.name))
        .collect();
    for n in b.user_notes(None) {
        let text = note_links::plain(&n.journal.description);
        let tags = n.journal.categories.join(" ");
        let title = n.title();
        let Some(s) = score(
            terms,
            &[Field(&title, 3.), Field(&tags, 2.), Field(&text, 1.)],
        ) else {
            continue;
        };
        let changed = n.changed();
        out.push(Hit {
            kind: Kind::Note,
            target: Target::Note {
                notebook: n.notebook.clone(),
                uid: n.journal.uid.clone(),
            },
            title: marked(&title, terms),
            detail: names.get(&n.notebook).cloned().unwrap_or_default(),
            snippet: snippet(&text, terms),
            url: note_links::note_url(&n.journal.uid),
            when: changed,
            all_day: false,
            score: s + if changed > 0 {
                nearness(now - changed, 60 * 86_400)
            } else {
                0.
            },
        });
    }
}

#[cfg(test)]
#[path = "everywhere_tests.rs"]
mod tests;
