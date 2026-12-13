//! Notes written in Markdown, and the links between notes and the rest of
//! what Picacho keeps: emails (`mid:`), events, tasks, contacts and other
//! notes, each by an address of its own. A note's text is kept as Markdown
//! in the journal entry's DESCRIPTION, so other apps that keep journals
//! show it as readable text.
//!
//! Backlinks are worked out from the notes alone (`Index`): nothing else is
//! changed when a note links to it, so an event on a server, a contact in
//! an address book or an email in a mailbox shows its notes wherever its
//! notes are kept.
use super::backend::Backend;
use super::backend::calendar::tasks::mail_link;
use super::backend::journal::{NoteDraft, UserNote};
use super::backend::scheduling::TASK_LINK;
use super::model::{Folder, Mail};
use std::collections::{HashMap, HashSet};

pub const EVENT_LINK: &str = "picacho-event:";
pub const CONTACT_LINK: &str = "picacho-contact:";
pub const NOTE_LINK: &str = "picacho-note:";
/// The most links read from one note.
const MOST_LINKS: usize = 256;
/// The longest title a `[[Title]]` link names, in characters.
const MOST_WIKI_TITLE: usize = 200;
/// The longest address read as a link.
const MOST_URL: usize = 2048;

/// Characters escaped in a UID in a link: those that would end it or be
/// read as part of the address's syntax.
const UID: &percent_encoding::AsciiSet = &percent_encoding::CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'?')
    .add(b'<')
    .add(b'>')
    .add(b'(')
    .add(b')')
    .add(b'[')
    .add(b']')
    .add(b'\\')
    .add(b'`');

/// What a link goes to.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Linked {
    /// An email, by its Message-ID without angle brackets.
    Mail(String),
    /// An event by UID: every repeat of a repeating one.
    Event(String),
    Task(String),
    Contact(String),
    /// An email address (`mailto:`), lowercase: whoever has it.
    Address(String),
    Note(String),
    /// A note by its title (`[[Title]]`), lowercase: resolved to the note
    /// with it (`Index::build`).
    Titled(String),
}

/// A link written in a note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub to: Linked,
    /// For an event, the repeat it names (its original start).
    pub occurrence: Option<i64>,
    /// Its text in the note.
    pub label: String,
    pub url: String,
}

fn encoded(uid: &str) -> String {
    percent_encoding::utf8_percent_encode(uid.trim(), UID).to_string()
}

fn decoded(text: &str) -> String {
    percent_encoding::percent_decode_str(text)
        .decode_utf8_lossy()
        .into_owned()
}

/// The address of an event, or of one repeat of it.
pub fn event_url(uid: &str, occurrence: Option<i64>) -> String {
    match occurrence {
        Some(at) => format!("{EVENT_LINK}{}?at={at}", encoded(uid)),
        None => format!("{EVENT_LINK}{}", encoded(uid)),
    }
}

pub fn task_url(uid: &str) -> String {
    format!("{TASK_LINK}{}", encoded(uid))
}

pub fn contact_url(uid: &str) -> String {
    format!("{CONTACT_LINK}{}", encoded(uid))
}

pub fn note_url(uid: &str) -> String {
    format!("{NOTE_LINK}{}", encoded(uid))
}

/// What `url` goes to, where it's one of Picacho's own addresses, an
/// email's or an email address.
pub fn parse_url(url: &str) -> Option<(Linked, Option<i64>)> {
    let url = url.trim();
    if url.len() > MOST_URL {
        return None;
    }
    let (scheme, rest) = url.split_once(':')?;
    let scheme = scheme.to_ascii_lowercase();
    let rest = rest.trim();
    if rest.is_empty() {
        return None;
    }
    let plain = |rest: &str| {
        let uid = decoded(rest);
        (!uid.trim().is_empty()).then(|| uid.trim().to_owned())
    };
    let to = match scheme.as_str() {
        "mid" => {
            // RFC 2392: `mid:message-id/content-id`.
            let id = decoded(rest.split('/').next().unwrap_or(rest));
            let id = id.trim().trim_matches(['<', '>']).trim();
            (!id.is_empty()).then(|| Linked::Mail(id.to_owned()))?
        }
        "mailto" => {
            let address = decoded(rest.split('?').next().unwrap_or(rest));
            let address = address.trim().to_lowercase();
            (address.contains('@') && !address.contains(',')).then_some(Linked::Address(address))?
        }
        "picacho-event" => {
            let (uid, query) = rest.split_once('?').unwrap_or((rest, ""));
            let at = query
                .split('&')
                .find_map(|p| p.strip_prefix("at="))
                .and_then(|t| t.parse::<i64>().ok());
            return Some((Linked::Event(plain(uid)?), at));
        }
        "picacho-task" => Linked::Task(plain(rest)?),
        "picacho-contact" => Linked::Contact(plain(rest)?),
        "picacho-note" => Linked::Note(plain(rest)?),
        _ => return None,
    };
    Some((to, None))
}

/// `[label](url)`, its label escaped where Markdown would read it.
pub fn markdown_link(label: &str, url: &str) -> String {
    let mut text = String::with_capacity(label.len() + url.len() + 6);
    text.push('[');
    for ch in label.chars().filter(|c| !c.is_control()) {
        if matches!(ch, '[' | ']' | '\\' | '*' | '_' | '`' | '<' | '>') {
            text.push('\\');
        }
        text.push(ch);
    }
    if label.trim().is_empty() {
        text.push_str(url);
    }
    text.push_str("](");
    // Angle brackets keep spaces and parentheses in the address.
    if url.contains([' ', '(', ')']) {
        text.push('<');
        text.push_str(&url.replace(['<', '>'], ""));
        text.push('>');
    } else {
        text.push_str(url);
    }
    text.push(')');
    text
}

fn parse_options() -> markdown::ParseOptions {
    markdown::ParseOptions::gfm()
}

/// The links in a note's Markdown, in order, Picacho's and the web's.
pub fn links_in(markdown_text: &str) -> Vec<Link> {
    let Ok(tree) = markdown::to_mdast(markdown_text, &parse_options()) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut stack = vec![&tree];
    while let Some(node) = stack.pop() {
        if out.len() >= MOST_LINKS {
            break;
        }
        if let markdown::mdast::Node::Text(t) = node {
            for title in wiki_titles(&t.value) {
                out.push(Link {
                    to: Linked::Titled(title.to_lowercase()),
                    occurrence: None,
                    label: title,
                    url: String::new(),
                });
            }
            continue;
        }
        if let markdown::mdast::Node::Link(l) = node {
            if let Some((to, occurrence)) = parse_url(&l.url) {
                out.push(Link {
                    to,
                    occurrence,
                    label: node.to_string(),
                    url: l.url.clone(),
                });
            }
            continue;
        }
        if let Some(children) = node.children() {
            stack.extend(children.iter().rev());
        }
    }
    out
}

/// The notes `text` names as `[[Title]]` (or `[[Title|shown]]`), in
/// order, each once.
pub fn wiki_titles(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("[[") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("]]") else {
            break;
        };
        let inner = &after[..end];
        rest = &after[end + 2..];
        if inner.contains(['\n', '[']) || inner.chars().count() > MOST_WIKI_TITLE {
            continue;
        }
        let title = inner.split('|').next().unwrap_or(inner).trim();
        if !title.is_empty()
            && out.len() < MOST_LINKS
            && !out.iter().any(|t| t.eq_ignore_ascii_case(title))
        {
            out.push(title.to_owned());
        }
    }
    out
}

/// A note's Markdown as plain text: its words without the marks around
/// them, a line for each paragraph, heading and item.
pub fn plain(markdown_text: &str) -> String {
    use markdown::mdast::Node;
    let Ok(tree) = markdown::to_mdast(markdown_text, &parse_options()) else {
        return markdown_text.to_owned();
    };
    fn walk(node: &Node, out: &mut String) {
        match node {
            Node::Text(t) => out.push_str(&t.value),
            Node::InlineCode(c) => out.push_str(&c.value),
            Node::Code(c) => {
                out.push_str(&c.value);
                out.push('\n');
            }
            Node::Break(_) => out.push('\n'),
            Node::Html(h) => out.push_str(&h.value),
            _ => {
                if let Some(children) = node.children() {
                    for c in children {
                        walk(c, out);
                    }
                }
                if matches!(
                    node,
                    Node::Paragraph(_)
                        | Node::Heading(_)
                        | Node::TableRow(_)
                        | Node::ThematicBreak(_)
                ) && !out.ends_with('\n')
                {
                    out.push('\n');
                }
                if matches!(node, Node::TableCell(_)) {
                    out.push(' ');
                }
            }
        }
    }
    let mut out = String::with_capacity(markdown_text.len());
    walk(&tree, &mut out);
    out.trim_end().to_owned()
}

/// A note's Markdown as the formatted editor reads it: HTML, with each
/// single line break kept (as the text was written in a plain field
/// before) and links to Picacho's own addresses kept.
pub fn to_html(markdown_text: &str) -> String {
    let options = markdown::Options {
        parse: parse_options(),
        compile: markdown::CompileOptions {
            allow_dangerous_html: false,
            // The editor keeps only the addresses it can open
            // (`richtext::html`), Picacho's among them.
            allow_dangerous_protocol: true,
            gfm_tagfilter: true,
            ..markdown::CompileOptions::gfm()
        },
    };
    let text = crate::sync::smtp::hard_breaks(markdown_text);
    markdown::to_html_with_options(&text, &options).unwrap_or_else(|_| markdown::to_html(&text))
}

/// The formatted editor's HTML as a note's Markdown: dashes for bullets,
/// fenced code, and a line break as a plain newline (`to_html` reads it
/// back as one).
pub fn from_html(html: &str) -> String {
    use htmd::options::{BrStyle, BulletListMarker, CodeBlockStyle, HrStyle, Options};
    let converter = htmd::HtmlToMarkdown::builder()
        .options(Options {
            bullet_list_marker: BulletListMarker::Dash,
            ul_bullet_spacing: 1,
            ol_number_spacing: 1,
            br_style: BrStyle::Backslash,
            hr_style: HrStyle::Dashes,
            code_block_style: CodeBlockStyle::Fenced,
            ..Options::default()
        })
        .skip_tags(vec![
            "head", "script", "style", "title", "meta", "link", "noscript", "img", "picture",
            "svg", "iframe", "object", "embed", "video", "audio",
        ])
        .add_handler(vec!["s", "del", "strike"], strikethrough)
        .build();
    let markdown_text = converter.convert(html).unwrap_or_default();
    let mut out = String::with_capacity(markdown_text.len());
    let mut fenced = false;
    for line in markdown_text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        let line = if fenced {
            line
        } else {
            match line.strip_suffix('\\') {
                Some(rest) if !rest.ends_with('\\') => rest,
                _ => line,
            }
        };
        out.push_str(line.trim_end_matches(' '));
        out.push('\n');
    }
    out.trim_matches('\n').to_owned()
}

fn strikethrough(
    handlers: &dyn htmd::element_handler::Handlers,
    element: &htmd::Element,
) -> Option<htmd::element_handler::HandlerResult> {
    let content = handlers
        .walk_children(element.node, element.context)
        .content;
    let inner = content.trim();
    if inner.is_empty() {
        return None;
    }
    let lead = &content[..content.len() - content.trim_start().len()];
    let trail = &content[content.trim_end().len()..];
    Some(format!("{lead}~~{inner}~~{trail}").into())
}

/// A note that links somewhere, as a backlink shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoteRef {
    pub notebook: String,
    pub uid: String,
    pub title: String,
    pub changed: i64,
}

/// Which notes link to what: every note's links (its text's, and the link
/// its entry keeps, as notes made from an email have), read once for each
/// change to the notes.
#[derive(Debug, Default)]
pub struct Index {
    notes: Vec<NoteRef>,
    to: HashMap<Linked, Vec<usize>>,
    /// Lowercase titles, for `[[Title]]`.
    titles: HashMap<String, usize>,
}

impl Index {
    pub fn build(notes: &[UserNote]) -> Self {
        let mut index = Index::default();
        for (at, n) in notes.iter().enumerate() {
            index.titles.entry(n.title().to_lowercase()).or_insert(at);
        }
        for n in notes {
            let at = index.notes.len();
            let title = n.title();
            index.notes.push(NoteRef {
                notebook: n.notebook.clone(),
                uid: n.journal.uid.clone(),
                title,
                changed: n.changed(),
            });
            let mut links = links_in(&n.journal.description);
            if let Some((to, occurrence)) = parse_url(&n.journal.url) {
                links.push(Link {
                    to,
                    occurrence,
                    label: String::new(),
                    url: n.journal.url.clone(),
                });
            }
            for l in &mut links {
                if let Linked::Titled(title) = &l.to
                    && let Some(&i) = index.titles.get(title)
                {
                    l.to = Linked::Note(notes[i].journal.uid.clone());
                }
            }
            let mut seen = HashSet::new();
            for l in links.iter().filter(|l| !matches!(l.to, Linked::Titled(_))) {
                // A note's links to itself aren't backlinks.
                if l.to == Linked::Note(n.journal.uid.clone()) {
                    continue;
                }
                if seen.insert(l.to.clone()) {
                    index.to.entry(l.to.clone()).or_default().push(at);
                }
            }
        }
        index
    }

    /// The notes linking to any of `to`, newest first, each once.
    pub fn linking(&self, to: &[Linked]) -> Vec<&NoteRef> {
        let mut at: Vec<usize> = to
            .iter()
            .filter_map(|t| self.to.get(t))
            .flatten()
            .copied()
            .collect();
        at.sort_unstable();
        at.dedup();
        let mut out: Vec<&NoteRef> = at.into_iter().map(|i| &self.notes[i]).collect();
        out.sort_by(|a, b| {
            b.changed
                .cmp(&a.changed)
                .then_with(|| a.title.cmp(&b.title))
        });
        out
    }

    /// The note with this UID, wherever it's kept.
    pub fn note(&self, uid: &str) -> Option<&NoteRef> {
        self.notes.iter().find(|n| n.uid == uid)
    }

    /// The note titled `title`, whatever its case.
    pub fn titled(&self, title: &str) -> Option<&NoteRef> {
        self.titles
            .get(&title.trim().to_lowercase())
            .map(|&i| &self.notes[i])
    }
}

/// What an email in a thread links by: its own Message-ID and those of
/// the messages before it in its thread (`References`), so a note about
/// any message of a conversation shows beside the later ones too.
pub fn thread_links(message_id: &str, references: &str) -> Vec<Linked> {
    let mut out: Vec<Linked> = Vec::new();
    let clean = |id: &str| id.trim().trim_matches(['<', '>']).trim().to_owned();
    let own = clean(message_id);
    if !own.is_empty() {
        out.push(Linked::Mail(own));
    }
    for id in references.split_whitespace().take(64) {
        let id = clean(id);
        if !id.is_empty() && !out.contains(&Linked::Mail(id.clone())) {
            out.push(Linked::Mail(id));
        }
    }
    out
}

/// The most emails a note about an event links to.
const MOST_RELATED: usize = 5;
/// The most messages looked at for an event's emails.
const RELATED_CANDIDATES: usize = 50;

/// The emails about event `uid`: those carrying an invitation for it (the
/// calendar's text, found in the index), outside Spam and Trash, newest
/// first, one for each thread: their subjects and `mid:` links.
pub fn event_mail(b: &Backend, uid: &str) -> Vec<(String, String)> {
    let uid = uid.trim();
    if uid.is_empty() || uid.len() > 512 {
        return Vec::new();
    }
    let Ok(ids) = b
        .store
        .search_texts(&[uid.to_owned()], &[], RELATED_CANDIDATES)
    else {
        return Vec::new();
    };
    let texts = b.store.attachment_texts(&ids).unwrap_or_default();
    let mut mails: Vec<Mail> = b
        .store
        .messages_by_ids(&ids)
        .unwrap_or_default()
        .into_values()
        .filter(|m| !m.message_id.is_empty() && !matches!(m.folder, Folder::Junk | Folder::Trash))
        .filter(|m| {
            texts.get(&m.id).is_some_and(|t| t.contains(uid))
                || m.body.as_deref().is_some_and(|t| t.contains(uid))
        })
        .collect();
    mails.sort_by(|a, b| b.date.cmp(&a.date).then_with(|| a.id.cmp(&b.id)));
    let mut threads = HashSet::new();
    let mut out = Vec::new();
    for m in mails {
        let thread = m
            .references()
            .split_whitespace()
            .next()
            .unwrap_or(&m.message_id)
            .trim_matches(['<', '>'])
            .to_owned();
        if !threads.insert(thread) {
            continue;
        }
        let subject = if m.subject.trim().is_empty() {
            t!("everywhere-no-subject").to_owned()
        } else {
            m.subject.trim().to_owned()
        };
        out.push((subject, mail_link(&m.message_id)));
        if out.len() >= MOST_RELATED {
            break;
        }
    }
    out
}

/// A new note about something: titled `title`, its text starting with a
/// link to it (`label`, `url`), then the emails given under a heading.
pub fn draft_about(
    title: &str,
    label: &str,
    url: &str,
    related: &[(String, String)],
    notebook: &str,
) -> NoteDraft {
    let mut body = markdown_link(label, url);
    if !related.is_empty() {
        body.push_str("\n\n### ");
        body.push_str(t!("note-links-related-email"));
        body.push_str("\n\n");
        let items: Vec<String> = related
            .iter()
            .map(|(label, url)| format!("- {}", markdown_link(label, url)))
            .collect();
        body.push_str(&items.join("\n"));
    }
    body.push_str("\n\n");
    NoteDraft {
        title: title.trim().to_owned(),
        body,
        notebook: notebook.to_owned(),
        ..Default::default()
    }
}

#[cfg(test)]
#[path = "note_links_tests.rs"]
mod tests;
