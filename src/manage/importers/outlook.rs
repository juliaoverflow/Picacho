//! Outlook: its mail in PST files (Outlook Data Files, read with
//! Microsoft's `outlook-pst`, both the Unicode and the older ANSI kind),
//! and on Windows its accounts in the registry (each mail profile's
//! `9375CFF0413111d3B88A00104B2A6676` key, a subkey per account).
//!
//! A PST message becomes an RFC 5322 message as an Outlook `.msg` file
//! does (`sync::msg::eml_from_mapi`): its properties, recipients and
//! attachments (attached messages without their own attachments). Its
//! folders are told apart by their container class: mail folders are
//! mailboxes (only mail is read from them: `IPM.Note`, meeting requests
//! and reports); calendar and task folders are calendars, and contact
//! folders address books, read as iCalendar and vCard (`items`). Offline
//! caches of Exchange (`.ost`) are not PST files, and are refused.
use super::*;
use crate::sync::msg::{MapiAttachment, MapiMessage, MapiProps};
use outlook_pst::{
    AnsiPstFile, UnicodePstFile,
    ltp::{
        prop_context::PropertyValue,
        table_context::{TableContext, TableRowData},
    },
    messaging::{
        attachment::{AnsiAttachment, Attachment as _, AttachmentData, UnicodeAttachment},
        folder::Folder as PstFolder,
        message::{AnsiMessage, Message as PstMessage, UnicodeMessage},
        store::{AnsiStore, EntryId, Store as PstStore, UnicodeStore},
    },
    ndb::node_id::NodeId,
};
use std::rc::Rc;

#[path = "outlook_items.rs"]
mod items;
pub(crate) use items::mailed;

/// How deep folders are followed.
const MAX_DEPTH: usize = 32;
/// The most folders a PST file is said to have.
const MAX_FOLDERS: usize = 10_000;
/// The most recipients and attachments read for a message.
const MAX_PARTS: usize = 2048;

/// Outlook's PST files in the places it keeps them, and on Windows the
/// accounts of its mail profiles.
pub(super) fn scan() -> Vec<FoundProfile> {
    let mut found = Vec::new();
    for file in default_pst_files() {
        if let Ok(profile) = scan_pst(&file) {
            found.push(profile);
        }
    }
    #[cfg(windows)]
    found.extend(registry::profiles());
    found
}

/// The PST files where Outlook keeps them: `Documents\Outlook Files` and
/// `%LOCALAPPDATA%\Microsoft\Outlook` on Windows.
fn default_pst_files() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(user) = directories::UserDirs::new()
        && let Some(documents) = user.document_dir()
    {
        dirs.push(documents.join("Outlook Files"));
    }
    if let Some(base) = directories::BaseDirs::new() {
        dirs.push(base.data_local_dir().join("Microsoft").join("Outlook"));
    }
    let mut files = Vec::new();
    for dir in dirs {
        let Ok(entries) = crate::sys::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("pst"))
                && path.is_file()
            {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

/// Either kind of PST store, opened.
enum Opened {
    Unicode(Rc<UnicodeStore>),
    Ansi(Rc<AnsiStore>),
}

impl Opened {
    fn open(path: &Path) -> Result<Self> {
        let unicode = UnicodePstFile::open(path)
            .and_then(|f| UnicodeStore::read(Rc::new(f)))
            .map(Self::Unicode);
        match unicode {
            Ok(store) => Ok(store),
            Err(_) => Ok(Self::Ansi(
                AnsiPstFile::open(path)
                    .and_then(|f| AnsiStore::read(Rc::new(f)))
                    .map_err(|e| {
                        anyhow::anyhow!(t!(
                            "manage-importers-pst-unreadable",
                            error = e.to_string()
                        ))
                    })?,
            )),
        }
    }
    fn store(&self) -> Rc<dyn PstStore> {
        match self {
            Self::Unicode(s) => s.clone(),
            Self::Ansi(s) => s.clone(),
        }
    }
    /// The message `entry`, with its recipients and attachments (none read
    /// for one larger than `limit`, which is left out by the caller). Its
    /// size is what is read, counted as it is (its properties and each
    /// attachment): the size it gives for itself (`PR_MESSAGE_SIZE`) is
    /// only a first check, as a file can say anything, and attachments can
    /// all name the same data.
    fn message(&self, entry: &EntryId, limit: usize) -> Result<(MapiMessage, bool)> {
        fn bytes_of(props: &MapiProps) -> usize {
            props.strings.values().map(String::len).sum::<usize>()
                + props.binaries.values().map(Vec::len).sum::<usize>()
        }
        macro_rules! read {
            ($store:expr, $message:ty, $attachment:ty) => {{
                let m = <$message>::read($store.clone(), entry, None)?;
                let props = props_of(m.properties().iter());
                let size = props.fixed.get(&0x0E08).copied().unwrap_or(0);
                if size > limit as u64 {
                    return Ok((MapiMessage::default(), false));
                }
                let mut read = bytes_of(&props);
                if read > limit {
                    return Ok((MapiMessage::default(), false));
                }
                let recipients = rows(m.recipient_table().map(|t| t.as_ref()));
                let mut attachments = Vec::new();
                if let Some(table) = m.attachment_table() {
                    for row in table.rows_matrix().take(MAX_PARTS) {
                        let node = NodeId::from(u32::from(row.id()));
                        let Ok(a) = <$attachment>::read(m.clone(), node, None) else {
                            continue;
                        };
                        let mut props = props_of(a.properties().iter());
                        read = read.saturating_add(bytes_of(&props));
                        if let Some(AttachmentData::Binary(data)) = a.data() {
                            read = read.saturating_add(data.buffer().len());
                        }
                        if read > limit {
                            return Ok((MapiMessage::default(), false));
                        }
                        match a.data() {
                            Some(AttachmentData::Binary(data)) => {
                                props.binaries.insert(0x3701, data.buffer().to_vec());
                                attachments.push(MapiAttachment::Data(props));
                            }
                            Some(AttachmentData::Message(nested)) => {
                                let inner = MapiMessage {
                                    props: props_of(nested.properties().iter()),
                                    recipients: rows(nested.recipient_table().map(|t| t.as_ref())),
                                    attachments: Vec::new(),
                                };
                                read = read.saturating_add(bytes_of(&inner.props));
                                if read > limit {
                                    return Ok((MapiMessage::default(), false));
                                }
                                attachments.push(MapiAttachment::Embedded(props, Box::new(inner)));
                            }
                            None => {}
                        }
                    }
                }
                Ok((
                    MapiMessage {
                        props,
                        recipients,
                        attachments,
                    },
                    true,
                ))
            }};
        }
        match self {
            Self::Unicode(s) => read!(s, UnicodeMessage, UnicodeAttachment),
            Self::Ansi(s) => read!(s, AnsiMessage, AnsiAttachment),
        }
    }
}

/// A calendar, task or contact item: its properties as they are, its
/// recipients (a meeting's attendees), and a contact's picture.
struct Item {
    props: items::ItemProps,
    recipients: Vec<MapiProps>,
    photo: Option<Vec<u8>>,
    /// A repeating appointment's changed occurrences' own items (its
    /// exception attachments), where asked for.
    exceptions: Vec<items::ItemProps>,
}

/// What of an item's attachments is read with it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Attached {
    Nothing,
    /// A contact's picture.
    Photo,
    /// A repeating appointment's changed occurrences.
    Exceptions,
}

impl Opened {
    /// Item `entry`, its properties `wanted` alone; and from its
    /// attachments, a contact's picture (the one marked
    /// `PR_ATTACHMENT_CONTACTPHOTO`; those too large to be one aren't
    /// read) or a repeating appointment's changed occurrences (attached
    /// messages, their properties `wanted` too; files aren't read).
    fn item(&self, entry: &EntryId, wanted: &[u16], attached: Attached) -> Result<Item> {
        macro_rules! read {
            ($store:expr, $message:ty, $attachment:ty) => {{
                let m = <$message>::read($store.clone(), entry, Some(wanted))?;
                let props = items::ItemProps::of(m.properties().iter());
                let recipients = rows(m.recipient_table().map(|t| t.as_ref()));
                let mut picture = None;
                let mut exceptions = Vec::new();
                if attached == Attached::Exceptions
                    && let Some(table) = m.attachment_table()
                {
                    for row in table.rows_matrix().take(items::MAX_EXCEPTIONS) {
                        // Attached messages only (method 5), never files.
                        let columns = row_props(table.as_ref(), row);
                        if columns.fixed.get(&0x3705).is_some_and(|m| *m != 5)
                            || columns.fixed.get(&0x0E20).copied().unwrap_or(0)
                                > 4 * items::MAX_PHOTO as u64
                        {
                            continue;
                        }
                        let node = NodeId::from(u32::from(row.id()));
                        let Ok(a) = <$attachment>::read(m.clone(), node, Some(wanted)) else {
                            continue;
                        };
                        if let Some(AttachmentData::Message(nested)) = a.data() {
                            exceptions.push(items::ItemProps::of(nested.properties().iter()));
                        }
                    }
                }
                if attached == Attached::Photo
                    && let Some(table) = m.attachment_table()
                {
                    for row in table.rows_matrix().take(MAX_PARTS) {
                        // Larger than a picture is kept: not read at all
                        // (the table gives each one's size).
                        let size = row_props(table.as_ref(), row)
                            .fixed
                            .get(&0x0E20)
                            .copied()
                            .unwrap_or(0);
                        if size > 2 * items::MAX_PHOTO as u64 {
                            continue;
                        }
                        let node = NodeId::from(u32::from(row.id()));
                        let Ok(a) = <$attachment>::read(m.clone(), node, None) else {
                            continue;
                        };
                        let flags = props_of(a.properties().iter());
                        if flags.fixed.get(&0x7FFF).copied() != Some(1) {
                            continue;
                        }
                        if let Some(AttachmentData::Binary(data)) = a.data()
                            && data.buffer().len() <= items::MAX_PHOTO
                        {
                            picture = Some(data.buffer().to_vec());
                        }
                        break;
                    }
                }
                Ok(Item {
                    props,
                    recipients,
                    photo: picture,
                    exceptions,
                })
            }};
        }
        match self {
            Self::Unicode(s) => read!(s, UnicodeMessage, UnicodeAttachment),
            Self::Ansi(s) => read!(s, AnsiMessage, AnsiAttachment),
        }
    }
}

/// A property's value kept as `MapiProps` keeps it.
fn put(props: &mut MapiProps, id: u16, value: &PropertyValue) {
    match value {
        PropertyValue::Unicode(v) => {
            props.strings.insert(id, v.to_string());
        }
        PropertyValue::String8(v) => {
            let bytes = v.buffer();
            let text = match std::str::from_utf8(bytes) {
                Ok(t) => t.to_owned(),
                Err(_) => encoding_rs::WINDOWS_1252.decode(bytes).0.into_owned(),
            };
            props
                .strings
                .entry(id)
                .or_insert_with(|| text.trim_end_matches('\0').to_owned());
        }
        PropertyValue::Binary(v) => {
            props.binaries.insert(id, v.buffer().to_vec());
        }
        PropertyValue::Integer16(v) => {
            props.fixed.insert(id, *v as u16 as u64);
        }
        PropertyValue::Integer32(v) => {
            props.fixed.insert(id, *v as u32 as u64);
        }
        PropertyValue::Integer64(v) | PropertyValue::Time(v) | PropertyValue::Currency(v) => {
            props.fixed.insert(id, *v as u64);
        }
        PropertyValue::Boolean(v) => {
            props.fixed.insert(id, u64::from(*v));
        }
        _ => {}
    }
}

fn props_of<'a>(values: impl Iterator<Item = (&'a u16, &'a PropertyValue)>) -> MapiProps {
    let mut props = MapiProps::default();
    for (id, value) in values {
        put(&mut props, *id, value);
    }
    props
}

/// A table's rows (recipients), each as properties.
fn rows(table: Option<&dyn TableContext>) -> Vec<MapiProps> {
    let Some(table) = table else {
        return Vec::new();
    };
    table
        .rows_matrix()
        .take(MAX_PARTS)
        .map(|row| row_props(table, row))
        .collect()
}

fn row_props(table: &dyn TableContext, row: &TableRowData) -> MapiProps {
    let mut props = MapiProps::default();
    let context = table.context();
    let Ok(values) = row.columns(context) else {
        return props;
    };
    for (column, value) in context.columns().iter().zip(values) {
        let Some(value) = value else { continue };
        if let Ok(value) = table.read_column(&value, column.prop_type()) {
            put(&mut props, column.prop_id(), &value);
        }
    }
    props
}

/// A folder of a PST store: its path of names, its message count, what it
/// holds, and it.
type PstFolderAt = (Vec<String>, usize, FolderKind, Rc<dyn PstFolder>);

/// What a PST folder holds, by its container class (`PR_CONTAINER_CLASS`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FolderKind {
    Mail,
    Calendar,
    Tasks,
    Contacts,
    /// Notes, the journal and the like, not imported.
    Other,
}

fn folder_kind(class: &str) -> FolderKind {
    let class = class.trim().to_ascii_lowercase();
    if class.is_empty() || class.starts_with("ipf.note") || class.starts_with("ipf.imap") {
        FolderKind::Mail
    } else if class.starts_with("ipf.appointment") {
        FolderKind::Calendar
    } else if class.starts_with("ipf.task") {
        FolderKind::Tasks
    } else if class.starts_with("ipf.contact") {
        FolderKind::Contacts
    } else if class.starts_with("ipf.stickynote")
        || class.starts_with("ipf.journal")
        || class.starts_with("ipf.configuration")
    {
        FolderKind::Other
    } else {
        FolderKind::Mail
    }
}

/// A folder's subfolders.
fn subfolders(store: &Rc<dyn PstStore>, folder: &dyn PstFolder) -> Vec<Rc<dyn PstFolder>> {
    let Some(table) = folder.hierarchy_table() else {
        return Vec::new();
    };
    table
        .rows_matrix()
        .filter_map(|row| {
            let node = NodeId::from(u32::from(row.id()));
            let entry = store.properties().make_entry_id(node).ok()?;
            store.open_folder(&entry).ok()
        })
        .collect()
}

/// Each folder under `folder` (itself left out): its path of names, its
/// message count and the folder.
fn walk(
    store: &Rc<dyn PstStore>,
    folder: &dyn PstFolder,
    names: &[String],
    depth: usize,
    out: &mut Vec<PstFolderAt>,
) {
    if depth > MAX_DEPTH {
        return;
    }
    for child in subfolders(store, folder) {
        if out.len() >= MAX_FOLDERS {
            return;
        }
        let properties = child.properties();
        let name = properties.display_name().unwrap_or_default();
        let count = properties.content_count().unwrap_or(0).max(0) as usize;
        let class = match properties.get(0x3613) {
            Some(PropertyValue::Unicode(v)) => v.to_string(),
            Some(PropertyValue::String8(v)) => String::from_utf8_lossy(v.buffer()).into_owned(),
            _ => String::new(),
        };
        let mut path = names.to_vec();
        path.push(name);
        out.push((path.clone(), count, folder_kind(&class), child.clone()));
        walk(store, child.as_ref(), &path, depth + 1, out);
    }
}

/// The folders of a PST store from its top of personal folders.
fn folders(opened: &Opened) -> Result<Vec<PstFolderAt>> {
    let store = opened.store();
    let top = store.properties().ipm_sub_tree_entry_id()?;
    let top = store.open_folder(&top)?;
    let mut out = Vec::new();
    walk(&store, top.as_ref(), &[], 0, &mut out);
    Ok(out)
}

/// Runs `read` on a PST file, which comes from anywhere: a panic in reading
/// it (a damaged or crafted file) is an error, not the end of Picacho.
fn guarded<T>(read: impl FnOnce() -> Result<T>) -> Result<T> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(read)).unwrap_or_else(|_| {
        Err(anyhow::anyhow!(t!(
            "manage-importers-pst-unreadable",
            error = "damaged"
        )))
    })
}

/// A PST file's mailboxes.
pub(crate) fn scan_pst(file: &Path) -> Result<FoundProfile> {
    guarded(|| scan_pst_unguarded(file))
}

fn scan_pst_unguarded(file: &Path) -> Result<FoundProfile> {
    let opened = Opened::open(file)?;
    let name = opened
        .store()
        .properties()
        .display_name()
        .ok()
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| file_label(file));
    let mut profile = FoundProfile::new(App::Outlook, name.clone(), file);
    for (path, count, kind, _) in folders(&opened)? {
        if count == 0 {
            continue;
        }
        let mut shown = vec![name.clone()];
        shown.extend(path.iter().cloned());
        match kind {
            FolderKind::Mail => profile.mailboxes.push(FoundMailbox {
                path: shown,
                source: MailSource::Pst {
                    file: file.to_owned(),
                    folder: path,
                },
                messages: count,
                bytes: 0,
            }),
            FolderKind::Calendar | FolderKind::Tasks => profile.calendars.push(FoundCalendar {
                name: shown.join(" › "),
                events: if kind == FolderKind::Calendar {
                    count
                } else {
                    0
                },
                tasks: if kind == FolderKind::Tasks { count } else { 0 },
                source: CalendarSource::Pst {
                    file: file.to_owned(),
                    folder: path,
                },
            }),
            FolderKind::Contacts => profile.address_books.push(FoundBook {
                name: shown.join(" › "),
                count,
                source: BookSource::Pst {
                    file: file.to_owned(),
                    folder: path,
                },
            }),
            FolderKind::Other => {}
        }
    }
    Ok(profile)
}

/// Whether a message of `class` is mail (not a contact, appointment, task
/// or note).
fn is_mail(class: &str) -> bool {
    let class = class.to_ascii_lowercase();
    class.is_empty()
        || class.starts_with("ipm.note")
        || class.starts_with("ipm.schedule.meeting")
        || class.starts_with("report.")
        || class == "ipm"
}

/// What Outlook's properties say of a message's marks: read
/// (`PR_MESSAGE_FLAGS`' read flag), flagged (`PR_FLAG_STATUS` 2), answered
/// (`PR_LAST_VERB_EXECUTED` reply or reply all), a draft (unsent).
fn status_of(props: &MapiProps) -> MboxStatus {
    let flags = props.fixed.get(&0x0E07).copied().unwrap_or(1);
    let verb = props.fixed.get(&0x1081).copied().unwrap_or(0);
    MboxStatus {
        known: true,
        read: flags & 0x1 != 0,
        draft: flags & 0x8 != 0,
        flagged: props.fixed.get(&0x1090).copied() == Some(2),
        answered: matches!(verb, 102 | 103),
        deleted: false,
    }
}

/// Hands each message in the PST file's folder at `path` (its names from
/// the top of personal folders) to `add`, as RFC 5322; one too large or
/// that can't be read as `None`. Returns how many were left out for their
/// size.
pub(crate) fn read_pst_folder(
    file: &Path,
    path: &[String],
    limit: usize,
    add: &mut dyn FnMut(Option<MboxMessage>) -> Result<()>,
) -> Result<usize> {
    guarded(|| read_pst_folder_unguarded(file, path, limit, add))
}

fn read_pst_folder_unguarded(
    file: &Path,
    path: &[String],
    limit: usize,
    add: &mut dyn FnMut(Option<MboxMessage>) -> Result<()>,
) -> Result<usize> {
    let opened = Opened::open(file)?;
    let store = opened.store();
    let folder = folder_at(&opened, path)?;
    let Some(contents) = folder.contents_table() else {
        return Ok(0);
    };
    let mut too_large = 0;
    for row in contents.rows_matrix() {
        let node = NodeId::from(u32::from(row.id()));
        let Ok(entry) = store.properties().make_entry_id(node) else {
            add(None)?;
            continue;
        };
        let message = match opened.message(&entry, limit) {
            Ok((_, false)) => {
                too_large += 1;
                add(None)?;
                continue;
            }
            Ok((message, true)) => message,
            Err(_) => {
                add(None)?;
                continue;
            }
        };
        let class = message
            .props
            .strings
            .get(&0x001A)
            .cloned()
            .unwrap_or_default();
        if !is_mail(&class) {
            continue;
        }
        let received = message
            .props
            .fixed
            .get(&0x0E06)
            .and_then(|ft| filetime_to_unix(*ft));
        let status = status_of(&message.props);
        match crate::sync::msg::eml_from_mapi(&message, limit) {
            Ok(raw) => add(Some(MboxMessage {
                raw,
                received,
                status: Some(status),
            }))?,
            Err(_) => add(None)?,
        }
    }
    Ok(too_large)
}

/// The PST file's folder at `path` (its names from the top of personal
/// folders).
fn folder_at(opened: &Opened, path: &[String]) -> Result<Rc<dyn PstFolder>> {
    folders(opened)?
        .into_iter()
        .find(|(p, _, _, _)| p == path)
        .map(|(_, _, _, f)| f)
        .context(t!("manage-importers-pst-folder-gone"))
}

/// The calendar or task list in the PST file's folder at `path`, as one
/// VCALENDAR, and how many of its items were left out.
pub(crate) fn read_pst_calendar(file: &Path, path: &[String]) -> Result<(String, usize)> {
    guarded(|| {
        let opened = Opened::open(file)?;
        let folder = folder_at(&opened, path)?;
        items::read_calendar(&opened, folder.as_ref())
    })
}

/// The contacts (and distribution lists, as groups) in the PST file's
/// folder at `path`.
pub(crate) fn read_pst_contacts(file: &Path, path: &[String]) -> Result<Vec<Card>> {
    guarded(|| {
        let opened = Opened::open(file)?;
        let folder = folder_at(&opened, path)?;
        items::read_contacts(&opened, folder.as_ref())
    })
}

/// A Windows FILETIME (100-ns ticks since 1601) as seconds since 1970.
fn filetime_to_unix(ft: u64) -> Option<i64> {
    const EPOCH_DIFF_SECS: u64 = 11_644_473_600;
    (ft / 10_000_000)
        .checked_sub(EPOCH_DIFF_SECS)
        .and_then(|s| i64::try_from(s).ok())
}

/// Outlook's mail profiles' accounts, from the registry.
#[cfg(windows)]
mod registry {
    use super::*;
    use windows_registry::CURRENT_USER;

    /// The key each mail profile keeps its accounts under.
    const ACCOUNTS: &str = "9375CFF0413111d3B88A00104B2A6676";

    /// A registry value as text: Outlook writes them as UTF-16 bytes
    /// (REG_BINARY), ended with a NUL; some are REG_SZ.
    fn text(key: &windows_registry::Key, name: &str) -> String {
        if let Ok(s) = key.get_string(name) {
            return s.trim_end_matches('\0').to_owned();
        }
        let Ok(value) = key.get_value(name) else {
            return String::new();
        };
        let bytes: &[u8] = &value;
        let units: Vec<u16> = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .take_while(|&u| u != 0)
            .collect();
        String::from_utf16_lossy(&units)
    }

    fn number(key: &windows_registry::Key, name: &str) -> Option<u32> {
        key.get_u32(name).ok()
    }

    pub(super) fn profiles() -> Vec<FoundProfile> {
        let mut found = Vec::new();
        for version in ["16.0", "15.0"] {
            let path = format!("Software\\Microsoft\\Office\\{version}\\Outlook\\Profiles");
            let Ok(profiles) = CURRENT_USER.open(&path) else {
                continue;
            };
            let Ok(names) = profiles.keys() else {
                continue;
            };
            for name in names {
                let Ok(accounts) = profiles.open(format!("{name}\\{ACCOUNTS}")) else {
                    continue;
                };
                let mut profile = FoundProfile::new(
                    App::Outlook,
                    name.clone(),
                    PathBuf::from(format!("HKCU\\{path}\\{name}")),
                );
                let Ok(subkeys) = accounts.keys() else {
                    continue;
                };
                for sub in subkeys {
                    let Ok(key) = accounts.open(&sub) else {
                        continue;
                    };
                    let email = text(&key, "Email");
                    if !email.contains('@') {
                        continue;
                    }
                    let imap = text(&key, "IMAP Server");
                    let pop = text(&key, "POP3 Server");
                    let (pop3, incoming_host) = if !imap.is_empty() {
                        (false, imap)
                    } else if !pop.is_empty() {
                        (true, pop)
                    } else {
                        // Exchange or Microsoft 365: set up as Outlook.
                        (false, "outlook.office365.com".to_owned())
                    };
                    let ssl = number(&key, if pop3 { "POP3 Use SSL" } else { "IMAP Use SSL" })
                        .unwrap_or(1);
                    let incoming_port = number(&key, if pop3 { "POP3 Port" } else { "IMAP Port" })
                        .and_then(|p| u16::try_from(p).ok())
                        .unwrap_or(match (pop3, ssl) {
                            (true, 1) => 995,
                            (true, _) => 110,
                            (false, 1) => 993,
                            (false, _) => 143,
                        });
                    // 0 none, 1 SSL/TLS, 2 STARTTLS, 3 automatic.
                    let smtp_security = number(&key, "SMTP Secure Connection")
                        .or_else(|| number(&key, "SMTP Use SSL"))
                        .unwrap_or(2);
                    let smtp_port = number(&key, "SMTP Port")
                        .and_then(|p| u16::try_from(p).ok())
                        .unwrap_or(if smtp_security == 1 { 465 } else { 587 });
                    let username = text(&key, if pop3 { "POP3 User" } else { "IMAP User" });
                    profile.accounts.push(FoundAccount {
                        name: text(&key, "Display Name"),
                        pop3,
                        incoming_host,
                        incoming_port,
                        incoming_starttls: ssl != 1,
                        smtp_host: text(&key, "SMTP Server"),
                        smtp_port,
                        smtp_tls: Some(smtp_security == 1),
                        username: if username.eq_ignore_ascii_case(&email) {
                            String::new()
                        } else {
                            username
                        },
                        oauth: false,
                        signature: String::new(),
                        email,
                    });
                }
                if !profile.accounts.is_empty() {
                    found.push(profile);
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlooks_marks_and_classes_are_read() {
        let mut props = MapiProps::default();
        props.fixed.insert(0x0E07, 0x1);
        props.fixed.insert(0x1090, 2);
        props.fixed.insert(0x1081, 102);
        let s = status_of(&props);
        assert!(s.read && s.flagged && s.answered && !s.draft);
        props.fixed.insert(0x0E07, 0x8);
        assert!(status_of(&props).draft && !status_of(&props).read);
        assert!(is_mail("IPM.Note"));
        assert!(is_mail("IPM.Note.SMIME"));
        assert!(is_mail("IPM.Schedule.Meeting.Request"));
        assert!(!is_mail("IPM.Contact"));
        assert!(!is_mail("IPM.Appointment"));
        assert_eq!(filetime_to_unix(116_444_736_000_000_000), Some(0));
    }

    #[test]
    fn a_file_that_isnt_a_pst_is_refused() {
        let dir = crate::sys::temp_dir().join(format!("picacho-pst-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("fake.pst");
        crate::sys::fs::write(&file, b"!BDN not really a store").unwrap();
        assert!(scan_pst(&file).is_err());
        let _ = crate::sys::fs::remove_dir_all(dir);
    }

    /// A MAPI message from a PST reads as mail: its sender, recipients,
    /// subject, text and attachment.
    #[test]
    fn mapi_messages_become_mail() {
        let mut m = MapiMessage::default();
        m.props.strings.insert(0x0037, "Quarterly".into());
        m.props.strings.insert(0x0C1A, "Ana".into());
        m.props.strings.insert(0x0C1F, "ana@example.com".into());
        m.props.strings.insert(0x1000, "Numbers attached.".into());
        let mut to = MapiProps::default();
        to.strings.insert(0x3001, "Bo".into());
        to.strings.insert(0x39FE, "bo@example.com".into());
        to.fixed.insert(0x0C15, 1);
        m.recipients.push(to);
        let mut a = MapiProps::default();
        a.strings.insert(0x3707, "q.csv".into());
        a.binaries.insert(0x3701, b"a,b\n1,2\n".to_vec());
        m.attachments.push(MapiAttachment::Data(a));
        let raw = crate::sync::msg::eml_from_mapi(&m, 1 << 20).unwrap();
        let parsed = mailparse::parse_mail(&raw).unwrap();
        use mailparse::MailHeaderMap as _;
        assert_eq!(
            parsed.headers.get_first_value("Subject").as_deref(),
            Some("Quarterly")
        );
        assert!(
            parsed
                .headers
                .get_first_value("From")
                .unwrap()
                .contains("ana@example.com")
        );
        assert!(
            parsed
                .headers
                .get_first_value("To")
                .unwrap()
                .contains("bo@example.com")
        );
        assert_eq!(parsed.subparts.len(), 2);
        assert!(
            crate::sync::msg::eml_from_mapi(&m, 10).is_err(),
            "too large"
        );
    }
}
