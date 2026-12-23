//! Outlook for Mac: its archives (`.olm`, from File › Export), ZIP files
//! of XML. Each account's mail is under `Accounts/<address>/` (and mail
//! kept On My Computer under `Local/`), in `com.microsoft.__Messages`,
//! a folder per mail folder (subfolders inside), a `message_NNNNN.xml` per
//! message: its headers, text and marks as fields (`OPFMessageCopy…`,
//! `OPFMessageGet…`), its attachments as files of their own named by
//! `OPFAttachmentURL`. Contacts, calendars and tasks are XML files of
//! their own beside them (`<contacts>`, `<appointments>`, `<tasks>`),
//! told apart by what they hold rather than by their names, which have
//! changed between versions.
//!
//! A message becomes an RFC 5322 message as a PST's does
//! (`sync::msg::eml_from_parts`): its addresses, date, IDs, plain and
//! HTML text and attachments (inline ones by their Content-ID). One
//! without a Message-ID is given one made from what it says, so importing
//! it again finds it there already. Events become VEVENTs, tasks VTODOs
//! and contacts vCards, read as any other (`ical_text`).
//!
//! Field names are matched without regard to case and to the
//! `OPF…Copy`/`OPF…Get` part of their names, so the names different
//! versions of Outlook write are read alike.
use super::ical_text::{Lines, calendar, cut, date, utc};
use super::packed::{self, Packed};
use super::*;
use crate::sync::msg::{MsgAttachment, ParsedMsg};
use chrono::{DateTime, Duration, NaiveDate, Utc};
use roxmltree::Node;
use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::sync::Arc;

/// The folder each account's mail is in, and attachments' inside it.
const MESSAGES: &str = "com.microsoft.__messages";
const ATTACHMENTS: &str = "com.microsoft.__attachments";
/// The largest message file read: a message's text twice (plain and
/// HTML), escaped as XML.
const MAX_MESSAGE_XML: usize = 3 * archive::MAX_IMPORT;
/// The largest contacts, calendar or task file read.
const MAX_ITEMS_XML: usize = 256 * 1024 * 1024;
/// The most XML nodes a file is parsed into.
const MAX_NODES: u32 = 4_000_000;
/// How many XML files beside the mail are looked into for what they hold.
const MAX_PEEKED: usize = 10_000;
/// How deep folders are followed.
const MAX_DEPTH: usize = 32;
/// The most folders an archive is said to have.
const MAX_FOLDERS: usize = 10_000;
/// The most attachments read for a message.
const MAX_ATTACHMENTS: usize = 1024;
/// The most a scan inflates of an archive's XML files beside the mail, all
/// of them together: an archive found in Downloads is scanned without
/// being asked for, and each may inflate to `MAX_ITEMS_XML`.
const MAX_SCAN_INFLATED: u64 = 512 * 1024 * 1024;

use super::super::archive;

/// Reads `inner`, taking what it reads from `left`, and ends where `left`
/// runs out.
struct Charged<'a, R> {
    inner: R,
    left: &'a mut u64,
}

impl<R: Read> Read for Charged<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let want = buf
            .len()
            .min(usize::try_from(*self.left).unwrap_or(usize::MAX));
        if want == 0 {
            return Ok(0);
        }
        let n = self.inner.read(&mut buf[..want])?;
        *self.left -= n as u64;
        Ok(n)
    }
}

/// Outlook for Mac's archives where people keep what they export: the
/// Downloads, Documents and Desktop folders (not their subfolders).
pub(super) fn scan() -> Vec<FoundProfile> {
    let Some(user) = directories::UserDirs::new() else {
        return Vec::new();
    };
    let mut files = Vec::new();
    for dir in [user.download_dir(), user.document_dir(), user.desktop_dir()]
        .into_iter()
        .flatten()
    {
        let Ok(entries) = crate::sys::fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("olm"))
                && entry.file_type().is_ok_and(|t| t.is_file())
                && !files.contains(&path)
            {
                files.push(path);
            }
        }
    }
    files.sort();
    files
        .iter()
        .filter_map(|f| match scan_olm(f) {
            Ok(p) => Some(p),
            Err(e) => {
                eprintln!("Picacho: couldn't read {}: {e:#}", f.display());
                None
            }
        })
        .collect()
}

/// Whether `path` is an Outlook for Mac archive: a ZIP file named `.olm`.
pub(super) fn is_olm(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("olm"))
        && packed::kind_of(path) == Some(packed::Kind::Zip)
}

/// Where in an entry's name its mail folder is: the part before
/// `com.microsoft.__Messages` (the account's), the folders' names after
/// it, and the file's own name; `None` for an entry that isn't a message
/// (an attachment's file, anything outside).
fn message_place(name: &str) -> Option<(&str, Vec<&str>, &str)> {
    let parts: Vec<&str> = name.split('/').filter(|p| !p.is_empty()).collect();
    let at = parts
        .iter()
        .position(|p| p.eq_ignore_ascii_case(MESSAGES))?;
    let (file, folders) = parts[at + 1..].split_last()?;
    if folders.is_empty()
        || folders.len() > MAX_DEPTH
        || folders.iter().any(|f| f.eq_ignore_ascii_case(ATTACHMENTS))
        || !file.to_ascii_lowercase().ends_with(".xml")
    {
        return None;
    }
    // The account's part of the name, as written (up to the folder).
    let end = name.to_ascii_lowercase().find(MESSAGES)?;
    Some((&name[..end], folders.to_vec(), file))
}

/// The name an account's part of the archive is shown with: its address
/// (`Accounts/<address>/`), On My Computer (`Local/`), or the folder's.
fn account_label(prefix: &str, archive: &str) -> String {
    let parts: Vec<&str> = prefix.split('/').filter(|p| !p.is_empty()).collect();
    match parts.as_slice() {
        [] => archive.to_owned(),
        [accounts, name, ..] if accounts.eq_ignore_ascii_case("accounts") => (*name).to_owned(),
        [local, ..] if local.eq_ignore_ascii_case("local") => {
            t!("manage-importers-olm-on-my-computer").to_owned()
        }
        more => more.last().map(|s| (*s).to_owned()).unwrap_or_default(),
    }
}

/// What an XML file beside the mail holds, by its first element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Items {
    Contacts,
    Appointments,
    Tasks,
}

/// The name of the first element of an XML file's beginning.
fn root_name(start: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(start);
    let mut rest: &str = &text;
    loop {
        let at = rest.find('<')?;
        rest = &rest[at + 1..];
        if rest.starts_with('?') || rest.starts_with('!') {
            // The declaration, comments, a doctype.
            continue;
        }
        let name: String = rest
            .chars()
            .take_while(|c| !c.is_whitespace() && *c != '>' && *c != '/')
            .collect();
        return (!name.is_empty()).then_some(name);
    }
}

/// The archive's mailboxes, address books, calendars and task lists.
pub(super) fn scan_olm(file: &Path) -> Result<FoundProfile> {
    guarded(|| scan_olm_unguarded(file))
}

fn scan_olm_unguarded(file: &Path) -> Result<FoundProfile> {
    let label = file_label(file);
    let shown = label
        .strip_suffix(".olm")
        .or_else(|| label.strip_suffix(".OLM"))
        .unwrap_or(&label)
        .to_owned();
    let mut profile = FoundProfile::new(App::OutlookMac, shown.clone(), file);
    let mut zip = packed::open_zip(file)?;
    // Each mail folder's message files, by the folder's own part of the
    // names (`…/com.microsoft.__Messages/Inbox/Sub`), and the names it's
    // shown with.
    let mut folders: BTreeMap<String, (Vec<String>, usize)> = BTreeMap::new();
    let mut others: Vec<(usize, String)> = Vec::new();
    // The names are gone through once, each let go as it's looked at.
    for (i, name) in zip.file_names().enumerate() {
        let Ok(name) = name.map(|n| packed::normalized(&n)) else {
            continue;
        };
        let name = name.as_str();
        if name.ends_with('/') {
            continue;
        }
        if let Some((prefix, path, _)) = message_place(name) {
            let key = folder_key(prefix, &path);
            if let Some((_, count)) = folders.get_mut(&key) {
                *count += 1;
            } else if folders.len() < MAX_FOLDERS {
                let mut shown_path = vec![account_label(prefix, &shown)];
                shown_path.extend(path.iter().map(|s| (*s).to_owned()));
                folders.insert(key, (shown_path, 1));
            }
        } else if name.to_ascii_lowercase().ends_with(".xml")
            && !name
                .to_ascii_lowercase()
                .split('/')
                .any(|p| p == MESSAGES || p == ATTACHMENTS)
            && others.len() < MAX_PEEKED
        {
            others.push((i, name.to_owned()));
        }
    }
    for (key, (path, count)) in folders {
        profile.mailboxes.push(FoundMailbox {
            path,
            source: MailSource::Olm {
                file: file.to_owned(),
                folder: key,
            },
            messages: count,
            bytes: 0,
        });
    }
    // The other XML files: what each holds, from its first element, and
    // how many items (counted as it's read through, not parsed).
    let mut budget = MAX_SCAN_INFLATED;
    for (i, name) in others {
        if budget == 0 {
            break;
        }
        let Ok(entry) = zip.by_index(i) else {
            continue;
        };
        let mut entry = Charged {
            inner: entry,
            left: &mut budget,
        };
        let mut start = vec![0u8; 4096];
        let mut read = 0;
        while read < start.len() {
            match entry.read(&mut start[read..]) {
                Ok(0) => break,
                Ok(n) => read += n,
                Err(_) => break,
            }
        }
        start.truncate(read);
        let kind = match root_name(&start).map(|n| n.to_ascii_lowercase()).as_deref() {
            Some("contacts") => Items::Contacts,
            Some("appointments") => Items::Appointments,
            Some("tasks") => Items::Tasks,
            _ => continue,
        };
        let needle: &[u8] = match kind {
            Items::Contacts => b"<contact>",
            Items::Appointments => b"<appointment>",
            Items::Tasks => b"<task>",
        };
        let count = packed::count_in(&start, &mut entry, needle, MAX_ITEMS_XML);
        if count == 0 {
            continue;
        }
        let source = Packed::Zip {
            file: file.to_owned(),
            entry: name.clone(),
        };
        // Named for its account and its own file's folder.
        let parts: Vec<&str> = name.split('/').collect();
        let prefix = if parts.len() > 2 {
            parts[..parts.len() - 2].join("/")
        } else {
            String::new()
        };
        let mut title = account_label(&prefix, &shown);
        if let Some(folder) = parts.len().checked_sub(2).and_then(|i| parts.get(i)) {
            title = format!("{title} › {folder}");
        }
        match kind {
            Items::Contacts => profile.address_books.push(FoundBook {
                name: title,
                count,
                source: BookSource::Olm(source),
            }),
            Items::Appointments | Items::Tasks => profile.calendars.push(FoundCalendar {
                name: title,
                events: if kind == Items::Appointments {
                    count
                } else {
                    0
                },
                tasks: if kind == Items::Tasks { count } else { 0 },
                source: CalendarSource::Olm(source),
            }),
        }
    }
    Ok(profile)
}

/// A mail folder's own part of entries' names: the account's part, then
/// `com.microsoft.__Messages`, then its folders, as written.
fn folder_key(prefix: &str, path: &[&str]) -> String {
    let mut key = prefix.to_owned();
    // The name as written there (its case kept).
    key.push_str("com.microsoft.__Messages");
    for p in path {
        key.push('/');
        key.push_str(p);
    }
    key
}

/// Runs `read` on an archive, which comes from anywhere: a panic in
/// reading it is an error, not the end of Picacho.
fn guarded<T>(read: impl FnOnce() -> Result<T>) -> Result<T> {
    super::guarded(read, || {
        t!("manage-importers-olm-unreadable", error = "damaged")
    })
}

/// An XML file's text: UTF-8, or another encoding its byte order mark
/// says.
fn decode(bytes: &[u8]) -> String {
    let (text, _, _) = encoding_rs::UTF_8.decode(bytes);
    text.into_owned()
}

/// An XML document parsed as files from anywhere are: no DTD, a bound on
/// its nodes.
fn parse_xml(text: &str) -> Result<roxmltree::Document<'_>> {
    roxmltree::Document::parse_with_options(
        text,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: MAX_NODES,
            ..Default::default()
        },
    )
    .map_err(|e| anyhow::anyhow!(t!("manage-importers-olm-unreadable", error = e.to_string())))
}

/// An element's name without Outlook's prefixes (`OPFMessageCopy`,
/// `OPFCalendarEventGet`, `OPFContactCopy`…), lower-cased.
fn field_name(node: Node<'_, '_>) -> String {
    let name = node.tag_name().name().to_ascii_lowercase();
    let Some(rest) = name.strip_prefix("opf") else {
        return name;
    };
    for kind in [
        "message",
        "calendarevent",
        "contact",
        "task",
        "note",
        "category",
    ] {
        if let Some(after) = rest.strip_prefix(kind) {
            for verb in ["copy", "get", "is", "has"] {
                if let Some(field) = after.strip_prefix(verb)
                    && !field.is_empty()
                {
                    // `Is`/`Has` are part of a flag's name.
                    return if verb == "is" || verb == "has" {
                        format!("{verb}{field}")
                    } else {
                        field.to_owned()
                    };
                }
            }
            return after.to_owned();
        }
    }
    rest.to_owned()
}

/// The fields of an item element: each child's name (`field_name`) with
/// the child.
struct Fields<'a, 'input> {
    children: Vec<(String, Node<'a, 'input>)>,
}

impl<'a, 'input> Fields<'a, 'input> {
    fn of(item: Node<'a, 'input>) -> Self {
        Self {
            children: item
                .children()
                .filter(Node::is_element)
                .map(|c| (field_name(c), c))
                .collect(),
        }
    }
    /// The first child of any of `names`.
    fn node(&self, names: &[&str]) -> Option<Node<'a, 'input>> {
        names.iter().find_map(|n| {
            self.children
                .iter()
                .find(|(name, _)| name == n)
                .map(|(_, node)| *node)
        })
    }
    /// The text of the first child of any of `names` that has some.
    fn text(&self, names: &[&str]) -> String {
        names
            .iter()
            .filter_map(|n| {
                self.children
                    .iter()
                    .find(|(name, _)| name == n)
                    .map(|(_, node)| text_of(*node))
            })
            .find(|t| !t.trim().is_empty())
            .unwrap_or_default()
    }
    /// The first of `names` read as a yes or no.
    fn flag(&self, names: &[&str]) -> bool {
        let t = self.text(names);
        matches!(t.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes")
            || t.trim().parse::<i64>().is_ok_and(|n| n > 0)
    }
    /// The first of `names` read as a time.
    fn time(&self, names: &[&str]) -> Option<DateTime<Utc>> {
        iso_time(&self.text(names))
    }
    /// Children whose names contain all of `parts`, with their text.
    fn like(&self, parts: &[&str]) -> Vec<(&str, String)> {
        self.children
            .iter()
            .filter(|(name, _)| parts.iter().all(|p| name.contains(p)))
            .map(|(name, node)| (name.as_str(), text_of(*node)))
            .filter(|(_, t)| !t.trim().is_empty())
            .collect()
    }
}

/// All the text inside an element, its CDATA too.
fn text_of(node: Node<'_, '_>) -> String {
    let mut out = String::new();
    for d in node.descendants() {
        if d.is_text()
            && let Some(t) = d.text()
        {
            out.push_str(t);
        }
    }
    out
}

/// An attribute of `node` whose name ends with `suffix` (case aside).
fn attribute_ending<'a>(node: Node<'a, '_>, suffix: &str) -> Option<&'a str> {
    node.attributes()
        .find(|a| a.name().to_ascii_lowercase().ends_with(suffix))
        .map(|a| a.value())
}

/// The people an address list holds (`<emailAddress
/// OPFContactEmailAddressAddress=… OPFContactEmailAddressName=…/>`), as
/// (name, address).
fn people(list: Option<Node<'_, '_>>) -> Vec<(String, String)> {
    let Some(list) = list else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for node in list.descendants().filter(Node::is_element) {
        let Some(address) = attribute_ending(node, "address") else {
            continue;
        };
        let address = clean_address(address);
        if address.is_empty() {
            continue;
        }
        let name = attribute_ending(node, "name")
            .unwrap_or("")
            .trim()
            .to_owned();
        out.push((name, address));
        if out.len() >= 4096 {
            break;
        }
    }
    out
}

/// An address with what can't be in one taken out (line breaks, angle
/// brackets, commas, spaces at its ends).
fn clean_address(address: &str) -> String {
    address
        .chars()
        .filter(|c| !c.is_control() && !c.is_whitespace() && !matches!(c, '<' | '>' | ',' | '"'))
        .collect::<String>()
        .trim()
        .to_owned()
}

/// A person as a header writes them: their name encoded where it isn't
/// ASCII, quoted where it is.
fn mailbox(name: &str, address: &str) -> String {
    let name: String = name.chars().filter(|c| !c.is_control()).collect();
    let name = name.trim();
    if name.is_ascii() || address.is_empty() {
        return crate::sync::msg::format_mailbox(name, address);
    }
    use base64::Engine as _;
    format!(
        "=?UTF-8?B?{}?= <{address}>",
        base64::engine::general_purpose::STANDARD.encode(name.as_bytes())
    )
}

/// The people of a list as a header's value.
fn header_of(people: &[(String, String)]) -> String {
    people
        .iter()
        .map(|(name, address)| mailbox(name, address))
        .collect::<Vec<_>>()
        .join(", ")
}

/// A Message-ID as a header has it: in angle brackets.
fn angle(id: &str) -> String {
    let id: String = id
        .chars()
        .filter(|c| !c.is_control() && !c.is_whitespace())
        .collect();
    if id.is_empty() || id.starts_with('<') {
        id
    } else {
        format!("<{id}>")
    }
}

/// Hands each message in the archive's mail folder `folder` (its part of
/// entries' names) to `add`, as RFC 5322; one too large, or that can't be
/// read, as `None`. Returns how many were left out for their size.
pub(crate) fn read_olm_folder(
    file: &Path,
    folder: &str,
    limit: usize,
    add: &mut dyn FnMut(Option<MboxMessage>) -> Result<()>,
) -> Result<usize> {
    guarded(|| read_olm_folder_unguarded(file, folder, limit, add))
}

fn read_olm_folder_unguarded(
    file: &Path,
    folder: &str,
    limit: usize,
    add: &mut dyn FnMut(Option<MboxMessage>) -> Result<()>,
) -> Result<usize> {
    let mut zip = packed::open_zip(file)?;
    // The folder's own message files (not its subfolders'), in order.
    let index = folder_index(file, &zip);
    let files = index
        .get(folder)
        .context(t!("manage-importers-archive-entry-gone"))?;
    let mut too_large = 0;
    for &i in files {
        let Some(Ok(name)) = zip
            .name_for_index(i)
            .map(|n| n.map(|n| packed::normalized(&n)))
        else {
            add(None)?;
            continue;
        };
        let bytes = {
            let Ok(mut entry) = zip.by_index(i) else {
                add(None)?;
                continue;
            };
            if entry.size() > MAX_MESSAGE_XML as u64 {
                too_large += 1;
                add(None)?;
                continue;
            }
            match packed::read_bounded(&mut entry, MAX_MESSAGE_XML) {
                Ok(bytes) => bytes,
                Err(_) => {
                    too_large += 1;
                    add(None)?;
                    continue;
                }
            }
        };
        let text = decode(&bytes);
        drop(bytes);
        let Ok(doc) = parse_xml(&text) else {
            add(None)?;
            continue;
        };
        let emails: Vec<Node<'_, '_>> = doc
            .root_element()
            .descendants()
            .filter(|n| n.is_element() && n.tag_name().name().eq_ignore_ascii_case("email"))
            .collect();
        if emails.is_empty() {
            add(None)?;
            continue;
        }
        for email in emails {
            match message_of(email, &name, &mut zip, limit) {
                Ok(Some(found)) => add(Some(found))?,
                Ok(None) => {
                    too_large += 1;
                    add(None)?;
                }
                Err(_) => add(None)?,
            }
        }
    }
    Ok(too_large)
}

/// Each mail folder's message files in an archive, by the folder's part
/// of their names (`folder_key`), as indexes in name order.
type FolderIndex = HashMap<String, Vec<usize>>;

/// The folder index of the archive `file` (opened as `zip`): made by going
/// through its names once, and kept for the last archive read while its
/// size and time are unchanged, as an import reads its folders one after
/// another (rather than going through every name again for each).
fn folder_index(
    file: &Path,
    zip: &zip::ZipArchive<std::io::BufReader<crate::sys::fs::File>>,
) -> Arc<FolderIndex> {
    let meta = crate::sys::fs::metadata(file).ok();
    let len = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let modified = meta.and_then(|m| m.modified().ok());
    {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((path, l, m, index, used)) = last.as_mut()
            && path == file
            && *l == len
            && *m == modified
        {
            *used = web_time::Instant::now();
            return index.clone();
        }
    }
    let mut named: HashMap<String, Vec<(String, usize)>> = HashMap::new();
    for (i, name) in zip.file_names().enumerate() {
        let Ok(name) = name.map(|n| packed::normalized(&n)) else {
            continue;
        };
        if let Some((prefix, path, _)) = message_place(&name) {
            let key = folder_key(prefix, &path);
            if named.len() < MAX_FOLDERS || named.contains_key(&key) {
                named.entry(key).or_default().push((name, i));
            }
        }
    }
    let index: FolderIndex = named
        .into_iter()
        .map(|(key, mut files)| {
            files.sort();
            (key, files.into_iter().map(|(_, i)| i).collect())
        })
        .collect();
    let index = Arc::new(index);
    *LAST.lock().unwrap_or_else(|e| e.into_inner()) = Some((
        file.to_owned(),
        len,
        modified,
        index.clone(),
        web_time::Instant::now(),
    ));
    super::watch_kept();
    index
}

/// The last archive's folder index (`folder_index`), with when it was
/// last used.
type KeptIndex = (
    PathBuf,
    u64,
    Option<web_time::SystemTime>,
    Arc<FolderIndex>,
    web_time::Instant,
);
static LAST: std::sync::Mutex<Option<KeptIndex>> = std::sync::Mutex::new(None);

/// Lets go of the last archive's folder index: now, or (`idle_only`) once
/// unused for a while. Returns whether it is still kept.
pub(super) fn forget_index(idle_only: bool) -> bool {
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if idle_only && last.as_ref().is_some_and(|k| !packed::idle(k.4)) {
        return true;
    }
    *last = None;
    false
}

/// The message an `<email>` element of the file `name` holds, with its
/// attachments from the archive; `None` where it comes to more than
/// `limit` bytes.
fn message_of(
    email: Node<'_, '_>,
    name: &str,
    zip: &mut zip::ZipArchive<std::io::BufReader<crate::sys::fs::File>>,
    limit: usize,
) -> Result<Option<MboxMessage>> {
    let f = Fields::of(email);
    // A whole message's source, where a version of Outlook keeps it.
    let source = f.text(&["source", "rawsource", "mimesource"]);
    let sent = f.time(&["senttime", "sentdate"]);
    let received = f.time(&["receivedtime", "receiveddate"]);
    let status = MboxStatus {
        known: true,
        read: f.flag(&["isread", "getisread"]),
        answered: f.flag(&["hasreplied", "isreplied", "hasrepliedto"]),
        flagged: f.flag(&["isflagged", "flagstatus"]),
        deleted: false,
        draft: false,
    };
    if source.len() > 32
        && mailparse::parse_headers(source.as_bytes()).is_ok_and(|(h, _)| !h.is_empty())
    {
        if source.len() > limit {
            return Ok(None);
        }
        return Ok(Some(MboxMessage {
            raw: archive::crlf(source.as_bytes()),
            received: received.map(|t| t.timestamp()),
            status: Some(status),
        }));
    }
    let from = people(f.node(&["fromaddresses", "from"]));
    let sender = people(f.node(&["senderaddress", "sender"]));
    let subject = f.text(&["subject"]);
    let plain = f.text(&["body", "plainbody", "textbody"]);
    let html = f.text(&["htmlbody"]);
    let mut message_id = angle(&f.text(&["messageid"]));
    if message_id.is_empty() {
        // Made from what it says, so the same message gets the same one.
        use sha2::Digest as _;
        let mut hash = sha2::Sha256::new();
        for part in [
            &sent.map(|t| t.to_rfc3339()).unwrap_or_default(),
            &header_of(&from),
            &subject,
            cut(&plain, 4096),
            cut(&html, 4096),
        ] {
            hash.update(part.as_bytes());
            hash.update([0]);
        }
        let digest = hash.finalize();
        let hex: String = digest[..16].iter().map(|b| format!("{b:02x}")).collect();
        message_id = format!("<{hex}@olm.picacho.invalid>");
    }
    let mut parsed = ParsedMsg {
        subject,
        from: header_of(if from.is_empty() { &sender } else { &from }),
        reply_to: header_of(&people(f.node(&["replytoaddresses", "replyto"]))),
        to: header_of(&people(f.node(&["toaddresses", "to"]))),
        cc: header_of(&people(f.node(&["ccaddresses", "cc"]))),
        bcc: header_of(&people(f.node(&["bccaddresses", "bcc"]))),
        date: sent.or(received).map(|t| t.to_rfc2822()),
        message_id,
        in_reply_to: angle(&f.text(&["inreplyto"])),
        references: f
            .text(&["references"])
            .split_whitespace()
            .map(angle)
            .collect::<Vec<_>>()
            .join(" "),
        plain,
        html,
        attachments: Vec::new(),
    };
    let mut budget = limit.saturating_sub(parsed.plain.len() + parsed.html.len());
    if let Some(list) = f.node(&["attachmentlist", "attachments"]) {
        for a in list
            .descendants()
            .filter(|n| n.is_element() && n != &list)
            .filter(|n| attribute_ending(*n, "url").is_some())
            .take(MAX_ATTACHMENTS)
        {
            let url = attribute_ending(a, "url").unwrap_or("");
            let Some(data) = attachment_data(zip, name, url, budget)? else {
                // Larger than what's left: the whole message is.
                return Ok(None);
            };
            let Some(data) = data else {
                continue;
            };
            budget = budget.saturating_sub(data.len() * 4 / 3);
            let name_attr = attribute_ending(a, "name").unwrap_or("").trim();
            let file_name: String = if name_attr.is_empty() {
                url.rsplit('/').next().unwrap_or("attachment").to_owned()
            } else {
                name_attr.to_owned()
            };
            let file_name: String = file_name
                .chars()
                .filter(|c| !c.is_control())
                .take(255)
                .collect();
            let mime = attribute_ending(a, "contenttype")
                .map(str::trim)
                .filter(|m| m.contains('/') && m.is_ascii() && !m.contains(['\r', '\n', ';']))
                .map(str::to_owned)
                .unwrap_or_else(|| {
                    new_mime_guess::from_path(&file_name)
                        .first_or_octet_stream()
                        .essence_str()
                        .to_owned()
                });
            let content_id = attribute_ending(a, "contentid")
                .unwrap_or("")
                .chars()
                .filter(|c| !c.is_control() && !c.is_whitespace() && !matches!(c, '<' | '>' | '"'))
                .take(998)
                .collect();
            parsed.attachments.push(MsgAttachment {
                name: file_name,
                mime,
                content_id,
                data,
            });
        }
    }
    match crate::sync::msg::eml_from_parts(&parsed, limit) {
        Ok(raw) => Ok(Some(MboxMessage {
            raw,
            received: received.or(sent).map(|t| t.timestamp()),
            status: Some(status),
        })),
        Err(_) => Ok(None),
    }
}

/// An attachment's content, from the archive's entry its URL names: as
/// written, from the archive's top, then beside the message's file and in
/// the account's part. `Ok(Some(None))` where it isn't in the archive (it
/// was left out of the export); `Ok(None)` where it's larger than `most`.
fn attachment_data(
    zip: &mut zip::ZipArchive<std::io::BufReader<crate::sys::fs::File>>,
    message: &str,
    url: &str,
    most: usize,
) -> Result<Option<Option<Vec<u8>>>> {
    let url = packed::normalized(url.trim());
    if url.is_empty() || url.split('/').any(|p| p == "..") {
        return Ok(Some(None));
    }
    let dir = message.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let mut candidates = vec![url.clone()];
    if !dir.is_empty() {
        candidates.push(format!("{dir}/{url}"));
    }
    if let Some(end) = message.to_ascii_lowercase().find(MESSAGES) {
        candidates.push(format!("{}{url}", &message[..end]));
    }
    let Some(index) = candidates.iter().find_map(|c| zip.index_for_name(c)) else {
        return Ok(Some(None));
    };
    let Ok(mut entry) = zip.by_index(index) else {
        return Ok(Some(None));
    };
    if entry.encrypted() {
        return Ok(Some(None));
    }
    if entry.size() > most as u64 {
        return Ok(None);
    }
    match packed::read_bounded(&mut entry, most) {
        Ok(data) => Ok(Some(Some(data))),
        Err(_) => Ok(None),
    }
}

/// The calendar or task list in an archive's XML file, as one VCALENDAR,
/// and how many of its items were left out.
pub(crate) fn read_olm_calendar(source: &Packed) -> Result<(String, usize)> {
    guarded(|| {
        let bytes = source.read_all(MAX_ITEMS_XML)?;
        let text = decode(&bytes);
        drop(bytes);
        calendar_of(&text)
    })
}

/// The events and tasks of an archive's calendar or task file's text.
fn calendar_of(text: &str) -> Result<(String, usize)> {
    let doc = parse_xml(text)?;
    let mut components = Lines::new();
    let mut left_out = 0;
    for item in doc.root_element().children().filter(Node::is_element) {
        let lines = match item.tag_name().name().to_ascii_lowercase().as_str() {
            "appointment" => event_of(item),
            "task" => task_of(item),
            _ => continue,
        };
        match lines {
            Some(lines) if components.len() + lines.len() <= ical_text::MOST_CALENDAR => {
                components.append(lines)
            }
            _ => left_out += 1,
        }
    }
    Ok((calendar(&components.into_string()), left_out))
}

/// A UID for an item without one: made from what it says.
fn made_uid(parts: &[&str]) -> String {
    use sha2::Digest as _;
    let mut hash = sha2::Sha256::new();
    for p in parts {
        hash.update(p.as_bytes());
        hash.update([0]);
    }
    let digest = hash.finalize();
    let hex: String = digest[..16].iter().map(|b| format!("{b:02x}")).collect();
    format!("{hex}@olm.picacho.invalid")
}

/// Text as plain text: HTML read as text, where it is HTML.
fn plain_text(text: &str) -> String {
    let trimmed = text.trim_start();
    if trimmed.starts_with('<') && trimmed.contains('>') {
        crate::sync::mime::html_to_text(text)
    } else {
        text.to_owned()
    }
}

/// A repeat rule as iCalendar's RRULE value, where the field holds one
/// (`FREQ=…`); only the characters a rule is written with.
fn rrule_of(text: &str) -> Option<String> {
    let text = text.trim();
    let text = text.strip_prefix("RRULE:").unwrap_or(text);
    (text.to_ascii_uppercase().starts_with("FREQ=")
        && text.len() <= 512
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '=' | ';' | ',' | '-' | '+' | ':')))
    .then(|| text.to_ascii_uppercase())
}

/// The VEVENT, VTODO… a field holds whole where a version of Outlook keeps
/// the item as iCalendar, unfolded lines kept as written.
fn embedded(item: Node<'_, '_>, component: &str) -> Option<Lines> {
    let begin = format!("BEGIN:{component}");
    let end = format!("END:{component}");
    for child in item.children().filter(Node::is_element) {
        let text = text_of(child);
        let Some(start) = text.find(&begin) else {
            continue;
        };
        let Some(stop) = text[start..].find(&end) else {
            continue;
        };
        let block = &text[start..start + stop + end.len()];
        let mut lines = Lines::new();
        // Already folded (or not): continuation lines kept as they are.
        let mut whole = String::new();
        for line in block.lines() {
            let line = line.trim_end_matches('\r');
            if (line.starts_with(' ') || line.starts_with('\t')) && !whole.is_empty() {
                whole.push_str(&line[1..]);
                continue;
            }
            if !whole.is_empty() {
                lines.raw(&whole);
            }
            whole = line.to_owned();
        }
        if !whole.is_empty() {
            lines.raw(&whole);
        }
        return Some(lines);
    }
    None
}

/// An appointment as a VEVENT.
fn event_of(item: Node<'_, '_>) -> Option<Lines> {
    if let Some(lines) = embedded(item, "VEVENT") {
        return Some(lines);
    }
    let f = Fields::of(item);
    let start_text = f.text(&["starttime", "startdate", "start"]);
    let start = iso_time(&start_text)?;
    let end = f.time(&["endtime", "enddate", "end"]);
    let all_day = f.flag(&["isalldayevent", "alldayevent", "isallday", "allday"]);
    let summary = f.text(&["summary", "subject", "title"]);
    let description = plain_text(&f.text(&["descriptionplain", "description", "notes", "body"]));
    let location = f.text(&["location"]);
    let uid = {
        let u = f.text(&["uuid", "uid", "globalid", "icaluid"]);
        if u.trim().is_empty() {
            made_uid(&[&start_text, &summary, &location])
        } else {
            u.trim().to_owned()
        }
    };
    let mut lines = Lines::new();
    lines.raw("BEGIN:VEVENT");
    lines.text("UID", &uid);
    lines.raw(&format!("DTSTAMP:{}", utc(Utc::now().naive_utc())));
    if all_day {
        let first = start.date_naive();
        let last = end.map(|e| e.date_naive()).filter(|d| *d > first);
        lines.raw(&format!("DTSTART;VALUE=DATE:{}", date(first)));
        lines.raw(&format!(
            "DTEND;VALUE=DATE:{}",
            date(last.unwrap_or(first + Duration::days(1)))
        ));
    } else {
        lines.raw(&format!("DTSTART:{}", utc(start.naive_utc())));
        let end = end.filter(|e| *e >= start).unwrap_or(start);
        lines.raw(&format!("DTEND:{}", utc(end.naive_utc())));
    }
    lines.text("SUMMARY", &summary);
    lines.text("LOCATION", &location);
    lines.text("DESCRIPTION", &description);
    if let Some(rule) = f
        .like(&["recurrence"])
        .iter()
        .find_map(|(_, t)| rrule_of(t))
    {
        lines.raw(&format!("RRULE:{rule}"));
    }
    let organizer = people(f.node(&["organizer"]));
    if let Some((name, address)) = organizer.first() {
        let cn = if name.is_empty() {
            String::new()
        } else {
            format!(";CN={}", ical_text::param(name))
        };
        lines.raw(&format!("ORGANIZER{cn}:mailto:{address}"));
    }
    for (name, address) in people(f.node(&["attendeelist", "attendees"])) {
        let cn = if name.is_empty() {
            String::new()
        } else {
            format!(";CN={}", ical_text::param(&name))
        };
        lines.raw(&format!("ATTENDEE{cn}:mailto:{address}"));
    }
    let reminder = f.text(&["reminderdelta", "reminderminutes"]);
    if f.flag(&["hasreminder", "isreminderset"])
        && let Ok(minutes) = reminder.trim().parse::<i64>()
        && (0..=60 * 24 * 365).contains(&minutes)
    {
        lines.raw("BEGIN:VALARM");
        lines.raw("ACTION:DISPLAY");
        lines.raw(&format!("TRIGGER:-PT{minutes}M"));
        lines.text(
            "DESCRIPTION",
            if summary.is_empty() {
                "Reminder"
            } else {
                &summary
            },
        );
        lines.raw("END:VALARM");
    }
    lines.raw("END:VEVENT");
    Some(lines)
}

/// A task as a VTODO.
fn task_of(item: Node<'_, '_>) -> Option<Lines> {
    if let Some(lines) = embedded(item, "VTODO") {
        return Some(lines);
    }
    let f = Fields::of(item);
    let summary = f.text(&["name", "subject", "title", "summary"]);
    let note = plain_text(&f.text(&["noteplain", "note", "notes", "description", "body"]));
    let start = f.time(&["startdate", "startdatetime"]);
    let due = f.time(&["duedate", "duedatetime"]);
    let completed_at = f.time(&["completeddatetime", "completeddate", "datecompleted"]);
    let done = f.flag(&["iscompleted", "completed"]) || completed_at.is_some();
    if summary.trim().is_empty() && note.trim().is_empty() {
        return None;
    }
    let uid = {
        let u = f.text(&["uuid", "uid", "globalid"]);
        if u.trim().is_empty() {
            made_uid(&[&summary, &due.map(|d| d.to_rfc3339()).unwrap_or_default()])
        } else {
            u.trim().to_owned()
        }
    };
    let mut lines = Lines::new();
    lines.raw("BEGIN:VTODO");
    lines.text("UID", &uid);
    lines.raw(&format!("DTSTAMP:{}", utc(Utc::now().naive_utc())));
    lines.text("SUMMARY", &summary);
    lines.text("DESCRIPTION", &note);
    // Dates without a time of day (Outlook's tasks are due on a day).
    let day = |t: DateTime<Utc>| -> NaiveDate { t.date_naive() };
    if let Some(start) = start {
        lines.raw(&format!("DTSTART;VALUE=DATE:{}", date(day(start))));
    }
    if let Some(due) = due {
        let due_day = day(due);
        let due_day = match start {
            Some(s) if day(s) > due_day => day(s),
            _ => due_day,
        };
        lines.raw(&format!("DUE;VALUE=DATE:{}", date(due_day)));
    }
    match f.text(&["priority"]).trim().to_ascii_lowercase().as_str() {
        "high" | "1" => lines.raw("PRIORITY:1"),
        "low" | "3" => lines.raw("PRIORITY:9"),
        "normal" | "medium" | "2" => lines.raw("PRIORITY:5"),
        _ => {}
    }
    if done {
        lines.raw("STATUS:COMPLETED");
        lines.raw("PERCENT-COMPLETE:100");
        if let Some(at) = completed_at {
            lines.raw(&format!("COMPLETED:{}", utc(at.naive_utc())));
        }
    } else {
        lines.raw("STATUS:NEEDS-ACTION");
    }
    lines.raw("END:VTODO");
    Some(lines)
}

/// The contacts in an archive's contacts file.
pub(crate) fn read_olm_contacts(source: &Packed) -> Result<Vec<Card>> {
    guarded(|| {
        let bytes = source.read_all(MAX_ITEMS_XML)?;
        let text = decode(&bytes);
        drop(bytes);
        contacts_of(&text)
    })
}

/// The contacts of a contacts file's text.
fn contacts_of(text: &str) -> Result<Vec<Card>> {
    const MAX_CARDS: usize = 100_000;
    let doc = parse_xml(text)?;
    let mut cards = Vec::new();
    for item in doc
        .root_element()
        .children()
        .filter(|n| n.is_element() && n.tag_name().name().eq_ignore_ascii_case("contact"))
    {
        if cards.len() >= MAX_CARDS {
            break;
        }
        if let Some(card) = contact_of(item) {
            cards.push(card);
        }
    }
    Ok(cards)
}

/// A contact as a card.
fn contact_of(item: Node<'_, '_>) -> Option<Card> {
    let f = Fields::of(item);
    let first = f.text(&["firstname", "givenname"]);
    let last = f.text(&["lastname", "surname", "familyname"]);
    let middle = f.text(&["middlename"]);
    let display = f.text(&["displayname", "fullname", "name"]);
    let org = f.text(&["businesscompany", "company", "companyname"]);
    let title = f.text(&["businesstitle", "jobtitle", "title"]);
    let note = plain_text(&f.text(&["notesplain", "notes", "note"]));
    let nickname = f.text(&["nickname"]);
    let birthday = f.time(&["birthday", "birthdate"]);
    let mut emails: Vec<String> = Vec::new();
    for node in item.descendants().filter(Node::is_element) {
        // `<contactEmailAddress OPFContactEmailAddressAddress=…/>`.
        if let Some(a) = node.attributes().find(|a| {
            a.name()
                .to_ascii_lowercase()
                .contains("emailaddressaddress")
        }) {
            let a = clean_address(a.value());
            if a.contains('@') && !emails.contains(&a) {
                emails.push(a);
            }
        }
    }
    for (_, text) in f.like(&["email"]) {
        let a = clean_address(&text);
        if a.contains('@') && !a.contains(' ') && !emails.contains(&a) {
            emails.push(a);
        }
    }
    let mut phones: Vec<(String, &'static str)> = Vec::new();
    for (name, text) in f
        .like(&["phone"])
        .into_iter()
        .filter(|(name, _)| !name.contains("phonetic"))
        .chain(f.like(&["fax"]))
    {
        let kind = if name.contains("fax") {
            "FAX"
        } else if name.contains("cell") || name.contains("mobile") {
            "CELL"
        } else if name.contains("home") {
            "HOME"
        } else if name.contains("business") || name.contains("work") {
            "WORK"
        } else {
            "VOICE"
        };
        let number = text.trim().to_owned();
        if !phones.iter().any(|(n, _)| *n == number) {
            phones.push((number, kind));
        }
    }
    if emails.is_empty() && phones.is_empty() {
        return None;
    }
    let shown = if !display.trim().is_empty() {
        display.trim().to_owned()
    } else {
        let joined = [first.trim(), middle.trim(), last.trim()]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ");
        if joined.is_empty() {
            if org.trim().is_empty() {
                emails.first().cloned().unwrap_or_default()
            } else {
                org.trim().to_owned()
            }
        } else {
            joined
        }
    };
    let mut lines = Lines::new();
    lines.raw("BEGIN:VCARD");
    lines.raw("VERSION:3.0");
    lines.text("FN", &shown);
    lines.raw(&format!(
        "N:{};{};{};;",
        vcard_escape(cut(last.trim(), 1024)),
        vcard_escape(cut(first.trim(), 1024)),
        vcard_escape(cut(middle.trim(), 1024))
    ));
    lines.text("NICKNAME", &nickname);
    for e in &emails {
        lines.raw(&format!("EMAIL;TYPE=INTERNET:{}", vcard_escape(e)));
    }
    for (number, kind) in &phones {
        lines.raw(&format!(
            "TEL;TYPE={kind}:{}",
            vcard_escape(cut(number, 256))
        ));
    }
    if !org.trim().is_empty() {
        lines.raw(&format!("ORG:{}", vcard_escape(cut(org.trim(), 1024))));
    }
    lines.text("TITLE", &title);
    for (kind, prefix) in [("HOME", "home"), ("WORK", "business"), ("OTHER", "other")] {
        let part = |what: &[&str]| -> String {
            f.children
                .iter()
                .find(|(name, _)| name.starts_with(prefix) && what.iter().any(|w| name.contains(w)))
                .map(|(_, n)| text_of(*n).trim().to_owned())
                .unwrap_or_default()
        };
        let street = part(&["street"]);
        let city = part(&["city"]);
        let region = part(&["state", "region", "province"]);
        let postal = part(&["zip", "postal"]);
        let country = part(&["country"]);
        if [&street, &city, &region, &postal, &country]
            .iter()
            .any(|p| !p.is_empty())
        {
            lines.raw(&format!(
                "ADR;TYPE={kind}:;;{};{};{};{};{}",
                vcard_escape(cut(&street, 1024)),
                vcard_escape(cut(&city, 256)),
                vcard_escape(cut(&region, 256)),
                vcard_escape(cut(&postal, 64)),
                vcard_escape(cut(&country, 256))
            ));
        }
    }
    if let Some(born) = birthday {
        lines.raw(&format!("BDAY:{}", born.date_naive().format("%Y-%m-%d")));
    }
    lines.text("NOTE", &note);
    let uid = f.text(&["uuid", "uid"]);
    if !uid.trim().is_empty() {
        lines.text("UID", uid.trim());
    }
    lines.raw("END:VCARD");
    crate::sync::carddav::parse_vcards(&lines.into_string())
        .into_iter()
        .next()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MESSAGE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<emails><email>
<OPFMessageCopyFromAddresses><emailAddress OPFContactEmailAddressAddress="ana@example.org" OPFContactEmailAddressName="Ána Lima"/></OPFMessageCopyFromAddresses>
<OPFMessageCopyToAddresses><emailAddress OPFContactEmailAddressAddress="bo@example.org" OPFContactEmailAddressName="Bo"/><emailAddress OPFContactEmailAddressAddress="cy@example.org&#10;Bcc: evil@x"/></OPFMessageCopyToAddresses>
<OPFMessageCopySentTime>2023-04-05T10:20:30</OPFMessageCopySentTime>
<OPFMessageCopyReceivedTime>2023-04-05T10:21:00</OPFMessageCopyReceivedTime>
<OPFMessageCopySubject>Lunch &amp; plans</OPFMessageCopySubject>
<OPFMessageCopyBody>See you there.</OPFMessageCopyBody>
<OPFMessageCopyHTMLBody><![CDATA[<p>See you <img src="cid:pic@1"></p>]]></OPFMessageCopyHTMLBody>
<OPFMessageCopyMessageID>abc@example.org</OPFMessageCopyMessageID>
<OPFMessageGetIsRead>1</OPFMessageGetIsRead>
<OPFMessageGetIsFlagged>0</OPFMessageGetIsFlagged>
<OPFMessageCopyAttachmentList>
<messageAttachment OPFAttachmentName="plan.txt" OPFAttachmentContentType="text/plain" OPFAttachmentURL="Accounts/ana@example.org/com.microsoft.__Messages/com.microsoft.__Attachments/1_plan.txt"/>
<messageAttachment OPFAttachmentName="pic.png" OPFAttachmentContentID="pic@1" OPFAttachmentContentType="image/png" OPFAttachmentURL="com.microsoft.__Attachments/pic.png"/>
<messageAttachment OPFAttachmentName="gone.bin" OPFAttachmentURL="../../etc/passwd"/>
</OPFMessageCopyAttachmentList>
</email></emails>"#;

    const UNNAMED: &str = r#"<emails><email>
<OPFMessageCopySubject>No id</OPFMessageCopySubject>
<OPFMessageCopyBody>Body</OPFMessageCopyBody>
<OPFMessageGetIsRead>0</OPFMessageGetIsRead>
<OPFMessageGetIsFlagged>1</OPFMessageGetIsFlagged>
</email></emails>"#;

    const CONTACTS: &str = r#"<?xml version="1.0"?>
<contacts>
<contact>
<OPFContactCopyFirstName>Ana</OPFContactCopyFirstName>
<OPFContactCopyLastName>Lima</OPFContactCopyLastName>
<OPFContactCopyBusinessCompany>Pinal; Inc</OPFContactCopyBusinessCompany>
<OPFContactCopyCellPhone>+1 555 0100</OPFContactCopyCellPhone>
<OPFContactCopyHomeCity>Tucson</OPFContactCopyHomeCity>
<OPFContactCopyEmailAddressList><contactEmailAddress OPFContactEmailAddressAddress="ana@example.org" OPFContactEmailAddressType="0"/></OPFContactCopyEmailAddressList>
<OPFContactCopyBirthday>1990-02-03T00:00:00</OPFContactCopyBirthday>
</contact>
<contact><OPFContactCopyDisplayName>Nobody</OPFContactCopyDisplayName></contact>
</contacts>"#;

    const CALENDAR: &str = r#"<?xml version="1.0"?>
<appointments>
<appointment>
<OPFCalendarEventCopySummary>Standup</OPFCalendarEventCopySummary>
<OPFCalendarEventCopyStartTime>2024-01-08T16:00:00</OPFCalendarEventCopyStartTime>
<OPFCalendarEventCopyEndTime>2024-01-08T16:15:00</OPFCalendarEventCopyEndTime>
<OPFCalendarEventCopyLocation>Room 1</OPFCalendarEventCopyLocation>
<OPFCalendarEventCopyUUID>standup@olm</OPFCalendarEventCopyUUID>
<OPFCalendarEventCopyRecurrenceRule>FREQ=WEEKLY;BYDAY=MO</OPFCalendarEventCopyRecurrenceRule>
<OPFCalendarEventCopyAttendeeList><appointmentAttendee OPFCalendarAttendeeAddress="bo@example.org" OPFCalendarAttendeeName="Bo"/></OPFCalendarEventCopyAttendeeList>
</appointment>
<appointment>
<OPFCalendarEventCopySummary>Holiday</OPFCalendarEventCopySummary>
<OPFCalendarEventCopyStartTime>2024-07-04T00:00:00</OPFCalendarEventCopyStartTime>
<OPFCalendarEventGetIsAllDayEvent>1</OPFCalendarEventGetIsAllDayEvent>
</appointment>
<appointment><OPFCalendarEventCopySummary>No time</OPFCalendarEventCopySummary></appointment>
</appointments>"#;

    const TASKS: &str = r#"<tasks>
<task><OPFTaskCopyName>Report</OPFTaskCopyName><OPFTaskCopyDueDate>2024-02-01T00:00:00</OPFTaskCopyDueDate><OPFTaskGetIsCompleted>0</OPFTaskGetIsCompleted></task>
<task><OPFTaskCopyName>Done one</OPFTaskCopyName><OPFTaskCopyCompletedDateTime>2024-01-02T03:04:05</OPFTaskCopyCompletedDateTime></task>
</tasks>"#;

    pub(crate) fn sample_olm(path: &Path) -> Result<()> {
        packed::tests::write_zip(
            path,
            &[
                (
                    "Accounts/ana@example.org/com.microsoft.__Messages/Inbox/message_00000.xml",
                    MESSAGE.as_bytes(),
                ),
                (
                    "Accounts/ana@example.org/com.microsoft.__Messages/Inbox/message_00001.xml",
                    UNNAMED.as_bytes(),
                ),
                (
                    "Accounts/ana@example.org/com.microsoft.__Messages/com.microsoft.__Attachments/1_plan.txt",
                    b"the plan",
                ),
                (
                    "Accounts/ana@example.org/com.microsoft.__Messages/Inbox/com.microsoft.__Attachments/pic.png",
                    b"\x89PNG",
                ),
                (
                    "Accounts/ana@example.org/com.microsoft.__Messages/Inbox/Receipts/message_00000.xml",
                    UNNAMED.as_bytes(),
                ),
                (
                    "Local/com.microsoft.__Messages/Sent Items/message_00000.xml",
                    UNNAMED.as_bytes(),
                ),
                (
                    "Accounts/ana@example.org/Contacts/contacts.xml",
                    CONTACTS.as_bytes(),
                ),
                (
                    "Accounts/ana@example.org/Calendar/calendar.xml",
                    CALENDAR.as_bytes(),
                ),
                ("Accounts/ana@example.org/Tasks/tasks.xml", TASKS.as_bytes()),
                ("Categories.xml", b"<categories><category/></categories>"),
            ],
        )
    }

    #[test]
    fn an_olm_archive_is_found_and_read() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-olm-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir)?;
        let file = dir.join("Archive.olm");
        sample_olm(&file)?;
        assert!(is_olm(&file));
        let found = scan_olm(&file)?;
        assert_eq!(found.app, App::OutlookMac);
        assert_eq!(found.name, "Archive");
        let labels: Vec<String> = found.mailboxes.iter().map(FoundMailbox::label).collect();
        let mac = t!("manage-importers-olm-on-my-computer");
        assert_eq!(
            labels,
            [
                "ana@example.org › Inbox".to_owned(),
                "ana@example.org › Inbox › Receipts".to_owned(),
                format!("{mac} › Sent Items"),
            ]
        );
        assert_eq!(found.mailboxes[0].messages, 2);
        assert_eq!(found.mailboxes[2].standard(), Some(Folder::Sent));
        assert_eq!(found.address_books.len(), 1);
        assert_eq!(found.address_books[0].count, 2);
        assert_eq!(found.calendars.len(), 2);
        assert_eq!(found.calendars[0].events, 3);
        assert_eq!(found.calendars[1].tasks, 2);

        // The inbox's own messages, not its subfolder's.
        let mut messages = Vec::new();
        let too_large = read_found(&found.mailboxes[0], &mut |m| {
            messages.push(m);
            Ok(())
        })?;
        assert_eq!(too_large, 0);
        assert_eq!(messages.len(), 2);
        let first = messages[0].as_ref().unwrap();
        let parsed = mailparse::parse_mail(&first.raw)?;
        use mailparse::MailHeaderMap as _;
        let h = &parsed.headers;
        assert_eq!(
            h.get_first_value("Subject").as_deref(),
            Some("Lunch & plans")
        );
        assert_eq!(
            h.get_first_value("Message-ID").as_deref(),
            Some("<abc@example.org>")
        );
        let from = h.get_first_value("From").unwrap();
        assert!(
            from.contains("Ána Lima") && from.contains("<ana@example.org>"),
            "{from}"
        );
        let to = h.get_first_value("To").unwrap();
        assert!(to.contains("bo@example.org"));
        // A line break in an address doesn't make a header of its own.
        assert!(h.get_first_value("Bcc").is_none(), "{to}");
        assert!(
            h.get_first_value("Date")
                .unwrap()
                .contains("5 Apr 2023 10:20:30")
        );
        let status = first.status.unwrap();
        assert!(status.read && !status.flagged);
        let text = String::from_utf8_lossy(&first.raw);
        assert!(text.contains("filename=\"plan.txt\""), "{text}");
        assert!(text.contains("Content-ID: <pic@1>"), "inline by its id");
        assert!(!text.contains("gone.bin"), "nothing out of the archive");
        assert!(text.contains(&{
            use base64::Engine as _;
            base64::engine::general_purpose::STANDARD.encode("the plan")
        }));
        // Without a Message-ID: one made from what it says, the same each time.
        let second = messages[1].as_ref().unwrap();
        let id = |raw: &[u8]| {
            mailparse::parse_headers(raw)
                .unwrap()
                .0
                .get_first_value("Message-ID")
                .unwrap()
        };
        assert!(id(&second.raw).ends_with("@olm.picacho.invalid>"));
        let mut again = Vec::new();
        read_found(&found.mailboxes[0], &mut |m| {
            again.push(m);
            Ok(())
        })?;
        assert_eq!(id(&again[1].as_ref().unwrap().raw), id(&second.raw));
        let s = second.status.unwrap();
        assert!(!s.read && s.flagged);

        let cards = found.address_books[0].cards()?;
        assert_eq!(cards.len(), 1);
        assert_eq!(cards[0].name, "Ana Lima");
        assert_eq!(cards[0].emails, ["ana@example.org"]);
        assert_eq!(cards[0].phones, ["+1 555 0100"]);
        assert_eq!(cards[0].org, "Pinal; Inc");
        assert_eq!(cards[0].birthday, "1990-02-03");

        let (events, left_out) = found.calendars[0].read()?;
        assert_eq!(left_out, 1, "the one without a time");
        let parsed = crate::sync::ical::parse(&events).events;
        assert_eq!(parsed.len(), 2);
        assert!(events.contains("RRULE:FREQ=WEEKLY;BYDAY=MO"));
        assert!(events.contains("DTSTART:20240108T160000Z"));
        assert!(events.contains("DTSTART;VALUE=DATE:20240704"));
        assert!(events.contains("DTEND;VALUE=DATE:20240705"));
        assert!(events.contains("ATTENDEE;CN=Bo:mailto:bo@example.org"));
        let (tasks, _) = found.calendars[1].read()?;
        let todos = crate::sync::ical::parse_tasks(&tasks);
        assert_eq!(todos.len(), 2);
        assert!(tasks.contains("DUE;VALUE=DATE:20240201"));
        assert!(tasks.contains("STATUS:COMPLETED"));
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }

    #[test]
    fn olm_names_and_fields_are_read_alike() {
        assert_eq!(
            message_place("Accounts/a@b/com.microsoft.__Messages/Inbox/Sub/message_1.xml"),
            Some(("Accounts/a@b/", vec!["Inbox", "Sub"], "message_1.xml"))
        );
        assert_eq!(
            message_place(
                "Accounts/a@b/com.microsoft.__Messages/Inbox/com.microsoft.__Attachments/x.xml"
            ),
            None
        );
        assert_eq!(
            message_place("Accounts/a@b/com.microsoft.__Messages/top.xml"),
            None
        );
        assert_eq!(
            root_name(b"<?xml version='1.0'?><!-- c --><contacts>"),
            Some("contacts".into())
        );
        assert_eq!(
            rrule_of("FREQ=DAILY;COUNT=3"),
            Some("FREQ=DAILY;COUNT=3".into())
        );
        assert_eq!(rrule_of("FREQ=DAILY\r\nATTENDEE:x"), None);
        assert_eq!(angle("a@b"), "<a@b>");
        assert_eq!(angle(" <a@b> "), "<a@b>");
        let mut counted: &[u8] = b"<task>x</task><task>";
        assert_eq!(packed::count_in(b"<ta", &mut counted, b"<task>", 1024), 2);
        // Bounded: what's past the bound isn't counted.
        let mut counted: &[u8] = b"<task>x</task><task>";
        assert_eq!(packed::count_in(b"", &mut counted, b"<task>", 8), 1);
    }
}
