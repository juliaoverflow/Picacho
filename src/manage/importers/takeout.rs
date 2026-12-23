//! Google Takeout: what Google lets people download of their account, as
//! `.zip` (or `.tgz`) archives (`takeout-<time>-001.zip`, more parts for a
//! large one) or the folder one unpacks to (`Takeout/`). Gmail's mail is
//! one mbox file (`All mail Including Spam and Trash.mbox`, or a file per
//! label chosen), each message once with its labels in an
//! `X-Gmail-Labels` header; contacts are vCard files (a file per group),
//! calendars iCalendar files (a file per calendar), tasks one JSON file
//! (`Tasks.json`, Google Tasks' lists), and Gmail's filters, where
//! exported from its settings, an Atom file (`mailFilters.xml`). Google
//! names Takeout's folders in the account's language, so files are told
//! apart by what they are, not by their folders.
//!
//! Gmail's labels become mailboxes as its IMAP shows them: each message in
//! the mailbox of each of its labels (`Work/Clients` nested), and in
//! Inbox, Sent or Drafts where it has those; in Trash or Spam alone where
//! it's there; in Archive (where an account keeps archived mail) where it
//! has none of those. Unread and Starred are its marks, not mailboxes,
//! and Gmail's categories, Important and Opened are left out. Finding the
//! labels reads the mailbox through once; importing reads it once more
//! for all the labels chosen together (`read_shared`), each message
//! handed to the import of every label it has.
use super::super::archive::{self, AddMessage, Feed};
use super::packed::{self, Entry, Packed};
use super::*;
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::sync::mpsc;
use std::sync::{Condvar, Mutex};

/// The largest Tasks JSON and filters file read.
const MAX_JSON: usize = 64 * 1024 * 1024;
const MAX_FILTERS_FILE: usize = 4 * 1024 * 1024;
/// The largest contacts file read whole as it's looked at (and kept for
/// importing, `packed::keep`); larger ones are counted as they stream by.
const MAX_KEPT_CARDS: usize = 16 * 1024 * 1024;
/// The most label mailboxes a mailbox is said to have.
const MAX_PLACES: usize = 10_000;
/// How many bytes of messages may wait between reading and importing.
const IN_FLIGHT: usize = 64 * 1024 * 1024;
/// Where Gmail keeps mail without Inbox, Sent, Drafts or a label of its
/// own; named as accounts' archive folders are (`standard_folder`).
const ARCHIVE: &str = "Archive";

/// Labels that are marks or Gmail's own sorting, not mailboxes.
fn is_mark(label: &str) -> bool {
    let l = label.to_ascii_lowercase();
    matches!(
        l.as_str(),
        "opened"
            | "unread"
            | "starred"
            | "important"
            | "archived"
            | "inbox"
            | "sent"
            | "drafts"
            | "draft"
            | "trash"
            | "spam"
    ) || l.starts_with("category ")
}

/// The labels of an `X-Gmail-Labels` value: split at commas outside
/// quotes, unquoted, encoded words read.
fn split_labels(value: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                current.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            ',' if !quoted => {
                let label = current.trim().to_owned();
                if !label.is_empty() {
                    out.push(label);
                }
                current.clear();
            }
            '\\' if quoted => {
                if let Some(next) = chars.next() {
                    current.push(next);
                }
            }
            c => current.push(c),
        }
        if out.len() >= 256 {
            break;
        }
    }
    let label = current.trim().to_owned();
    if !label.is_empty() && out.len() < 256 {
        out.push(label);
    }
    out
}

/// A message's labels, from its `X-Gmail-Labels` header.
fn labels_of(raw: &[u8]) -> Vec<String> {
    use mailparse::MailHeaderMap as _;
    let Ok((headers, _)) = mailparse::parse_headers(raw) else {
        return Vec::new();
    };
    headers
        .get_first_value("X-Gmail-Labels")
        .map(|v| split_labels(&v))
        .unwrap_or_default()
}

/// The mailboxes a message with `labels` is in, each a path of names.
fn places_of(labels: &[String]) -> Vec<Vec<String>> {
    let has = |name: &str| labels.iter().any(|l| l.eq_ignore_ascii_case(name));
    if has("Trash") {
        return vec![vec!["Trash".to_owned()]];
    }
    if has("Spam") {
        return vec![vec!["Spam".to_owned()]];
    }
    let mut out: Vec<Vec<String>> = Vec::new();
    for system in ["Inbox", "Sent", "Drafts"] {
        if has(system) || (system == "Drafts" && has("Draft")) {
            out.push(vec![system.to_owned()]);
        }
    }
    for label in labels.iter().filter(|l| !is_mark(l)) {
        let path: Vec<String> = label
            .split('/')
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .map(str::to_owned)
            .collect();
        if !path.is_empty() && !out.contains(&path) {
            out.push(path);
        }
    }
    if out.is_empty() {
        out.push(vec![ARCHIVE.to_owned()]);
    }
    out
}

/// A message's marks from its labels: read unless Unread, starred where
/// Starred, a draft where in Drafts.
fn status_of(labels: &[String]) -> MboxStatus {
    let has = |name: &str| labels.iter().any(|l| l.eq_ignore_ascii_case(name));
    MboxStatus {
        known: true,
        read: !has("Unread"),
        answered: false,
        flagged: has("Starred"),
        deleted: false,
        draft: has("Drafts") || has("Draft"),
    }
}

/// Whether the mbox file at `path` is Gmail's: its first messages carry
/// `X-Gmail-Labels`.
pub(super) fn is_labeled_mbox(path: &Path) -> bool {
    let Ok(file) = crate::sys::fs::File::open(path) else {
        return false;
    };
    let mut start = Vec::new();
    if file.take(256 * 1024).read_to_end(&mut start).is_err() || !start.starts_with(b"From ") {
        return false;
    }
    memchr::memmem::find(&start.to_ascii_lowercase(), b"\nx-gmail-labels:").is_some()
}

/// What reading a mailbox through for its labels found.
#[derive(Debug, Default)]
struct Labels {
    /// How many messages are in each mailbox.
    places: BTreeMap<Vec<String>, usize>,
    /// The addresses mail was delivered to, counted: the most common is
    /// the account's.
    delivered_to: HashMap<String, usize>,
}

impl Labels {
    /// The account's address, where mail says it.
    fn owner(&self) -> Option<String> {
        self.delivered_to
            .iter()
            .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
            .map(|(e, _)| e.clone())
    }
}

/// Reads a mailbox through, counting its messages by label mailbox.
fn scan_labels(reader: &mut dyn Read, found: &mut Labels) -> Result<()> {
    use mailparse::MailHeaderMap as _;
    archive::read_mbox(reader, |message| {
        let Some(message) = message else {
            return Ok(());
        };
        let Ok((headers, _)) = mailparse::parse_headers(&message.raw) else {
            return Ok(());
        };
        let labels = headers
            .get_first_value("X-Gmail-Labels")
            .map(|v| split_labels(&v))
            .unwrap_or_default();
        for place in places_of(&labels) {
            if let Some(n) = found.places.get_mut(&place) {
                *n += 1;
            } else if found.places.len() < MAX_PLACES {
                found.places.insert(place, 1);
            }
        }
        if let Some(to) = headers.get_first_value("Delivered-To") {
            let to = to.trim().to_ascii_lowercase();
            if to.contains('@') && to.len() <= 254 {
                if let Some(n) = found.delivered_to.get_mut(&to) {
                    *n += 1;
                } else if found.delivered_to.len() < 64 {
                    found.delivered_to.insert(to, 1);
                }
            }
        }
        Ok(())
    })
}

/// A list of Google Tasks: its id, title and how many tasks it has.
type TaskList = (String, String, usize);

/// What a Takeout holds, as it's read.
#[derive(Default)]
struct Found {
    mail: Vec<(Packed, Labels)>,
    books: Vec<(String, Packed, usize)>,
    calendars: Vec<(String, Packed, usize, usize)>,
    tasks: Vec<(Packed, Vec<TaskList>)>,
    filters: Vec<(Packed, Vec<u8>)>,
}

/// A file's name without its folders and extension.
fn stem(name: &str) -> String {
    let file = name.rsplit('/').next().unwrap_or(name);
    file.rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(file)
        .trim()
        .to_owned()
}

/// Looks at one file of a Takeout (`name` in it, `size` bytes as its
/// archive says, read from `reader`), as `source`, adding what it is to
/// `found`. Files larger than what's read of their kind aren't read.
fn look_at(
    name: &str,
    size: u64,
    reader: &mut dyn Read,
    source: Packed,
    found: &mut Found,
) -> Result<()> {
    let lower = name.to_ascii_lowercase();
    let fits = |most: usize| size <= most as u64;
    if lower.ends_with(".mbox") {
        let mut labels = Labels::default();
        scan_labels(reader, &mut labels)?;
        if !labels.places.is_empty() {
            found.mail.push((source, labels));
        }
    } else if lower.ends_with(".vcf") {
        // A small one read whole, and kept (`packed::keep`) for importing.
        if fits(MAX_KEPT_CARDS) {
            let bytes = packed::read_bounded(reader, MAX_KEPT_CARDS).unwrap_or_default();
            let count = memchr::memmem::find_iter(&bytes, b"BEGIN:VCARD").count();
            if count > 0 {
                packed::keep(&source, &bytes);
                found.books.push((stem(name), source, count));
            }
        } else {
            let count = packed::count_in(&[], reader, b"BEGIN:VCARD", MAX_VCARD_FILE);
            if count > 0 {
                found.books.push((stem(name), source, count));
            }
        }
    } else if lower.ends_with(".ics") && fits(ical_text::MOST_CALENDAR) {
        // Both counted in one read: the file is read once.
        let bytes = packed::read_bounded(reader, ical_text::MOST_CALENDAR).unwrap_or_default();
        let events = memchr::memmem::find_iter(&bytes, b"BEGIN:VEVENT").count();
        let tasks = memchr::memmem::find_iter(&bytes, b"BEGIN:VTODO").count();
        if events + tasks > 0 {
            packed::keep(&source, &bytes);
            found.calendars.push((stem(name), source, events, tasks));
        }
    } else if lower.ends_with(".json") && fits(MAX_JSON) {
        if let Ok(bytes) = packed::read_bounded(reader, MAX_JSON)
            && let Some(lists) = task_lists(&bytes)
        {
            packed::keep(&source, &bytes);
            found.tasks.push((source, lists));
        }
    } else if lower.ends_with(".xml")
        && fits(MAX_FILTERS_FILE)
        && let Ok(bytes) = packed::read_bounded(reader, MAX_FILTERS_FILE)
        && memchr::memmem::find(&bytes, b"apps:property").is_some()
    {
        found.filters.push((source, bytes));
    }
    Ok(())
}

/// The parts of a Takeout download `path` is one of
/// (`takeout-<time>-<nnn>.zip`, the same `<time>`), itself first where it
/// isn't.
fn parts_of(path: &Path) -> Vec<PathBuf> {
    let name = file_label(path);
    let Some((stamp, rest)) = name.rsplit_once('-') else {
        return vec![path.to_owned()];
    };
    let Some((number, ext)) = rest.split_once('.') else {
        return vec![path.to_owned()];
    };
    if !stamp.to_ascii_lowercase().starts_with("takeout-")
        || number.is_empty()
        || !number.chars().all(|c| c.is_ascii_digit())
    {
        return vec![path.to_owned()];
    }
    let Some(dir) = path.parent() else {
        return vec![path.to_owned()];
    };
    let mut parts: Vec<PathBuf> = crate::sys::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| {
                    let n = file_label(p);
                    n.strip_prefix(stamp)
                        .and_then(|r| r.strip_prefix('-'))
                        .and_then(|r| r.strip_suffix(ext))
                        .and_then(|r| r.strip_suffix('.'))
                        .is_some_and(|num| {
                            !num.is_empty() && num.chars().all(|c| c.is_ascii_digit())
                        })
                        && p.is_file()
                })
                .take(1000)
                .collect()
        })
        .unwrap_or_default();
    if !parts.contains(&path.to_owned()) {
        parts.push(path.to_owned());
    }
    parts.sort();
    parts
}

/// A Takeout download (`.zip`, `.tgz`, `.tar`): its parts all read, each
/// an entry at a time; `None` where it holds nothing of Takeout's.
pub(super) fn scan_archive(path: &Path) -> Result<Option<FoundProfile>> {
    guarded(|| {
        let mut found = Found::default();
        for part in parts_of(path) {
            let Some(kind) = packed::kind_of(&part) else {
                continue;
            };
            packed::visit(
                &part,
                kind,
                &mut |entry: &Entry<'_>, reader: &mut dyn Read| {
                    look_at(
                        entry.name,
                        entry.size,
                        reader,
                        packed::entry_of(&part, kind, entry.name),
                        &mut found,
                    )
                },
            )?;
        }
        Ok(profile_of(path, found))
    })
}

/// A Takeout folder (`Takeout`, the folder holding it, or one of its
/// own): its files, a few folders deep.
pub(super) fn scan_dir(dir: &Path) -> Result<Option<FoundProfile>> {
    const MAX_FILES: usize = 100_000;
    fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
        let Ok(entries) = crate::sys::fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            if out.len() >= MAX_FILES {
                return;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() && depth < 6 {
                walk(&entry.path(), depth + 1, out);
            } else if kind.is_file() {
                out.push(entry.path());
            }
        }
    }
    let is_takeout = file_label(dir).eq_ignore_ascii_case("takeout")
        || dir.join("Takeout").is_dir()
        || dir.join("archive_browser.html").is_file();
    let mut files = Vec::new();
    walk(dir, 0, &mut files);
    // Not Takeout's folder: only mailboxes of Gmail's make it one.
    if !is_takeout
        && !files.iter().any(|f| {
            f.extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("mbox"))
                && is_labeled_mbox(f)
        })
    {
        return Ok(None);
    }
    guarded(|| {
        let mut found = Found::default();
        for file in files {
            let name = file.to_string_lossy().replace('\\', "/");
            let lower = name.to_ascii_lowercase();
            if lower.ends_with(".mbox") && !is_labeled_mbox(&file) {
                continue;
            }
            if ![".mbox", ".vcf", ".ics", ".json", ".xml"]
                .iter()
                .any(|e| lower.ends_with(e))
            {
                continue;
            }
            let mut reader = std::io::BufReader::new(crate::sys::fs::File::open(&file)?);
            look_at(
                &name,
                size_of(&file),
                &mut reader,
                Packed::File(file.clone()),
                &mut found,
            )?;
        }
        Ok(profile_of(dir, found))
    })
}

/// A Gmail mbox file chosen on its own.
pub(super) fn scan_mbox(path: &Path) -> Result<FoundProfile> {
    guarded(|| {
        let mut found = Found::default();
        let mut reader = std::io::BufReader::new(crate::sys::fs::File::open(path)?);
        look_at(
            &path.to_string_lossy(),
            size_of(path),
            &mut reader,
            Packed::File(path.to_owned()),
            &mut found,
        )?;
        profile_of(path, found).context(t!("manage-importers-nothing-found", path = path.display()))
    })
}

/// Runs `read` on a download, which comes from anywhere: a panic in
/// reading it is an error, not the end of Picacho.
fn guarded<T>(read: impl FnOnce() -> Result<T>) -> Result<T> {
    super::guarded(read, || {
        t!("manage-importers-archive-unreadable", error = "damaged")
    })
}

/// Runs `read` on a Gmail mailbox: a panic in reading it is an error.
fn guarded_mailbox<T>(read: impl FnOnce() -> Result<T>) -> Result<T> {
    super::guarded(read, || {
        t!("manage-importers-takeout-unreadable", error = "damaged")
    })
}

/// What was found, as a profile named for the account (where its mail
/// says whose it is).
fn profile_of(path: &Path, found: Found) -> Option<FoundProfile> {
    let owner = found
        .mail
        .iter()
        .find_map(|(_, labels)| labels.owner())
        .or_else(|| {
            found
                .filters
                .iter()
                .find_map(|(_, bytes)| filters_author(bytes))
        });
    let top = owner
        .clone()
        .unwrap_or_else(|| t!("manage-importers-takeout-gmail").to_owned());
    let name = owner.clone().unwrap_or_else(|| {
        let label = file_label(path);
        label
            .rsplit_once('.')
            .map(|(s, _)| s.to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or(label)
    });
    let mut profile = FoundProfile::new(App::GoogleTakeout, name, path);
    for (source, labels) in found.mail {
        for (place, count) in labels.places {
            let mut shown = vec![top.clone()];
            shown.extend(place.iter().cloned());
            profile.mailboxes.push(FoundMailbox {
                path: shown,
                source: MailSource::Takeout {
                    source: source.clone(),
                    place,
                },
                messages: count,
                bytes: 0,
            });
        }
    }
    for (name, source, count) in found.books {
        profile.address_books.push(FoundBook {
            name,
            count,
            source: BookSource::Vcards(vec![source]),
        });
    }
    for (name, source, events, tasks) in found.calendars {
        profile.calendars.push(FoundCalendar {
            name,
            events,
            tasks,
            source: CalendarSource::Packed(source),
        });
    }
    for (source, lists) in found.tasks {
        for (id, title, count) in lists {
            profile.calendars.push(FoundCalendar {
                name: title,
                events: 0,
                tasks: count,
                source: CalendarSource::GoogleTasks {
                    source: source.clone(),
                    list: id,
                },
            });
        }
    }
    for (_, bytes) in found.filters {
        if let Some(filters) = gmail_filters(&bytes, owner.as_deref()) {
            profile.filters.push(filters);
        }
    }
    (!profile.is_empty()).then_some(profile)
}

/// Google Tasks' lists in a Takeout's `Tasks.json`: each list's id, title
/// and how many tasks it has; `None` where the file isn't that.
fn task_lists(bytes: &[u8]) -> Option<Vec<TaskList>> {
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    if value.get("kind").and_then(|k| k.as_str()) != Some("tasks#taskLists") {
        return None;
    }
    let lists = value.get("items")?.as_array()?;
    let out: Vec<TaskList> = lists
        .iter()
        .take(10_000)
        .enumerate()
        .filter_map(|(i, list)| {
            let id = list
                .get("id")
                .and_then(|v| v.as_str())
                .map(str::to_owned)
                .unwrap_or_else(|| format!("#{i}"));
            let title = list
                .get("title")
                .and_then(|v| v.as_str())
                .filter(|t| !t.trim().is_empty())
                .unwrap_or(t!("manage-importers-takeout-tasks"))
                .to_owned();
            let count = list
                .get("items")
                .and_then(|v| v.as_array())
                .map(|items| items.iter().filter(|t| !is_deleted(t)).count())
                .unwrap_or(0);
            (count > 0).then_some((id, title, count))
        })
        .collect();
    (!out.is_empty()).then_some(out)
}

/// Whether a task was deleted (still in the export, marked so).
fn is_deleted(task: &serde_json::Value) -> bool {
    task.get("deleted").and_then(|v| v.as_bool()) == Some(true)
}

/// The tasks of the list `list` (by its id) of a Takeout's `Tasks.json`,
/// as one VCALENDAR of VTODOs, and how many were left out.
pub(crate) fn read_tasks(source: &Packed, list: &str) -> Result<(String, usize)> {
    use super::ical_text::{Lines, calendar, date, utc};
    let bytes = source.read_all(MAX_JSON)?;
    let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| {
        anyhow::anyhow!(t!(
            "manage-importers-archive-unreadable",
            error = e.to_string()
        ))
    })?;
    drop(bytes);
    let lists = value
        .get("items")
        .and_then(|v| v.as_array())
        .context(t!("manage-importers-archive-entry-gone"))?;
    let found = lists
        .iter()
        .enumerate()
        .find(|(i, l)| {
            l.get("id").and_then(|v| v.as_str()) == Some(list) || format!("#{i}") == list
        })
        .map(|(_, l)| l)
        .context(t!("manage-importers-archive-entry-gone"))?;
    let mut components = Lines::new();
    let mut left_out = 0;
    let text = |t: &serde_json::Value, k: &str| -> String {
        t.get(k).and_then(|v| v.as_str()).unwrap_or("").to_owned()
    };
    let uid_of = |id: &str| -> String {
        let id: String = id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            .take(128)
            .collect();
        format!("{id}@tasks.google.com")
    };
    for task in found
        .get("items")
        .and_then(|v| v.as_array())
        .map(Vec::as_slice)
        .unwrap_or(&[])
    {
        if is_deleted(task) {
            continue;
        }
        let id = text(task, "id");
        let title = text(task, "title");
        let notes = text(task, "notes");
        if id.is_empty() || (title.trim().is_empty() && notes.trim().is_empty()) {
            left_out += 1;
            continue;
        }
        let mut lines = Lines::new();
        lines.raw("BEGIN:VTODO");
        lines.text("UID", &uid_of(&id));
        let updated = iso_time(&text(task, "updated")).unwrap_or_else(chrono::Utc::now);
        lines.raw(&format!("DTSTAMP:{}", utc(updated.naive_utc())));
        lines.raw(&format!("LAST-MODIFIED:{}", utc(updated.naive_utc())));
        lines.text("SUMMARY", &title);
        lines.text("DESCRIPTION", &notes);
        // Google Tasks keeps a due day, written as its midnight in UTC.
        if let Some(due) = iso_time(&text(task, "due")) {
            lines.raw(&format!("DUE;VALUE=DATE:{}", date(due.date_naive())));
        }
        let parent = text(task, "parent");
        if !parent.is_empty() {
            lines.text("RELATED-TO", &uid_of(&parent));
        }
        if text(task, "status") == "completed" {
            lines.raw("STATUS:COMPLETED");
            lines.raw("PERCENT-COMPLETE:100");
            if let Some(at) = iso_time(&text(task, "completed")) {
                lines.raw(&format!("COMPLETED:{}", utc(at.naive_utc())));
            }
        } else {
            lines.raw("STATUS:NEEDS-ACTION");
        }
        lines.raw("END:VTODO");
        if components.len() + lines.len() > ical_text::MOST_CALENDAR {
            left_out += 1;
            continue;
        }
        components.append(lines);
    }
    Ok((calendar(&components.into_string()), left_out))
}

/// The account a Gmail filters export is from (its feed's author).
fn filters_author(bytes: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(bytes);
    let doc = parse_xml(&text).ok()?;
    let author = doc
        .root_element()
        .children()
        .find(|n| n.has_tag_name("author") || n.tag_name().name() == "author")?;
    let email = author
        .children()
        .find(|n| n.tag_name().name() == "email")?
        .text()?
        .trim()
        .to_ascii_lowercase();
    email.contains('@').then_some(email)
}

/// An XML document parsed as files from anywhere are.
fn parse_xml(text: &str) -> Result<roxmltree::Document<'_>> {
    Ok(roxmltree::Document::parse_with_options(
        text,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: 1_000_000,
            ..Default::default()
        },
    )?)
}

/// Whether a Gmail search's words are plain words (no operators, quotes,
/// groups or OR), which a rule's "contains" can match no more broadly.
fn plain_words(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && !value.contains([':', '"', '(', ')', '{', '}', '*', '|'])
        && !value.split_whitespace().any(|w| {
            w == "OR" || w == "AND" || w.starts_with('-') || w.starts_with('+') || w == "AROUND"
        })
}

/// Gmail's filters (an export of its settings: Atom entries of
/// `apps:property` name and value pairs) as rules for the account
/// `owner` (or the feed's author). Tests Picacho has are made (sender,
/// recipients, subject, plain words, size, attachments); a filter with a
/// search it can't make (operators, groups, OR) isn't imported.
fn gmail_filters(bytes: &[u8], owner: Option<&str>) -> Option<FoundFilters> {
    use crate::manage::organize::{Condition, Rule, RuleAction, RuleField, RuleOp};
    let text = String::from_utf8_lossy(bytes);
    let doc = parse_xml(&text).ok()?;
    let email = owner.map(str::to_owned).or_else(|| filters_author(bytes));
    let mut rules = Vec::new();
    let mut left_out = 0;
    for entry in doc
        .root_element()
        .children()
        .filter(|n| n.tag_name().name() == "entry")
        .take(1_000)
    {
        let props: Vec<(&str, &str)> = entry
            .children()
            .filter(|n| n.tag_name().name() == "property")
            .filter_map(|n| Some((n.attribute("name")?, n.attribute("value").unwrap_or(""))))
            .collect();
        let get = |k: &str| props.iter().find(|(n, _)| *n == k).map(|(_, v)| v.trim());
        let mut conditions = Vec::new();
        let mut ok = true;
        for (key, field, negate) in [
            ("from", RuleField::From, false),
            ("to", RuleField::To, false),
            ("subject", RuleField::Subject, false),
            ("hasTheWord", RuleField::Body, false),
            ("doesNotHaveTheWord", RuleField::Body, true),
        ] {
            let Some(value) = get(key).filter(|v| !v.is_empty()) else {
                continue;
            };
            if !plain_words(value) {
                ok = false;
                break;
            }
            conditions.push(Condition {
                field,
                op: RuleOp::Contains,
                value: value.to_owned(),
                negate,
                ..Condition::default()
            });
        }
        if let (Some(op), Some(size)) = (get("sizeOperator"), get("size")) {
            let unit: u64 = match get("sizeUnit").unwrap_or("s_sb") {
                "s_smb" => 1024 * 1024,
                "s_skb" => 1024,
                _ => 1,
            };
            match (op, size.parse::<u64>()) {
                ("s_sl", Ok(n)) => conditions.push(Condition {
                    field: RuleField::Size,
                    op: RuleOp::Over,
                    value: n.saturating_mul(unit).div_ceil(1024).to_string(),
                    ..Condition::default()
                }),
                ("s_ss", Ok(n)) => conditions.push(Condition {
                    field: RuleField::Size,
                    op: RuleOp::Under,
                    value: (n.saturating_mul(unit) / 1024).to_string(),
                    ..Condition::default()
                }),
                _ => ok = false,
            }
        }
        if get("hasAttachment") == Some("true") {
            conditions.push(Condition {
                field: RuleField::Attachment,
                ..Condition::default()
            });
        }
        if !ok || conditions.is_empty() {
            left_out += 1;
            continue;
        }
        let mut actions = Vec::new();
        if let Some(label) = get("label").filter(|l| !l.is_empty()) {
            actions.push(RuleAction::Label(label.to_owned()));
        }
        if get("shouldArchive") == Some("true") {
            actions.push(RuleAction::Archive);
        }
        if get("shouldMarkAsRead") == Some("true") {
            actions.push(RuleAction::MarkRead);
        }
        if get("shouldStar") == Some("true") {
            actions.push(RuleAction::Star);
        }
        if get("shouldTrash") == Some("true") {
            actions.retain(|a| !a.moves());
            actions.push(RuleAction::Trash);
        }
        if let Some(to) = get("forwardTo").filter(|t| t.contains('@')) {
            actions.push(RuleAction::Forward(to.to_owned()));
        }
        if actions.is_empty() {
            left_out += 1;
            continue;
        }
        rules.push(Rule {
            name: String::new(),
            conditions,
            any: false,
            actions,
            account: String::new(),
            enabled: true,
            stop: false,
            when: Default::default(),
        });
    }
    if rules.is_empty() && left_out == 0 {
        return None;
    }
    Some(FoundFilters {
        name: email
            .clone()
            .unwrap_or_else(|| t!("manage-importers-takeout-gmail").to_owned()),
        emails: email.into_iter().collect(),
        rules,
        left_out,
    })
}

/// Hands each message of the mailbox `place` in `source` to `add`, with
/// its marks from its labels; one too large as `None`.
pub(crate) fn read_place(
    source: &Packed,
    place: &[String],
    add: &mut dyn FnMut(Option<MboxMessage>) -> Result<()>,
) -> Result<usize> {
    guarded_mailbox(|| {
        source.with_reader(|reader| {
            archive::read_mbox(reader, |message| {
                let Some(mut message) = message else {
                    return add(None);
                };
                let labels = labels_of(&message.raw);
                if places_of(&labels).iter().any(|p| p == place) {
                    message.status = Some(status_of(&labels));
                    add(Some(message))?;
                }
                Ok(())
            })
        })?;
        Ok(0)
    })
}

/// How many bytes of messages are read and not yet imported, which
/// reading waits on.
struct Gate {
    used: Mutex<usize>,
    freed: Condvar,
}

impl Gate {
    /// Waits until `n` more bytes fit (or nothing else waits), unless a
    /// stop is asked for.
    fn acquire(&self, n: usize, cancel: &AtomicBool) {
        let mut used = self.used.lock().unwrap_or_else(|e| e.into_inner());
        while *used > 0 && used.saturating_add(n) > IN_FLIGHT && !cancel.load(Ordering::Relaxed) {
            used = self
                .freed
                .wait_timeout(used, std::time::Duration::from_millis(100))
                .unwrap_or_else(|e| e.into_inner())
                .0;
        }
        *used += n;
    }
    fn release(&self, n: usize) {
        let mut used = self.used.lock().unwrap_or_else(|e| e.into_inner());
        *used = used.saturating_sub(n);
        self.freed.notify_all();
    }
}

/// A message on its way to the imports of its labels, its bytes given
/// back to the gate once every one of them is done with it. It counts
/// for itself and for the copy each import makes while adding it.
struct Shared<'g> {
    message: MboxMessage,
    gate: &'g Gate,
    bytes: usize,
}

impl Drop for Shared<'_> {
    fn drop(&mut self) {
        self.gate.release(self.bytes);
    }
}

/// How a pass of `read_shared` went.
pub(super) struct SharedPass<R> {
    /// Each place's import's outcome (`None` where its thread failed).
    pub results: Vec<Option<R>>,
    /// Messages too large to be read, left out of every place.
    pub too_large: usize,
    /// What ended reading early (a stop, a damaged file).
    pub read_error: Option<anyhow::Error>,
}

/// The most places imported at once by `read_shared`: each runs on a
/// thread of its own (an account's import, with a connection of its own),
/// and a crafted file can name `MAX_PLACES` labels.
const PLACES_AT_ONCE: usize = 16;

/// `read_shared_once` for `PLACES_AT_ONCE` of `places` at a time, `source`
/// read again for each group. A group whose reading failed or was stopped
/// ends it: the places after it say their import failed (`None`).
pub(super) fn read_shared<R: Send>(
    source: &Packed,
    places: &[Vec<String>],
    cancel: &AtomicBool,
    consume: &(dyn Fn(usize, &mut Feed<'_>) -> R + Sync),
) -> SharedPass<R> {
    if places.len() <= PLACES_AT_ONCE {
        return read_shared_once(source, places, cancel, consume);
    }
    let mut out = SharedPass {
        results: Vec::with_capacity(places.len()),
        too_large: 0,
        read_error: None,
    };
    for (n, group) in places.chunks(PLACES_AT_ONCE).enumerate() {
        let first = n * PLACES_AT_ONCE;
        let pass = read_shared_once(
            source,
            group,
            cancel,
            &move |i: usize, feed: &mut Feed<'_>| consume(first + i, feed),
        );
        // The same messages each time: counted once.
        if n == 0 {
            out.too_large = pass.too_large;
        }
        out.results.extend(pass.results);
        let ended = pass.read_error.is_some() || cancel.load(Ordering::Relaxed);
        if out.read_error.is_none() {
            out.read_error = pass.read_error;
        }
        if ended {
            break;
        }
    }
    out.results.resize_with(places.len(), || None);
    out
}

/// Reads `source` once, handing each message to the imports of each of
/// `places` it's in, with its marks: `consume` runs each place's import
/// (with its index) on a thread of its own, fed as reading goes. At most
/// `IN_FLIGHT` bytes of messages (with the imports' copies of them) wait
/// between reading and importing, but for one message larger than that
/// on its own.
fn read_shared_once<R: Send>(
    source: &Packed,
    places: &[Vec<String>],
    cancel: &AtomicBool,
    consume: &(dyn Fn(usize, &mut Feed<'_>) -> R + Sync),
) -> SharedPass<R> {
    let gate = Gate {
        used: Mutex::new(0),
        freed: Condvar::new(),
    };
    let mut too_large = 0;
    let mut read_error = None;
    let results = crate::sys::thread::scope(|scope| {
        let mut senders: Vec<Option<mpsc::Sender<std::sync::Arc<Shared<'_>>>>> = Vec::new();
        let mut handles = Vec::new();
        for i in 0..places.len() {
            let (tx, rx) = mpsc::channel::<std::sync::Arc<Shared<'_>>>();
            senders.push(Some(tx));
            handles.push(scope.spawn(move || {
                let mut feed = |add: &mut AddMessage<'_>| -> Result<()> {
                    for shared in rx.iter() {
                        // Held until added, so the copy is counted too.
                        add(Some(shared.message.clone()))?;
                        drop(shared);
                    }
                    Ok(())
                };
                consume(i, &mut feed)
            }));
        }
        let read = guarded_mailbox(|| {
            source.with_reader(|reader| {
                archive::read_mbox(reader, |message| {
                    if cancel.load(Ordering::Relaxed) {
                        bail!(t!("manage-archive-the-import-was-stopped"));
                    }
                    let Some(mut message) = message else {
                        too_large += 1;
                        return Ok(());
                    };
                    let labels = labels_of(&message.raw);
                    let wanted: Vec<usize> = places_of(&labels)
                        .iter()
                        .filter_map(|p| places.iter().position(|q| q == p))
                        .collect();
                    if wanted.is_empty() || senders.iter().all(Option::is_none) {
                        return Ok(());
                    }
                    message.status = Some(status_of(&labels));
                    let bytes = message.raw.len().saturating_mul(wanted.len() + 1);
                    gate.acquire(bytes, cancel);
                    let shared = std::sync::Arc::new(Shared {
                        message,
                        gate: &gate,
                        bytes,
                    });
                    for i in wanted {
                        if let Some(tx) = &senders[i]
                            && tx.send(shared.clone()).is_err()
                        {
                            // That import ended (refused, or stopped).
                            senders[i] = None;
                        }
                    }
                    Ok(())
                })
            })
        });
        if let Err(e) = read {
            read_error = Some(e);
        }
        drop(senders);
        handles
            .into_iter()
            .map(|h| h.join().ok())
            .collect::<Vec<Option<R>>>()
    });
    SharedPass {
        results,
        too_large,
        read_error,
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// A Takeout mbox: an inbox message labeled Work/Clients, an archived
    /// one, a starred unread sent one, one in Trash with a label.
    pub(in super::super) fn sample_mbox() -> Vec<u8> {
        let mut mbox = Vec::new();
        for (i, labels) in [
            "Inbox,Opened,\"Work/Clients\",Category Updates",
            "Archived,Opened",
            "Sent,Unread,Starred",
            "Trash,Work/Clients",
        ]
        .iter()
        .enumerate()
        {
            let raw = format!(
                "X-GM-THRID: {i}\r\nX-Gmail-Labels: {labels}\r\nDelivered-To: ana@gmail.com\r\nFrom: b@x\r\nSubject: m{i}\r\nMessage-ID: <{i}@x>\r\n\r\nbody {i}\r\n"
            );
            archive::write_mbox_message(&mut mbox, raw.as_bytes(), "a@x", 1_704_103_200).unwrap();
        }
        mbox
    }

    const TASKS: &str = r#"{"kind":"tasks#taskLists","items":[{"kind":"tasks#taskList","id":"L1","title":"My Tasks","items":[
        {"kind":"tasks#task","id":"T1","title":"Report","notes":"Q1","status":"needsAction","due":"2024-02-01T00:00:00.000Z","updated":"2024-01-01T10:00:00.000Z"},
        {"kind":"tasks#task","id":"T2","title":"Sub","status":"completed","completed":"2024-01-02T10:00:00.000Z","parent":"T1"},
        {"kind":"tasks#task","id":"T3","title":"Gone","deleted":true}]},
        {"kind":"tasks#taskList","id":"L2","title":"Empty","items":[]}]}"#;

    const FILTERS: &str = r#"<?xml version='1.0' encoding='UTF-8'?><feed xmlns='http://www.w3.org/2005/Atom' xmlns:apps='http://schemas.google.com/apps/2006'>
<title>Mail Filters</title><author><name>Ana</name><email>ana@gmail.com</email></author>
<entry><category term='filter'></category><title>Mail Filter</title>
<apps:property name='from' value='rust-lang.org'/><apps:property name='label' value='Lists'/><apps:property name='shouldArchive' value='true'/></entry>
<entry><category term='filter'></category><title>Mail Filter</title>
<apps:property name='hasTheWord' value='from:(a OR b)'/><apps:property name='shouldTrash' value='true'/></entry>
<entry><category term='filter'></category><title>Mail Filter</title>
<apps:property name='sizeOperator' value='s_sl'/><apps:property name='size' value='5'/><apps:property name='sizeUnit' value='s_smb'/><apps:property name='shouldStar' value='true'/></entry>
</feed>"#;

    #[test]
    fn labels_say_mailboxes_and_marks() {
        assert_eq!(
            split_labels("Inbox,\"a, b\",=?UTF-8?Q?x?=, Work/Clients"),
            ["Inbox", "a, b", "=?UTF-8?Q?x?=", "Work/Clients"]
        );
        let labels = split_labels("Inbox,Opened,Work/Clients,Category Social,Important");
        assert_eq!(
            places_of(&labels),
            [
                vec!["Inbox".to_owned()],
                vec!["Work".to_owned(), "Clients".to_owned()]
            ]
        );
        assert_eq!(
            places_of(&split_labels("Trash,Work")),
            [vec!["Trash".to_owned()]]
        );
        assert_eq!(
            places_of(&split_labels("Spam,Unread")),
            [vec!["Spam".to_owned()]]
        );
        assert_eq!(
            places_of(&split_labels("Archived,Opened")),
            [vec![ARCHIVE.to_owned()]]
        );
        assert_eq!(places_of(&[]), [vec![ARCHIVE.to_owned()]]);
        let s = status_of(&split_labels("Sent,Unread,Starred"));
        assert!(!s.read && s.flagged && s.known);
        assert!(plain_words("invoice receipt"));
        assert!(!plain_words("from:(a OR b)"));
        assert!(!plain_words("a OR b"));
        assert!(!plain_words("-spam"));
    }

    #[test]
    fn a_takeout_download_is_found_and_read() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-takeout-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir)?;
        let mbox = sample_mbox();
        let vcf = "BEGIN:VCARD\r\nVERSION:3.0\r\nFN:Bo\r\nEMAIL:bo@example.org\r\nEND:VCARD\r\n";
        let ics = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nX-WR-CALNAME:ana\r\nBEGIN:VEVENT\r\nUID:e1\r\nDTSTART:20240101T100000Z\r\nSUMMARY:x\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        // Two parts of one download, and a tgz of the same.
        let one = dir.join("takeout-20240101T000000Z-001.zip");
        let two = dir.join("takeout-20240101T000000Z-002.zip");
        packed::tests::write_zip(
            &one,
            &[
                ("Takeout/archive_browser.html", b"<html></html>"),
                ("Takeout/Mail/All mail Including Spam and Trash.mbox", &mbox),
                (
                    "Takeout/Contacts/My Contacts/My Contacts.vcf",
                    vcf.as_bytes(),
                ),
            ],
        )?;
        packed::tests::write_zip(
            &two,
            &[
                ("Takeout/Calendar/ana@gmail.com.ics", ics.as_bytes()),
                ("Takeout/Tasks/Tasks.json", TASKS.as_bytes()),
                (
                    "Takeout/Mail/User Settings/mailFilters.xml",
                    FILTERS.as_bytes(),
                ),
            ],
        )?;
        let found = scan_archive(&two)?.expect("a Takeout");
        assert_eq!(found.app, App::GoogleTakeout);
        assert_eq!(found.name, "ana@gmail.com");
        let labels: Vec<String> = found.mailboxes.iter().map(FoundMailbox::label).collect();
        assert_eq!(
            labels,
            [
                "ana@gmail.com › Archive",
                "ana@gmail.com › Inbox",
                "ana@gmail.com › Sent",
                "ana@gmail.com › Trash",
                "ana@gmail.com › Work › Clients",
            ]
        );
        let counts: Vec<usize> = found.mailboxes.iter().map(|m| m.messages).collect();
        assert_eq!(counts, [1, 1, 1, 1, 1]);
        assert_eq!(found.mailboxes[0].standard(), Some(Folder::Archive));
        assert_eq!(found.mailboxes[3].standard(), Some(Folder::Trash));
        assert_eq!(found.address_books.len(), 1);
        assert_eq!(found.address_books[0].name, "My Contacts");
        assert_eq!(
            found.address_books[0].cards()?[0].emails,
            ["bo@example.org"]
        );
        assert_eq!(found.calendars.len(), 2);
        assert_eq!(found.calendars[0].name, "ana@gmail.com");
        let (events, _) = found.calendars[0].read()?;
        assert_eq!(crate::sync::ical::parse(&events).events.len(), 1);
        assert_eq!(
            (found.calendars[1].name.as_str(), found.calendars[1].tasks),
            ("My Tasks", 2)
        );
        let (tasks, left_out) = found.calendars[1].read()?;
        assert_eq!(left_out, 0);
        let todos = crate::sync::ical::parse_tasks(&tasks);
        assert_eq!(todos.len(), 2);
        assert!(tasks.contains("UID:T1@tasks.google.com"));
        assert!(tasks.contains("DUE;VALUE=DATE:20240201"));
        assert!(tasks.contains("RELATED-TO:T1@tasks.google.com"));
        assert!(tasks.contains("STATUS:COMPLETED"));
        assert_eq!(found.filters.len(), 1);
        let filters = &found.filters[0];
        assert_eq!(filters.emails, ["ana@gmail.com"]);
        assert_eq!(filters.rules.len(), 2);
        assert_eq!(filters.left_out, 1);
        assert_eq!(filters.rules[1].conditions[0].value, "5120");

        // One label's mailbox read alone: its message, with its marks.
        let sent = &found.mailboxes[2];
        let mut seen = Vec::new();
        read_found(sent, &mut |m| {
            seen.extend(m);
            Ok(())
        })?;
        assert_eq!(seen.len(), 1);
        let s = seen[0].status.unwrap();
        assert!(!s.read && s.flagged);

        // The same read once for several labels.
        let MailSource::Takeout { source, .. } = &found.mailboxes[0].source else {
            panic!("a Takeout mailbox");
        };
        let places: Vec<Vec<String>> = found
            .mailboxes
            .iter()
            .map(|m| match &m.source {
                MailSource::Takeout { place, .. } => place.clone(),
                _ => unreachable!(),
            })
            .collect();
        let pass = read_shared(source, &places, &AtomicBool::new(false), &|i, feed| {
            let mut subjects = Vec::new();
            let read = feed(&mut |m| {
                if let Some(m) = m {
                    let (h, _) = mailparse::parse_headers(&m.raw)?;
                    use mailparse::MailHeaderMap as _;
                    subjects.push(h.get_first_value("Subject").unwrap_or_default());
                }
                Ok(())
            });
            read.map(move |_| (i, subjects))
        });
        assert!(pass.read_error.is_none());
        let got: Vec<(usize, Vec<String>)> = pass
            .results
            .into_iter()
            .map(|r| r.unwrap().unwrap())
            .collect();
        assert_eq!(
            got,
            [
                (0, vec!["m1".to_owned()]),
                (1, vec!["m0".to_owned()]),
                (2, vec!["m2".to_owned()]),
                (3, vec!["m3".to_owned()]),
                (4, vec!["m0".to_owned()]),
            ]
        );

        // The tgz download, and the unpacked folder, find the same mail.
        let tgz = dir.join("takeout.tgz");
        packed::tests::write_tgz(&tgz, &[("Takeout/Mail/All mail.mbox", &mbox)])?;
        let from_tgz = scan_archive(&tgz)?.expect("a Takeout");
        assert_eq!(from_tgz.mailboxes.len(), 5);
        let unpacked = dir.join("unpacked/Takeout/Mail");
        crate::sys::fs::create_dir_all(&unpacked)?;
        crate::sys::fs::write(unpacked.join("All mail.mbox"), &mbox)?;
        let from_dir = scan_dir(&dir.join("unpacked"))?.expect("a Takeout");
        assert_eq!(from_dir.mailboxes.len(), 5);
        let alone = scan_mbox(&unpacked.join("All mail.mbox"))?;
        assert_eq!(alone.mailboxes.len(), 5);
        assert!(is_labeled_mbox(&unpacked.join("All mail.mbox")));
        // Not a Takeout: nothing.
        let other = dir.join("other");
        crate::sys::fs::create_dir_all(&other)?;
        crate::sys::fs::write(other.join("x.txt"), "x")?;
        assert!(scan_dir(&other)?.is_none());
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    #[test]
    fn the_shared_pass_stops_and_survives_a_failed_import() -> Result<()> {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-takeout-pass-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir)?;
        let file = dir.join("all.mbox");
        crate::sys::fs::write(&file, sample_mbox())?;
        let source = Packed::File(file);
        let places = vec![
            vec!["Inbox".to_owned()],
            vec!["Work".to_owned(), "Clients".to_owned()],
        ];
        // The first import refuses at once; the second still gets its own
        // (the message in Trash too isn't in Work/Clients).
        let pass = read_shared(&source, &places, &AtomicBool::new(false), &|i, feed| {
            let mut n = 0;
            let r = feed(&mut |_| {
                if i == 0 {
                    bail!("refused");
                }
                n += 1;
                Ok(())
            });
            (r.is_ok(), n)
        });
        assert!(pass.read_error.is_none());
        assert_eq!(pass.results[0], Some((false, 0)));
        assert_eq!(pass.results[1], Some((true, 1)));
        // Stopped: reading ends, said so.
        let pass = read_shared(&source, &places, &AtomicBool::new(true), &|_, feed| {
            feed(&mut |_| Ok(())).is_ok()
        });
        assert!(pass.read_error.is_some());
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    /// Many labels are imported a group at a time, never a thread each at
    /// once: every place still gets its own messages, by its index.
    #[test]
    fn many_places_are_read_a_group_at_a_time() -> Result<()> {
        let dir =
            crate::sys::temp_dir().join(format!("picacho-takeout-many-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir)?;
        let file = dir.join("all.mbox");
        crate::sys::fs::write(&file, sample_mbox())?;
        let source = Packed::File(file);
        let mut places: Vec<Vec<String>> = (0..40).map(|i| vec![format!("None {i}")]).collect();
        places[37] = vec!["Work".to_owned(), "Clients".to_owned()];
        let running = std::sync::atomic::AtomicUsize::new(0);
        let most = std::sync::atomic::AtomicUsize::new(0);
        let pass = read_shared(&source, &places, &AtomicBool::new(false), &|i, feed| {
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            most.fetch_max(now, Ordering::SeqCst);
            let mut n = 0;
            let r = feed(&mut |_| {
                n += 1;
                Ok(())
            });
            running.fetch_sub(1, Ordering::SeqCst);
            (i, r.is_ok(), n)
        });
        assert!(pass.read_error.is_none());
        assert_eq!(pass.results.len(), 40);
        for (i, r) in pass.results.iter().enumerate() {
            let expected = if i == 37 { 1 } else { 0 };
            assert_eq!(*r, Some((i, true, expected)), "{i}");
        }
        assert!(most.load(Ordering::SeqCst) <= PLACES_AT_ONCE);
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }
}
