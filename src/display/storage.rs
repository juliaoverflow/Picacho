//! Settings → Storage: the cleanup explorer (`manage::backend::storage`).
//!
//! The page shows each account's server storage (its quota, where the
//! server says) beside what its mail takes as this computer knows it; the
//! room Picacho's own files take on this computer, as one bar split by
//! what takes it (the database, Maildir storage, Local Folders, Local
//! AI's and translation's models, opened attachments' copies, unfinished
//! downloads), each with its way to free room; and the senders, messages
//! and attachments that take the most, of one account or all of them,
//! and the largest messages in Local Folders.
//!
//! Strip takes a message's attachments out (one, or all of them), on its
//! server too, leaving a short note in each one's place; Detach saves
//! them to a file first, the note saying where. Both ask first (the
//! reader's Delete and Detach Attachments, `ui/message_tools.rs`; Local Folders' own,
//! `local_folders.rs`), and the page comes back once asked, measured
//! again once the message is rewritten.
//!
//! The report is made off the window's thread; opening the page again or
//! Refresh starts a new one and stops the one running, whose answer is
//! then dropped.
use super::*;
use crate::manage::backend::local_folders::FolderPath;
use crate::manage::backend::storage::{
    LargeAttachment, LargeLocal, LargeMessage, ServerFolder, StorageReport, Usage,
};

/// What the window keeps of Settings → Storage.
#[derive(Default)]
pub(super) struct StorageUi {
    /// As last measured.
    pub(super) report: Option<Arc<StorageReport>>,
    /// Measuring now.
    pub(super) loading: bool,
    /// Which measuring is the latest: answers of others are dropped.
    generation: u64,
    /// Stops the measuring running.
    stop: Arc<AtomicBool>,
    /// Why it couldn't be measured.
    error: Option<String>,
    /// The account whose lists are shown; every account's for `None`.
    pub(super) filter: Option<String>,
    /// A cleanup of Picacho's own files running.
    busy: Option<Cleanup>,
    /// What each account's mailboxes take on its server, by account id,
    /// largest first, where the server says (`None`: it can't); asked once
    /// per account until Refresh.
    pub(super) server_folders: HashMap<String, Option<Vec<ServerFolder>>>,
}

/// Cleanups of Picacho's own files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cleanup {
    GiveBack,
    ClearOpened,
}

/// What Settings → Storage does.
#[derive(Clone)]
pub(super) enum StorageAction {
    /// Measures again.
    Refresh,
    /// Shows one account's lists (its id), or every account's.
    Filter(Option<String>),
    /// Searches the mail for a sender's (their address).
    ShowSender(String),
    /// Opens a message in its mailbox: (account, mailbox, id).
    OpenMessage(String, Mailbox, String),
    /// Strips (or, with `true`, detaches) a message's attachments: one by
    /// its place among them, or all of them. Asks first.
    Strip(String, Option<usize>, bool),
    /// Opens a Local Folders message: its folder, and it in the preview.
    OpenLocal(FolderPath, String),
    /// Strips (or detaches) a Local Folders message's attachments. Asks
    /// first.
    StripLocal(FolderPath, String, bool),
    /// Confirmed from the page: Settings shown again (where it was a
    /// dialog the question took the place of), then the action run.
    Resume(Box<Action>, bool),
    /// Gives the database's free space back to the system.
    GiveBackSpace,
    /// Removes opened attachments' copies.
    ClearOpened,
    /// Opens Local Folders.
    OpenLocalFolders,
}

/// The colors of what takes room on this computer, in the bar and beside
/// its legend; those not from the theme read on light and dark alike.
const VIOLET: u32 = 0x8b5cf6;
const CYAN: u32 = 0x06b6d4;
const PINK: u32 = 0xec4899;

/// One of what takes room on this computer, as the page shows it.
struct DevicePart {
    /// Names its row (`storage-device-…`).
    key: &'static str,
    color: u32,
    title: String,
    caption: String,
    bytes: u64,
    /// Its size as said (perhaps "at least").
    shown: String,
    /// What frees its room, where something does.
    button: Option<Stateful<Div>>,
}

impl DevicePart {
    fn new(
        key: &'static str,
        color: u32,
        title: String,
        caption: String,
        bytes: u64,
        shown: String,
        button: Option<Stateful<Div>>,
    ) -> Self {
        Self {
            key,
            color,
            title,
            caption,
            bytes,
            shown,
            button,
        }
    }
}

/// A size as the page says it: GB from a gigabyte, else as elsewhere.
/// What a server's folders say of their mail marked deleted (STATUS
/// DELETED-STORAGE and DELETED, RFC 9208 §4.2): its bytes, and how many
/// messages, each summed over the folders that say.
fn deleted_on_server(folders: Option<&[ServerFolder]>) -> (Option<u64>, Option<u64>) {
    let folders = folders.unwrap_or_default();
    let sum = |each: fn(&ServerFolder) -> Option<u64>| {
        folders.iter().filter_map(each).reduce(u64::saturating_add)
    };
    (sum(|f| f.deleted_bytes), sum(|f| f.deleted))
}

pub(super) fn size_text(bytes: u64) -> String {
    const GIB: u64 = 1024 * 1024 * 1024;
    if bytes >= GIB {
        t!(
            "settings-gb",
            size = crate::i18n::decimal(bytes as f64 / GIB as f64, 1)
        )
    } else {
        human_size(bytes)
    }
}

/// A folder's size, "at least" where it couldn't all be counted.
fn usage_text(usage: &Usage) -> String {
    if usage.complete {
        size_text(usage.bytes)
    } else {
        t!("storage-at-least", size = size_text(usage.bytes))
    }
}

/// A line of text cut to fit, at most `most` characters kept to draw.
fn short(text: &str, most: usize) -> String {
    let text = text.trim();
    match text.char_indices().nth(most) {
        Some((at, _)) => format!("{}…", &text[..at]),
        None => text.to_owned(),
    }
}

impl MailApp {
    pub(super) fn storage_action(
        &mut self,
        action: StorageAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            StorageAction::Refresh => {
                self.storage_ui.server_folders.clear();
                self.load_storage(cx)
            }
            StorageAction::Filter(filter) => {
                self.storage_ui.filter =
                    filter.filter(|id| self.accounts.iter().any(|a| &a.id == id));
            }
            StorageAction::ShowSender(address) => {
                self.leave_settings();
                self.handle(Action::SearchFor(search_term("from", &address)), w, cx);
            }
            StorageAction::OpenMessage(account, mailbox, id) => {
                self.handle(Action::OpenSummaryMail(account, mailbox, id), w, cx)
            }
            StorageAction::Strip(id, index, detach) => {
                let was = self.modal == Some(Modal::Settings);
                let ask = if detach {
                    Action::DetachAttachments(id, index)
                } else {
                    Action::DeleteAttachments(id, index)
                };
                self.handle(ask, w, cx);
                self.resume_after_asking(was);
            }
            StorageAction::OpenLocal(folder, unique) => {
                self.leave_settings();
                self.handle(
                    Action::Calendar(calendar_views::CalAction::Open(
                        calendar_views::AppView::LocalFolders,
                    )),
                    w,
                    cx,
                );
                self.handle(
                    Action::Local(local_folders::LocalAction::OpenFolder(folder)),
                    w,
                    cx,
                );
                self.handle(
                    Action::Local(local_folders::LocalAction::Focus(unique)),
                    w,
                    cx,
                );
            }
            StorageAction::StripLocal(folder, unique, detach) => {
                let was = self.modal == Some(Modal::Settings);
                self.handle(
                    Action::Local(local_folders::LocalAction::AskRemoveAttachments(
                        folder, unique, None, detach,
                    )),
                    w,
                    cx,
                );
                self.resume_after_asking(was);
            }
            StorageAction::Resume(action, settings) => {
                if settings && self.modal.is_none() {
                    self.page = Page::Storage;
                    self.modal = Some(Modal::Settings);
                    self.anim += 1;
                }
                self.handle(*action, w, cx);
            }
            StorageAction::GiveBackSpace => self.storage_cleanup(Cleanup::GiveBack, cx),
            StorageAction::ClearOpened => self.storage_cleanup(Cleanup::ClearOpened, cx),
            StorageAction::OpenLocalFolders => {
                self.leave_settings();
                self.handle(
                    Action::Calendar(calendar_views::CalAction::Open(
                        calendar_views::AppView::LocalFolders,
                    )),
                    w,
                    cx,
                );
            }
        }
        cx.notify();
    }

    /// Settings, where it's a dialog, gives way to what's opened from it.
    fn leave_settings(&mut self) {
        self.menu = None;
        if self.modal == Some(Modal::Settings) {
            self.modal = None;
        }
    }

    /// A question just asked in place of the Settings dialog (`was`)
    /// brings Settings back once confirmed, on this page.
    fn resume_after_asking(&mut self, was: bool) {
        if let Some(Modal::Confirm(confirm)) = &mut self.modal
            && !matches!(&*confirm.action, Action::Storage(StorageAction::Resume(..)))
        {
            let inner = (*confirm.action).clone();
            confirm.action = Rc::new(Action::Storage(StorageAction::Resume(Box::new(inner), was)));
        }
    }

    /// Measures again: the accounts' servers asked for their quotas where
    /// not known yet, and the report made anew, stopping one running.
    pub(super) fn load_storage(&mut self, cx: &mut Context<Self>) {
        let ids: Vec<String> = self
            .accounts
            .iter()
            .filter(|a| !self.quotas.contains_key(&a.id))
            .map(|a| a.id.clone())
            .collect();
        for id in ids {
            self.load_quota(&id, cx);
        }
        self.load_server_folders(cx);
        self.storage_ui.stop.store(true, Ordering::Relaxed);
        let stop = Arc::new(AtomicBool::new(false));
        self.storage_ui.stop = stop.clone();
        self.storage_ui.generation += 1;
        let generation = self.storage_ui.generation;
        self.storage_ui.loading = true;
        let accounts = self.accounts.clone();
        self.task(
            cx,
            move |b| b.storage_report(&accounts, &|| stop.load(Ordering::Relaxed)),
            move |this, result, cx| {
                if this.storage_ui.generation != generation {
                    return;
                }
                this.storage_ui.loading = false;
                match result {
                    Ok(report) => {
                        this.storage_ui.error = None;
                        this.storage_ui.report = Some(Arc::new(report));
                    }
                    Err(e) => this.storage_ui.error = Some(format!("{e:#}")),
                }
                cx.notify();
            },
        );
    }

    /// Asks IMAP servers what each mailbox takes (STATUS=SIZE), for the
    /// accounts not asked yet, each on its own.
    fn load_server_folders(&mut self, cx: &mut Context<Self>) {
        let accounts: Vec<Account> = self
            .accounts
            .iter()
            .filter(|a| {
                a.imap()
                    && !a.incoming_host.is_empty()
                    && !self.storage_ui.server_folders.contains_key(&a.id)
                    && !self.account_blocked(&a.id)
            })
            .cloned()
            .collect();
        for a in accounts {
            // Asked: not again while this one runs.
            self.storage_ui.server_folders.insert(a.id.clone(), None);
            let id = a.id.clone();
            self.task(
                cx,
                move |b| b.server_folder_sizes(&a),
                move |this, result, cx| {
                    // Not worth saying where it fails: the quota says it.
                    if let Ok(sizes) = result {
                        this.storage_ui.server_folders.insert(id, sizes);
                        cx.notify();
                    }
                },
            );
        }
    }

    /// Mail was rewritten or removed: measured again where the page is
    /// shown (opening it measures anew anyway).
    pub(super) fn storage_changed(&mut self, cx: &mut Context<Self>) {
        let shown = self.page == Page::Storage
            && (self.modal == Some(Modal::Settings) || self.settings_window.is_some());
        if shown {
            self.load_storage(cx);
        }
    }

    /// Another page of Settings: the measuring running stops, its answer
    /// dropped.
    pub(super) fn leave_storage(&mut self) {
        if self.storage_ui.loading {
            self.storage_ui.stop.store(true, Ordering::Relaxed);
            self.storage_ui.generation += 1;
            self.storage_ui.loading = false;
        }
    }

    fn storage_cleanup(&mut self, cleanup: Cleanup, cx: &mut Context<Self>) {
        if self.storage_ui.busy.is_some() {
            return;
        }
        self.storage_ui.busy = Some(cleanup);
        self.task(
            cx,
            move |b| match cleanup {
                Cleanup::GiveBack => b.give_back_database_space(),
                Cleanup::ClearOpened => Ok(b.clear_opened_attachments()),
            },
            move |this, result, cx| {
                this.storage_ui.busy = None;
                match result {
                    Ok(freed) => {
                        let text = match cleanup {
                            Cleanup::GiveBack if freed == 0 => {
                                t!("storage-nothing-to-give-back").to_owned()
                            }
                            Cleanup::GiveBack => {
                                t!("storage-space-given-back", size = size_text(freed))
                            }
                            Cleanup::ClearOpened => {
                                t!("storage-opened-cleared", size = size_text(freed))
                            }
                        };
                        this.notice(text, false, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                this.load_storage(cx);
            },
        );
        cx.notify();
    }

    /// A mailbox's name, as the sidebar shows it.
    fn storage_mailbox_label(&self, account: &str, mailbox: &Mailbox) -> String {
        match mailbox {
            Mailbox::Standard(f) => f.label().to_owned(),
            Mailbox::Remote(name) => self.folder_label(account, name),
        }
    }

    /// An account's name on the page.
    fn storage_account_label(&self, id: &str) -> String {
        self.accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| a.email.clone())
            .unwrap_or_default()
    }

    /// Settings → Storage.
    pub(super) fn storage_page(&self, cx: &Context<Self>) -> AnyElement {
        let report = self.storage_ui.report.clone();
        let mut page = self
            .settings_column()
            .id("storage-page")
            .debug_selector(|| "storage-page".into())
            .child(self.storage_header(cx));
        if !self.accounts.is_empty() {
            page = page.child(self.storage_accounts(report.as_deref(), cx));
        }
        if let Some(report) = report.as_deref() {
            page = page.child(self.storage_device(report, cx));
            if !self.accounts.is_empty() {
                let filter = self.storage_ui.filter.as_deref();
                page = page
                    .child(self.storage_senders(report, filter, cx))
                    .child(self.storage_messages(report, filter, cx))
                    .child(self.storage_attachments(report, filter, cx));
            }
            if !report.local.is_empty() {
                page = page.child(self.storage_local(report, cx));
            }
        }
        page.into_any_element()
    }

    /// What the page is, when it was measured, and Refresh.
    fn storage_header(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let status = if self.storage_ui.loading {
            Some(t!("storage-measuring").to_owned())
        } else {
            self.storage_ui
                .report
                .as_ref()
                .map(|r| t!("storage-measured", when = date_short(r.at)))
        };
        let mut rows = Rows::new().row(small(t!("storage-caption").into())).row(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(self.button(
                    "storage-refresh",
                    t!("storage-refresh"),
                    "refresh",
                    Action::Storage(StorageAction::Refresh),
                    false,
                    cx,
                ))
                .when(self.storage_ui.loading, |d| d.child(spinner(11., c.muted)))
                .when_some(status, |d, s| d.child(small(s))),
        );
        if let Some(e) = &self.storage_ui.error {
            rows = rows.row(
                div()
                    .id("storage-error")
                    .debug_selector(|| "storage-error".into())
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(t!("storage-couldnt-measure", e = e.clone())),
            );
        }
        self.settings_group(t!("storage-title"), rows)
    }

    /// Each account's server storage and what its mail takes here.
    fn storage_accounts(&self, report: Option<&StorageReport>, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let mut rows = Rows::new();
        for a in &self.accounts {
            let mut row = div()
                .id(SharedString::from(format!("storage-account-{}", a.id)))
                .flex()
                .flex_col()
                .gap_1()
                .child(self.setting_label(&a.email, ""))
                // Asked of servers that can say (`load_quota`'s): POP3 has
                // no storage to report, and a blocked account isn't asked.
                .when(
                    a.provider != Provider::Pop3
                        && !a.incoming_host.is_empty()
                        && (self.quotas.contains_key(&a.id) || !self.account_blocked(&a.id)),
                    |d| d.child(self.storage(a)),
                );
            // What deleted mail still takes there (RFC 9208's
            // DELETED-STORAGE), freed once it's expunged: the quota's, else
            // what the folders asked say (STATUS DELETED-STORAGE), else how
            // many messages are marked deleted (STATUS DELETED).
            let folders = self
                .storage_ui
                .server_folders
                .get(&a.id)
                .and_then(|f| f.as_deref());
            let (deleted_bytes, deleted_count) = deleted_on_server(folders);
            if let Some(Some(quota)) = self.quotas.get(&a.id)
                && let Some((deleted, _)) = quota.deleted_kib
                && deleted > 0
            {
                row = row.child(small(t!(
                    "storage-deleted-storage",
                    size = size_text(deleted.saturating_mul(1024))
                )));
            } else if let Some(bytes) = deleted_bytes.filter(|b| *b > 0) {
                row = row.child(small(t!(
                    "storage-deleted-storage",
                    size = size_text(bytes)
                )));
            } else if let Some(count) = deleted_count.filter(|n| *n > 0) {
                row = row.child(small(t!(
                    "storage-deleted-messages",
                    count = count as usize,
                    shown = fmt_count(count as usize)
                )));
            }
            // Its largest mailboxes on the server.
            if let Some(Some(folders)) = self.storage_ui.server_folders.get(&a.id)
                && !folders.is_empty()
            {
                const SHOWN: usize = 5;
                let listed: Vec<String> = folders
                    .iter()
                    .take(SHOWN)
                    .map(|f| {
                        let label = if f.name.eq_ignore_ascii_case("INBOX") {
                            Folder::Inbox.label().to_owned()
                        } else {
                            self.folder_label(&a.id, &f.name)
                        };
                        format!("{} {}", short(&label, 60), size_text(f.bytes))
                    })
                    .collect();
                let selector = format!("storage-server-folders-{}", a.id);
                row = row.child(
                    div()
                        .id(SharedString::from(selector.clone()))
                        .debug_selector(move || selector)
                        .child(small(t!(
                            "storage-server-folders",
                            folders = listed.join(" · ")
                        ))),
                );
            }
            if let Some(here) = report
                .and_then(|r| r.accounts.iter().find(|u| u.account == a.id))
                .map(|u| u.here)
            {
                let count = here.messages as usize;
                let mut text = t!(
                    "storage-account-here",
                    count = count,
                    shown = fmt_count(count),
                    size = size_text(here.bytes)
                );
                if here.with_attachments > 0 {
                    text = format!(
                        "{text} · {}",
                        t!(
                            "storage-account-attachments",
                            size = size_text(here.with_attachments)
                        )
                    );
                }
                row = row.child(small(text));
            }
            rows = rows.row(row);
        }
        // Whose lists are shown below.
        if self.accounts.len() > 1 && report.is_some() {
            let chip = |id: String, label: String, on: Option<String>| {
                let selected = self.storage_ui.filter == on;
                self.button(
                    id,
                    &label,
                    "",
                    Action::Storage(StorageAction::Filter(on)),
                    selected,
                    cx,
                )
                .aria_selected(selected)
            };
            let mut chips = div()
                .id("storage-filter")
                .debug_selector(|| "storage-filter".into())
                .role(Role::RadioGroup)
                .flex()
                .flex_wrap()
                .gap_2()
                .child(chip(
                    "storage-filter-all".into(),
                    t!("storage-all-accounts").into(),
                    None,
                ));
            for a in &self.accounts {
                chips = chips.child(chip(
                    format!("storage-filter-{}", a.id),
                    a.email.clone(),
                    Some(a.id.clone()),
                ));
            }
            rows = rows.row(self.setting(t!("storage-show-for"), "", chips));
            // What the mail of those shown takes together.
            if let Some(report) = report {
                let here = report.here(self.storage_ui.filter.as_deref());
                let count = here.messages as usize;
                rows = rows.row(
                    div()
                        .id("storage-filtered-total")
                        .debug_selector(|| "storage-filtered-total".into())
                        .child(small(t!(
                            "storage-account-here",
                            count = count,
                            shown = fmt_count(count),
                            size = size_text(here.bytes)
                        ))),
                );
            }
        }
        self.settings_group(t!("storage-mailboxes"), rows)
    }

    /// The room Picacho's files take here: one bar, and what takes it.
    fn storage_device(&self, report: &StorageReport, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let d = &report.device;
        let db = d.database;
        let busy = self.storage_ui.busy;
        let act = |a: StorageAction| Action::Storage(a);
        let mut parts: Vec<DevicePart> = Vec::new();
        let mut db_caption = t!("storage-database-caption", size = size_text(db.sources));
        // Free space worth giving back: now where the database can do it
        // as it runs, else as Picacho quits.
        let give_back = db.free >= 1024 * 1024;
        if give_back {
            let free = if db.incremental {
                t!("storage-database-free", size = size_text(db.free))
            } else {
                t!("storage-database-free-on-quit", size = size_text(db.free))
            };
            db_caption = format!("{db_caption} {free}");
        }
        let db_bytes = db.file.saturating_add(db.journal);
        parts.push(DevicePart::new(
            "mail-db",
            c.accent,
            t!("storage-database").into(),
            db_caption,
            db_bytes,
            size_text(db_bytes),
            (give_back && db.incremental).then(|| {
                self.button(
                    "storage-give-back",
                    if busy == Some(Cleanup::GiveBack) {
                        t!("storage-giving-back")
                    } else {
                        t!("storage-give-back")
                    },
                    "",
                    act(StorageAction::GiveBackSpace),
                    false,
                    cx,
                )
            }),
        ));
        if let Some(maildir) = d.maildir {
            parts.push(DevicePart::new(
                "maildir",
                c.success,
                t!("storage-maildir").into(),
                t!("storage-maildir-caption").into(),
                maildir.bytes,
                usage_text(&maildir),
                Some(self.button(
                    "storage-maildir-manage",
                    t!("storage-manage"),
                    "",
                    Action::SettingsPage(Page::Backup),
                    false,
                    cx,
                )),
            ));
        }
        parts.push(DevicePart::new(
            "local-folders",
            c.warning,
            t!("local-folders-title").into(),
            t!("storage-local-folders-caption").into(),
            d.local_folders.bytes,
            usage_text(&d.local_folders),
            Some(self.button(
                "storage-local-open",
                t!("storage-open"),
                "",
                act(StorageAction::OpenLocalFolders),
                false,
                cx,
            )),
        ));
        parts.push(DevicePart::new(
            "models",
            VIOLET,
            t!("settings-local-ai").into(),
            t!("storage-models-caption").into(),
            d.models,
            size_text(d.models),
            Some(self.button(
                "storage-models-manage",
                t!("storage-manage"),
                "",
                Action::SettingsPage(Page::LocalAi),
                false,
                cx,
            )),
        ));
        parts.push(DevicePart::new(
            "translation",
            CYAN,
            t!("storage-translation-models").into(),
            t!("storage-translation-models-caption").into(),
            d.translation_models,
            size_text(d.translation_models),
            (d.translation_models > 0).then(|| {
                self.button(
                    "storage-translation-manage",
                    t!("storage-manage"),
                    "",
                    Action::SettingsPage(Page::Translation),
                    false,
                    cx,
                )
            }),
        ));
        parts.push(DevicePart::new(
            "opened",
            PINK,
            t!("storage-opened").into(),
            t!("storage-opened-caption").into(),
            d.opened.bytes,
            usage_text(&d.opened),
            (d.opened.bytes > 0).then(|| {
                self.button(
                    "storage-clear-opened",
                    if busy == Some(Cleanup::ClearOpened) {
                        t!("storage-clearing")
                    } else {
                        t!("storage-clear")
                    },
                    "",
                    act(StorageAction::ClearOpened),
                    false,
                    cx,
                )
            }),
        ));
        parts.push(DevicePart::new(
            "partials",
            c.muted,
            t!("storage-partials").into(),
            t!("storage-partials-caption").into(),
            d.partials.bytes,
            usage_text(&d.partials),
            None,
        ));
        let total = d.total();
        let bar = div()
            .id("storage-device-bar")
            .debug_selector(|| "storage-device-bar".into())
            .role(Role::Image)
            .aria_label(t!("storage-device-total", size = size_text(total)))
            .h(px(12.))
            .w_full()
            .flex()
            .overflow_hidden()
            .rounded_full()
            .bg(rgb(c.border))
            .children(parts.iter().filter(|p| p.bytes > 0).map(|p| {
                let share = (p.bytes as f64 / total.max(1) as f64).clamp(0., 1.) as f32;
                div().h_full().w(relative(share)).bg(rgb(p.color))
            }));
        let mut rows = Rows::new().row(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(self.setting_label(&t!("storage-device-total", size = size_text(total)), ""))
                .child(bar),
        );
        for DevicePart {
            key,
            color,
            title,
            caption,
            shown,
            button,
            ..
        } in parts
        {
            rows = rows.row(
                div()
                    .id(SharedString::from(format!("storage-device-{key}")))
                    .debug_selector(move || format!("storage-device-{key}"))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .size(px(10.))
                            .rounded_full()
                            .flex_shrink_0()
                            .bg(rgb(color)),
                    )
                    .child(
                        self.setting_label(&title, &caption)
                            .flex_1()
                            .min_w(px(200.)),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(shown),
                    )
                    .children(button),
            );
        }
        self.settings_group(t!("storage-on-this-device"), rows)
    }

    /// A list row: a title and a caption, a bar of `share` under them
    /// (where given), its size, and its buttons.
    fn storage_row(
        &self,
        id: String,
        title: String,
        caption: String,
        share: Option<f32>,
        size: u64,
        buttons: Vec<Stateful<Div>>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let selector = id.clone();
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .flex()
            .flex_wrap()
            .items_center()
            .gap_3()
            .child(
                div()
                    .flex_1()
                    .min_w(px(200.))
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .truncate()
                            .child(title),
                    )
                    .when(!caption.is_empty(), |d| {
                        d.child(
                            div()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .truncate()
                                .child(caption),
                        )
                    })
                    .when_some(share, |d, share| {
                        d.child(
                            div()
                                .mt_1()
                                .h(px(4.))
                                .w_full()
                                .rounded_full()
                                .bg(rgb(c.border))
                                .child(
                                    div()
                                        .h_full()
                                        .w(relative(share.clamp(0., 1.)))
                                        .rounded_full()
                                        .bg(rgb(c.accent)),
                                ),
                        )
                    }),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(size_text(size)),
            )
            .child(div().flex().flex_shrink_0().gap_1().children(buttons))
    }

    /// Strip and Detach… for a message (all of its attachments: `None`)
    /// or one of its attachments.
    fn strip_buttons(
        &self,
        key: &str,
        id: &str,
        index: Option<usize>,
        cx: &Context<Self>,
    ) -> Vec<Stateful<Div>> {
        let act =
            |detach: bool| Action::Storage(StorageAction::Strip(id.to_owned(), index, detach));
        vec![
            self.button(
                format!("storage-detach-{key}"),
                t!("storage-detach"),
                "download",
                act(true),
                false,
                cx,
            ),
            self.button(
                format!("storage-strip-{key}"),
                t!("storage-strip"),
                "trash",
                act(false),
                false,
                cx,
            ),
        ]
    }

    /// The senders whose mail takes the most.
    fn storage_senders(
        &self,
        report: &StorageReport,
        filter: Option<&str>,
        cx: &Context<Self>,
    ) -> Div {
        let c = self.colors();
        let senders = report.senders(filter);
        let most = senders.first().map_or(1, |s| s.bytes.max(1));
        let mut rows = Rows::new().row(
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!("storage-senders-caption")),
        );
        if senders.is_empty() {
            rows = rows.row(self.storage_empty());
        }
        for (i, s) in senders.iter().enumerate() {
            let address = if s.address.is_empty() {
                t!("storage-unknown-sender").to_owned()
            } else {
                s.address.clone()
            };
            let title = if s.name.trim().is_empty() || s.name.eq_ignore_ascii_case(&s.address) {
                short(&address, 120)
            } else {
                format!("{} · {}", short(&s.name, 80), short(&address, 120))
            };
            let count = s.messages as usize;
            let caption = t!("storage-messages", count = count, shown = fmt_count(count));
            let buttons = if s.address.is_empty() {
                Vec::new()
            } else {
                vec![self.button(
                    format!("storage-sender-show-{i}"),
                    t!("storage-show-mail"),
                    "search",
                    Action::Storage(StorageAction::ShowSender(s.address.clone())),
                    false,
                    cx,
                )]
            };
            rows = rows.row(self.storage_row(
                format!("storage-sender-{i}"),
                title,
                caption,
                Some(s.bytes as f32 / most as f32),
                s.bytes,
                buttons,
            ));
        }
        self.settings_group(t!("storage-top-senders"), rows)
    }

    fn storage_empty(&self) -> Div {
        let c = self.colors();
        div()
            .text_size(c.ts(12.))
            .text_color(rgb(c.muted))
            .child(t!("storage-nothing-here"))
    }

    /// Who a message is from, when, and where: a row's caption.
    fn storage_caption(&self, from: &str, date: i64, place: String) -> String {
        [short(from, 120), date_short(date), place]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · ")
    }

    /// The largest messages.
    fn storage_messages(
        &self,
        report: &StorageReport,
        filter: Option<&str>,
        cx: &Context<Self>,
    ) -> Div {
        let messages = report.messages(filter);
        let mut rows = Rows::new();
        if messages.is_empty() {
            rows = rows.row(self.storage_empty());
        }
        for (i, m) in messages.into_iter().enumerate() {
            rows = rows.row(self.storage_message_row(i, m, filter.is_none(), cx));
        }
        self.settings_group(t!("storage-largest-messages"), rows)
    }

    fn storage_message_row(
        &self,
        i: usize,
        m: &LargeMessage,
        all: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let subject = if m.subject.trim().is_empty() {
            t!("ui-no-subject").to_owned()
        } else {
            short(&m.subject, 200)
        };
        let mut place = self.storage_mailbox_label(&m.account, &m.mailbox);
        if all && self.accounts.len() > 1 {
            place = format!("{place} ({})", self.storage_account_label(&m.account));
        }
        let from = if m.sender.is_empty() {
            &m.from
        } else {
            &m.sender
        };
        let caption = self.storage_caption(from, m.date, place);
        let mut buttons = vec![self.button(
            format!("storage-message-open-{i}"),
            t!("storage-open"),
            "",
            Action::Storage(StorageAction::OpenMessage(
                m.account.clone(),
                m.mailbox.clone(),
                m.id.clone(),
            )),
            false,
            cx,
        )];
        // Drafts' attachments are changed in the composer.
        if m.has_attachments && m.mailbox != Mailbox::Standard(Folder::Drafts) {
            buttons.extend(self.strip_buttons(&format!("message-{i}"), &m.id, None, cx));
        }
        self.storage_row(
            format!("storage-message-{i}"),
            subject,
            caption,
            None,
            m.size,
            buttons,
        )
    }

    /// The largest attachments.
    fn storage_attachments(
        &self,
        report: &StorageReport,
        filter: Option<&str>,
        cx: &Context<Self>,
    ) -> Div {
        let c = self.colors();
        let attachments = report.attachments(filter);
        let mut rows = Rows::new().row(
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!("storage-strip-caption")),
        );
        if attachments.is_empty() {
            rows = rows.row(self.storage_empty());
        }
        for (i, x) in attachments.into_iter().enumerate() {
            rows = rows.row(self.storage_attachment_row(i, x, filter.is_none(), cx));
        }
        self.settings_group(t!("storage-largest-attachments"), rows)
    }

    fn storage_attachment_row(
        &self,
        i: usize,
        x: &LargeAttachment,
        all: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let subject = if x.subject.trim().is_empty() {
            t!("ui-no-subject").to_owned()
        } else {
            short(&x.subject, 120)
        };
        let mut place = subject;
        if all && self.accounts.len() > 1 {
            place = format!("{place} ({})", self.storage_account_label(&x.account));
        }
        let caption = self.storage_caption(&x.from, x.date, place);
        let mut buttons = vec![self.button(
            format!("storage-attachment-open-{i}"),
            t!("storage-open"),
            "",
            Action::Storage(StorageAction::OpenMessage(
                x.account.clone(),
                x.mailbox.clone(),
                x.id.clone(),
            )),
            false,
            cx,
        )];
        if x.mailbox != Mailbox::Standard(Folder::Drafts) {
            buttons.extend(self.strip_buttons(
                &format!("attachment-{i}"),
                &x.id,
                Some(x.index),
                cx,
            ));
        }
        self.storage_row(
            format!("storage-attachment-{i}"),
            short(&x.name, 200),
            caption,
            None,
            x.size,
            buttons,
        )
    }

    /// The largest messages in Local Folders.
    fn storage_local(&self, report: &StorageReport, cx: &Context<Self>) -> Div {
        let mut rows = Rows::new();
        for (i, m) in report.local.iter().enumerate() {
            rows = rows.row(self.storage_local_row(i, m, cx));
        }
        self.settings_group(t!("storage-largest-local"), rows)
    }

    fn storage_local_row(&self, i: usize, m: &LargeLocal, cx: &Context<Self>) -> Stateful<Div> {
        let subject = if m.subject.trim().is_empty() {
            t!("ui-no-subject").to_owned()
        } else {
            short(&m.subject, 200)
        };
        let caption = self.storage_caption(&m.from, m.date, m.folder.label());
        let act = |a: StorageAction| Action::Storage(a);
        let mut buttons = vec![self.button(
            format!("storage-local-show-{i}"),
            t!("storage-open"),
            "",
            act(StorageAction::OpenLocal(m.folder.clone(), m.unique.clone())),
            false,
            cx,
        )];
        if m.attachments {
            buttons.push(self.button(
                format!("storage-detach-local-{i}"),
                t!("storage-detach"),
                "download",
                act(StorageAction::StripLocal(
                    m.folder.clone(),
                    m.unique.clone(),
                    true,
                )),
                false,
                cx,
            ));
            buttons.push(self.button(
                format!("storage-strip-local-{i}"),
                t!("storage-strip"),
                "trash",
                act(StorageAction::StripLocal(
                    m.folder.clone(),
                    m.unique.clone(),
                    false,
                )),
                false,
                cx,
            ));
        }
        self.storage_row(
            format!("storage-local-{i}"),
            subject,
            caption,
            None,
            m.size,
            buttons,
        )
    }
}
