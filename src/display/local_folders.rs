//! Local Folders in the window: mail kept on this computer apart from any
//! account (`manage::backend::local_folders`), in place of the message
//! list and reader (an `AppView`, from the sidebar, a phone's Mailboxes
//! or the command palette).
//!
//! The page lists the tree of folders beside the open folder's messages
//! and a preview of the one focused (opened whole in a window of its own
//! on desktops). Folders are made, renamed, moved, deleted, imported into
//! from files, exported as mbox and shown in the file manager; messages
//! are marked, moved or copied between folders, restored to an account,
//! and deleted for good. From the mail, a message's or a selection's menu
//! copies or moves it into a local folder, and a mailbox's menu archives
//! the whole mailbox (or its older mail) here, removing it from the
//! server once each message is saved when asked (`ArchiveForm`).
//!
//! The preview draws a message's HTML as the reader does (remote content
//! blocked as Settings → Reading says, until allowed for it), and saves its
//! attachments. Deleting moves to Local Folders' Trash; only there, or by
//! emptying it, is mail deleted for good. Files still to follow the
//! database's encryption are converted as a `Job` once the page opens.
//!
//! The work runs off the window's thread through `MailApp::task`; long
//! work (copying from a server, restoring, importing, exporting) is one
//! `Job` at a time, which Stop ends between messages.
//!
//! Once read, the tree is watched (`manage::local_watch`): what another
//! app changes in it (mbsync or offlineimap syncing a Maildir tree chosen
//! as the location, mutt marking mail) is read again while the page shows
//! (`local_watch_tick`). The location menu says whether such an app keeps
//! the tree in sync (`LocalAction::ToggleSynced`).
use super::*;
use crate::manage::backend::local_folders::{
    self as local, Deleted, FolderPath, LocalFolder, LocalMessage, LocalOutcome,
};
use crate::manage::local_watch::TreeWatch;

/// A message row's height; the list draws only the rows in view.
const ROW: f32 = 54.;
/// The folder tree's width beside the messages.
const TREE_WIDTH: f32 = 240.;
/// The preview's width beside the list.
const PREVIEW_WIDTH: f32 = 400.;
/// Below this width (the room beside the sidebar) one pane shows at a time.
const SIDE_BY_SIDE: f32 = 900.;
/// On a tablet, the folder tree stays beside the messages (or the message
/// open from them) down to this width: an iPad upright.
const TABLET_TREE_BESIDE: f32 = 600.;

/// How the page lays out its tree, messages and preview.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Panes {
    /// One at a time: the tree, an open folder's messages, or a message.
    One,
    /// The tree, beside the open folder's messages or, in their place,
    /// the message open from them (a tablet upright).
    TreeBeside,
    /// The tree, the messages and the message open, side by side.
    All,
}

/// The panes for `room` across. A tablet (`touch`) keeps the tree beside
/// the rest down to a narrower width than a desktop window.
pub(super) fn panes(room: f32, touch: bool) -> Panes {
    if room >= SIDE_BY_SIDE {
        Panes::All
    } else if touch && room >= TABLET_TREE_BESIDE {
        Panes::TreeBeside
    } else {
        Panes::One
    }
}
/// The most lines of a message's text the preview shows.
const PREVIEW_LINES: usize = 800;
/// The choices for archiving only older mail, in days (0: all of it).
const OLDER: [u32; 5] = [0, 30, 90, 365, 730];

/// Long work running: what it is, and its stop.
struct Job {
    label: String,
    stop: Arc<AtomicBool>,
}

/// What the preview shows of the focused message (its unique name first).
enum Preview {
    None,
    Loading(String),
    Shown(String, Box<Mail>),
    Failed(String, String),
}

impl Preview {
    fn key(&self) -> Option<&str> {
        match self {
            Self::None => None,
            Self::Loading(k) | Self::Shown(k, _) | Self::Failed(k, _) => Some(k),
        }
    }
}

/// The Archive to Local Folders dialog's choices.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ArchiveForm {
    account: String,
    mailbox: Mailbox,
    /// The folder chosen; `None` for a new one named after the account and
    /// mailbox (`default_target`).
    target: Option<FolderPath>,
    /// Only mail older than this many days; 0 for all.
    days: u32,
    /// Remove each message from the server once it's saved here.
    remove: bool,
}

/// The dialogs of Local Folders.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum LocalModal {
    /// Names a new folder inside `parent` (at the top for `None`); with
    /// `then`, these messages (ids) are copied into it once made, and
    /// removed from their server if it says so.
    NewFolder {
        parent: Option<FolderPath>,
        then: Option<(Vec<String>, bool)>,
    },
    /// Renames a folder.
    Rename(FolderPath),
    /// Archives a mailbox (`LocalView::archive`).
    Archive,
}

/// The page's state.
pub(super) struct LocalView {
    folders: Vec<LocalFolder>,
    /// The folders were read at least once.
    loaded: bool,
    loading: bool,
    generation: u64,
    /// Why the folders couldn't be read (the location gone).
    problem: Option<String>,
    /// Where the tree is, and whether it's a location chosen rather than
    /// the data folder's (read with the folders, off the window's thread).
    root: std::path::PathBuf,
    root_chosen: bool,
    /// Files are still to follow the database's encryption.
    seal_pending: bool,
    /// Another app keeps the tree in sync (`Backend::local_synced`).
    synced: bool,
    /// How its folders are laid out (`Backend::local_layout`).
    layout: local::Layout,
    /// The tree watched for other apps' changes, once read; the root a
    /// watch is being started for; whether the loop looking at it runs.
    watch: Option<Arc<TreeWatch>>,
    watch_starting: Option<std::path::PathBuf>,
    watch_loop: bool,
    /// When the tree was last polled, and whether a poll runs.
    polled: web_time::Instant,
    polling: bool,
    /// The preview's HTML, and whether it's shown (`None`: as Settings →
    /// Reading says) and its remote content allowed (for this message).
    html: Entity<HtmlView>,
    html_choice: Option<bool>,
    remote: bool,
    open: Option<FolderPath>,
    collapsed: HashSet<FolderPath>,
    messages: Vec<LocalMessage>,
    /// What the search keeps: indexes into `messages`.
    shown: Vec<usize>,
    listing: bool,
    list_generation: u64,
    /// Messages picked for acting on together, by unique name.
    picked: HashSet<String>,
    focused: Option<String>,
    preview: Preview,
    job: Option<Job>,
    archive: Option<ArchiveForm>,
    pub(super) search: Entity<InputState>,
    pub(super) name: Entity<InputState>,
    scroll: UniformListScrollHandle,
    tree_scroll: ScrollHandle,
    preview_scroll: ScrollHandle,
}

impl LocalView {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            folders: Vec::new(),
            loaded: false,
            loading: false,
            generation: 0,
            problem: None,
            root: std::path::PathBuf::new(),
            root_chosen: false,
            seal_pending: false,
            synced: false,
            layout: local::Layout::Nested,
            watch: None,
            watch_starting: None,
            watch_loop: false,
            polled: web_time::Instant::now(),
            polling: false,
            html: cx.new(HtmlView::new),
            html_choice: None,
            remote: false,
            open: None,
            collapsed: HashSet::new(),
            messages: Vec::new(),
            shown: Vec::new(),
            listing: false,
            list_generation: 0,
            picked: HashSet::new(),
            focused: None,
            preview: Preview::None,
            job: None,
            archive: None,
            search: input(t!("local-folders-search"), false, window, cx),
            name: input(t!("local-folders-folder-name"), false, window, cx),
            scroll: UniformListScrollHandle::new(),
            tree_scroll: ScrollHandle::new(),
            preview_scroll: ScrollHandle::new(),
        }
    }

    /// The folder `path`, if listed.
    fn folder(&self, path: &FolderPath) -> Option<&LocalFolder> {
        self.folders.iter().find(|f| &f.path == path)
    }

    /// Whether the folder `path` is the Trash or in it.
    fn in_trash(&self, path: &FolderPath) -> bool {
        self.folder(path).is_some_and(|f| f.in_trash)
    }

    /// The preview's HTML events: links open as the reader's do, and a
    /// `#` link's target scrolls into view.
    pub(super) fn subscribe(&self, cx: &mut Context<MailApp>) -> Vec<Subscription> {
        vec![
            cx.subscribe(&self.html, |this, _, link: &HtmlLink, cx| {
                if let HtmlLink::Opened(url) = link {
                    this.open_email_link(url.clone(), cx);
                }
            }),
            cx.subscribe(&self.html, |this, _, reveal: &HtmlReveal, cx| {
                crate::display::html::scroll_to_reveal(&this.local_view.preview_scroll, reveal);
                cx.notify();
            }),
        ]
    }

    /// Whether a folder is hidden by a collapsed folder it's inside.
    fn hidden(&self, path: &FolderPath) -> bool {
        let mut p = path.parent();
        while let Some(parent) = p {
            if self.collapsed.contains(&parent) {
                return true;
            }
            p = parent.parent();
        }
        false
    }
}

/// Attachments chosen from a local message, and all it listed then.
#[derive(Clone, Default)]
pub(super) struct PickedFiles {
    listed: Vec<Attachment>,
    chosen: Vec<Attachment>,
}

/// What Local Folders does.
#[derive(Clone)]
pub(super) enum LocalAction {
    /// Reads the folders and the open folder again.
    Refresh,
    OpenFolder(FolderPath),
    /// Back to the folders (one pane at a time).
    CloseFolder,
    /// Shows or hides the folders inside one.
    Toggle(FolderPath),
    FolderMenu(FolderPath),
    /// Asks for a new folder's name, inside one or at the top.
    NewFolder(Option<FolderPath>),
    Rename(FolderPath),
    /// The name dialog's button.
    SaveName,
    /// Deletes a folder and what it holds: into the Trash, or (confirmed)
    /// for good from there.
    DeleteFolder(FolderPath),
    /// Confirmed: deletes everything in the Trash for good.
    EmptyTrash,
    MoveFolderMenu(FolderPath),
    MoveFolder(FolderPath, Option<FolderPath>),
    /// Adds mail files the person chooses to a folder.
    ImportFiles(FolderPath),
    /// Saves a folder's messages as an mbox file.
    Export(FolderPath),
    /// Shows a folder (or the whole tree) in the file manager.
    Reveal(Option<FolderPath>),
    /// Where the tree is: choose another location, or the default.
    LocationMenu,
    ChooseLocation,
    DefaultLocation,
    /// Says whether another app (mbsync, offlineimap) keeps the chosen
    /// location in sync, or not.
    ToggleSynced,
    /// How the chosen location's folders are laid out.
    SetLayout(local::Layout),
    /// Previews a message (by unique name), or closes the preview.
    Focus(String),
    Unfocus,
    /// Opens a message whole in a window of its own.
    OpenWindow(String),
    /// Saves a message as an `.eml` file, exactly as kept.
    SaveFile(String),
    MessageMenu(String),
    Pick(String),
    PickAll,
    PickNone,
    /// Marks messages: read or not, starred or not.
    Mark(Vec<String>, Option<bool>, Option<bool>),
    /// Deletes messages: into the Trash, or (confirmed) for good from it.
    Delete(Vec<String>),
    /// The preview's HTML shown or not, and its remote content allowed.
    ToggleHtml,
    AllowRemote,
    /// Saves an attachment of the previewed message (its part).
    SaveAttachment(usize),
    /// Asks before deleting (or, with `true`, detaching: each saved where
    /// chosen next) attachments of a message in a folder: one by its part
    /// (as the preview lists it), or all of them.
    AskRemoveAttachments(FolderPath, String, Option<usize>, bool),
    /// Confirmed: takes these attachments (none: all) out of the message's
    /// file, saving each first with `true`.
    RemoveAttachments(FolderPath, String, PickedFiles, bool),
    /// The folders messages can move (or, with `true`, be copied) into.
    TransferMenu(Vec<String>, bool),
    Transfer(Vec<String>, FolderPath, bool),
    /// The accounts messages can go back to (removed from here with `true`).
    RestoreMenu(Vec<String>, bool),
    /// One account's mailboxes they can go back to.
    RestoreAccountMenu(Vec<String>, String, bool),
    Restore(Vec<String>, String, Mailbox, bool),
    /// From the mail: the local folders messages (ids) can be copied into
    /// (moved, with `true`: removed from their server once saved).
    MailMenu(Vec<String>, bool),
    CopyMail(Vec<String>, FolderPath, bool),
    /// A new folder for them first.
    NewFolderFor(Vec<String>, bool),
    /// Opens the Archive to Local Folders dialog for a mailbox.
    ArchiveMailbox(String, Mailbox),
    ArchiveTargetMenu,
    ArchiveTarget(Option<FolderPath>),
    ArchiveDays(u32),
    ArchiveRemove,
    ArchiveStart,
    /// Stops the work running, between messages.
    Stop,
}

/// What a notice says was done.
#[derive(Clone, Copy)]
enum Done {
    Copied,
    Moved,
    Restored,
    Imported,
    Exported,
}

/// `total` with `more` added.
fn merge(total: &mut LocalOutcome, more: LocalOutcome) {
    total.done += more.done;
    total.already += more.already;
    total.skipped += more.skipped;
    total.removed.extend(more.removed);
    total.stopped |= more.stopped;
}

/// A notice of what was done, such as "Copied 12 messages to Archive".
fn outcome_notice(o: &LocalOutcome, done: Done, place: &str) -> String {
    let count = o.done;
    let shown = fmt_count(count);
    let place = place.to_owned();
    let mut text = match done {
        Done::Copied => t!(
            "local-folders-copied-to",
            count = count,
            shown = shown,
            place = place
        ),
        Done::Moved => t!(
            "local-folders-moved-to",
            count = count,
            shown = shown,
            place = place
        ),
        Done::Restored => t!(
            "local-folders-restored-to",
            count = count,
            shown = shown,
            place = place
        ),
        Done::Imported => t!(
            "local-folders-imported-into",
            count = count,
            shown = shown,
            place = place
        ),
        Done::Exported => t!("local-folders-exported", count = count, shown = shown),
    };
    let more = |text: String, more: String| t!("manage-archive-and", notice = text, more = more);
    if o.already > 0 {
        text = more(
            text,
            t!(
                "local-folders-already-kept",
                count = o.already,
                shown = fmt_count(o.already)
            ),
        );
    }
    if o.skipped > 0 {
        text = more(text, t!("manage-archive-skipped", count = o.skipped));
    }
    if o.unlisted > 0 {
        text = more(
            text,
            t!(
                "local-folders-unlisted",
                count = o.unlisted,
                shown = fmt_count(o.unlisted)
            ),
        );
    }
    if o.offline {
        text = more(text, t!("local-folders-offline").to_owned());
    }
    if o.stopped {
        text = more(text, t!("local-folders-stopped").to_owned());
    }
    text
}

/// Whether `text` holds `word` (lowercase), case aside: without copying
/// ASCII text (most senders and subjects), lowercased otherwise.
fn contains_folded(text: &str, word: &str) -> bool {
    if word.is_empty() {
        return true;
    }
    if text.is_ascii() && word.is_ascii() {
        let (text, word) = (text.as_bytes(), word.as_bytes());
        return text.len() >= word.len()
            && text
                .windows(word.len())
                .any(|w| w.eq_ignore_ascii_case(word));
    }
    text.to_lowercase().contains(word)
}

/// A folder name made from any text (an account's address, a mailbox's
/// name): `local::name_from`, or `_` when nothing is left of it.
fn safe_name(text: &str) -> String {
    local::name_from(text).unwrap_or_else(|| "_".to_owned())
}

impl MailApp {
    pub(super) fn local_action(
        &mut self,
        action: LocalAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            LocalAction::Refresh => self.load_local(cx),
            LocalAction::OpenFolder(path) => {
                if self.local_view.open.as_ref() != Some(&path) {
                    self.local_view.open = Some(path);
                    self.local_view.messages.clear();
                    self.local_view.shown.clear();
                    self.local_view.picked.clear();
                    self.local_unfocus(cx);
                    self.local_view
                        .scroll
                        .scroll_to_item(0, ScrollStrategy::Top);
                }
                self.list_local(cx);
            }
            LocalAction::CloseFolder => {
                self.local_view.open = None;
                self.local_view.picked.clear();
                self.local_unfocus(cx);
            }
            LocalAction::Toggle(path) => {
                if !self.local_view.collapsed.remove(&path) {
                    self.local_view.collapsed.insert(path);
                }
            }
            LocalAction::FolderMenu(path) => {
                let entries = self.local_folder_entries(&path);
                self.open_menu_here(entries, w, cx);
                return;
            }
            LocalAction::NewFolder(parent) => {
                self.open_local_name(LocalModal::NewFolder { parent, then: None }, "", w, cx)
            }
            LocalAction::NewFolderFor(ids, remove) => self.open_local_name(
                LocalModal::NewFolder {
                    parent: None,
                    then: Some((ids, remove)),
                },
                "",
                w,
                cx,
            ),
            LocalAction::Rename(path) => {
                let name = path.name().to_owned();
                self.open_local_name(LocalModal::Rename(path), &name, w, cx)
            }
            LocalAction::SaveName => self.save_local_name(w, cx),
            LocalAction::DeleteFolder(path) => self.delete_local_folder(path, cx),
            LocalAction::EmptyTrash => self.empty_local_trash(cx),
            LocalAction::ToggleHtml => {
                let on = self.local_html_on();
                self.local_view.html_choice = Some(!on);
                self.local_show_html(cx);
            }
            LocalAction::AllowRemote => {
                self.local_view.remote = true;
                self.local_show_html(cx);
            }
            LocalAction::SaveAttachment(part) => self.save_local_attachment(part, cx),
            LocalAction::AskRemoveAttachments(folder, unique, part, detach) => {
                self.ask_remove_local_attachments(folder, unique, part, detach, w, cx)
            }
            LocalAction::RemoveAttachments(folder, unique, attachments, detach) => {
                self.remove_local_attachments(folder, unique, attachments, detach, cx)
            }
            LocalAction::MoveFolderMenu(path) => {
                let entries = self.local_move_folder_entries(&path);
                self.open_menu_here(entries, w, cx);
                return;
            }
            LocalAction::MoveFolder(path, into) => self.move_local_folder(path, into, cx),
            LocalAction::ImportFiles(path) => self.import_into_local(path, cx),
            LocalAction::Export(path) => self.export_local(path, cx),
            LocalAction::Reveal(path) => {
                let root = &self.local_view.root;
                if !root.as_os_str().is_empty() {
                    let tree = local::Tree::new(root.clone(), self.local_view.layout);
                    let dir = path.map_or(root.clone(), |p| tree.dir(&p));
                    cx.reveal_path(&dir);
                }
            }
            LocalAction::LocationMenu => {
                let entries = self.local_location_entries();
                self.open_menu_here(entries, w, cx);
                return;
            }
            LocalAction::ChooseLocation => self.choose_local_location(cx),
            LocalAction::DefaultLocation => self.set_local_location(None, cx),
            LocalAction::SetLayout(layout) => {
                self.task(
                    cx,
                    move |b| b.set_local_layout(layout),
                    |this, result, cx| match result {
                        Ok(()) => {
                            this.local_view.open = None;
                            this.local_view.messages.clear();
                            this.local_view.shown.clear();
                            this.local_view.picked.clear();
                            this.local_view.collapsed.clear();
                            this.local_unfocus(cx);
                            this.load_local(cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            LocalAction::ToggleSynced => {
                let on = !self.local_view.synced;
                self.task(
                    cx,
                    move |b| b.set_local_synced(on),
                    move |this, result, cx| match result {
                        Ok(()) => {
                            this.local_view.synced = on;
                            this.notice(
                                if on {
                                    t!("local-folders-synced-on")
                                } else {
                                    t!("local-folders-synced-off")
                                },
                                false,
                                cx,
                            );
                            // Files follow (`local_seal_pending`).
                            this.load_local(cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            LocalAction::Focus(unique) => self.local_focus(unique, cx),
            LocalAction::Unfocus => self.local_unfocus(cx),
            LocalAction::OpenWindow(unique) => self.open_local_window(unique, w, cx),
            LocalAction::SaveFile(unique) => self.save_local_file(unique, cx),
            LocalAction::MessageMenu(unique) => {
                let entries = self.local_message_entries(&unique);
                self.open_menu_here(entries, w, cx);
                return;
            }
            LocalAction::Pick(unique) => {
                if !self.local_view.picked.remove(&unique) {
                    self.local_view.picked.insert(unique);
                }
            }
            LocalAction::PickAll => {
                let all: Vec<String> = self
                    .local_view
                    .shown
                    .iter()
                    .filter_map(|&i| self.local_view.messages.get(i))
                    .map(|m| m.unique.clone())
                    .collect();
                self.local_view.picked.extend(all);
            }
            LocalAction::PickNone => self.local_view.picked.clear(),
            LocalAction::Mark(uniques, read, starred) => {
                self.mark_local(uniques, read, starred, cx)
            }
            LocalAction::Delete(uniques) => self.delete_local_messages(uniques, cx),
            LocalAction::TransferMenu(uniques, keep) => {
                let entries = self.local_transfer_entries(&uniques, keep);
                self.open_menu_here(entries, w, cx);
                return;
            }
            LocalAction::Transfer(uniques, to, keep) => self.transfer_local(uniques, to, keep, cx),
            LocalAction::RestoreMenu(uniques, remove) => {
                let entries = self.local_restore_entries(&uniques, remove);
                self.open_menu_here(entries, w, cx);
                return;
            }
            LocalAction::RestoreAccountMenu(uniques, account, remove) => {
                let entries = self.local_restore_mailbox_entries(&uniques, &account, remove);
                self.open_menu_here(entries, w, cx);
                return;
            }
            LocalAction::Restore(uniques, account, mailbox, remove) => {
                self.restore_from_local(uniques, account, mailbox, remove, cx)
            }
            LocalAction::MailMenu(ids, remove) => {
                let entries = self.local_mail_entries(&ids, remove);
                self.open_menu_here(entries, w, cx);
                return;
            }
            LocalAction::CopyMail(ids, to, remove) => self.copy_mail_to_local(ids, to, remove, cx),
            LocalAction::ArchiveMailbox(account, mailbox) => {
                self.local_view.archive = Some(ArchiveForm {
                    account,
                    mailbox,
                    target: None,
                    days: 0,
                    remove: false,
                });
                self.status.clear();
                self.error = false;
                self.modal = Some(Modal::Local(LocalModal::Archive));
                self.anim += 1;
                // Its menu of folders lists what's there now.
                self.load_local(cx);
            }
            LocalAction::ArchiveTargetMenu => {
                let entries = self.archive_target_entries();
                self.open_menu_here(entries, w, cx);
                return;
            }
            LocalAction::ArchiveTarget(target) => {
                if let Some(form) = &mut self.local_view.archive {
                    form.target = target;
                }
            }
            LocalAction::ArchiveDays(days) => {
                if let Some(form) = &mut self.local_view.archive {
                    form.days = days;
                }
            }
            LocalAction::ArchiveRemove => {
                if let Some(form) = &mut self.local_view.archive {
                    form.remove = !form.remove && archive_can_remove(&form.mailbox);
                }
            }
            LocalAction::ArchiveStart => self.start_archive(w, cx),
            LocalAction::Stop => {
                if let Some(job) = &self.local_view.job {
                    job.stop.store(true, Ordering::Relaxed);
                }
            }
        }
        cx.notify();
    }

    /// Reads the folders again if they were read before (mail was added
    /// to them from elsewhere, an import from another app): what's shown
    /// stays current, and nothing is read for a page never opened.
    pub(super) fn reload_local_if_loaded(&mut self, cx: &mut Context<Self>) {
        if self.local_view.loaded {
            self.load_local(cx);
        }
    }

    /// Reads the folders (and the open folder's messages) again, as the
    /// page opens and after anything changed them.
    pub(super) fn load_local(&mut self, cx: &mut Context<Self>) {
        self.local_view.generation += 1;
        let generation = self.local_view.generation;
        self.local_view.loading = true;
        // What changed so far is read now.
        if let Some(watch) = &self.local_view.watch {
            watch.forget();
        }
        self.task(
            cx,
            |b| {
                let root = (
                    b.local_root(),
                    b.local_root_chosen(),
                    b.local_synced(),
                    b.local_layout(),
                );
                Ok((b.local_folders(), root, b.local_seal_pending()))
            },
            move |this, result, cx| {
                if this.local_view.generation != generation {
                    return;
                }
                let view = &mut this.local_view;
                view.loading = false;
                view.loaded = true;
                let Ok((folders, (root, chosen, synced, layout), pending)) = result else {
                    return;
                };
                view.root = root;
                view.root_chosen = chosen;
                view.synced = synced;
                view.layout = layout;
                view.seal_pending = pending;
                match folders {
                    Ok(folders) => {
                        view.problem = None;
                        view.folders = folders;
                    }
                    Err(e) => {
                        view.problem = Some(format!("{e:#}"));
                        view.folders.clear();
                    }
                }
                let paths: HashSet<&FolderPath> = view.folders.iter().map(|f| &f.path).collect();
                view.collapsed.retain(|p| paths.contains(p));
                if let Some(form) = &mut view.archive
                    && form.target.as_ref().is_some_and(|t| !paths.contains(t))
                {
                    form.target = None;
                }
                let open_kept = view.open.as_ref().map(|o| paths.contains(o));
                if view.seal_pending && view.problem.is_none() {
                    this.convert_local(cx);
                }
                this.local_watch_ensure(cx);
                match open_kept {
                    Some(true) => this.list_local(cx),
                    Some(false) => {
                        this.local_view.open = None;
                        this.local_view.messages.clear();
                        this.local_view.shown.clear();
                        this.local_view.picked.clear();
                        this.local_unfocus(cx);
                    }
                    None => {}
                }
            },
        );
    }

    /// Watches the tree just read (`manage::local_watch`), unless it is
    /// watched already or couldn't be read; a tree no longer the location
    /// stops being watched. The watch starts off the window's thread (the
    /// system's watching walks the tree), and with it the loop looking at
    /// it each second (`local_watch_tick`).
    fn local_watch_ensure(&mut self, cx: &mut Context<Self>) {
        let view = &mut self.local_view;
        let root = view.root.clone();
        if root.as_os_str().is_empty() || view.problem.is_some() {
            view.watch = None;
            view.watch_starting = None;
            return;
        }
        if view.watch.as_ref().is_some_and(|w| w.root() == root)
            || view.watch_starting.as_ref() == Some(&root)
        {
            return;
        }
        view.watch = None;
        view.watch_starting = Some(root.clone());
        let started = cx
            .background_executor()
            .spawn(async move { TreeWatch::start(&root) });
        cx.spawn(async move |this, cx| {
            let watch = started.await;
            let _ = this.update(cx, |this, cx| {
                let view = &mut this.local_view;
                if view.watch_starting.as_deref() != Some(watch.root()) {
                    return;
                }
                view.watch_starting = None;
                view.watch = Some(Arc::new(watch));
                view.polled = web_time::Instant::now();
                if !view.watch_loop {
                    view.watch_loop = true;
                    cx.spawn(async move |this, cx| {
                        loop {
                            cx.background_executor().timer(Duration::from_secs(1)).await;
                            let going = this.update(cx, |this, cx| {
                                if this.retired {
                                    return false;
                                }
                                this.local_watch_tick(cx);
                                true
                            });
                            if !going.unwrap_or(false) {
                                break;
                            }
                        }
                    })
                    .detach();
                }
            });
        })
        .detach();
    }

    /// Reads the folders again once the watched tree changed and settled,
    /// while the page shows and no job writes to it (opening the page
    /// reads them anyway, and a job reads them when it ends); and polls
    /// the tree, off the window's thread, when it's time
    /// (`TreeWatch::poll_every`).
    pub(super) fn local_watch_tick(&mut self, cx: &mut Context<Self>) {
        let Some(watch) = self.local_view.watch.clone() else {
            return;
        };
        if self.app_view != Some(calendar_views::AppView::LocalFolders) {
            return;
        }
        if self.local_view.job.is_none() && !self.local_view.loading && watch.take_settled() {
            self.load_local(cx);
            return;
        }
        if !self.local_view.polling && self.local_view.polled.elapsed() >= watch.poll_every() {
            self.local_view.polling = true;
            self.local_view.polled = web_time::Instant::now();
            let polled = cx.background_executor().spawn(async move { watch.poll() });
            cx.spawn(async move |this, cx| {
                polled.await;
                let _ = this.update(cx, |this, _| this.local_view.polling = false);
            })
            .detach();
        }
    }

    /// Reads the open folder's messages.
    fn list_local(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.local_view.open.clone() else {
            return;
        };
        self.local_view.list_generation += 1;
        let generation = self.local_view.list_generation;
        self.local_view.listing = true;
        self.task(
            cx,
            move |b| b.local_messages(&path),
            move |this, result, cx| {
                if this.local_view.list_generation != generation {
                    return;
                }
                this.local_view.listing = false;
                match result {
                    Ok(messages) => {
                        let view = &mut this.local_view;
                        let present: HashSet<&str> =
                            messages.iter().map(|m| m.unique.as_str()).collect();
                        view.picked.retain(|u| present.contains(u.as_str()));
                        let focus_gone = view
                            .focused
                            .as_ref()
                            .is_some_and(|f| !present.contains(f.as_str()));
                        view.messages = messages;
                        if focus_gone {
                            this.local_unfocus(cx);
                        }
                        this.local_refilter(cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
            },
        );
    }

    /// What the search keeps of the open folder's messages: those whose
    /// sender, recipients, subject or preview hold every word typed.
    pub(super) fn local_refilter(&mut self, cx: &Context<Self>) {
        let query = Self::value(&self.local_view.search, cx);
        let words: Vec<String> = query
            .split_whitespace()
            .take(16)
            .map(|w| w.chars().take(256).collect::<String>().to_lowercase())
            .collect();
        let view = &mut self.local_view;
        view.shown = view
            .messages
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                let s = &m.summary;
                let fields = [&s.sender, &s.from, &s.to, &s.subject, &s.snippet];
                words
                    .iter()
                    .all(|w| fields.iter().any(|f| contains_folded(f, w)))
            })
            .map(|(i, _)| i)
            .collect();
    }

    /// The search's text changed.
    pub(super) fn local_search_changed(&mut self, cx: &mut Context<Self>) {
        self.local_refilter(cx);
        self.local_view
            .scroll
            .scroll_to_item(0, ScrollStrategy::Top);
        cx.notify();
    }

    /// Takes the previewed message's strips no longer shown out of the
    /// window's atlas (`HtmlView::release`), from the window's render.
    pub(super) fn release_local_html(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.local_view
            .html
            .update(cx, |view, _| view.release(window));
    }

    /// Local Folders is left (for mail, or another view): the message
    /// previewed is closed, its document let go rather than kept behind.
    pub(super) fn leave_local_folders(&mut self, cx: &mut Context<Self>) {
        if self.app_view == Some(calendar_views::AppView::LocalFolders) {
            self.local_unfocus(cx);
        }
    }

    /// No message is shown: its document (the HTML view's worker, decoded
    /// images and strips) goes with it.
    pub(super) fn local_unfocus(&mut self, cx: &mut Context<Self>) {
        self.local_view.focused = None;
        self.local_view.preview = Preview::None;
        self.local_view.remote = false;
        self.local_view.html.update(cx, |v, cx| v.clear(cx));
    }

    /// Brings every file to the database's encryption, as a job, unless
    /// other work is running (the next opening of the page tries again).
    fn convert_local(&mut self, cx: &mut Context<Self>) {
        if self.local_view.job.is_some() {
            return;
        }
        let Some(stop) = self.local_job(t!("local-folders-converting").to_owned(), cx) else {
            return;
        };
        self.task(
            cx,
            move |b| b.local_upkeep(usize::MAX, &|| stop.load(Ordering::Relaxed)),
            |this, result, cx| {
                this.local_view.job = None;
                match result {
                    Ok(more) => {
                        this.local_view.seal_pending = more;
                        if !more {
                            this.notice(t!("local-folders-converted"), false, cx);
                        }
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                this.list_local(cx);
            },
        );
    }

    /// Whether the preview shows HTML: as chosen, else as Settings →
    /// Reading says.
    fn local_html_on(&self) -> bool {
        self.local_view
            .html_choice
            .unwrap_or(self.reading_defaults.html)
    }

    /// Hands the previewed message's HTML to its view (or clears it), as
    /// shown now: remote content blocked unless allowed, in the email's
    /// colors.
    fn local_show_html(&mut self, cx: &mut Context<Self>) {
        let options = self.reading_defaults;
        let view = &self.local_view;
        match &view.preview {
            Preview::Shown(_, m) if self.local_html_on() && m.html.is_some() => {
                let source = Rc::new(m.html.clone().unwrap_or_default());
                let inline = m.inline.clone();
                let account = m.account.clone();
                let blocked = options.block_remote && !view.remote;
                let dark = self.email_dark(options);
                let clean = self.clean_links;
                let policy = self.tracker_policy();
                view.html.update(cx, |v, cx| {
                    v.set_tracker_policy(&policy, cx);
                    v.set_content(&source, &inline, &account, blocked, dark, clean, cx)
                });
            }
            _ => view.html.update(cx, |v, cx| v.clear(cx)),
        }
    }

    /// The messages a menu of `unique`'s acts on: the picked ones when it
    /// is one of them, else it alone.
    fn local_targets(&self, unique: &str) -> Vec<String> {
        if self.local_view.picked.contains(unique) {
            let mut picked: Vec<String> = self.local_view.picked.iter().cloned().collect();
            picked.sort();
            picked
        } else {
            vec![unique.to_owned()]
        }
    }

    /// Starts long work, unless some is running already (said so).
    fn local_job(&mut self, label: String, cx: &mut Context<Self>) -> Option<Arc<AtomicBool>> {
        if let Some(job) = &self.local_view.job {
            let busy = t!("local-folders-busy", job = job.label.clone());
            self.notice(busy, true, cx);
            return None;
        }
        let stop = Arc::new(AtomicBool::new(false));
        self.local_view.job = Some(Job {
            label: label.clone(),
            stop: stop.clone(),
        });
        self.notice(label, false, cx);
        Some(stop)
    }

    fn open_local_name(
        &mut self,
        modal: LocalModal,
        text: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.status.clear();
        self.error = false;
        self.modal = Some(Modal::Local(modal));
        self.anim += 1;
        let text = text.to_owned();
        self.local_view.name.update(cx, |s, cx| {
            s.set_text(text, w, cx);
            s.focus(w, cx);
        });
    }

    /// The name dialog's button: makes or renames the folder.
    fn save_local_name(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(Modal::Local(modal)) = self.modal.clone() else {
            return;
        };
        let name = Self::value(&self.local_view.name, cx);
        // Checked here first, so the dialog says what's wrong.
        let name = match local::check_name(&name) {
            Ok(name) => name,
            Err(e) => {
                self.status = format!("{e:#}");
                self.error = true;
                return;
            }
        };
        match modal {
            LocalModal::NewFolder { parent, then } => {
                self.task(
                    cx,
                    move |b| b.create_local_folder(parent.as_ref(), &name),
                    move |this, result, cx| match result {
                        Ok(path) => {
                            this.modal = None;
                            this.status.clear();
                            this.load_local(cx);
                            match then {
                                // Asked first, as from the menu.
                                Some((ids, true)) => {
                                    if let Action::Ask(confirm) = this.ask_move_mail(ids, path) {
                                        this.modal = Some(Modal::Confirm(confirm));
                                    }
                                }
                                Some((ids, false)) => this.copy_mail_to_local(ids, path, false, cx),
                                // The new folder opens on the page.
                                None if this.app_view
                                    == Some(calendar_views::AppView::LocalFolders) =>
                                {
                                    this.local_view.open = Some(path);
                                    this.local_view.messages.clear();
                                    this.local_view.shown.clear();
                                    this.local_view.picked.clear();
                                    this.local_unfocus(cx);
                                }
                                None => {}
                            }
                        }
                        Err(e) => {
                            this.status = format!("{e:#}");
                            this.error = true;
                        }
                    },
                );
            }
            LocalModal::Rename(path) => {
                self.task(
                    cx,
                    move |b| b.rename_local_folder(&path, &name).map(|to| (path, to)),
                    move |this, result, cx| match result {
                        Ok((from, to)) => {
                            this.modal = None;
                            this.status.clear();
                            this.local_followed(&from, Some(&to));
                            this.load_local(cx);
                        }
                        Err(e) => {
                            this.status = format!("{e:#}");
                            this.error = true;
                        }
                    },
                );
            }
            LocalModal::Archive => {}
        }
        self.focus.focus(w, cx);
    }

    /// A folder renamed or moved from `from` to `to` (or deleted, `None`):
    /// the open folder, collapsed folders and the archive's choice follow.
    fn local_followed(&mut self, from: &FolderPath, to: Option<&FolderPath>) {
        let follow = |p: &FolderPath| -> Option<FolderPath> {
            if !p.is_within(from) {
                return Some(p.clone());
            }
            let to = to?;
            let mut parts = to.parts().to_vec();
            parts.extend_from_slice(&p.parts()[from.parts().len()..]);
            FolderPath::new(&parts).ok()
        };
        let view = &mut self.local_view;
        if let Some(open) = view.open.clone() {
            view.open = follow(&open);
            if view.open.is_none() {
                view.messages.clear();
                view.shown.clear();
                view.picked.clear();
                view.focused = None;
                view.preview = Preview::None;
            } else if view.open.as_ref() != Some(&open) {
                // Its messages' folder moved with it.
                let moved = view.open.clone().unwrap_or_default();
                for m in &mut view.messages {
                    m.folder = moved.clone();
                }
            }
        }
        view.collapsed = view.collapsed.iter().filter_map(follow).collect();
        if let Some(form) = &mut view.archive {
            form.target = form.target.as_ref().and_then(follow);
        }
    }

    fn delete_local_folder(&mut self, path: FolderPath, cx: &mut Context<Self>) {
        let label = path.label();
        self.task(
            cx,
            move |b| b.delete_local_folder(&path).map(|done| (path, done)),
            move |this, result, cx| match result {
                Ok((path, (done, moved))) => {
                    this.local_followed(&path, moved.as_ref());
                    let text = match done {
                        Deleted::ToTrash(n) => t!(
                            "local-folders-folder-to-trash",
                            folder = label,
                            count = n,
                            shown = fmt_count(n)
                        ),
                        Deleted::ForGood(n) => t!(
                            "local-folders-deleted-folder",
                            folder = label,
                            count = n,
                            shown = fmt_count(n)
                        ),
                    };
                    this.notice(text, false, cx);
                    this.load_local(cx);
                }
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    fn empty_local_trash(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            |b| Ok((b.empty_local_trash()?, b.local_trash()?)),
            |this, result, cx| match result {
                Ok((n, trash)) => {
                    // The Trash stays; what was in it is gone.
                    let view = &mut this.local_view;
                    if view.open.as_ref().is_some_and(|o| o.is_within(&trash)) {
                        view.open = Some(trash);
                    }
                    this.notice(
                        t!("local-folders-emptied", count = n, shown = fmt_count(n)),
                        false,
                        cx,
                    );
                    this.load_local(cx);
                }
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    fn move_local_folder(
        &mut self,
        path: FolderPath,
        into: Option<FolderPath>,
        cx: &mut Context<Self>,
    ) {
        self.task(
            cx,
            move |b| {
                b.move_local_folder(&path, into.as_ref())
                    .map(|to| (path, to))
            },
            move |this, result, cx| match result {
                Ok((from, to)) => {
                    this.local_followed(&from, Some(&to));
                    this.load_local(cx);
                }
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// Adds mail files the person chooses to a folder.
    fn import_into_local(&mut self, path: FolderPath, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: true,
            multiple: true,
            prompt: Some(t!("ui-import").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(files))) = picker.await else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                let label = path.label();
                let Some(stop) =
                    this.local_job(t!("local-folders-importing", place = label.clone()), cx)
                else {
                    return;
                };
                this.task(
                    cx,
                    move |b| b.import_into_local(&files, &path, &stop),
                    move |this, result, cx| {
                        this.local_view.job = None;
                        match result {
                            Ok(o) => {
                                this.notice(outcome_notice(&o, Done::Imported, &label), false, cx)
                            }
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                        this.load_local(cx);
                    },
                );
            });
        })
        .detach();
    }

    /// Saves a folder's messages to an mbox file the person chooses.
    fn export_local(&mut self, path: FolderPath, cx: &mut Context<Self>) {
        let name = format!("{}.mbox", safe_name(&path.parts().join(" - ")));
        let start = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(std::path::PathBuf::from)
            .filter(|home| home.is_dir())
            .unwrap_or_else(|| self.save_start());
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            let Some(stop) = this.local_job(t!("ui-exporting").to_owned(), cx) else {
                return;
            };
            this.task(
                cx,
                move |b| {
                    let outcome = b.export_local(&path, target.path(), &stop)?;
                    target.commit()?;
                    Ok(outcome)
                },
                move |this, result, cx| {
                    this.local_view.job = None;
                    match result {
                        Ok(o) => this.notice(outcome_notice(&o, Done::Exported, ""), false, cx),
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    }
                },
            );
        });
    }

    /// Keeps the tree in a folder the person chooses.
    fn choose_local_location(&mut self, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(t!("local-folders-choose").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.pop() else {
                return;
            };
            let _ = this.update(cx, |this, cx| this.set_local_location(Some(path), cx));
        })
        .detach();
    }

    fn set_local_location(&mut self, path: Option<std::path::PathBuf>, cx: &mut Context<Self>) {
        self.task(
            cx,
            move |b| b.set_local_root(path.as_deref()),
            |this, result, cx| match result {
                Ok(root) => {
                    this.local_view.open = None;
                    this.local_view.messages.clear();
                    this.local_view.shown.clear();
                    this.local_view.picked.clear();
                    this.local_view.collapsed.clear();
                    this.local_unfocus(cx);
                    this.notice(
                        t!("local-folders-location-set", path = root.display()),
                        false,
                        cx,
                    );
                    this.load_local(cx);
                }
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// Previews a message, reading it whole (and marking it read).
    fn local_focus(&mut self, unique: String, cx: &mut Context<Self>) {
        let Some(folder) = self.local_view.open.clone() else {
            return;
        };
        if self.local_view.preview.key() == Some(unique.as_str()) {
            self.local_view.focused = Some(unique);
            return;
        }
        self.local_view.focused = Some(unique.clone());
        self.local_view.preview = Preview::Loading(unique.clone());
        self.local_view.remote = false;
        self.local_view
            .preview_scroll
            .set_offset(point(px(0.), px(0.)));
        let key = unique.clone();
        let opened = folder.clone();
        self.task(
            cx,
            move |b| b.open_local_message(&folder, &unique),
            move |this, result, cx| {
                if this.local_view.focused.as_deref() != Some(key.as_str()) {
                    return;
                }
                match result {
                    Ok(mail) => {
                        this.local_note_read(&opened, &key);
                        this.local_view.preview = Preview::Shown(key, Box::new(mail));
                    }
                    Err(e) => this.local_view.preview = Preview::Failed(key, format!("{e:#}")),
                }
                this.local_show_html(cx);
            },
        );
    }

    /// A message of `folder` was marked read: its row and its folder's
    /// count follow.
    fn local_note_read(&mut self, folder: &FolderPath, unique: &str) {
        let view = &mut self.local_view;
        if view.open.as_ref() != Some(folder) {
            return;
        }
        if let Some(m) = view
            .messages
            .iter_mut()
            .find(|m| m.unique == unique && !m.read)
        {
            m.read = true;
            if let Some(f) = view.folders.iter_mut().find(|f| &f.path == folder) {
                f.unread = f.unread.saturating_sub(1);
            }
        }
    }

    /// Opens a message whole in a window of its own, as an email file is.
    fn open_local_window(&mut self, unique: String, w: &mut Window, cx: &mut Context<Self>) {
        if self.mobile.on {
            self.local_focus(unique, cx);
            return;
        }
        let Some(folder) = self.local_view.open.clone() else {
            return;
        };
        if let Preview::Shown(key, mail) = &self.local_view.preview
            && *key == unique
        {
            let mail = (**mail).clone();
            self.show_mail_window(mail, w, cx);
            return;
        }
        // Read off the window's thread, then shown in a window of its own.
        let backend = self.backend.clone();
        self.busy += 1;
        cx.spawn_in(w, async move |this, cx| {
            let key = unique.clone();
            let opened = folder.clone();
            let result = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.open_local_message(&folder, &unique)
                    }))
                    .unwrap_or_else(|_| {
                        Err(anyhow::anyhow!(t!(
                            "ui-something-went-wrong-while-doing-this"
                        )))
                    })
                })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.busy = this.busy.saturating_sub(1);
                match result {
                    Ok(mail) => {
                        this.local_note_read(&opened, &key);
                        this.show_mail_window(mail, w, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Saves a message as an `.eml` file the person chooses, named after
    /// its subject.
    fn save_local_file(&mut self, unique: String, cx: &mut Context<Self>) {
        let Some(folder) = self.local_view.open.clone() else {
            return;
        };
        let subject = self
            .local_view
            .messages
            .iter()
            .find(|m| m.unique == unique)
            .map(|m| m.summary.subject.clone())
            .unwrap_or_default();
        let stem: String = subject
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || " -_.@".contains(c) {
                    c
                } else {
                    '_'
                }
            })
            .take(80)
            .collect();
        let stem = stem.trim().trim_matches(['.', '_']).trim();
        let name = format!("{}.eml", if stem.is_empty() { "message" } else { stem });
        let start = self.save_start();
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            this.task(
                cx,
                move |b| {
                    let raw = b.local_source(&folder, &unique)?;
                    crate::sys::fs::write(target.path(), raw)?;
                    target.commit()?;
                    Ok(target.shown())
                },
                |this, result, cx| match result {
                    Ok(shown) => {
                        this.notice(t!("local-folders-saved-file", path = shown), false, cx)
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            );
        });
    }

    fn mark_local(
        &mut self,
        uniques: Vec<String>,
        read: Option<bool>,
        starred: Option<bool>,
        cx: &mut Context<Self>,
    ) {
        let Some(folder) = self.local_view.open.clone() else {
            return;
        };
        // Shown at once; the files follow.
        let chosen: HashSet<&String> = uniques.iter().collect();
        for m in &mut self.local_view.messages {
            if chosen.contains(&m.unique) {
                if let Some(read) = read {
                    m.read = read;
                }
                if let Some(starred) = starred {
                    m.starred = starred;
                }
            }
        }
        let unread = self.local_view.messages.iter().filter(|m| !m.read).count();
        if let Some(f) = self
            .local_view
            .folders
            .iter_mut()
            .find(|f| f.path == folder)
        {
            f.unread = unread;
        }
        if let Preview::Shown(key, mail) = &mut self.local_view.preview
            && chosen.contains(key)
            && let Some(starred) = starred
        {
            mail.starred = starred;
        }
        self.task(
            cx,
            move |b| b.mark_local(&folder, &uniques, read, starred),
            |this, result, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                    this.list_local(cx);
                }
            },
        );
    }

    fn delete_local_messages(&mut self, uniques: Vec<String>, cx: &mut Context<Self>) {
        let Some(folder) = self.local_view.open.clone() else {
            return;
        };
        self.task(
            cx,
            move |b| b.delete_local(&folder, &uniques),
            |this, result, cx| {
                match result {
                    Ok(Deleted::ToTrash(n)) => this.notice(
                        t!("local-folders-to-trash", count = n, shown = fmt_count(n)),
                        false,
                        cx,
                    ),
                    Ok(Deleted::ForGood(n)) => this.notice(
                        t!("local-folders-deleted", count = n, shown = fmt_count(n)),
                        false,
                        cx,
                    ),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                this.load_local(cx);
            },
        );
    }

    /// Saves an attachment of the previewed message where the person
    /// chooses.
    fn save_local_attachment(&mut self, part: usize, cx: &mut Context<Self>) {
        let (Some(folder), Preview::Shown(unique, m)) =
            (self.local_view.open.clone(), &self.local_view.preview)
        else {
            return;
        };
        let Some(a) = m.attachments().iter().find(|a| a.part == part) else {
            return;
        };
        let unique = unique.clone();
        let name: String = a
            .name
            .chars()
            .map(|c| {
                if c.is_control() || "/\\:".contains(c) {
                    '_'
                } else {
                    c
                }
            })
            .collect();
        let start = self.save_start();
        self.ask_save_file(start, name.trim(), cx, move |this, mut target, cx| {
            this.task(
                cx,
                move |b| {
                    let bytes = b.local_attachment(&folder, &unique, part)?;
                    crate::sys::fs::write(target.path(), bytes)?;
                    crate::manage::backend::opened::mark_from_internet(target.path());
                    target.commit()?;
                    Ok(target.shown())
                },
                |this, result, cx| match result {
                    Ok(shown) => {
                        this.notice(t!("local-folders-saved-file", path = shown), false, cx)
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            );
        });
    }

    /// The attachments of a message as its preview lists them, where the
    /// preview shows it; none where it doesn't (all of them, then).
    fn previewed_attachments(&self, folder: &FolderPath, unique: &str) -> Vec<Attachment> {
        match &self.local_view.preview {
            Preview::Shown(key, m)
                if key == unique && self.local_view.open.as_ref() == Some(folder) =>
            {
                m.attachments().to_vec()
            }
            _ => Vec::new(),
        }
    }

    /// Asks before deleting (or detaching) a local message's attachments:
    /// the one at `part`, or all of them.
    fn ask_remove_local_attachments(
        &mut self,
        folder: FolderPath,
        unique: String,
        part: Option<usize>,
        detach: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shown = self.previewed_attachments(&folder, &unique);
        let listed = shown.clone();
        let chosen: Vec<Attachment> = match part {
            Some(part) => match shown.into_iter().find(|a| a.part == part) {
                Some(a) => vec![a],
                None => return,
            },
            None => shown,
        };
        let count = chosen.len();
        let names = attachment_names(&chosen);
        let action = Action::Local(LocalAction::RemoveAttachments(
            folder,
            unique,
            PickedFiles { listed, chosen },
            detach,
        ));
        let ask = if detach {
            Self::ask(
                &t!(
                    "ui-detach-attachments-title",
                    count = count,
                    shown = fmt_count(count)
                ),
                t!("storage-local-detach-body", names = names),
                t!("ui-detach-attachments-button"),
                action,
            )
        } else {
            Self::ask(
                &t!(
                    "ui-delete-attachments-title",
                    count = count,
                    shown = fmt_count(count)
                ),
                t!("storage-local-delete-body", names = names),
                t!("ui-delete-attachments-button"),
                action,
            )
        };
        self.handle(ask, w, cx);
    }

    /// Takes `attachments` (none: all) out of a local message's file, once
    /// asked; detaching asks where they are saved first, a file for one, a
    /// folder for several.
    fn remove_local_attachments(
        &mut self,
        folder: FolderPath,
        unique: String,
        attachments: PickedFiles,
        detach: bool,
        cx: &mut Context<Self>,
    ) {
        if !detach {
            self.run_remove_local_attachments(folder, unique, attachments, None, cx);
            return;
        }
        match attachments.chosen.as_slice() {
            [one] => {
                let name = safe_file_name(&one.name);
                let start = self.save_start();
                self.ask_save_file(start, &name, cx, move |this, target, cx| {
                    let to = DetachDest::File(target);
                    this.run_remove_local_attachments(folder, unique, attachments, Some(to), cx);
                });
            }
            _ => {
                self.ask_save_folder(t!("ui-detach-here").into(), cx, move |this, target, cx| {
                    let to = DetachDest::Folder(target);
                    this.run_remove_local_attachments(folder, unique, attachments, Some(to), cx);
                });
            }
        }
    }

    /// `remove_local_attachments`' work, off the window's thread; the
    /// folder's list and the preview read again after.
    fn run_remove_local_attachments(
        &mut self,
        folder: FolderPath,
        unique: String,
        attachments: PickedFiles,
        to: Option<DetachDest>,
        cx: &mut Context<Self>,
    ) {
        self.notice(t!("ui-removing-attachments"), false, cx);
        let (from, key) = (folder.clone(), unique.clone());
        self.task(
            cx,
            move |b| match to {
                Some(mut dest) => {
                    let target = dest.to();
                    let done = b.detach_local_attachments_then(
                        &folder,
                        &unique,
                        &attachments.listed,
                        &attachments.chosen,
                        &target,
                        &mut |saved| dest.publish(saved),
                    )?;
                    Ok((done, dest.place()))
                }
                None => Ok((
                    b.delete_local_attachments(
                        &folder,
                        &unique,
                        &attachments.listed,
                        &attachments.chosen,
                    )?,
                    String::new(),
                )),
            },
            move |this, result, cx| {
                match result {
                    Ok((done, place)) => {
                        let count = done.names.len();
                        let text = if done.saved.is_empty() {
                            deleted_text(count, done.freed)
                        } else {
                            t!(
                                "ui-attachments-detached",
                                count = count,
                                shown = fmt_count(count),
                                place = place
                            )
                        };
                        let text = if done.unsigned {
                            format!("{text} {}", t!("ui-attachments-signature-removed"))
                        } else {
                            text
                        };
                        this.notice(text, false, cx);
                    }
                    Err(e) => this.notice(
                        t!("ui-couldnt-remove-attachments", e = format!("{e:#}")),
                        true,
                        cx,
                    ),
                }
                // The file as it is now: listed and previewed again.
                if this.local_view.open.as_ref() == Some(&from) {
                    if this.local_view.preview.key() == Some(key.as_str()) {
                        this.local_view.preview = Preview::None;
                        this.local_focus(key, cx);
                    }
                    this.list_local(cx);
                }
                this.storage_changed(cx);
            },
        );
    }

    fn transfer_local(
        &mut self,
        uniques: Vec<String>,
        to: FolderPath,
        keep: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(from) = self.local_view.open.clone() else {
            return;
        };
        let label = to.label();
        self.task(
            cx,
            move |b| b.transfer_local(&from, &uniques, &to, keep),
            move |this, result, cx| {
                match result {
                    Ok(o) => this.notice(
                        outcome_notice(&o, if keep { Done::Copied } else { Done::Moved }, &label),
                        false,
                        cx,
                    ),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                this.load_local(cx);
            },
        );
    }

    fn restore_from_local(
        &mut self,
        uniques: Vec<String>,
        account: String,
        mailbox: Mailbox,
        remove: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(folder) = self.local_view.open.clone() else {
            return;
        };
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        let place = format!(
            "{} › {}",
            a.label(),
            self.local_mailbox_label(&a.id, &mailbox)
        );
        let n = uniques.len();
        let Some(stop) = self.local_job(
            t!(
                "local-folders-restoring",
                count = n,
                shown = fmt_count(n),
                place = place.clone()
            ),
            cx,
        ) else {
            return;
        };
        self.task(
            cx,
            move |b| b.restore_from_local(&folder, &uniques, &a, &mailbox, remove, &stop),
            move |this, result, cx| {
                this.local_view.job = None;
                match result {
                    Ok(o) => this.notice(outcome_notice(&o, Done::Restored, &place), false, cx),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                this.load_local(cx);
                this.reload_cached(cx);
                this.refresh_counts(cx);
            },
        );
    }

    /// The listed messages of `ids`, by account, placeholders aside.
    pub(super) fn mail_by_account(&self, ids: &[String]) -> Vec<(Account, Vec<Mail>)> {
        let chosen: HashSet<&str> = ids.iter().map(String::as_str).collect();
        let mut groups: Vec<(Account, Vec<Mail>)> = Vec::new();
        for m in self
            .messages
            .picked_rows(|m| chosen.contains(&*m.id) && !m.pending())
        {
            let Some(a) = self.account_of(m) else {
                continue;
            };
            match groups.iter_mut().find(|(g, _)| g.id == a.id) {
                Some((_, list)) => list.push(m.clone().into()),
                None => groups.push((a, vec![m.clone().into()])),
            }
        }
        groups
    }

    /// The question before messages leave their server for a local folder.
    fn ask_move_mail(&self, ids: Vec<String>, to: FolderPath) -> Action {
        let n = ids.len();
        Self::ask(
            t!("local-folders-move-title"),
            t!(
                "local-folders-move-body",
                count = n,
                shown = fmt_count(n),
                folder = to.label()
            ),
            t!("local-folders-move-confirm"),
            Action::Local(LocalAction::CopyMail(ids, to, true)),
        )
    }

    /// Copies (or moves) listed messages into a local folder.
    fn copy_mail_to_local(
        &mut self,
        ids: Vec<String>,
        to: FolderPath,
        remove: bool,
        cx: &mut Context<Self>,
    ) {
        if self.wait_for_rows(&ids, cx, {
            let (ids, to) = (ids.clone(), to.clone());
            move |this, cx| this.copy_mail_to_local(ids, to, remove, cx)
        }) {
            return;
        }
        let groups = self.mail_by_account(&ids);
        if groups.is_empty() {
            return;
        }
        let n: usize = groups.iter().map(|(_, m)| m.len()).sum();
        let label = to.label();
        let started = if remove {
            t!(
                "local-folders-moving",
                count = n,
                shown = fmt_count(n),
                place = label.clone()
            )
        } else {
            t!(
                "local-folders-copying",
                count = n,
                shown = fmt_count(n),
                place = label.clone()
            )
        };
        let Some(stop) = self.local_job(started, cx) else {
            return;
        };
        self.task(
            cx,
            move |b| {
                let mut total = LocalOutcome::default();
                for (a, mails) in &groups {
                    if stop.load(Ordering::Relaxed) {
                        total.stopped = true;
                        break;
                    }
                    merge(&mut total, b.copy_to_local(a, mails, &to, remove, &stop)?);
                }
                Ok((total, to))
            },
            move |this, result, cx| {
                this.local_view.job = None;
                match result {
                    Ok((o, to)) => {
                        let done = if remove { Done::Moved } else { Done::Copied };
                        this.notice(outcome_notice(&o, done, &label), false, cx);
                        this.mail_left(&o.removed, cx);
                        if this.local_view.loaded {
                            this.load_local(cx);
                        }
                        let _ = to;
                    }
                    Err(e) => {
                        this.notice(format!("{e:#}"), true, cx);
                        if remove {
                            this.reload_cached(cx);
                            this.refresh_counts(cx);
                        }
                    }
                }
            },
        );
    }

    /// Messages removed from their server once kept here leave the list.
    fn mail_left(&mut self, removed: &[String], cx: &mut Context<Self>) {
        if removed.is_empty() {
            return;
        }
        let gone: HashSet<&str> = removed.iter().map(String::as_str).collect();
        self.selection.retain(|s| !gone.contains(s.as_str()));
        self.messages.retain(|m| !gone.contains(&*m.id));
        if self
            .selected
            .as_ref()
            .is_some_and(|s| gone.contains(s.as_str()))
        {
            self.selected = None;
        }
        self.filter(cx);
        self.reload_cached(cx);
        self.refresh_counts(cx);
    }

    /// The Archive dialog's button: archives the mailbox.
    fn start_archive(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some(form) = self.local_view.archive.clone() else {
            return;
        };
        let Some(a) = self.accounts.iter().find(|a| a.id == form.account).cloned() else {
            return;
        };
        let target = form
            .target
            .clone()
            .or_else(|| self.default_target(&a, &form.mailbox));
        let Some(target) = target else {
            self.status = t!("local-folders-enter-a-name").to_owned();
            self.error = true;
            return;
        };
        let label = target.label();
        let started = if form.remove {
            t!("local-folders-archiving-removing", place = label.clone())
        } else {
            t!("local-folders-archiving", place = label.clone())
        };
        let Some(stop) = self.local_job(started, cx) else {
            return;
        };
        self.modal = None;
        self.local_view.archive = None;
        self.focus.focus(w, cx);
        let before =
            (form.days > 0).then(|| chrono::Utc::now().timestamp() - i64::from(form.days) * 86_400);
        let (mailbox, remove) = (form.mailbox, form.remove);
        let account = a.id.clone();
        self.task(
            cx,
            move |b| b.archive_to_local(&a, &mailbox, &target, before, remove, &stop),
            move |this, result, cx| {
                this.local_view.job = None;
                match result {
                    Ok(o) => {
                        let done = if remove { Done::Moved } else { Done::Copied };
                        this.notice(outcome_notice(&o, done, &label), false, cx);
                        this.mail_left(&o.removed, cx);
                    }
                    Err(e) => {
                        this.notice(format!("{e:#}"), true, cx);
                        if remove {
                            this.reload_cached(cx);
                            this.refresh_counts(cx);
                        }
                    }
                }
                let _ = account;
                this.load_local(cx);
            },
        );
    }

    /// The folder a mailbox is archived into unless another is chosen:
    /// the account's name, then the mailbox's.
    fn default_target(&self, a: &Account, mailbox: &Mailbox) -> Option<FolderPath> {
        let account = if a.email.trim().is_empty() {
            a.label().to_owned()
        } else {
            a.email.clone()
        };
        let mailbox = self.local_mailbox_label(&a.id, mailbox);
        FolderPath::new(&[safe_name(&account), safe_name(&mailbox)]).ok()
    }

    /// A mailbox's name as shown.
    fn local_mailbox_label(&self, account: &str, mailbox: &Mailbox) -> String {
        match mailbox {
            Mailbox::Standard(folder) => folder.label().to_owned(),
            Mailbox::Remote(name) => self.folder_label(account, name),
        }
    }

    // Menus.

    /// The local folders listed for a menu, each indented under its
    /// parent, but those in `except` (and the folders inside them).
    fn local_folder_choices(
        &self,
        except: Option<&FolderPath>,
        within: bool,
        action: impl Fn(&FolderPath) -> Action,
    ) -> Vec<Entry> {
        self.local_view
            .folders
            .iter()
            .filter(|f| match except {
                Some(e) if within => !f.path.is_within(e),
                Some(e) => f.path != *e,
                // Mail from accounts isn't filed into the Trash.
                None => !(within && f.in_trash),
            })
            .map(|f| {
                // Em spaces indent subfolders beneath their parents.
                let label = format!("{}{}", "\u{2003}".repeat(f.path.depth()), f.path.name());
                entry(label, "folder", action(&f.path))
            })
            .collect()
    }

    fn local_folder_entries(&self, path: &FolderPath) -> Vec<Entry> {
        let p = path.clone();
        let folder = self.local_view.folder(path);
        let count = folder.map_or(0, |f| f.count);
        let reveal = (!self.mobile.on).then(|| {
            entry(
                t!("local-folders-show-in-files"),
                "folder-open",
                Action::Local(LocalAction::Reveal(Some(p.clone()))),
            )
        });
        // The Trash: emptied, never renamed, moved or deleted.
        if folder.is_some_and(|f| f.trash) {
            let mut entries: Vec<Entry> = reveal.into_iter().collect();
            entries.push(Entry::Separator);
            entries.push(danger(
                t!("ui-empty-trash"),
                "trash",
                Self::ask(
                    t!("ui-empty-trash-2"),
                    t!("local-folders-empty-trash-body").to_owned(),
                    t!("ui-empty-trash-2"),
                    Action::Local(LocalAction::EmptyTrash),
                ),
            ));
            return entries;
        }
        let mut entries = vec![
            entry(
                t!("local-folders-new-folder-inside"),
                "folder-plus",
                Action::Local(LocalAction::NewFolder(Some(p.clone()))),
            ),
            entry(
                t!("ui-rename"),
                "pencil",
                Action::Local(LocalAction::Rename(p.clone())),
            ),
            entry(
                t!("local-folders-move-folder"),
                "folder-input",
                Action::Local(LocalAction::MoveFolderMenu(p.clone())),
            ),
            Entry::Separator,
            entry(
                t!("ui-import-messages"),
                "upload",
                Action::Local(LocalAction::ImportFiles(p.clone())),
            ),
            entry(
                t!("ui-export-as-mbox"),
                "download",
                Action::Local(LocalAction::Export(p.clone())),
            ),
        ];
        entries.extend(reveal);
        entries.push(Entry::Separator);
        if folder.is_some_and(|f| f.in_trash) {
            entries.push(danger(
                t!("local-folders-delete-folder-for-good"),
                "trash",
                Self::ask(
                    t!("ui-delete-folder-2"),
                    t!(
                        "local-folders-delete-folder-body",
                        folder = path.label(),
                        count = count,
                        shown = fmt_count(count)
                    ),
                    t!("ui-delete-2"),
                    Action::Local(LocalAction::DeleteFolder(p)),
                ),
            ));
        } else {
            entries.push(danger(
                t!("local-folders-folder-to-trash-menu"),
                "trash",
                Action::Local(LocalAction::DeleteFolder(p)),
            ));
        }
        entries
    }

    fn local_move_folder_entries(&self, path: &FolderPath) -> Vec<Entry> {
        let mut entries = Vec::new();
        if path.parent().is_some() {
            entries.push(entry(
                t!("local-folders-to-the-top"),
                "folder-tree",
                Action::Local(LocalAction::MoveFolder(path.clone(), None)),
            ));
        }
        let choices = self.local_folder_choices(Some(path), true, |to| {
            Action::Local(LocalAction::MoveFolder(path.clone(), Some(to.clone())))
        });
        // Not into the folder it's in already.
        let parent = path.parent();
        let choices: Vec<Entry> = choices
            .into_iter()
            .zip(
                self.local_view
                    .folders
                    .iter()
                    .filter(|f| !f.path.is_within(path)),
            )
            .filter(|(_, f)| Some(&f.path) != parent.as_ref())
            .map(|(e, _)| e)
            .collect();
        entries.extend(choices);
        entries
    }

    fn local_location_entries(&self) -> Vec<Entry> {
        let mut entries = vec![
            entry(
                t!("local-folders-new-folder"),
                "folder-plus",
                Action::Local(LocalAction::NewFolder(None)),
            ),
            entry(
                t!("ui-refresh"),
                "refresh",
                Action::Local(LocalAction::Refresh),
            ),
        ];
        if !self.mobile.on {
            entries.push(Entry::Separator);
            entries.push(entry(
                t!("local-folders-show-in-files"),
                "folder-open",
                Action::Local(LocalAction::Reveal(None)),
            ));
            entries.push(entry(
                t!("local-folders-change-location"),
                "hard-drive",
                Action::Local(LocalAction::ChooseLocation),
            ));
            if self.local_view.root_chosen {
                entries.push(entry(
                    t!("local-folders-default-location"),
                    "hard-drive",
                    Action::Local(LocalAction::DefaultLocation),
                ));
                entries.push(checked(
                    t!("local-folders-synced"),
                    self.local_view.synced,
                    Action::Local(LocalAction::ToggleSynced),
                ));
                entries.push(Entry::Separator);
                for layout in local::Layout::ALL {
                    let label = match layout {
                        local::Layout::Nested => t!("local-folders-layout-nested"),
                        local::Layout::MaildirPlus => t!("local-folders-layout-maildir-plus"),
                        local::Layout::Flat => t!("local-folders-layout-flat"),
                    };
                    entries.push(checked(
                        label,
                        self.local_view.layout == layout,
                        Action::Local(LocalAction::SetLayout(layout)),
                    ));
                }
            }
        }
        entries
    }

    fn local_message_entries(&self, unique: &str) -> Vec<Entry> {
        let targets = self.local_targets(unique);
        let n = targets.len();
        let rows: Vec<&LocalMessage> = self
            .local_view
            .messages
            .iter()
            .filter(|m| targets.contains(&m.unique))
            .collect();
        let all_read = rows.iter().all(|m| m.read);
        let all_starred = rows.iter().all(|m| m.starred);
        let act = |a: LocalAction| Action::Local(a);
        let mut entries = Vec::new();
        if n == 1 && !self.mobile.on {
            entries.push(entry(
                t!("ui-open-in-new-window"),
                "popout",
                act(LocalAction::OpenWindow(unique.to_owned())),
            ));
            entries.push(entry(
                t!("local-folders-save-file"),
                "save",
                act(LocalAction::SaveFile(unique.to_owned())),
            ));
            entries.push(Entry::Separator);
        }
        // Its attachments taken out of the file, one message at a time.
        if n == 1
            && let Some(folder) = self.local_view.open.clone()
            && (rows.iter().any(|m| m.summary.attachments)
                || !self.previewed_attachments(&folder, unique).is_empty())
        {
            entries.push(entry(
                t!("ui-detach-attachments"),
                "download",
                act(LocalAction::AskRemoveAttachments(
                    folder.clone(),
                    unique.to_owned(),
                    None,
                    true,
                )),
            ));
            entries.push(entry(
                t!("ui-delete-attachments"),
                "trash",
                act(LocalAction::AskRemoveAttachments(
                    folder,
                    unique.to_owned(),
                    None,
                    false,
                )),
            ));
            entries.push(Entry::Separator);
        }
        entries.extend([
            if all_read {
                entry(
                    t!("ui-mark-as-unread-2"),
                    "mail",
                    act(LocalAction::Mark(targets.clone(), Some(false), None)),
                )
            } else {
                entry(
                    t!("ui-mark-as-read-2"),
                    "mail-open",
                    act(LocalAction::Mark(targets.clone(), Some(true), None)),
                )
            },
            if all_starred {
                entry(
                    t!("ui-unstar-2"),
                    "star",
                    act(LocalAction::Mark(targets.clone(), None, Some(false))),
                )
            } else {
                entry(
                    t!("ui-star-2"),
                    "star",
                    act(LocalAction::Mark(targets.clone(), None, Some(true))),
                )
            },
            Entry::Separator,
        ]);
        if self.local_view.folders.len() > 1 {
            entries.push(entry(
                t!("local-folders-move-to-folder", count = n),
                "folder-input",
                act(LocalAction::TransferMenu(targets.clone(), false)),
            ));
            entries.push(entry(
                t!("local-folders-copy-to-folder", count = n),
                "copy",
                act(LocalAction::TransferMenu(targets.clone(), true)),
            ));
        }
        if !self.accounts.is_empty() {
            entries.push(entry(
                t!("local-folders-copy-to-account", count = n),
                "upload",
                act(LocalAction::RestoreMenu(targets.clone(), false)),
            ));
            entries.push(entry(
                t!("local-folders-move-to-account", count = n),
                "archive-restore",
                act(LocalAction::RestoreMenu(targets.clone(), true)),
            ));
        }
        entries.push(Entry::Separator);
        entries.push(self.local_delete_entry(targets));
        entries
    }

    /// Delete for messages of the open folder: into the Trash, or, asked
    /// first, for good from it.
    fn local_delete_entry(&self, targets: Vec<String>) -> Entry {
        let n = targets.len();
        let binned = self
            .local_view
            .open
            .as_ref()
            .is_some_and(|o| self.local_view.in_trash(o));
        if binned {
            danger(
                t!("ui-delete-permanently-2"),
                "trash",
                self.local_delete_action(targets),
            )
        } else {
            danger(
                t!("local-folders-to-trash-menu", count = n),
                "trash",
                self.local_delete_action(targets),
            )
        }
    }

    /// What Delete does to messages of the open folder: moves them to the
    /// Trash at once; in the Trash, asks before deleting them for good.
    fn local_delete_action(&self, targets: Vec<String>) -> Action {
        let n = targets.len();
        let binned = self
            .local_view
            .open
            .as_ref()
            .is_some_and(|o| self.local_view.in_trash(o));
        if binned {
            Self::ask(
                t!("ui-delete-permanently-3"),
                t!("local-folders-delete-body", count = n, shown = fmt_count(n)),
                t!("ui-delete-2"),
                Action::Local(LocalAction::Delete(targets)),
            )
        } else {
            Action::Local(LocalAction::Delete(targets))
        }
    }

    fn local_transfer_entries(&self, uniques: &[String], keep: bool) -> Vec<Entry> {
        self.local_folder_choices(self.local_view.open.as_ref(), false, |to| {
            Action::Local(LocalAction::Transfer(uniques.to_vec(), to.clone(), keep))
        })
    }

    fn local_restore_entries(&self, uniques: &[String], remove: bool) -> Vec<Entry> {
        self.accounts
            .iter()
            .map(|a| {
                let label = if a.label().is_empty() {
                    a.email.clone()
                } else {
                    format!("{} ({})", a.label(), a.email)
                };
                entry(
                    label,
                    "mail",
                    Action::Local(LocalAction::RestoreAccountMenu(
                        uniques.to_vec(),
                        a.id.clone(),
                        remove,
                    )),
                )
            })
            .collect()
    }

    fn local_restore_mailbox_entries(
        &self,
        uniques: &[String],
        account: &str,
        remove: bool,
    ) -> Vec<Entry> {
        let to = |mailbox: Mailbox| {
            Action::Local(LocalAction::Restore(
                uniques.to_vec(),
                account.to_owned(),
                mailbox,
                remove,
            ))
        };
        let mut entries: Vec<Entry> = [
            (Folder::Inbox, "inbox"),
            (Folder::Archive, "archive"),
            (Folder::Sent, "send"),
        ]
        .into_iter()
        .map(|(f, icon)| entry(f.label(), icon, to(Mailbox::Standard(f))))
        .collect();
        if self.manages_folders(account) {
            let folders = self.ordered_folders(account);
            if !folders.is_empty() {
                entries.push(Entry::Separator);
            }
            entries.extend(folders.iter().map(|f| {
                let label = format!("{}{}", "\u{2003}".repeat(f.depth), f.label);
                entry(label, "folder", to(Mailbox::Remote(f.name.clone())))
            }));
        }
        entries
    }

    /// From the mail: the local folders `ids` can go into.
    fn local_mail_entries(&self, ids: &[String], remove: bool) -> Vec<Entry> {
        let mut entries = self.local_folder_choices(None, true, |to| {
            if remove {
                self.ask_move_mail(ids.to_vec(), to.clone())
            } else {
                Action::Local(LocalAction::CopyMail(ids.to_vec(), to.clone(), false))
            }
        });
        if !entries.is_empty() {
            entries.push(Entry::Separator);
        }
        entries.push(entry(
            t!("local-folders-new-folder"),
            "folder-plus",
            Action::Local(LocalAction::NewFolderFor(ids.to_vec(), remove)),
        ));
        entries
    }

    /// A message's or a selection's entries for Local Folders: Copy to
    /// and Move to Local Folder…, for mail from accounts.
    pub(super) fn local_entries(&self, target: &MoveTarget) -> Vec<Entry> {
        if self.accounts.is_empty() {
            return Vec::new();
        }
        let ids = self.target_ids(target);
        if ids.is_empty() {
            return Vec::new();
        }
        let n = ids.len();
        vec![
            entry(
                t!("local-folders-copy-to-local", count = n),
                "hard-drive-download",
                Action::Local(LocalAction::MailMenu(ids.clone(), false)),
            ),
            entry(
                t!("local-folders-move-to-local", count = n),
                "hard-drive",
                Action::Local(LocalAction::MailMenu(ids, true)),
            ),
        ]
    }

    fn archive_target_entries(&self) -> Vec<Entry> {
        let Some(form) = &self.local_view.archive else {
            return Vec::new();
        };
        let mut entries = Vec::new();
        if let Some(a) = self.accounts.iter().find(|a| a.id == form.account)
            && let Some(default) = self.default_target(a, &form.mailbox)
        {
            entries.push(checked(
                t!("local-folders-new-named", folder = default.label()),
                form.target.is_none(),
                Action::Local(LocalAction::ArchiveTarget(None)),
            ));
        }
        if !self.local_view.folders.is_empty() {
            entries.push(Entry::Separator);
        }
        entries.extend(
            self.local_view
                .folders
                .iter()
                .filter(|f| !f.in_trash)
                .map(|f| {
                    let label = format!("{}{}", "\u{2003}".repeat(f.path.depth()), f.path.name());
                    checked(
                        label,
                        form.target.as_ref() == Some(&f.path),
                        Action::Local(LocalAction::ArchiveTarget(Some(f.path.clone()))),
                    )
                }),
        );
        entries
    }

    // Drawing.

    /// The page, in place of the list and reader.
    pub(super) fn local_folders_page(
        &self,
        corners: Corners<Pixels>,
        mobile: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let view = &self.local_view;
        let tree_beside = || {
            div()
                .w(px(TREE_WIDTH))
                .flex_shrink_0()
                .h_full()
                .border_r_1()
                .border_color(rgb(c.border))
                .child(self.local_tree(cx))
        };
        let body = div().flex().flex_1().min_h_0().min_w_0().map(|d| {
            match self.local_panes(mobile) {
                Panes::All => d
                    .child(tree_beside())
                    .child(self.local_messages_pane(true, cx))
                    .when(view.focused.is_some(), |d| {
                        d.child(
                            div()
                                .w(px(PREVIEW_WIDTH))
                                .flex_shrink_0()
                                .h_full()
                                .border_l_1()
                                .border_color(rgb(c.border))
                                .child(self.local_preview(true, cx)),
                        )
                    }),
                // The message open takes the messages' place, and goes
                // back to them; the folders stay.
                Panes::TreeBeside => d.child(tree_beside()).child(
                    div().flex_1().min_w_0().h_full().flex().flex_col().child(
                        if view.open.is_some() && view.focused.is_some() {
                            self.local_preview(false, cx)
                        } else {
                            self.local_messages_pane(true, cx)
                        },
                    ),
                ),
                Panes::One if view.open.is_none() => d.child(self.local_tree(cx)),
                Panes::One if view.focused.is_some() => d.child(self.local_preview(false, cx)),
                Panes::One => d.child(self.local_messages_pane(false, cx)),
            }
        });
        div()
            .id("local-folders-page")
            .debug_selector(|| "local-folders-page".into())
            .role(Role::Main)
            .aria_label(t!("local-folders-title"))
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(c.surface))
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .when(!mobile, |d| d.child(self.local_title(cx)))
            .when(mobile, |d| d.child(self.local_mobile_tools(cx)))
            .children(self.local_banners(cx))
            .child(body)
            .into_any_element()
    }

    /// The panes here: in the room beside the sidebar on a desktop, the
    /// window's on a tablet, one at a time on a phone (`mobile` is the phone
    /// or tablet's screen).
    fn local_panes(&self, mobile: bool) -> Panes {
        let room = if mobile {
            self.mobile.pane_room
        } else {
            let window = self.window_width.get();
            window - self.layout(window, self.compact.get()).sidebar
        };
        panes(room, mobile)
    }

    /// What Back does in Local Folders on a phone or tablet before leaving
    /// them: a message that took the messages' place goes back to them, and
    /// a folder's messages that took the tree's place go back to the tree.
    pub(super) fn local_folders_back(&self) -> Option<Action> {
        let view = &self.local_view;
        let folder_open = view.open.is_some();
        match self.local_panes(true) {
            Panes::All => None,
            _ if folder_open && view.focused.is_some() => Some(Action::Local(LocalAction::Unfocus)),
            Panes::One if folder_open => Some(Action::Local(LocalAction::CloseFolder)),
            Panes::One | Panes::TreeBeside => None,
        }
    }

    fn local_title(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        div()
            .h(px(57.))
            .flex_shrink_0()
            .px_4()
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(rgb(c.border))
            .child(icon_el("hard-drive", 18., Hue::Teal.ink(c)))
            .child(
                div()
                    .text_size(c.ts(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("local-folders-title")),
            )
            .when(self.local_view.loading, |d| d.child(spinner(13., c.muted)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .child(self.local_view.root.display().to_string()),
            )
            .child(self.button(
                "local-folders-menu",
                t!("local-folders-more"),
                "ellipsis",
                Action::Local(LocalAction::LocationMenu),
                false,
                cx,
            ))
            .child(self.button(
                "local-folders-close",
                t!("calendar-views-back-to-mail"),
                "close",
                Action::Calendar(calendar_views::CalAction::Close),
                false,
                cx,
            ))
    }

    /// A phone's tools above the page: New Folder and the menu.
    fn local_mobile_tools(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        div()
            .flex_shrink_0()
            .px_3()
            .py_2()
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(rgb(c.border))
            .child(self.button(
                "local-folders-new-mobile",
                t!("local-folders-new-folder"),
                "folder-plus",
                Action::Local(LocalAction::NewFolder(None)),
                false,
                cx,
            ))
            .child(div().flex_1())
            .when(self.local_view.loading, |d| d.child(spinner(13., c.muted)))
            .child(self.button(
                "local-folders-menu",
                t!("local-folders-more"),
                "ellipsis",
                Action::Local(LocalAction::LocationMenu),
                false,
                cx,
            ))
    }

    /// The work running, the location's problem, and the database's
    /// encryption not covering the files.
    fn local_banners(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let c = self.colors();
        let view = &self.local_view;
        let banner = |id: &'static str, icon: &'static str, color: u32, text: String| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .flex_shrink_0()
                .px_4()
                .py_2()
                .flex()
                .items_center()
                .gap_2()
                .border_b_1()
                .border_color(rgb(c.border))
                .text_size(c.ts(12.))
                .text_color(rgb(c.text))
                .child(icon_el(icon, 14., color))
                .child(div().flex_1().min_w_0().child(text))
        };
        let mut out = Vec::new();
        if let Some(job) = &view.job {
            out.push(
                banner("local-folders-job", "clock", c.accent, job.label.clone())
                    .child(spinner(13., c.muted))
                    .child(self.button(
                        "local-folders-stop",
                        t!("local-folders-stop"),
                        "",
                        Action::Local(LocalAction::Stop),
                        false,
                        cx,
                    ))
                    .into_any_element(),
            );
        }
        if let Some(problem) = &view.problem {
            out.push(
                banner(
                    "local-folders-problem",
                    "warning",
                    c.danger,
                    problem.clone(),
                )
                .when(!self.mobile.on, |d| {
                    d.child(self.button(
                        "local-folders-relocate",
                        t!("local-folders-change-location"),
                        "",
                        Action::Local(LocalAction::ChooseLocation),
                        false,
                        cx,
                    ))
                })
                .into_any_element(),
            );
        }
        out
    }

    /// The folders, nested, with New Folder above them.
    fn local_tree(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let view = &self.local_view;
        let rows: Vec<AnyElement> = view
            .folders
            .iter()
            .filter(|f| !view.hidden(&f.path))
            .enumerate()
            .map(|(i, f)| self.local_folder_row(i, f, cx))
            .collect();
        let empty = rows.is_empty() && view.loaded && view.problem.is_none();
        div()
            .id("local-folders-tree")
            .debug_selector(|| "local-folders-tree".into())
            .role(Role::Tree)
            .aria_label(t!("local-folders-title"))
            .track_scroll(&view.tree_scroll)
            .size_full()
            .overflow_y_scroll()
            .p_2()
            .flex()
            .flex_col()
            .gap(px(1.))
            .when(!self.mobile.on, |d| {
                d.child(
                    div().pb_2().child(
                        self.button(
                            "local-folders-new",
                            t!("local-folders-new-folder"),
                            "folder-plus",
                            Action::Local(LocalAction::NewFolder(None)),
                            false,
                            cx,
                        )
                        .w_full(),
                    ),
                )
            })
            .children(rows)
            .when(empty, |d| {
                d.child(
                    div()
                        .id("local-folders-empty")
                        .debug_selector(|| "local-folders-empty".into())
                        .p_3()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap_2()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(icon_el("hard-drive", 28., c.border))
                        .child(div().text_center().child(t!("local-folders-none"))),
                )
            })
            .into_any_element()
    }

    fn local_folder_row(&self, index: usize, f: &LocalFolder, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let view = &self.local_view;
        let active = view.open.as_ref() == Some(&f.path);
        let collapsed = view.collapsed.contains(&f.path);
        let (open, menu, toggle) = (f.path.clone(), f.path.clone(), f.path.clone());
        let name = f.path.name().to_owned();
        let spoken = if f.unread > 0 {
            format!("{name}, {}", f.unread)
        } else {
            name.clone()
        };
        div()
            .id(SharedString::from(format!("local-folder-{index}")))
            .debug_selector(move || format!("local-folder-{index}"))
            .role(Role::TreeItem)
            .aria_label(spoken)
            .aria_selected(active)
            .when(f.has_children, |d| d.aria_expanded(!collapsed))
            .focusable()
            .tab_stop(true)
            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
            .h(px(if self.mobile.on { mobile::TOUCH } else { 30. }))
            .pl(px(4. + 14. * f.path.depth() as f32))
            .pr_2()
            .rounded(px(radius_sm()))
            .flex()
            .items_center()
            .gap_1()
            .cursor_pointer()
            .text_size(c.ts(13.))
            .when(active, |d| d.bg(rgb(c.soft)))
            .hover(move |s| s.bg(rgb(if active { c.soft } else { c.bg })))
            .text_color(rgb(if active { c.text } else { c.muted }))
            .child(
                div()
                    .id(SharedString::from(format!("local-folder-toggle-{index}")))
                    .size(px(16.))
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .when(f.has_children, |d| {
                        d.child(icon_el(
                            if collapsed {
                                "chevron-right"
                            } else {
                                "chevron-down"
                            },
                            12.,
                            c.muted,
                        ))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, w, cx| {
                            cx.stop_propagation();
                            this.handle(Action::Local(LocalAction::Toggle(toggle.clone())), w, cx)
                        }))
                    }),
            )
            .child(icon_el(
                if f.trash {
                    "trash"
                } else if active {
                    "folder-open"
                } else {
                    "folder"
                },
                15.,
                if active { c.accent } else { c.muted },
            ))
            .child(div().flex_1().min_w_0().truncate().child(name))
            .when(f.unread > 0, |d| {
                d.child(
                    div()
                        .text_size(c.ts(11.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(c.text))
                        .child(fmt_count(f.unread)),
                )
            })
            .on_click(cx.listener(move |this, _, w, cx| {
                this.handle(Action::Local(LocalAction::OpenFolder(open.clone())), w, cx)
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let entries = this.local_folder_entries(&menu);
                    this.open_menu(e.position, entries, cx)
                }),
            )
            .into_any_element()
    }

    /// The open folder's messages: its name, the search, what's picked
    /// and the list.
    fn local_messages_pane(&self, wide: bool, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let view = &self.local_view;
        let Some(open) = &view.open else {
            return div()
                .id("local-folders-pick-folder")
                .debug_selector(|| "local-folders-pick-folder".into())
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .p_8()
                .text_size(c.ts(13.))
                .text_color(rgb(c.muted))
                .child(icon_el("folder-tree", 28., c.border))
                .child(
                    div()
                        .text_center()
                        .max_w(px(420.))
                        .child(t!("local-folders-intro")),
                )
                .into_any_element();
        };
        let picked = view.picked.len();
        let shown = view.shown.len();
        let folder = open.clone();
        let header = div()
            .flex_shrink_0()
            .px_4()
            .py_3()
            .flex()
            .flex_col()
            .gap_2()
            .border_b_1()
            .border_color(rgb(c.border))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .when(!wide, |d| {
                        d.child(self.button(
                            "local-folders-back",
                            t!("local-folders-all-folders"),
                            "arrow-left",
                            Action::Local(LocalAction::CloseFolder),
                            false,
                            cx,
                        ))
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(open.label()),
                    )
                    .when(view.listing, |d| d.child(spinner(13., c.muted)))
                    .child(self.button(
                        "local-folders-folder-menu",
                        t!("local-folders-folder-actions"),
                        "ellipsis",
                        Action::Local(LocalAction::FolderMenu(folder)),
                        false,
                        cx,
                    )),
            )
            .child(
                div()
                    .id("local-folders-search")
                    .w_full()
                    .max_w(px(480.))
                    .child(field(Input::new(&view.search), c, false)),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .min_h(px(28.))
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .map(|d| {
                        if picked == 0 {
                            return d
                                .child(t!(
                                    "local-folders-count",
                                    count = shown,
                                    shown = fmt_count(shown)
                                ))
                                .when(shown > 0, |d| {
                                    d.child(self.link(
                                        "local-folders-pick-all",
                                        t!("attachments-pick-all"),
                                        Action::Local(LocalAction::PickAll),
                                        cx,
                                    ))
                                });
                        }
                        let mut targets: Vec<String> = view.picked.iter().cloned().collect();
                        targets.sort();
                        let small = |b: Stateful<Div>| b.h(px(28.)).text_size(c.ts(12.));
                        d.child(
                            div()
                                .text_color(rgb(c.text))
                                .font_weight(FontWeight::MEDIUM)
                                .child(t!(
                                    "local-folders-picked",
                                    count = picked,
                                    shown = fmt_count(picked)
                                )),
                        )
                        .when(view.folders.len() > 1, |d| {
                            d.child(small(self.button(
                                "local-folders-move-picked",
                                t!("local-folders-move"),
                                "folder-input",
                                Action::Local(LocalAction::TransferMenu(targets.clone(), false)),
                                false,
                                cx,
                            )))
                        })
                        .when(!self.accounts.is_empty(), |d| {
                            d.child(small(self.button(
                                "local-folders-restore-picked",
                                t!("local-folders-restore"),
                                "archive-restore",
                                Action::Local(LocalAction::RestoreMenu(targets.clone(), true)),
                                false,
                                cx,
                            )))
                        })
                        .child(small(self.button(
                            "local-folders-delete-picked",
                            t!("attachments-delete-picked"),
                            "trash",
                            self.local_delete_action(targets),
                            false,
                            cx,
                        )))
                        .child(self.link(
                            "local-folders-pick-none",
                            t!("attachments-pick-none"),
                            Action::Local(LocalAction::PickNone),
                            cx,
                        ))
                    }),
            );
        let list = if shown == 0 {
            let filtered = !view.messages.is_empty();
            div()
                .id("local-folders-no-messages")
                .debug_selector(|| "local-folders-no-messages".into())
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .p_8()
                .text_size(c.ts(13.))
                .text_color(rgb(c.muted))
                .child(if view.listing {
                    spinner(20., c.muted).into_any_element()
                } else {
                    icon_el("folder", 28., c.border).into_any_element()
                })
                .child(div().text_center().child(if view.listing {
                    t!("attachments-loading")
                } else if filtered {
                    t!("local-folders-none-match")
                } else {
                    t!("local-folders-folder-empty")
                }))
                .into_any_element()
        } else {
            let entity = cx.entity();
            uniform_list("local-message-list", shown, move |range, _, cx| {
                entity.update(cx, |this, cx| {
                    let cx: &Context<Self> = cx;
                    range
                        .filter_map(|i| {
                            let m = this
                                .local_view
                                .messages
                                .get(*this.local_view.shown.get(i)?)?;
                            Some(this.local_message_row(i, m, cx))
                        })
                        .collect::<Vec<_>>()
                })
            })
            .track_scroll(&view.scroll)
            .flex_1()
            .min_h_0()
            .map(|list| panes::scroll_frame(list, &view.scroll))
            .into_any_element()
        };
        div()
            .id("local-folders-messages")
            .debug_selector(|| "local-folders-messages".into())
            .flex_1()
            .min_w_0()
            .h_full()
            .flex()
            .flex_col()
            .child(header)
            .child(list)
            .into_any_element()
    }

    fn local_message_row(&self, index: usize, m: &LocalMessage, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let view = &self.local_view;
        let picked = view.picked.contains(&m.unique);
        let focused = view.focused.as_deref() == Some(m.unique.as_str());
        let s = &m.summary;
        let who = match (s.sender.trim(), s.from.trim()) {
            ("", "") => t!("local-folders-unknown-sender").to_owned(),
            ("", from) => from.to_owned(),
            (sender, _) => sender.to_owned(),
        };
        let subject = if s.subject.trim().is_empty() {
            t!("ui-no-subject").to_owned()
        } else {
            s.subject.clone()
        };
        let (focus, menu, pick) = (m.unique.clone(), m.unique.clone(), m.unique.clone());
        let unread = !m.read;
        div()
            .id(SharedString::from(format!("local-message-{index}")))
            .debug_selector(move || format!("local-message-{index}"))
            .role(Role::Button)
            .aria_label(format!("{who}, {subject}"))
            .h(px(ROW))
            .w_full()
            .px_3()
            .flex()
            .items_center()
            .gap_3()
            .cursor_pointer()
            .bg(rgb(if focused { c.soft } else { c.surface }))
            .hover(move |s| s.bg(rgb(if focused { c.soft } else { c.bg })))
            .when(index > 0, |d| d.border_t_1().border_color(rgb(c.border)))
            .on_click(cx.listener(move |this, e: &ClickEvent, w, cx| {
                let action = if e.click_count() >= 2 {
                    LocalAction::OpenWindow(focus.clone())
                } else {
                    LocalAction::Focus(focus.clone())
                };
                this.handle(Action::Local(action), w, cx)
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let entries = this.local_message_entries(&menu);
                    this.open_menu(e.position, entries, cx)
                }),
            )
            .child(
                div()
                    .id(SharedString::from(format!("local-pick-{index}")))
                    .debug_selector(move || format!("local-pick-{index}"))
                    .role(Role::CheckBox)
                    .aria_label(t!("attachments-pick"))
                    .aria_toggled(if picked {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .size(px(28.))
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius_sm()))
                    .hover(move |s| s.bg(rgb(c.raised)))
                    .child(icon_el(
                        if picked { "square-check" } else { "square" },
                        16.,
                        if picked { c.accent } else { c.muted },
                    ))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, w, cx| {
                        cx.stop_propagation();
                        this.handle(Action::Local(LocalAction::Pick(pick.clone())), w, cx)
                    })),
            )
            .child(
                div()
                    .size(px(8.))
                    .flex_shrink_0()
                    .rounded_full()
                    .when(unread, |d| d.bg(rgb(c.accent))),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(c.ts(13.))
                                    .font_weight(if unread {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(rgb(c.text))
                                    .child(who),
                            )
                            .when(m.starred, |d| {
                                d.child(icon_el("star-filled", 12., c.accent))
                            })
                            .when(s.attachments, |d| {
                                d.child(icon_el("paperclip", 12., c.muted))
                            })
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_size(c.ts(11.5))
                                    .text_color(rgb(c.muted))
                                    .child(date_short(m.date)),
                            ),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(c.ts(12.))
                            .text_color(rgb(if unread { c.text } else { c.muted }))
                            .child(subject),
                    ),
            )
            .into_any_element()
    }

    /// The focused message: its headers, text and attachments' names,
    /// with what can be done with it.
    fn local_preview(&self, wide: bool, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let view = &self.local_view;
        let Some(unique) = view.focused.clone() else {
            return div().into_any_element();
        };
        let act = |a: LocalAction| Action::Local(a);
        let tools = div()
            .flex_shrink_0()
            .px_3()
            .py_2()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(rgb(c.border))
            .child(self.button(
                "local-preview-close",
                if wide {
                    t!("local-folders-close-preview")
                } else {
                    t!("ui-back")
                },
                if wide { "close" } else { "arrow-left" },
                act(LocalAction::Unfocus),
                false,
                cx,
            ))
            .child(div().flex_1())
            .children(self.local_preview_toggles(cx))
            .when(!self.mobile.on, |d| {
                d.child(self.button(
                    "local-preview-open",
                    t!("ui-open-in-new-window"),
                    "popout",
                    act(LocalAction::OpenWindow(unique.clone())),
                    false,
                    cx,
                ))
            })
            .child(self.button(
                "local-preview-more",
                t!("local-folders-message-actions"),
                "ellipsis",
                act(LocalAction::MessageMenu(unique.clone())),
                false,
                cx,
            ));
        let body: AnyElement = match &view.preview {
            Preview::None | Preview::Loading(_) => div()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .py_8()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(spinner(18., c.muted))
                .child(t!("attachments-loading"))
                .into_any_element(),
            Preview::Failed(_, why) => div()
                .p_4()
                .text_size(c.ts(12.))
                .text_color(rgb(c.danger))
                .child(why.clone())
                .into_any_element(),
            Preview::Shown(_, m) => self.local_mail_view(m, cx),
        };
        div()
            .id("local-preview")
            .debug_selector(|| "local-preview".into())
            .size_full()
            .flex()
            .flex_col()
            .child(tools)
            .child(
                div()
                    .id("local-preview-scroll")
                    .track_scroll(&view.preview_scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_4()
                    .child(body),
            )
            .into_any_element()
    }

    /// The preview's HTML and remote content buttons, for a message with
    /// HTML.
    fn local_preview_toggles(&self, cx: &Context<Self>) -> Vec<AnyElement> {
        let Preview::Shown(_, m) = &self.local_view.preview else {
            return Vec::new();
        };
        if m.html.is_none() {
            return Vec::new();
        }
        let on = self.local_html_on();
        let mut out = vec![
            self.button(
                "local-preview-html",
                if on {
                    t!("local-folders-plain-text")
                } else {
                    t!("local-folders-show-html")
                },
                if on { "text" } else { "formatted" },
                Action::Local(LocalAction::ToggleHtml),
                false,
                cx,
            )
            .into_any_element(),
        ];
        if on && self.reading_defaults.block_remote && !self.local_view.remote {
            out.push(
                self.button(
                    "local-preview-remote",
                    t!("local-folders-load-remote"),
                    "image",
                    Action::Local(LocalAction::AllowRemote),
                    false,
                    cx,
                )
                .into_any_element(),
            );
        }
        out
    }

    fn local_mail_view(&self, m: &Mail, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let line = |label: &'static str, value: String| {
            div()
                .flex()
                .gap_2()
                .text_size(c.ts(12.))
                .child(
                    div()
                        .w(px(52.))
                        .flex_shrink_0()
                        .text_color(rgb(c.muted))
                        .child(label),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_color(rgb(c.text))
                        .child(value),
                )
        };
        let from = if m.sender.trim().is_empty() || m.sender == m.from {
            m.from.to_string()
        } else {
            format!("{} <{}>", m.sender, m.from)
        };
        let text = match (m.body.as_ref(), m.html.as_ref()) {
            (Some(body), _) if !body.trim().is_empty() => body.clone(),
            (_, Some(html)) => crate::sync::mime::html_to_text(html),
            _ => String::new(),
        };
        let subject = if m.subject.trim().is_empty() {
            t!("ui-no-subject").to_owned()
        } else {
            m.subject.clone()
        };
        // The folder and file of the message shown, for taking its
        // attachments out.
        let place = match (&self.local_view.open, self.local_view.preview.key()) {
            (Some(folder), Some(unique)) if m.id == local::mail_id(folder, unique) => {
                Some((folder.clone(), unique.to_owned()))
            }
            _ => None,
        };
        div()
            .id("local-preview-mail")
            .debug_selector(|| "local-preview-mail".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_size(c.ts(16.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(subject),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(line(t!("local-folders-from"), from))
                    .when(!m.to.trim().is_empty(), |d| {
                        d.child(line(t!("local-folders-to"), m.to.to_string()))
                    })
                    .when(!m.cc().trim().is_empty(), |d| {
                        d.child(line(t!("local-folders-cc"), m.cc().to_owned()))
                    })
                    .child(line(t!("local-folders-date"), date_full(m.date))),
            )
            .when(!m.attachments().is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1()
                        .children(m.attachments().iter().map(|a| {
                            let part = a.part;
                            let label = format!("{} · {}", a.name, human_size(a.size as u64));
                            // Detach and Delete, for the message previewed.
                            let remove = |detach: bool| {
                                let (folder, unique) = place.clone()?;
                                let (key, icon, words) = if detach {
                                    ("detach", "download", t!("ui-detach-attachments"))
                                } else {
                                    ("delete", "trash", t!("ui-delete-attachments"))
                                };
                                let action = Action::Local(LocalAction::AskRemoveAttachments(
                                    folder,
                                    unique,
                                    Some(part),
                                    detach,
                                ));
                                Some(
                                    div()
                                        .id(SharedString::from(format!(
                                            "local-attachment-{key}-{part}"
                                        )))
                                        .debug_selector(move || {
                                            format!("local-attachment-{key}-{part}")
                                        })
                                        .role(Role::Button)
                                        .aria_label(format!("{words} {}", a.name))
                                        .p_1()
                                        .rounded(px(radius_sm()))
                                        .cursor_pointer()
                                        .hover(move |s| s.bg(rgb(c.soft)))
                                        .child(icon_el(icon, 12., c.muted))
                                        .on_click(cx.listener(move |this, _, w, cx| {
                                            this.handle(action.clone(), w, cx)
                                        })),
                                )
                            };
                            let chip = div()
                                .id(SharedString::from(format!("local-attachment-{part}")))
                                .debug_selector(move || format!("local-attachment-{part}"))
                                .role(Role::Button)
                                .aria_label(t!(
                                    "local-folders-save-attachment",
                                    name = a.name.clone()
                                ))
                                .px_2()
                                .py_1()
                                .flex()
                                .items_center()
                                .gap_1()
                                .rounded(px(radius_sm()))
                                .bg(rgb(c.raised))
                                .cursor_pointer()
                                .hover(move |s| s.bg(rgb(c.soft)))
                                .text_size(c.ts(11.5))
                                .child(icon_el("paperclip", 12., c.muted))
                                .child(label)
                                .child(icon_el("download", 12., c.muted))
                                .on_click(cx.listener(move |this, _, w, cx| {
                                    this.handle(
                                        Action::Local(LocalAction::SaveAttachment(part)),
                                        w,
                                        cx,
                                    )
                                }));
                            div()
                                .flex()
                                .items_center()
                                .gap(px(2.))
                                .child(chip)
                                .children(remove(true))
                                .children(remove(false))
                        })),
                )
            })
            .child(if self.local_html_on() && m.html.is_some() {
                div()
                    .id("local-preview-html-body")
                    .debug_selector(|| "local-preview-html-body".into())
                    .pt_2()
                    .border_t_1()
                    .border_color(rgb(c.border))
                    .child(self.local_view.html.clone())
                    .into_any_element()
            } else {
                div()
                    .id("local-preview-text")
                    .debug_selector(|| "local-preview-text".into())
                    .pt_2()
                    .border_t_1()
                    .border_color(rgb(c.border))
                    .text_size(c.ts(13.))
                    .line_height(relative(1.5))
                    .whitespace_normal()
                    .children(
                        text.lines()
                            .take(PREVIEW_LINES)
                            .map(|l| div().min_h(px(8.)).child(l.to_owned()))
                            .collect::<Vec<_>>(),
                    )
                    .into_any_element()
            })
            .into_any_element()
    }

    // Dialogs.

    pub(super) fn local_modal_title(&self, modal: &LocalModal) -> &'static str {
        match modal {
            LocalModal::NewFolder { .. } => t!("local-folders-new-folder-title"),
            LocalModal::Rename(_) => t!("local-folders-rename-title"),
            LocalModal::Archive => t!("local-folders-archive-title"),
        }
    }

    pub(super) fn local_modal(&self, modal: &LocalModal, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let name_field = || {
            div()
                .id("local-folder-name")
                .debug_selector(|| "local-folder-name".into())
                .child(
                    field(Input::new(&self.local_view.name), c, false)
                        .h(px(if self.mobile.on { mobile::TOUCH } else { 39. }))
                        .text_size(c.ts(13.)),
                )
        };
        let caption = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        match modal {
            LocalModal::NewFolder { parent, then } => {
                let text = match (parent, then) {
                    (_, Some((ids, _))) => t!(
                        "local-folders-new-for-messages",
                        count = ids.len(),
                        shown = fmt_count(ids.len())
                    ),
                    (Some(p), None) => t!("local-folders-new-inside", folder = p.label()),
                    (None, None) => t!("local-folders-new-at-top").to_owned(),
                };
                div()
                    .id("local-new-folder")
                    .debug_selector(|| "local-new-folder".into())
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(caption(text))
                    .child(name_field())
                    .into_any_element()
            }
            LocalModal::Rename(path) => div()
                .id("local-rename-folder")
                .debug_selector(|| "local-rename-folder".into())
                .flex()
                .flex_col()
                .gap_3()
                .child(caption(t!(
                    "local-folders-rename-caption",
                    folder = path.label()
                )))
                .child(name_field())
                .into_any_element(),
            LocalModal::Archive => self.archive_form(cx),
        }
    }

    fn archive_form(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some(form) = &self.local_view.archive else {
            return div().into_any_element();
        };
        let Some(a) = self.accounts.iter().find(|a| a.id == form.account) else {
            return div().into_any_element();
        };
        let mailbox = self.local_mailbox_label(&a.id, &form.mailbox);
        let target = match &form.target {
            Some(t) => t.label(),
            None => self
                .default_target(a, &form.mailbox)
                .map(|t| t!("local-folders-new-named", folder = t.label()))
                .unwrap_or_default(),
        };
        let heading = |text: &'static str| {
            div()
                .text_size(c.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(c.text))
                .child(text)
        };
        let chip = |days: u32| {
            let on = form.days == days;
            let label = if days == 0 {
                t!("local-folders-all-mail").to_owned()
            } else {
                t!("local-folders-older-than", days = days)
            };
            let id = format!("local-archive-days-{days}");
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id.clone())
                .role(Role::RadioButton)
                .aria_label(label.clone())
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .h(px(if self.mobile.on { mobile::TOUCH } else { 28. }))
                .px_3()
                .flex()
                .items_center()
                .rounded_full()
                .cursor_pointer()
                .text_size(c.ts(12.))
                .bg(rgb(if on { c.soft } else { c.surface }))
                .text_color(rgb(if on { c.text } else { c.muted }))
                .border_1()
                .border_color(rgb(if on { c.soft } else { c.border }))
                .hover(move |s| s.bg(rgb(if on { c.soft } else { c.raised })))
                .child(label)
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Local(LocalAction::ArchiveDays(days)), w, cx)
                }))
        };
        div()
            .id("local-archive")
            .debug_selector(|| "local-archive".into())
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .text_size(c.ts(13.))
                    .line_height(relative(1.45))
                    .child(t!(
                        "local-folders-archive-intro",
                        mailbox = mailbox,
                        account = a.email.clone()
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(heading(t!("local-folders-into")))
                    .child(
                        div()
                            .id("local-archive-target")
                            .debug_selector(|| "local-archive-target".into())
                            .role(Role::Button)
                            .aria_label(target.clone())
                            .h(px(if self.mobile.on { mobile::TOUCH } else { 32. }))
                            .px_3()
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(px(radius_sm()))
                            .border_1()
                            .border_color(rgb(c.border))
                            .cursor_pointer()
                            .text_size(c.ts(12.5))
                            .hover(move |s| s.bg(rgb(c.raised)))
                            .child(icon_el("folder", 14., c.muted))
                            .child(div().flex_1().min_w_0().truncate().child(target))
                            .child(icon_el("chevrons-up-down", 13., c.muted))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.handle(Action::Local(LocalAction::ArchiveTargetMenu), w, cx)
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(heading(t!("local-folders-which")))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_1()
                            .children(OLDER.into_iter().map(chip)),
                    ),
            )
            .when(archive_can_remove(&form.mailbox), |d| {
                d.child(
                    self.toggle_row(
                        t!("local-folders-remove-from-server"),
                        t!("local-folders-remove-caption"),
                        self.switch(
                            "local-archive-remove".into(),
                            form.remove,
                            Action::Local(LocalAction::ArchiveRemove),
                            cx,
                        )
                        .debug_selector(|| "local-archive-remove".into()),
                    ),
                )
            })
            .child(
                div()
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .child(t!("local-folders-archive-whole")),
            )
            .into_any_element()
    }

    /// The dialog's buttons.
    pub(super) fn local_modal_footer(
        &self,
        footer: Div,
        modal: &LocalModal,
        cx: &Context<Self>,
    ) -> Div {
        let footer = footer.child(div().flex_1()).child(self.button(
            "local-modal-cancel",
            t!("ui-cancel"),
            "",
            Action::Close,
            false,
            cx,
        ));
        match modal {
            LocalModal::NewFolder { .. } => footer.child(self.button(
                "local-modal-save",
                t!("local-folders-create"),
                "",
                Action::Local(LocalAction::SaveName),
                true,
                cx,
            )),
            LocalModal::Rename(_) => footer.child(self.button(
                "local-modal-save",
                t!("ui-rename"),
                "",
                Action::Local(LocalAction::SaveName),
                true,
                cx,
            )),
            LocalModal::Archive => {
                let remove = self.local_view.archive.as_ref().is_some_and(|f| f.remove);
                if remove {
                    footer.child(self.danger_button(
                        "local-archive-start",
                        t!("local-folders-archive-and-remove"),
                        "",
                        Action::Local(LocalAction::ArchiveStart),
                        cx,
                    ))
                } else {
                    footer.child(self.button(
                        "local-archive-start",
                        t!("local-folders-archive"),
                        "hard-drive-download",
                        Action::Local(LocalAction::ArchiveStart),
                        true,
                        cx,
                    ))
                }
            }
        }
    }
}

/// Whether a mailbox's archived mail may be removed from its server: not
/// from mailboxes made of others (Starred, All Mail), nor Drafts.
fn archive_can_remove(mailbox: &Mailbox) -> bool {
    !mailbox.folder().is_virtual() && mailbox.folder() != Folder::Drafts
}

#[cfg(test)]
#[path = "local_folders_tests.rs"]
mod view_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn names_made_from_any_text_are_usable() {
        assert_eq!(safe_name("ana@example.org"), "ana@example.org");
        assert_eq!(safe_name("INBOX/Receipts: 2024"), "INBOX_Receipts_ 2024");
        assert_eq!(safe_name("...hidden..."), "hidden");
        assert!(local::check_name(&safe_name("cur")).is_ok());
        assert!(local::check_name(&safe_name("CON")).is_ok());
        assert!(local::check_name(&safe_name(&"é".repeat(200))).is_ok());
    }

    #[test]
    fn search_matches_case_aside() {
        assert!(contains_folded("Invoice from ACME", "acme"));
        assert!(contains_folded("Ärger im Büro", "büro"));
        assert!(contains_folded("ÄRGER", "ärger"));
        assert!(!contains_folded("short", "longer text"));
        assert!(contains_folded("anything", ""));
    }

    #[test]
    fn notices_say_what_was_done() {
        let o = LocalOutcome {
            done: 3,
            already: 2,
            skipped: 1,
            removed: vec![],
            stopped: true,
            unlisted: 4,
            offline: true,
        };
        let text = outcome_notice(&o, Done::Moved, "Archive");
        assert!(text.contains('3') && text.contains("Archive"), "{text}");
        assert!(text.contains('2') && text.contains('1'), "{text}");
        assert!(text.contains('4'), "{text}");
        assert!(text.contains(t!("local-folders-offline")), "{text}");
    }
}
