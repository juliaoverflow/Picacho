//! Settings → Backup & Sync: profiles (`manage::profiles`), backups of
//! settings and accounts (`backup`), moving from Thunderbird, Apple Mail
//! and Outlook (`importers`), settings shared across computers
//! (`settings_sync`), and Maildir storage (`maildir`).
use super::*;
use crate::manage::backend::backup::profile_archive::{self, ArchiveOptions, ArchiveProgress};
use crate::manage::backend::backup::schedule::{self, Destination, Frequency, Schedule, What};
use crate::manage::backend::backup::{self, ExportOptions, ExtraFiles, ImportOptions};
use crate::manage::backend::importers::{FoundAccount, FoundProfile, ImportInto};
use crate::manage::backend::settings_sync::{self, Group, SyncProblem, SyncStatus};
use crate::manage::openpgp::KeysImported;
use crate::manage::profiles::Registry;
use crate::manage::store::MaildirStatus;
use anyhow::{Context as _, ensure};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;

/// What Backup & Sync's controls do.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum MigrationAction {
    /// Opens Settings → Backup & Sync (from the welcome screen, to
    /// restore a backup or move from another app first).
    OpenPage,
    // Profiles.
    NewProfile,
    AddExistingProfile,
    OpenProfile(String),
    /// Starts renaming (or, renaming already, saves the name typed).
    RenameProfile(String),
    CancelProfileEdit,
    /// Removes a profile (the folder too with `true`): asks first.
    RemoveProfile(String, bool),
    StartWith(String),
    AskAtStart(bool),
    // Backups.
    IncludeCredentials(bool),
    Export,
    Import,
    /// The backup chosen, restored with the passphrase typed.
    Restore,
    CancelRestore,
    RestoreSettings(bool),
    RestoreAccounts(bool),
    RestoreCredentials(bool),
    // Full archives.
    ExportArchive,
    StopArchive,
    /// Opens a sealed archive into its ZIP file, with the passphrase typed.
    OpenArchive,
    // Scheduled backups.
    ScheduleFrequency(Frequency),
    ScheduleContents(What),
    ScheduleDestination(Destination),
    ScheduleFolder,
    ScheduleKeep(u32),
    ScheduleCredentials(bool),
    SaveSchedulePassphrase,
    ForgetSchedulePassphrase,
    BackUpNow,
    // Other apps.
    Scan,
    ScanPath,
    SetUp(usize, usize),
    ToggleMailbox(usize, usize),
    ToggleMailboxes(usize),
    Target(MailTarget),
    ImportMail(usize),
    CancelImport,
    ImportContacts(usize),
    /// The calendar found events go to (an href; `None`: where new
    /// events go), and the task list found tasks go to.
    CalendarTarget(Option<String>),
    TaskTarget(Option<String>),
    ImportCalendars(usize),
    ImportRules(usize),
    /// The profile's OpenPGP keys, opened with the password typed.
    ImportKeys(usize),
    // Settings sync.
    SyncThrough(String),
    SyncGroup(Group),
    SyncNow,
    /// Encrypts settings sync with the passphrase typed (or changes it).
    SetSyncPassphrase,
    /// Stops encrypting settings sync here.
    TurnOffSyncEncryption,
    // Storage.
    Maildir(bool),
    RevealMaildir,
}

/// Calendars or task lists to choose from: (href, name).
type Choices = Vec<(String, String)>;

/// Where mail imported from another app goes, as chosen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum MailTarget {
    /// The account of this id's server.
    Account(String),
    /// Local Folders on this computer.
    LocalFolders,
}

/// The state of Backup & Sync.
pub(super) struct MigrationUi {
    /// This computer's profiles; `None` on phones.
    registry: Option<Registry>,
    profile_name: Entity<InputState>,
    /// The profile being renamed.
    renaming: Option<String>,
    /// The profile Remove was pressed for, and whether its folder goes too.
    removing: Option<(String, bool)>,
    passphrase: Entity<InputState>,
    credentials: bool,
    restore: ImportOptions,
    /// A backup chosen that needs its passphrase.
    pending: Option<PathBuf>,
    /// A full archive being written: how far it has got, and its Stop.
    archiving: Option<Arc<ArchiveProgress>>,
    archive_cancel: Arc<AtomicBool>,
    /// Scheduled backups: as set, how the last one went, whether one is
    /// being made, and whether their passphrase is in the keychain.
    schedule: Schedule,
    schedule_status: schedule::Status,
    schedule_making: bool,
    schedule_passphrase_kept: bool,
    schedule_passphrase_known: bool,
    schedule_passphrase: Entity<InputState>,
    /// Stops a backup the window started (never set while it's open).
    schedule_cancel: Arc<AtomicBool>,
    found: Vec<FoundProfile>,
    scanned: bool,
    /// Mailboxes left out of an import (profile, mailbox).
    excluded: HashSet<(usize, usize)>,
    /// Where mail is imported into, once chosen.
    target: Option<MailTarget>,
    /// An import running: the profile, how many mailboxes, which now.
    importing: Option<(usize, usize, Arc<AtomicUsize>)>,
    /// A calendar import running: the profile, how many calendars, which
    /// now.
    importing_calendars: Option<(usize, usize, Arc<AtomicUsize>)>,
    /// The calendar and task list found events and tasks go to (`None`:
    /// where new ones go), and those there are to choose from (href,
    /// name), read when other apps are looked at.
    calendar_target: Option<String>,
    task_target: Option<String>,
    calendar_choices: Choices,
    task_choices: Choices,
    /// Thunderbird's Primary Password (or a key's own passphrase), for
    /// its OpenPGP keys.
    key_password: Entity<InputState>,
    cancel: Arc<AtomicBool>,
    busy: bool,
    /// What the last action said, and whether it went wrong.
    status: Option<(bool, String)>,
    sync_status: SyncStatus,
    /// How many notes are too many for Settings Sync's Notebooks group,
    /// staying on this computer (counted while the page is open).
    notebooks_left_out: usize,
    /// Settings Sync's passphrase, as typed.
    sync_passphrase: Entity<InputState>,
    /// When settings of each group were last taken from another computer,
    /// as the window last read them (`adopt_synced_settings`).
    applied: BTreeMap<Group, i64>,
    maildir: MaildirStatus,
    /// When the window last shared settings and kept Maildir storage.
    upkept: Option<std::time::Instant>,
}

impl MigrationUi {
    pub(super) fn new(store: &Store, window: &mut Window, cx: &mut App) -> Self {
        Self {
            // Tests keep away from this computer's own profiles.
            registry: if cfg!(test) { None } else { Registry::load() },
            profile_name: input(t!("migration-profile-name"), false, window, cx),
            renaming: None,
            removing: None,
            passphrase: input(t!("migration-passphrase"), true, window, cx),
            credentials: false,
            restore: ImportOptions::default(),
            pending: None,
            archiving: None,
            archive_cancel: Arc::new(AtomicBool::new(false)),
            schedule: Schedule::load(store),
            schedule_status: schedule::Status::load(store),
            schedule_making: false,
            schedule_passphrase_kept: false,
            schedule_passphrase_known: false,
            schedule_passphrase: input(t!("migration-schedule-passphrase"), true, window, cx),
            schedule_cancel: Arc::new(AtomicBool::new(false)),
            found: Vec::new(),
            scanned: false,
            excluded: HashSet::new(),
            target: None,
            importing: None,
            importing_calendars: None,
            calendar_target: None,
            task_target: None,
            calendar_choices: Vec::new(),
            task_choices: Vec::new(),
            key_password: input(t!("migration-key-password"), true, window, cx),
            cancel: Arc::new(AtomicBool::new(false)),
            busy: false,
            status: None,
            sync_status: SyncStatus::default(),
            notebooks_left_out: 0,
            sync_passphrase: input(t!("migration-sync-passphrase"), true, window, cx),
            applied: settings_sync::applied_at(store),
            maildir: store.maildir_status().unwrap_or_default(),
            upkept: None,
        }
    }
}

impl MailApp {
    /// The files outside the data directory a backup takes.
    fn backup_files(&self) -> ExtraFiles {
        ExtraFiles {
            shortcuts: Some(shortcuts::file_path()),
            themes: Some(theme::dir_for(&self.backend.store.path)),
        }
    }

    fn migration_status(&mut self, ok: bool, text: impl Into<String>, cx: &mut Context<Self>) {
        self.migration.status = Some((ok, text.into()));
        cx.notify();
    }

    /// Runs `job` off the window's thread, saying how it went.
    fn migration_run(
        &mut self,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>) -> anyhow::Result<String> + Send + 'static,
    ) {
        if self.migration.busy {
            return;
        }
        self.migration.busy = true;
        self.migration.status = None;
        self.task(cx, job, |this, result, cx| {
            this.migration.busy = false;
            match result {
                Ok(text) => this.migration_status(true, text, cx),
                Err(e) => this.migration_status(false, format!("{e:#}"), cx),
            }
            // Settings Sync may have brought another computer's settings.
            this.migration.sync_status = this.backend.settings_sync_status();
            this.adopt_synced_settings(cx);
        });
    }

    /// Where mail from another app is imported into: the place chosen
    /// while it's still there; with no account to import into, Local
    /// Folders, the only place there is.
    fn import_target(&self) -> Option<MailTarget> {
        let importable = |id: &str| !fwd::is_view(id) && self.accounts.iter().any(|a| a.id == id);
        match &self.migration.target {
            Some(MailTarget::LocalFolders) => Some(MailTarget::LocalFolders),
            Some(MailTarget::Account(id)) if importable(id) => {
                Some(MailTarget::Account(id.clone()))
            }
            _ if !self.accounts.iter().any(|a| importable(&a.id)) => Some(MailTarget::LocalFolders),
            _ => None,
        }
    }

    /// The calendars and task lists found events and tasks can go to, read
    /// again (off the window's thread) when other apps are looked at.
    fn read_import_choices(&mut self, cx: &mut Context<Self>) {
        self.task(
            cx,
            |b| {
                let calendars: Vec<(String, String)> = b
                    .calendar_list()
                    .into_iter()
                    .filter(|c| c.writable && c.events)
                    .map(|c| (c.href, c.name))
                    .collect();
                let lists: Vec<(String, String)> = b
                    .task_list_choices()
                    .into_iter()
                    .map(|c| (c.href, c.name))
                    .collect();
                Ok((calendars, lists))
            },
            |this, result: anyhow::Result<(Choices, Choices)>, cx| {
                if let Ok((calendars, lists)) = result {
                    let ui = &mut this.migration;
                    if ui
                        .calendar_target
                        .as_ref()
                        .is_some_and(|t| !calendars.iter().any(|(h, _)| h == t))
                    {
                        ui.calendar_target = None;
                    }
                    if ui
                        .task_target
                        .as_ref()
                        .is_some_and(|t| !lists.iter().any(|(h, _)| h == t))
                    {
                        ui.task_target = None;
                    }
                    ui.calendar_choices = calendars;
                    ui.task_choices = lists;
                    cx.notify();
                }
            },
        );
    }

    /// What importing keys did, said.
    fn keys_notice(done: &KeysImported) -> String {
        let mut text = t!(
            "migration-keys-imported",
            own = done.secret,
            others = done.public + done.undecided
        );
        let mut add = |more: String| text = crate::i18n::sentences(&text, &more);
        if done.undecided > 0 {
            add(t!("migration-keys-undecided", count = done.undecided));
        }
        if done.rejected > 0 {
            add(t!("migration-keys-rejected", count = done.rejected));
        }
        if done.locked > 0 {
            add(if done.needs_password {
                t!("migration-keys-need-primary-password", count = done.locked)
            } else {
                t!("migration-keys-locked", count = done.locked)
            });
        }
        if done.unreadable > 0 {
            add(t!("migration-keys-unreadable", count = done.unreadable));
        }
        text
    }

    /// Accounts a backup or import added: shown as any account added is.
    fn accounts_added(&mut self, cx: &mut Context<Self>) {
        let Ok(all) = self.backend.store.accounts() else {
            return;
        };
        let new: Vec<Account> = all
            .into_iter()
            .filter(|a| !self.accounts.iter().any(|b| b.id == a.id))
            .collect();
        if new.is_empty() {
            return;
        }
        for a in &new {
            self.accounts.push(a.clone());
            self.load_avatar(a.clone(), cx);
        }
        self.sync_tree();
        if self.account.is_none() {
            self.account = new.first().map(|a| a.id.clone());
        }
        self.update_scope();
        if self.onboarding {
            self.onboarding = false;
            self.step = Step::Welcome;
        }
        self.load_generation += 1;
        self.filter(cx);
        self.refresh(cx);
    }

    /// The setup form for an account found in another app, filled in.
    fn set_up_found(&mut self, found: FoundAccount, w: &mut Window, cx: &mut Context<Self>) {
        if found.added(&self.accounts) {
            self.notice(t!("ui-this-account-is-already-added"), true, cx);
            return;
        }
        // Settings opened over the welcome screen gives way to the setup.
        if self.onboarding && self.modal == Some(Modal::Settings) {
            self.modal = None;
        }
        self.handle(Action::Connect, w, cx);
        Self::set(&self.form[EMAIL], found.email.clone(), w, cx);
        let service = found.service();
        if service != Service::Other {
            self.choose_service(service, w, cx);
            return;
        }
        self.service = Service::Other;
        self.apply_settings(
            &discover::Settings {
                provider: if found.pop3 {
                    Provider::Pop3
                } else {
                    Provider::Imap
                },
                incoming_host: found.incoming_host.clone(),
                incoming_port: found.incoming_port,
                smtp_host: found.smtp_host.clone(),
                smtp_port: found.smtp_port,
                smtp_tls: found.smtp_tls,
                incoming_starttls: found.incoming_starttls,
                username: (!found.username.is_empty()).then(|| found.username.clone()),
                ..Default::default()
            },
            w,
            cx,
        );
        self.manual = true;
        self.step = Step::Credentials;
        self.anim += 1;
        self.form[PASSWORD].update(cx, |s, cx| s.focus(w, cx));
    }

    /// The profiles as their file has them now (another Picacho, or the
    /// Profile Manager, may have changed them).
    fn reload_profiles(&mut self) {
        if let Some(registry) = self.migration.registry.as_mut() {
            registry.reload();
        }
    }

    /// Changes the profiles with `change`, saying how it went.
    fn profiles_change(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut Registry) -> anyhow::Result<()>,
    ) {
        let Some(registry) = self.migration.registry.as_mut() else {
            return;
        };
        match change(registry) {
            Ok(()) => self.migration.status = None,
            Err(e) => self.migration.status = Some((false, format!("{e:#}"))),
        }
        cx.notify();
    }

    /// Restores the backup chosen, as the switches say.
    fn restore_backup(&mut self, cx: &mut Context<Self>) {
        self.restore_backup_with(None, cx);
    }

    /// `restore_backup`, clearing the passphrase field once taken where the
    /// window is at hand.
    fn restore_backup_with(&mut self, w: Option<&mut Window>, cx: &mut Context<Self>) {
        let Some(path) = self.migration.pending.clone() else {
            return;
        };
        if self.migration.busy {
            return;
        }
        let passphrase = zeroize::Zeroizing::new(Self::value(&self.migration.passphrase, cx));
        if let Some(w) = w {
            Self::set(&self.migration.passphrase, "", w, cx);
        }
        let options = self.migration.restore;
        let files = self.backup_files();
        self.migration.busy = true;
        self.migration.status = None;
        self.task(
            cx,
            move |b| {
                let passphrase = (!passphrase.is_empty()).then(|| passphrase.as_str());
                b.import_backup(&path, passphrase, options, &files)
            },
            move |this, result, cx| {
                this.migration.busy = false;
                match result {
                    Ok(summary) => {
                        this.migration.pending = None;
                        if summary.shortcuts {
                            shortcuts::reload(cx);
                        }
                        this.accounts_added(cx);
                        this.migration_status(true, summary.notice(false), cx);
                    }
                    Err(e) => this.migration_status(false, format!("{e:#}"), cx),
                }
            },
        );
    }

    /// Saves the backup schedule as set, with where this computer keeps
    /// the shortcuts and themes (for backups the background makes).
    fn save_schedule(&mut self, cx: &mut Context<Self>) {
        let files = self.backup_files();
        let path = |p: Option<PathBuf>| p.map(|p| p.display().to_string()).unwrap_or_default();
        let s = &mut self.migration.schedule;
        s.shortcuts = path(files.shortcuts);
        s.themes = path(files.themes);
        if let Err(e) = s.save(&self.backend.store) {
            self.migration_status(false, format!("{e:#}"), cx);
        }
        cx.notify();
    }

    /// Writes a full archive where the person chooses, sealed with the
    /// passphrase typed (and with passwords and keys where switched on).
    fn export_archive(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.migration.archiving.is_some() || self.migration.busy {
            return;
        }
        let passphrase = zeroize::Zeroizing::new(Self::value(&self.migration.passphrase, cx));
        let credentials = self.migration.credentials;
        if credentials && passphrase.is_empty() {
            self.migration_status(false, t!("manage-backup-credentials-need-passphrase"), cx);
            return;
        }
        if !passphrase.is_empty() && passphrase.chars().count() < backup::MIN_PASSPHRASE {
            self.migration_status(
                false,
                t!(
                    "manage-backup-passphrase-too-short",
                    min = backup::MIN_PASSPHRASE
                ),
                cx,
            );
            return;
        }
        let name = format!(
            "{} {}.{}",
            t!("manage-archive-folder-name"),
            chrono::Local::now().format("%Y-%m-%d"),
            if passphrase.is_empty() {
                profile_archive::ZIP_EXTENSION
            } else {
                profile_archive::SEALED_EXTENSION
            }
        );
        let files = self.backup_files();
        Self::set(&self.migration.passphrase, "", w, cx);
        let start = self.save_start();
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            let progress = Arc::new(ArchiveProgress::default());
            this.migration.archiving = Some(progress.clone());
            this.migration.archive_cancel = Arc::new(AtomicBool::new(false));
            this.migration.status = None;
            let cancel = this.migration.archive_cancel.clone();
            // The count shown as it goes.
            cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor()
                        .timer(Duration::from_millis(500))
                        .await;
                    let going = this
                        .update(cx, |this, cx| {
                            cx.notify();
                            this.migration.archiving.is_some()
                        })
                        .unwrap_or(false);
                    if !going {
                        break;
                    }
                }
            })
            .detach();
            this.task(
                cx,
                move |b| {
                    let options = ArchiveOptions {
                        passphrase: (!passphrase.is_empty()).then(|| passphrase.clone()),
                        credentials,
                    };
                    let made =
                        b.export_archive(target.path(), &options, &files, &progress, &cancel)?;
                    target.commit()?;
                    Ok(made)
                },
                |this, result, cx| {
                    this.migration.archiving = None;
                    match result {
                        Ok(made) => this.migration_status(true, made.notice(), cx),
                        Err(e) => this.migration_status(false, format!("{e:#}"), cx),
                    }
                },
            );
        });
    }

    /// Opens a sealed archive the person chooses into its ZIP file, with
    /// the passphrase typed.
    fn open_archive(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.migration.busy {
            return;
        }
        let passphrase = zeroize::Zeroizing::new(Self::value(&self.migration.passphrase, cx));
        if passphrase.is_empty() {
            self.migration_status(false, t!("manage-archive-needs-passphrase"), cx);
            return;
        }
        Self::set(&self.migration.passphrase, "", w, cx);
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("migration-archive-open").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                if !profile_archive::is_sealed(&path) {
                    this.migration_status(false, t!("manage-archive-not-sealed-archive"), cx);
                    return;
                }
                let stem = path
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .unwrap_or_else(|| t!("manage-archive-folder-name").to_owned());
                let name = format!("{stem}.{}", profile_archive::ZIP_EXTENSION);
                let start = path
                    .parent()
                    .map(std::path::Path::to_path_buf)
                    .unwrap_or_else(|| this.save_start());
                this.ask_save_file(start, &name, cx, move |this, mut target, cx| {
                    this.migration_run(cx, move |_| {
                        profile_archive::open_sealed(&path, target.path(), &passphrase)?;
                        target.commit()?;
                        Ok(t!("migration-archive-opened").to_owned())
                    });
                });
            });
        })
        .detach();
    }

    pub(super) fn migration_action(
        &mut self,
        action: MigrationAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use MigrationAction as M;
        match action {
            M::OpenPage => {
                self.handle(Action::Settings, w, cx);
                self.handle(Action::SettingsPage(Page::Backup), w, cx);
            }
            M::NewProfile => {
                let name = Self::value(&self.migration.profile_name, cx);
                self.reload_profiles();
                let mut made = None;
                self.profiles_change(cx, |r| {
                    made = Some(r.create(&name)?);
                    Ok(())
                });
                if let Some(p) = made {
                    Self::set(&self.migration.profile_name, "", w, cx);
                    self.migration_status(true, t!("migration-profile-made", name = p.name), cx);
                }
            }
            M::AddExistingProfile => {
                let picker = cx.prompt_for_paths(PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: false,
                    prompt: Some(t!("migration-choose").into()),
                });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = picker.await
                        && let Some(path) = paths.into_iter().next()
                    {
                        let _ = this.update(cx, |this, cx| {
                            let typed = Self::value(&this.migration.profile_name, cx);
                            let name = if typed.trim().is_empty() {
                                path.file_name()
                                    .map(|n| n.to_string_lossy().into_owned())
                                    .unwrap_or_default()
                            } else {
                                typed
                            };
                            this.reload_profiles();
                            this.profiles_change(cx, |r| r.add_existing(&name, &path).map(drop));
                        });
                    }
                })
                .detach();
            }
            M::OpenProfile(id) => {
                let Some(profile) = self.migration.registry.as_ref().and_then(|r| r.get(&id))
                else {
                    return;
                };
                #[cfg(not(any(target_os = "android", target_os = "ios")))]
                match crate::display::resident::open_profile(&profile.path) {
                    Ok(()) => self.migration_status(
                        true,
                        t!("migration-profile-opening", name = profile.name),
                        cx,
                    ),
                    Err(e) => self.migration_status(false, e.to_string(), cx),
                }
                #[cfg(any(target_os = "android", target_os = "ios"))]
                let _ = profile;
            }
            M::RenameProfile(id) => {
                if self.migration.renaming.as_deref() == Some(id.as_str()) {
                    let name = Self::value(&self.migration.profile_name, cx);
                    self.profiles_change(cx, |r| r.rename(&id, &name));
                    if self.migration.status.is_none() {
                        self.migration.renaming = None;
                        Self::set(&self.migration.profile_name, "", w, cx);
                    }
                } else {
                    let current = self
                        .migration
                        .registry
                        .as_ref()
                        .and_then(|r| r.get(&id))
                        .map(|p| p.name)
                        .unwrap_or_default();
                    Self::set(&self.migration.profile_name, current, w, cx);
                    self.migration.renaming = Some(id);
                    self.migration.removing = None;
                    self.migration
                        .profile_name
                        .update(cx, |s, cx| s.focus(w, cx));
                }
            }
            M::CancelProfileEdit => {
                self.migration.renaming = None;
                self.migration.removing = None;
                Self::set(&self.migration.profile_name, "", w, cx);
            }
            M::RemoveProfile(id, delete) => {
                if self.migration.removing != Some((id.clone(), delete)) {
                    self.migration.removing = Some((id, delete));
                    self.migration.renaming = None;
                    cx.notify();
                    return;
                }
                self.migration.removing = None;
                let here = self.backend.store.path.clone();
                self.profiles_change(cx, |r| {
                    let profile = r.get(&id).context(t!("manage-profiles-no-such-profile"))?;
                    ensure!(
                        !crate::manage::profiles::same_path(&profile.path, &here),
                        t!("migration-profile-is-this-one")
                    );
                    #[cfg(not(any(target_os = "android", target_os = "ios")))]
                    let running = crate::display::instance::running;
                    #[cfg(any(target_os = "android", target_os = "ios"))]
                    let running = |_: &std::path::Path| false;
                    r.remove(&id, delete, running)
                });
            }
            M::StartWith(id) => self.profiles_change(cx, |r| r.set_start_with(&id)),
            M::AskAtStart(ask) => self.profiles_change(cx, |r| r.set_ask_at_start(ask)),
            M::IncludeCredentials(on) => self.migration.credentials = on,
            M::Export => {
                let passphrase =
                    zeroize::Zeroizing::new(Self::value(&self.migration.passphrase, cx));
                let credentials = self.migration.credentials;
                if credentials && passphrase.is_empty() {
                    self.migration_status(
                        false,
                        t!("manage-backup-credentials-need-passphrase"),
                        cx,
                    );
                    return;
                }
                if !passphrase.is_empty() && passphrase.chars().count() < backup::MIN_PASSPHRASE {
                    self.migration_status(
                        false,
                        t!(
                            "manage-backup-passphrase-too-short",
                            min = backup::MIN_PASSPHRASE
                        ),
                        cx,
                    );
                    return;
                }
                let name = format!(
                    "Picacho {}.{}",
                    chrono::Local::now().format("%Y-%m-%d"),
                    backup::EXTENSION
                );
                let files = self.backup_files();
                // Not left in the field once taken.
                Self::set(&self.migration.passphrase, "", w, cx);
                let start = self.save_start();
                self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
                    this.migration_run(cx, move |b| {
                        let options = ExportOptions {
                            passphrase: (!passphrase.is_empty()).then(|| passphrase.clone()),
                            credentials,
                        };
                        let exported = b.export_backup(target.path(), &options, &files)?;
                        target.commit()?;
                        Ok(exported.notice(true))
                    });
                });
            }
            M::Import => {
                let picker = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: false,
                    prompt: Some(t!("migration-restore").into()),
                });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = picker.await
                        && let Some(path) = paths.into_iter().next()
                    {
                        let _ =
                            this.update(cx, |this, cx| match Backend::backup_is_sealed(&path) {
                                Ok(true) => {
                                    this.migration.pending = Some(path);
                                    this.migration_status(
                                        true,
                                        t!("manage-backup-needs-passphrase"),
                                        cx,
                                    );
                                }
                                Ok(false) => {
                                    this.migration.pending = Some(path);
                                    this.restore_backup(cx);
                                }
                                Err(e) => this.migration_status(false, format!("{e:#}"), cx),
                            });
                    }
                })
                .detach();
            }
            M::Restore => self.restore_backup_with(Some(w), cx),
            M::CancelRestore => {
                self.migration.pending = None;
                self.migration.status = None;
            }
            M::RestoreSettings(on) => self.migration.restore.settings = on,
            M::RestoreAccounts(on) => self.migration.restore.accounts = on,
            M::RestoreCredentials(on) => self.migration.restore.credentials = on,
            M::ExportArchive => self.export_archive(w, cx),
            M::StopArchive => self.migration.archive_cancel.store(true, Ordering::Relaxed),
            M::OpenArchive => self.open_archive(w, cx),
            M::ScheduleFrequency(f) => {
                self.migration.schedule.frequency = f;
                self.save_schedule(cx);
            }
            M::ScheduleContents(what) => {
                self.migration.schedule.contents = what;
                self.save_schedule(cx);
            }
            M::ScheduleDestination(to) => {
                self.migration.schedule.destination = to;
                self.save_schedule(cx);
            }
            M::ScheduleKeep(keep) => {
                self.migration.schedule.keep = keep;
                self.save_schedule(cx);
            }
            M::ScheduleCredentials(on) => {
                self.migration.schedule.credentials = on;
                self.save_schedule(cx);
            }
            M::ScheduleFolder => {
                // Android: the document picker, keeping access past restarts.
                #[cfg(target_os = "android")]
                self.task(
                    cx,
                    |_| {
                        Ok(crate::android::pick_lasting_folder()?.map(|uri| {
                            let name = crate::android::SaveFolder::from_uri(&uri)
                                .name()
                                .unwrap_or_default();
                            (uri, name)
                        }))
                    },
                    |this, result, cx| match result {
                        Ok(Some((uri, name))) => {
                            this.migration.schedule.folder = uri;
                            this.migration.schedule.folder_label = name;
                            this.migration.schedule.destination = Destination::Folder;
                            this.save_schedule(cx);
                        }
                        Ok(None) => {}
                        Err(e) => this.migration_status(false, format!("{e:#}"), cx),
                    },
                );
                #[cfg(not(target_os = "android"))]
                {
                    let picker = cx.prompt_for_paths(PathPromptOptions {
                        files: false,
                        directories: true,
                        multiple: false,
                        prompt: Some(t!("migration-schedule-choose-folder").into()),
                    });
                    cx.spawn(async move |this, cx| {
                        if let Ok(Ok(Some(paths))) = picker.await
                            && let Some(path) = paths.into_iter().next()
                        {
                            let _ = this.update(cx, |this, cx| {
                                this.migration.schedule.folder = path.display().to_string();
                                this.migration.schedule.folder_label.clear();
                                this.migration.schedule.destination = Destination::Folder;
                                this.save_schedule(cx);
                            });
                        }
                    })
                    .detach();
                }
            }
            M::SaveSchedulePassphrase => {
                let passphrase =
                    zeroize::Zeroizing::new(Self::value(&self.migration.schedule_passphrase, cx));
                if passphrase.chars().count() < backup::MIN_PASSPHRASE {
                    self.migration_status(
                        false,
                        t!(
                            "manage-backup-passphrase-too-short",
                            min = backup::MIN_PASSPHRASE
                        ),
                        cx,
                    );
                    return;
                }
                Self::set(&self.migration.schedule_passphrase, "", w, cx);
                self.task(
                    cx,
                    move |_| schedule::set_passphrase(Some(&passphrase)),
                    |this, result, cx| match result {
                        Ok(()) => {
                            this.migration.schedule_passphrase_kept = true;
                            this.migration_status(
                                true,
                                t!("migration-schedule-passphrase-saved"),
                                cx,
                            );
                        }
                        Err(e) => this.migration_status(false, format!("{e:#}"), cx),
                    },
                );
            }
            M::ForgetSchedulePassphrase => {
                self.task(
                    cx,
                    |_| schedule::set_passphrase(None),
                    |this, result, cx| match result {
                        Ok(()) => {
                            this.migration.schedule_passphrase_kept = false;
                            this.migration.status = None;
                            cx.notify();
                        }
                        Err(e) => this.migration_status(false, format!("{e:#}"), cx),
                    },
                );
            }
            M::BackUpNow => {
                if self.migration.schedule_making {
                    return;
                }
                self.migration.schedule_making = true;
                self.migration.status = None;
                let cancel = self.migration.schedule_cancel.clone();
                self.task(
                    cx,
                    move |b| {
                        let (tell, told) = std::sync::mpsc::channel();
                        ensure!(
                            schedule::start(b, cancel, move |result| {
                                let _ = tell.send(result);
                            }),
                            t!("migration-schedule-already-running")
                        );
                        told.recv().unwrap_or_else(|_| {
                            Err(anyhow::anyhow!(t!("migration-schedule-stopped")))
                        })
                    },
                    |this, result, cx| {
                        this.migration.schedule_making = false;
                        this.migration.schedule_status =
                            schedule::Status::load(&this.backend.store);
                        match result {
                            Ok(status) => this.migration_status(
                                true,
                                t!(
                                    "migration-schedule-made",
                                    name = status.last_name,
                                    place = status.last_place
                                ),
                                cx,
                            ),
                            Err(e) => this.migration_status(false, format!("{e:#}"), cx),
                        }
                    },
                );
            }
            M::Scan => {
                if self.migration.busy {
                    return;
                }
                self.migration.busy = true;
                self.migration.status = None;
                self.task(
                    cx,
                    |_| Ok(crate::manage::backend::importers::scan()),
                    |this, result: anyhow::Result<Vec<FoundProfile>>, cx| {
                        this.migration.busy = false;
                        this.migration.scanned = true;
                        this.migration.excluded.clear();
                        this.migration.found = result.unwrap_or_default();
                        if this.migration.found.is_empty() {
                            this.migration_status(true, t!("migration-nothing-found"), cx);
                        }
                        this.read_import_choices(cx);
                        cx.notify();
                    },
                );
            }
            M::ScanPath => {
                let picker = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: true,
                    multiple: false,
                    prompt: Some(t!("migration-choose").into()),
                });
                cx.spawn(async move |this, cx| {
                    if let Ok(Ok(Some(paths))) = picker.await
                        && let Some(path) = paths.into_iter().next()
                    {
                        let _ = this.update(cx, |this, cx| {
                            this.migration.busy = true;
                            this.task(
                                cx,
                                move |_| crate::manage::backend::importers::scan_path(&path),
                                |this, result, cx| {
                                    this.migration.busy = false;
                                    this.migration.scanned = true;
                                    match result {
                                        Ok(found) => {
                                            this.migration.found.retain(|p| p.path != found.path);
                                            this.migration.excluded.clear();
                                            this.migration.found.insert(0, found);
                                            this.migration.status = None;
                                            this.read_import_choices(cx);
                                        }
                                        Err(e) => {
                                            this.migration_status(false, format!("{e:#}"), cx)
                                        }
                                    }
                                    cx.notify();
                                },
                            );
                        });
                    }
                })
                .detach();
            }
            M::SetUp(p, a) => {
                let Some(found) = self
                    .migration
                    .found
                    .get(p)
                    .and_then(|f| f.accounts.get(a))
                    .cloned()
                else {
                    return;
                };
                self.set_up_found(found, w, cx);
            }
            M::ToggleMailbox(p, m) => {
                if !self.migration.excluded.remove(&(p, m)) {
                    self.migration.excluded.insert((p, m));
                }
            }
            M::ToggleMailboxes(p) => {
                let count = self.migration.found.get(p).map_or(0, |f| f.mailboxes.len());
                let any_in = (0..count).any(|m| !self.migration.excluded.contains(&(p, m)));
                for m in 0..count {
                    if any_in {
                        self.migration.excluded.insert((p, m));
                    } else {
                        self.migration.excluded.remove(&(p, m));
                    }
                }
            }
            M::Target(target) => self.migration.target = Some(target),
            M::ImportMail(p) => {
                if self.migration.importing.is_some() {
                    return;
                }
                let into = match self.import_target() {
                    Some(MailTarget::LocalFolders) => ImportInto::LocalFolders,
                    Some(MailTarget::Account(id)) => {
                        match self.accounts.iter().find(|a| a.id == id) {
                            Some(a) => ImportInto::Account(Box::new(a.clone())),
                            None => {
                                self.migration_status(false, t!("migration-choose-account"), cx);
                                return;
                            }
                        }
                    }
                    None => {
                        self.migration_status(false, t!("migration-choose-account"), cx);
                        return;
                    }
                };
                let local = matches!(into, ImportInto::LocalFolders);
                let Some(profile) = self.migration.found.get(p) else {
                    return;
                };
                let mailboxes: Vec<_> = profile
                    .mailboxes
                    .iter()
                    .enumerate()
                    .filter(|(m, _)| !self.migration.excluded.contains(&(p, *m)))
                    .map(|(_, mb)| mb.clone())
                    .collect();
                if mailboxes.is_empty() {
                    self.migration_status(false, t!("migration-choose-mailboxes"), cx);
                    return;
                }
                let progress = Arc::new(AtomicUsize::new(0));
                self.migration.importing = Some((p, mailboxes.len(), progress.clone()));
                self.migration.cancel = Arc::new(AtomicBool::new(false));
                self.migration.status = None;
                let cancel = self.migration.cancel.clone();
                // The count shown as the import goes.
                cx.spawn(async move |this, cx| {
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_millis(500))
                            .await;
                        let going = this
                            .update(cx, |this, cx| {
                                cx.notify();
                                this.migration.importing.is_some()
                            })
                            .unwrap_or(false);
                        if !going {
                            break;
                        }
                    }
                })
                .detach();
                self.task(
                    cx,
                    move |b| {
                        b.import_found(&into, &mailboxes, &cancel, &|i| {
                            progress.store(i, Ordering::Relaxed)
                        })
                    },
                    move |this, result, cx| {
                        this.migration.importing = None;
                        match result {
                            Ok(done) => this.migration_status(done.ok(), done.notice(), cx),
                            Err(e) => this.migration_status(false, format!("{e:#}"), cx),
                        }
                        if local {
                            this.reload_local_if_loaded(cx);
                        } else {
                            this.refresh(cx);
                        }
                    },
                );
            }
            M::CancelImport => self.migration.cancel.store(true, Ordering::Relaxed),
            M::ImportContacts(p) => {
                let Some(books) = self.migration.found.get(p).map(|f| f.address_books.clone())
                else {
                    return;
                };
                self.migration_run(cx, move |b| {
                    let n = b.import_found_contacts(&books)?;
                    Ok(t!("migration-contacts-imported", count = n))
                });
            }
            M::CalendarTarget(href) => self.migration.calendar_target = href,
            M::TaskTarget(href) => self.migration.task_target = href,
            M::ImportCalendars(p) => {
                if self.migration.importing_calendars.is_some() {
                    return;
                }
                let Some(calendars) = self.migration.found.get(p).map(|f| f.calendars.clone())
                else {
                    return;
                };
                if calendars.is_empty() {
                    return;
                }
                let calendar = self.migration.calendar_target.clone();
                let tasks = self.migration.task_target.clone();
                let progress = Arc::new(AtomicUsize::new(0));
                self.migration.importing_calendars = Some((p, calendars.len(), progress.clone()));
                self.migration.cancel = Arc::new(AtomicBool::new(false));
                self.migration.status = None;
                let cancel = self.migration.cancel.clone();
                self.task(
                    cx,
                    move |b| {
                        b.import_found_calendars(
                            &calendars,
                            calendar.as_deref(),
                            tasks.as_deref(),
                            &cancel,
                            &|i| progress.store(i, Ordering::Relaxed),
                        )
                    },
                    move |this, result, cx| {
                        this.migration.importing_calendars = None;
                        match result {
                            Ok(done) => this.migration_status(done.ok(), done.notice(), cx),
                            Err(e) => this.migration_status(false, format!("{e:#}"), cx),
                        }
                        cx.notify();
                    },
                );
            }
            M::ImportRules(p) => {
                let Some(filters) = self.migration.found.get(p).map(|f| f.filters.clone()) else {
                    return;
                };
                let store = self.backend.store.clone();
                let made = crate::manage::backend::importers::found_rules_for(
                    &filters,
                    &self.accounts,
                    &|id| store.folders(id),
                    &self.org.rules,
                );
                let notice = made.notice();
                let any = !made.rules.is_empty();
                self.org.rules.extend(made.rules);
                if any {
                    self.save_org(cx);
                }
                self.migration_status(any || made.already > 0, notice, cx);
            }
            M::ImportKeys(p) => {
                let Some(keys) = self.migration.found.get(p).and_then(|f| f.keys.clone()) else {
                    return;
                };
                let password =
                    zeroize::Zeroizing::new(Self::value(&self.migration.key_password, cx));
                Self::set(&self.migration.key_password, "", w, cx);
                self.migration_run(cx, move |b| {
                    let done = b.import_found_keys(&keys, &password)?;
                    Ok(Self::keys_notice(&done))
                });
            }
            M::SyncThrough(account) => {
                let groups = self.backend.settings_sync().groups;
                let chosen = account.clone();
                self.migration_run(cx, move |b| {
                    b.set_settings_sync(&chosen, &groups)?;
                    if chosen.is_empty() {
                        return Ok(t!("migration-sync-off").to_owned());
                    }
                    b.sync_settings(true)?;
                    Ok(t!("migration-sync-on").to_owned())
                });
            }
            M::SyncGroup(group) => {
                let mut config = self.backend.settings_sync();
                if group.sealed_only() && !config.encrypted {
                    return;
                }
                if let Some(i) = config.groups.iter().position(|g| *g == group) {
                    config.groups.remove(i);
                } else {
                    config.groups.push(group);
                }
                if let Err(e) = self
                    .backend
                    .set_settings_sync(&config.account, &config.groups)
                {
                    self.migration_status(false, format!("{e:#}"), cx);
                }
            }
            M::SyncNow => {
                self.migration_run(cx, |b| {
                    b.sync_settings(true)?;
                    Ok(t!("migration-synced").to_owned())
                });
            }
            M::SetSyncPassphrase => {
                if self.migration.busy {
                    return;
                }
                let passphrase =
                    zeroize::Zeroizing::new(Self::value(&self.migration.sync_passphrase, cx));
                if passphrase.chars().count() < settings_sync::MIN_PASSPHRASE {
                    self.migration_status(
                        false,
                        t!(
                            "manage-settings-sync-passphrase-too-short",
                            min = settings_sync::MIN_PASSPHRASE
                        ),
                        cx,
                    );
                    return;
                }
                Self::set(&self.migration.sync_passphrase, "", w, cx);
                let changing = self.backend.settings_sync().encrypted;
                self.migration_run(cx, move |b| {
                    b.set_settings_sync_passphrase(&passphrase)?;
                    b.sync_settings(true)?;
                    Ok(if changing {
                        t!("migration-sync-passphrase-changed")
                    } else {
                        t!("migration-sync-encrypted")
                    }
                    .to_owned())
                });
            }
            M::TurnOffSyncEncryption => {
                self.migration_run(cx, |b| {
                    b.turn_off_settings_sync_encryption()?;
                    b.sync_settings(true)?;
                    Ok(t!("migration-sync-unencrypted").to_owned())
                });
            }
            M::Maildir(on) => {
                if self.migration.busy {
                    return;
                }
                self.migration.busy = true;
                self.migration.status = None;
                self.migration.upkept = None;
                self.task(
                    cx,
                    move |b| {
                        b.store.set_maildir(on)?;
                        // A first step at once, so the page says how it goes.
                        b.store.maildir_step()?;
                        b.store.maildir_status()
                    },
                    move |this, result, cx| {
                        this.migration.busy = false;
                        match result {
                            Ok(status) => {
                                this.migration.maildir = status;
                                let text = if on {
                                    t!("migration-maildir-on")
                                } else {
                                    t!("migration-maildir-off")
                                };
                                this.migration_status(true, text, cx);
                            }
                            Err(e) => this.migration_status(false, format!("{e:#}"), cx),
                        }
                    },
                );
            }
            M::RevealMaildir => {
                let root = self.backend.store.maildir_root().to_owned();
                if root.exists() {
                    cx.reveal_path(&root);
                }
            }
        }
        cx.notify();
    }

    /// On the window's 20-second timer: shares settings when it's time
    /// (`Backend::sync_settings` decides), keeps Maildir storage (moving
    /// sources a few steps at a time while switching), and reads their
    /// state for the page.
    pub(super) fn migration_tick(&mut self, cx: &mut Context<Self>) {
        let moving = self.migration.maildir.moving();
        let every = if moving {
            Duration::from_secs(20)
        } else {
            Duration::from_secs(60)
        };
        if self.migration.upkept.is_some_and(|at| at.elapsed() < every) {
            return;
        }
        self.migration.upkept = Some(std::time::Instant::now());
        let stop = self.migration.cancel.clone();
        // What the page shows is counted only while it's open, or sources
        // are moving.
        let count = moving || (self.page == Page::Backup && self.modal == Some(Modal::Settings));
        let backup_cancel = self.migration.schedule_cancel.clone();
        // The keychain is asked once, then while the page is open.
        let ask_keychain = !cfg!(test) && (count || !self.migration.schedule_passphrase_known);
        self.task(
            cx,
            move |b| {
                // A scheduled backup that's due, on a thread of its own.
                schedule::start_if_due(b.clone(), backup_cancel, |result| {
                    if let Err(e) = result {
                        eprintln!("Picacho: the scheduled backup couldn't be made: {e:#}");
                    }
                });
                if let Err(e) = b.sync_settings(false) {
                    eprintln!("Picacho: couldn't share settings: {e:#}");
                }
                if let Err(e) = b.store.maildir_upkeep(50, &|| stop.load(Ordering::Relaxed)) {
                    eprintln!("Picacho: Maildir storage: {e:#}");
                }
                if let Err(e) = b.local_upkeep(500, &|| stop.load(Ordering::Relaxed)) {
                    eprintln!("Picacho: Local Folders: {e:#}");
                }
                let maildir = if count {
                    Some(b.store.maildir_status()?)
                } else {
                    None
                };
                let notebooks = b.settings_sync();
                let left_out =
                    (count && notebooks.on() && notebooks.active().contains(&Group::Notebooks))
                        .then(|| b.shared_notebooks_left_out());
                let kept = ask_keychain.then(schedule::has_passphrase);
                let backups = (
                    schedule::Status::load(&b.store),
                    schedule::making_anywhere(&b.store),
                    kept,
                );
                Ok((b.settings_sync_status(), maildir, backups, left_out))
            },
            |this, result, cx| {
                if let Ok((sync, maildir, (status, making, kept), left_out)) = result {
                    this.migration.sync_status = sync;
                    if let Some(left_out) = left_out {
                        this.migration.notebooks_left_out = left_out;
                    }
                    if let Some(maildir) = maildir {
                        this.migration.maildir = maildir;
                    }
                    this.migration.schedule_status = status;
                    this.migration.schedule_making = making;
                    if let Some(kept) = kept {
                        this.migration.schedule_passphrase_kept = kept;
                        this.migration.schedule_passphrase_known = true;
                    }
                    cx.notify();
                }
                this.adopt_synced_settings(cx);
            },
        );
    }

    /// Reads again what Settings Sync took from another computer since the
    /// window last looked (here or in the background process), so the
    /// window shows it and never writes its older copy back over it.
    /// Appearance and Reading & Privacy apply at the next launch, as ever
    /// (but how fast mail is read aloud, at once).
    pub(super) fn adopt_synced_settings(&mut self, cx: &mut Context<Self>) {
        let now = settings_sync::applied_at(&self.backend.store);
        if now == self.migration.applied {
            return;
        }
        let changed: Vec<Group> = Group::ALL
            .into_iter()
            .filter(|g| now.get(g) != self.migration.applied.get(g))
            .collect();
        self.migration.applied = now;
        let store = self.backend.store.clone();
        for group in changed {
            match group {
                // Read aloud's speed applies at once; the rest at the next
                // launch.
                Group::Reading => {
                    self.read_aloud.settings = crate::manage::speech::Settings::load(&store);
                }
                Group::Appearance => {}
                Group::Organizing => {
                    self.org = crate::manage::organize::Organizing::load(&store);
                    self.org.adopt_accounts(&self.accounts);
                    self.control = crate::manage::inbox_control::InboxControl::load(&store);
                    self.labels = crate::manage::label_colors::LabelColors::load(&store);
                    self.filter(cx);
                }
                Group::Workspaces => {
                    self.workspaces = crate::manage::workspaces::Workspaces::load(&store);
                    let ids: Vec<String> = self.accounts.iter().map(|a| a.id.clone()).collect();
                    if !ids.is_empty() {
                        self.workspaces.reconcile(&ids);
                    }
                    self.ws_ui.applied = self.workspaces.current().map(|w| w.id.clone());
                    self.workspace_shown(cx);
                }
                Group::Cleanup => self.reload_retention(),
                Group::Junk => {
                    self.junk.settings = crate::manage::junk::JunkSettings::load(&store);
                    self.junk.stats = None;
                }
                Group::LocalAi => {
                    let history = crate::manage::local_ai::reply_history(&store);
                    if history != self.reply_history {
                        self.reply_history = history;
                        self.reply_history_rev += 1;
                    }
                    self.reload_sort_learning(cx);
                }
                // Taken in another process, maybe: the Notes view reads
                // its notebooks again.
                Group::Notebooks => self.notes.forget_shown(),
            }
        }
        cx.notify();
    }

    /// Settings → Backup & Sync.
    pub(super) fn migration_page(&self, cx: &Context<Self>) -> AnyElement {
        let ui = &self.migration;
        let c = self.colors();
        let act = |a: MigrationAction| Action::Migration(a);
        let caption = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut column = self.settings_column();
        if let Some((ok, text)) = &ui.status {
            column = column.child(
                div()
                    .id("migration-status")
                    .debug_selector(|| "migration-status".into())
                    .role(if *ok { Role::Status } else { Role::Alert })
                    .px_3()
                    .py_2()
                    .rounded(px(radius_md()))
                    .bg(rgb(c.surface))
                    .text_size(c.ts(12.))
                    .text_color(rgb(if *ok { c.text } else { c.danger }))
                    .child(text.clone()),
            );
        }
        if let Some(registry) = &ui.registry {
            column = column.child(
                self.settings_group(t!("migration-profiles"), self.profile_rows(registry, cx)),
            );
        }
        column = column.child(self.settings_group(t!("migration-backup"), self.backup_rows(cx)));
        column =
            column.child(self.settings_group(t!("migration-schedule"), self.schedule_rows(cx)));
        if !self.mobile.on {
            column = column
                .child(self.settings_group(t!("migration-other-apps"), self.other_app_rows(cx)));
        }
        column = column.child(self.settings_group(t!("mail-move-title"), self.mail_move_rows(cx)));
        column = column.child(self.settings_group(t!("pim-move-title"), self.pim_move_rows(cx)));
        column =
            column.child(self.settings_group(t!("migration-settings-sync"), self.sync_rows(cx)));
        // Storage.
        let encrypted = self.backend.store.encrypted();
        let status = &ui.maildir;
        let mut storage = Rows::new().row(self.switch_setting(
            t!("migration-maildir"),
            if encrypted {
                t!("manage-maildir-not-while-encrypted")
            } else {
                t!("migration-maildir-caption")
            },
            "migration-maildir".into(),
            status.on,
            act(MigrationAction::Maildir(!status.on && !encrypted)),
            cx,
        ));
        let state = if status.moving() {
            if status.on {
                t!("migration-maildir-moving-out", count = status.in_database)
            } else {
                t!("migration-maildir-moving-in", count = status.in_files)
            }
        } else if status.on {
            t!("migration-maildir-kept", count = status.in_files)
        } else {
            t!("migration-maildir-in-database").to_owned()
        };
        storage = storage.row(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(caption(state).flex_1().min_w(px(200.)))
                .when(status.on || status.in_files > 0, |d| {
                    d.child(
                        caption(self.backend.store.maildir_root().display().to_string())
                            .min_w(px(200.)),
                    )
                    .when(!self.mobile.on, |d| {
                        d.child(self.button(
                            "migration-reveal-maildir",
                            t!("migration-show-folder"),
                            "external",
                            act(MigrationAction::RevealMaildir),
                            false,
                            cx,
                        ))
                    })
                }),
        );
        column = column.child(self.settings_group(t!("migration-storage"), storage));
        column.into_any_element()
    }

    fn profile_rows(&self, registry: &Registry, cx: &Context<Self>) -> Rows {
        let ui = &self.migration;
        let c = self.colors();
        let act = |a: MigrationAction| Action::Migration(a);
        let here = &self.backend.store.path;
        let start = registry.start_with();
        let mut rows = Rows::new().row(
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!("migration-profiles-caption")),
        );
        for profile in registry.list() {
            let current = crate::manage::profiles::same_path(&profile.path, here);
            let id = profile.id.clone();
            let mut buttons = div().flex().flex_wrap().gap_2();
            if !current {
                buttons = buttons.child(self.button(
                    format!("profile-open-{id}"),
                    t!("migration-open"),
                    "external",
                    act(MigrationAction::OpenProfile(id.clone())),
                    false,
                    cx,
                ));
            }
            buttons = buttons.child(self.button(
                format!("profile-rename-{id}"),
                if ui.renaming.as_deref() == Some(id.as_str()) {
                    t!("migration-save-name")
                } else {
                    t!("profiles-rename")
                },
                "text",
                act(MigrationAction::RenameProfile(id.clone())),
                ui.renaming.as_deref() == Some(id.as_str()),
                cx,
            ));
            if id != start {
                buttons = buttons.child(self.button(
                    format!("profile-start-{id}"),
                    t!("profiles-start-by-default"),
                    "check",
                    act(MigrationAction::StartWith(id.clone())),
                    false,
                    cx,
                ));
            }
            if !current && !profile.is_default() {
                for delete in [false, true] {
                    let asked = ui.removing == Some((id.clone(), delete));
                    let label = match (delete, asked) {
                        (false, false) => t!("profiles-unlist"),
                        (false, true) => t!("profiles-confirm-unlist"),
                        (true, false) => t!("profiles-delete"),
                        (true, true) => t!("profiles-confirm-delete"),
                    };
                    buttons = buttons.child(self.button(
                        format!("profile-remove-{id}-{delete}"),
                        label,
                        "trash",
                        act(MigrationAction::RemoveProfile(id.clone(), delete)),
                        asked,
                        cx,
                    ));
                }
            }
            let name = if current {
                t!("migration-this-profile", name = profile.name.clone())
            } else {
                profile.name.clone()
            };
            let mut caption = profile.path.display().to_string();
            if id == start {
                caption = crate::i18n::sentences(&caption, t!("profiles-starts-by-default"));
            }
            rows = rows.row(self.setting(&name, &caption, buttons));
            if ui.removing.as_ref().is_some_and(|(r, d)| r == &id && *d) {
                rows = rows.row(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(t!("profiles-delete-warning")),
                );
            }
        }
        let field = div()
            .id("migration-profile-name")
            .debug_selector(|| "migration-profile-name".into())
            .w(px(240.))
            .max_w_full()
            .child(super::field(Input::new(&ui.profile_name), c, false));
        let mut edit = div().flex().flex_wrap().items_center().gap_2().child(field);
        if ui.renaming.is_some() || ui.removing.is_some() {
            edit = edit.child(self.button(
                "migration-profile-cancel",
                t!("migration-cancel"),
                "close",
                act(MigrationAction::CancelProfileEdit),
                false,
                cx,
            ));
        } else {
            edit = edit
                .child(self.button(
                    "migration-new-profile",
                    t!("profiles-create"),
                    "plus",
                    act(MigrationAction::NewProfile),
                    true,
                    cx,
                ))
                .child(self.button(
                    "migration-add-profile",
                    t!("migration-add-existing"),
                    "upload",
                    act(MigrationAction::AddExistingProfile),
                    false,
                    cx,
                ));
        }
        rows.row(edit).row(self.switch_setting(
            t!("profiles-ask-at-start"),
            t!("migration-ask-caption"),
            "migration-ask-at-start".into(),
            registry.ask_at_start,
            act(MigrationAction::AskAtStart(!registry.ask_at_start)),
            cx,
        ))
    }

    fn backup_rows(&self, cx: &Context<Self>) -> Rows {
        let ui = &self.migration;
        let c = self.colors();
        let act = |a: MigrationAction| Action::Migration(a);
        let field = div()
            .id("migration-passphrase")
            .debug_selector(|| "migration-passphrase".into())
            .w(px(260.))
            .max_w_full()
            .child(super::field(Input::new(&ui.passphrase), c, false));
        let mut rows = Rows::new()
            .row(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("migration-backup-caption")),
            )
            .row(self.setting_row(
                t!("migration-passphrase"),
                t!("migration-passphrase-caption"),
                field,
            ));
        if let Some(path) = &ui.pending {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            rows = rows
                .row(
                    self.setting(
                        &t!("migration-restore-from", name = name),
                        t!("migration-restore-caption"),
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(self.switch_setting(
                                t!("migration-restore-settings"),
                                "",
                                "migration-restore-settings".into(),
                                ui.restore.settings,
                                act(MigrationAction::RestoreSettings(!ui.restore.settings)),
                                cx,
                            ))
                            .child(self.switch_setting(
                                t!("migration-restore-accounts"),
                                "",
                                "migration-restore-accounts".into(),
                                ui.restore.accounts,
                                act(MigrationAction::RestoreAccounts(!ui.restore.accounts)),
                                cx,
                            ))
                            .child(self.switch_setting(
                                t!("migration-restore-credentials"),
                                "",
                                "migration-restore-credentials".into(),
                                ui.restore.credentials,
                                act(MigrationAction::RestoreCredentials(!ui.restore.credentials)),
                                cx,
                            )),
                    ),
                )
                .row(
                    div()
                        .flex()
                        .justify_end()
                        .gap_2()
                        .child(self.button(
                            "migration-cancel-restore",
                            t!("migration-cancel"),
                            "close",
                            act(MigrationAction::CancelRestore),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            "migration-restore-now",
                            if ui.busy {
                                t!("migration-working")
                            } else {
                                t!("migration-restore-now")
                            },
                            "download",
                            act(MigrationAction::Restore),
                            true,
                            cx,
                        )),
                );
            return rows;
        }
        rows.row(self.switch_setting(
            t!("migration-include-credentials"),
            t!("migration-include-credentials-caption"),
            "migration-include-credentials".into(),
            ui.credentials,
            act(MigrationAction::IncludeCredentials(!ui.credentials)),
            cx,
        ))
        .row(
            div()
                .flex()
                .flex_wrap()
                .justify_end()
                .gap_2()
                .child(self.button(
                    "migration-import-backup",
                    t!("migration-restore"),
                    "download",
                    act(MigrationAction::Import),
                    false,
                    cx,
                ))
                .child(self.button(
                    "migration-export-backup",
                    if ui.busy {
                        t!("migration-working")
                    } else {
                        t!("migration-export")
                    },
                    "upload",
                    act(MigrationAction::Export),
                    true,
                    cx,
                )),
        )
        .row(self.archive_row(cx))
    }

    /// A full archive: what it holds, and making one (or how far it has
    /// got), or opening a sealed one.
    fn archive_row(&self, cx: &Context<Self>) -> Div {
        let ui = &self.migration;
        let c = self.colors();
        let act = |a: MigrationAction| Action::Migration(a);
        let control = match &ui.archiving {
            Some(progress) => div()
                .flex()
                .flex_wrap()
                .items_center()
                .justify_end()
                .gap_2()
                .child(
                    div()
                        .id("migration-archiving")
                        .debug_selector(|| "migration-archiving".into())
                        .role(Role::Status)
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!(
                            "migration-archiving",
                            at = (progress.done.load(Ordering::Relaxed) + 1)
                                .min(progress.total.load(Ordering::Relaxed).max(1)),
                            total = progress.total.load(Ordering::Relaxed).max(1)
                        )),
                )
                .child(self.button(
                    "migration-stop-archive",
                    t!("migration-stop"),
                    "close",
                    act(MigrationAction::StopArchive),
                    false,
                    cx,
                )),
            None => div()
                .flex()
                .flex_wrap()
                .justify_end()
                .gap_2()
                .child(self.button(
                    "migration-open-archive",
                    t!("migration-archive-open"),
                    "download",
                    act(MigrationAction::OpenArchive),
                    false,
                    cx,
                ))
                .child(self.button(
                    "migration-export-archive",
                    t!("migration-archive-export"),
                    "upload",
                    act(MigrationAction::ExportArchive),
                    true,
                    cx,
                )),
        };
        self.setting(
            t!("migration-archive"),
            t!("migration-archive-caption"),
            control,
        )
    }

    /// Settings → Backup & Sync → Scheduled Backups.
    fn schedule_rows(&self, cx: &Context<Self>) -> Rows {
        let ui = &self.migration;
        let s = &ui.schedule;
        let c = self.colors();
        let act = |a: MigrationAction| Action::Migration(a);
        let caption = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut rows = Rows::new()
            .row(caption(t!("migration-schedule-caption").to_owned()))
            .row(
                self.setting(
                    t!("migration-schedule-how-often"),
                    "",
                    self.segmented(
                        "migration-schedule-frequency",
                        Frequency::ALL
                            .into_iter()
                            .map(|f| {
                                (
                                    f.label().to_owned(),
                                    act(MigrationAction::ScheduleFrequency(f)),
                                    s.frequency == f,
                                )
                            })
                            .collect(),
                        cx,
                    ),
                ),
            )
            .row(
                self.setting(
                    t!("migration-schedule-what"),
                    match s.contents {
                        What::Settings => t!("migration-schedule-settings-caption"),
                        What::Everything => t!("migration-schedule-everything-caption"),
                    },
                    self.segmented(
                        "migration-schedule-contents",
                        What::ALL
                            .into_iter()
                            .map(|what| {
                                (
                                    what.label().to_owned(),
                                    act(MigrationAction::ScheduleContents(what)),
                                    s.contents == what,
                                )
                            })
                            .collect(),
                        cx,
                    ),
                ),
            );
        // Where: a folder, or the cloud storage set up for large
        // attachments where it's one that keeps backups.
        let cloud = &self.compose_options.cloud;
        let cloud_ok = cloud.configured()
            && cloud.kind.available_here()
            && schedule::cloud_keeps_backups(cloud.kind);
        let cloud_label = if cloud_ok {
            cloud.host_label(|id| {
                self.accounts
                    .iter()
                    .find(|a| a.id == id)
                    .map(|a| a.email.clone())
            })
        } else {
            t!("migration-schedule-cloud").to_owned()
        };
        let where_caption = match s.destination {
            Destination::Folder if s.folder.trim().is_empty() => {
                if schedule::default_folder().is_some() {
                    t!("migration-schedule-device-folder").to_owned()
                } else {
                    t!("migration-schedule-no-folder").to_owned()
                }
            }
            Destination::Folder
                if schedule::is_document_folder(&s.folder) && !s.folder_label.trim().is_empty() =>
            {
                s.folder_label.clone()
            }
            Destination::Folder => s.folder.clone(),
            Destination::Cloud if cloud_ok => t!(
                "migration-schedule-cloud-caption",
                place = cloud_label.clone()
            ),
            Destination::Cloud => t!("migration-schedule-cloud-none").to_owned(),
        };
        let mut place = div().flex().flex_col().gap_2().child(self.segmented(
            "migration-schedule-destination",
            vec![
                (
                    t!("migration-schedule-folder").to_owned(),
                    act(MigrationAction::ScheduleDestination(Destination::Folder)),
                    s.destination == Destination::Folder,
                ),
                (
                    cloud_label,
                    act(MigrationAction::ScheduleDestination(Destination::Cloud)),
                    s.destination == Destination::Cloud,
                ),
            ],
            cx,
        ));
        // An iPhone or iPad keeps them in the app's own Documents.
        if s.destination == Destination::Folder && !cfg!(target_os = "ios") {
            place = place.child(div().flex().justify_end().child(self.button(
                "migration-schedule-choose-folder",
                t!("migration-schedule-choose-folder"),
                "folder-open",
                act(MigrationAction::ScheduleFolder),
                false,
                cx,
            )));
        }
        rows = rows.row(self.setting(t!("migration-schedule-where"), &where_caption, place));
        rows = rows.row(
            self.setting(
                t!("migration-schedule-keep"),
                t!("migration-schedule-keep-caption"),
                self.segmented(
                    "migration-schedule-keep",
                    [3u32, 7, 14, 30, 0]
                        .into_iter()
                        .map(|n| {
                            (
                                if n == 0 {
                                    t!("migration-schedule-keep-all").to_owned()
                                } else {
                                    n.to_string()
                                },
                                act(MigrationAction::ScheduleKeep(n)),
                                s.keep == n,
                            )
                        })
                        .collect(),
                    cx,
                ),
            ),
        );
        rows = rows.row(self.switch_setting(
            t!("migration-include-credentials"),
            t!("migration-schedule-credentials-caption"),
            "migration-schedule-credentials".into(),
            s.credentials,
            act(MigrationAction::ScheduleCredentials(!s.credentials)),
            cx,
        ));
        let field = div()
            .id("migration-schedule-passphrase")
            .debug_selector(|| "migration-schedule-passphrase".into())
            .w(px(260.))
            .max_w_full()
            .child(super::field(Input::new(&ui.schedule_passphrase), c, false));
        let mut passphrase = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(field)
            .child(self.button(
                "migration-schedule-save-passphrase",
                if ui.schedule_passphrase_kept {
                    t!("migration-schedule-change-passphrase")
                } else {
                    t!("migration-schedule-save-passphrase")
                },
                "lock",
                act(MigrationAction::SaveSchedulePassphrase),
                false,
                cx,
            ));
        if ui.schedule_passphrase_kept {
            passphrase = passphrase.child(self.button(
                "migration-schedule-forget-passphrase",
                t!("migration-schedule-forget-passphrase"),
                "trash",
                act(MigrationAction::ForgetSchedulePassphrase),
                false,
                cx,
            ));
        }
        rows = rows.row(self.setting(
            t!("migration-schedule-passphrase"),
            if ui.schedule_passphrase_kept {
                t!("migration-schedule-passphrase-kept")
            } else {
                t!("migration-schedule-passphrase-needed")
            },
            passphrase,
        ));
        // How the last one went, and Back Up Now.
        let status = &ui.schedule_status;
        let when = |ts: i64| {
            chrono::DateTime::from_timestamp(ts, 0)
                .map(|d| {
                    crate::i18n::dates::format(&d.with_timezone(&chrono::Local), t!("dates-full"))
                })
                .unwrap_or_default()
        };
        let (state, failed) = if ui.schedule_making {
            (t!("migration-schedule-making").to_owned(), false)
        } else if !status.error.is_empty() && status.last_try >= status.last_ok {
            (
                t!(
                    "migration-schedule-failed",
                    when = when(status.last_try),
                    error = status.error.clone()
                ),
                true,
            )
        } else if status.last_ok > 0 {
            (
                t!(
                    "migration-schedule-last",
                    when = when(status.last_ok),
                    place = status.last_place.clone()
                ),
                false,
            )
        } else {
            (t!("migration-schedule-never").to_owned(), false)
        };
        rows.row(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .id("migration-schedule-status")
                        .debug_selector(|| "migration-schedule-status".into())
                        .role(if failed { Role::Alert } else { Role::Status })
                        .flex_1()
                        .min_w(px(200.))
                        .text_size(c.ts(12.))
                        .text_color(rgb(if failed { c.danger } else { c.muted }))
                        .child(state),
                )
                .child(self.button(
                    "migration-back-up-now",
                    if ui.schedule_making {
                        t!("migration-working")
                    } else {
                        t!("migration-schedule-now")
                    },
                    "upload",
                    act(MigrationAction::BackUpNow),
                    true,
                    cx,
                )),
        )
    }

    fn other_app_rows(&self, cx: &Context<Self>) -> Rows {
        let ui = &self.migration;
        let c = self.colors();
        let act = |a: MigrationAction| Action::Migration(a);
        let caption = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut rows = Rows::new()
            .row(caption(t!("migration-other-apps-caption").to_owned()))
            .row(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap_2()
                    .child(self.button(
                        "migration-scan-path",
                        t!("migration-choose"),
                        "upload",
                        act(MigrationAction::ScanPath),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        "migration-scan",
                        if ui.busy && ui.importing.is_none() {
                            t!("migration-looking")
                        } else {
                            t!("migration-scan")
                        },
                        "refresh",
                        act(MigrationAction::Scan),
                        true,
                        cx,
                    )),
            );
        if ui.found.is_empty() {
            return rows;
        }
        // Where mail goes: one of the accounts, or Local Folders.
        let target = self.import_target();
        let mut targets: Vec<(String, Action, bool)> = self
            .accounts
            .iter()
            .filter(|a| !fwd::is_view(&a.id))
            .map(|a| {
                let this = MailTarget::Account(a.id.clone());
                let on = target.as_ref() == Some(&this);
                (a.email.clone(), act(MigrationAction::Target(this)), on)
            })
            .collect();
        targets.push((
            t!("migration-into-local-folders").to_owned(),
            act(MigrationAction::Target(MailTarget::LocalFolders)),
            target == Some(MailTarget::LocalFolders),
        ));
        let mailboxes_caption = if target == Some(MailTarget::LocalFolders) {
            t!("migration-mailboxes-local-caption")
        } else {
            t!("migration-mailboxes-caption")
        };
        for (p, profile) in ui.found.iter().enumerate() {
            let title = format!("{} — {}", profile.app.label(), profile.name);
            rows = rows.row(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(caption(profile.path.display().to_string()))
                    .children(profile.note.clone().map(|n| {
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.warning))
                            .child(n)
                    })),
            );
            for (i, a) in profile.accounts.iter().enumerate() {
                let added = a.added(&self.accounts);
                let detail = format!(
                    "{} · {}:{}",
                    if a.pop3 { "POP3" } else { "IMAP" },
                    a.incoming_host,
                    a.incoming_port
                );
                let control = if added {
                    caption(t!("migration-account-added").to_owned()).into_any_element()
                } else {
                    self.button(
                        format!("migration-set-up-{p}-{i}"),
                        t!("migration-set-up"),
                        "plus",
                        act(MigrationAction::SetUp(p, i)),
                        false,
                        cx,
                    )
                    .into_any_element()
                };
                let name = if a.name.is_empty() {
                    a.email.clone()
                } else {
                    format!("{} <{}>", a.name, a.email)
                };
                rows = rows.row(self.setting_row(&name, &detail, control));
            }
            if !profile.mailboxes.is_empty() {
                let mut list = div().flex().flex_col().gap_1();
                for (m, mailbox) in profile.mailboxes.iter().enumerate() {
                    let on = !ui.excluded.contains(&(p, m));
                    let count = if mailbox.messages > 0 {
                        t!("migration-messages", count = mailbox.messages)
                    } else if mailbox.bytes > 0 {
                        t!(
                            "migration-size",
                            size =
                                crate::i18n::decimal(mailbox.bytes as f64 / (1024.0 * 1024.0), 1)
                        )
                    } else {
                        String::new()
                    };
                    let label = mailbox.label();
                    let id = format!("migration-mailbox-{p}-{m}");
                    list = list.child(
                        div()
                            .id(SharedString::from(id.clone()))
                            .debug_selector(move || id.clone())
                            .role(Role::CheckBox)
                            .aria_label(label.clone())
                            .aria_toggled(if on { Toggled::True } else { Toggled::False })
                            .focusable()
                            .tab_stop(true)
                            .flex()
                            .items_center()
                            .gap_2()
                            .cursor_pointer()
                            .text_size(c.ts(12.))
                            .child(
                                div()
                                    .size(px(14.))
                                    .flex_shrink_0()
                                    .rounded(px(3.))
                                    .border_1()
                                    .border_color(rgb(if on { c.accent } else { c.border }))
                                    .when(on, |d| d.bg(rgb(c.accent)))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .when(on, |d| d.child(icon_el("check", 10., c.on_accent))),
                            )
                            .child(div().flex_1().min_w_0().truncate().child(label))
                            .child(div().text_color(rgb(c.muted)).child(count))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.handle(
                                    Action::Migration(MigrationAction::ToggleMailbox(p, m)),
                                    w,
                                    cx,
                                )
                            })),
                    );
                }
                rows = rows.row(
                    self.setting(
                        t!("migration-mailboxes"),
                        mailboxes_caption,
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                self.scroll_boxes
                                    .column(format!("migration-mailbox-list-{p}"))
                                    .max_h(px(220.))
                                    .child(list),
                            )
                            .child(div().flex().justify_end().child(self.button(
                                format!("migration-toggle-mailboxes-{p}"),
                                t!("migration-toggle-all"),
                                "select",
                                act(MigrationAction::ToggleMailboxes(p)),
                                false,
                                cx,
                            ))),
                    ),
                );
                let importing_here = ui.importing.as_ref().filter(|(ip, _, _)| *ip == p);
                let control = match importing_here {
                    Some((_, total, at)) => div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(caption(t!(
                            "migration-importing",
                            at = at.load(Ordering::Relaxed) + 1,
                            total = *total
                        )))
                        .child(self.button(
                            format!("migration-cancel-import-{p}"),
                            t!("migration-stop"),
                            "close",
                            act(MigrationAction::CancelImport),
                            false,
                            cx,
                        )),
                    None => div().child(self.button(
                        format!("migration-import-mail-{p}"),
                        t!("migration-import-mail"),
                        "download",
                        act(MigrationAction::ImportMail(p)),
                        true,
                        cx,
                    )),
                };
                rows = rows
                    .row(self.setting(
                        t!("migration-into"),
                        t!("migration-into-caption"),
                        self.dropdown(&format!("migration-target-{p}"), targets.clone(), cx),
                    ))
                    .row(div().flex().justify_end().child(control));
            }
            if !profile.address_books.is_empty() {
                let count: usize = profile.address_books.iter().map(|b| b.count).sum();
                let names: Vec<&str> = profile
                    .address_books
                    .iter()
                    .map(|b| b.name.as_str())
                    .collect();
                rows = rows.row(self.setting_row(
                    &t!("migration-contacts", count = count),
                    &names.join(", "),
                    self.button(
                        format!("migration-import-contacts-{p}"),
                        t!("migration-import-contacts"),
                        "contact",
                        act(MigrationAction::ImportContacts(p)),
                        false,
                        cx,
                    ),
                ));
            }
            if !profile.calendars.is_empty() {
                rows = rows.rows(self.found_calendar_rows(p, profile, cx));
            }
            if !profile.filters.is_empty() {
                let count: usize = profile.filters.iter().map(|f| f.rules.len()).sum();
                let names: Vec<&str> = profile.filters.iter().map(|f| f.name.as_str()).collect();
                rows = rows.row(self.setting_row(
                    &t!("migration-rules", count = count),
                    &names.join(", "),
                    self.button(
                        format!("migration-import-rules-{p}"),
                        t!("migration-import-rules"),
                        "filter",
                        act(MigrationAction::ImportRules(p)),
                        false,
                        cx,
                    ),
                ));
            }
            if let Some(keys) = &profile.keys {
                let detail = if keys.protected {
                    t!("migration-keys-caption-protected")
                } else {
                    t!("migration-keys-caption")
                };
                rows = rows.row(
                    self.setting(
                        &t!("migration-keys", own = keys.secret, others = keys.public),
                        detail,
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(keys.secret > 0, |d| {
                                d.child(
                                    div()
                                        .flex_1()
                                        .min_w(px(160.))
                                        .debug_selector(|| "migration-key-password".into())
                                        .child(super::field(
                                            Input::new(&ui.key_password),
                                            c,
                                            false,
                                        )),
                                )
                            })
                            .child(self.button(
                                format!("migration-import-keys-{p}"),
                                t!("migration-import-keys"),
                                "lock",
                                act(MigrationAction::ImportKeys(p)),
                                false,
                                cx,
                            )),
                    ),
                );
            }
        }
        rows
    }

    /// A found profile's calendars: what they hold, the calendar and task
    /// list they go to, and Import (or how it goes).
    fn found_calendar_rows(
        &self,
        p: usize,
        profile: &FoundProfile,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let ui = &self.migration;
        let c = self.colors();
        let act = |a: MigrationAction| Action::Migration(a);
        let caption = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let events: usize = profile.calendars.iter().map(|k| k.events).sum();
        let tasks: usize = profile.calendars.iter().map(|k| k.tasks).sum();
        let names: Vec<&str> = profile.calendars.iter().map(|k| k.name.as_str()).collect();
        let mut out: Vec<AnyElement> = Vec::new();
        out.push(
            self.setting_row(
                &t!("migration-calendars", events = events, tasks = tasks),
                &names.join(", "),
                div(),
            )
            .into_any_element(),
        );
        let choices = |id: &str,
                       options: &[(String, String)],
                       chosen: &Option<String>,
                       make: fn(Option<String>) -> MigrationAction| {
            let mut list = vec![(
                t!("migration-where-new-ones-go").to_owned(),
                act(make(None)),
                chosen.is_none(),
            )];
            list.extend(options.iter().map(|(href, name)| {
                (
                    name.clone(),
                    act(make(Some(href.clone()))),
                    chosen.as_deref() == Some(href.as_str()),
                )
            }));
            self.dropdown(id, list, cx)
        };
        if events > 0 {
            out.push(
                self.setting(
                    t!("migration-events-into"),
                    t!("migration-events-into-caption"),
                    choices(
                        &format!("migration-calendar-target-{p}"),
                        &ui.calendar_choices,
                        &ui.calendar_target,
                        MigrationAction::CalendarTarget,
                    ),
                )
                .into_any_element(),
            );
        }
        if tasks > 0 {
            out.push(
                self.setting(
                    t!("migration-tasks-into"),
                    t!("migration-tasks-into-caption"),
                    choices(
                        &format!("migration-task-target-{p}"),
                        &ui.task_choices,
                        &ui.task_target,
                        MigrationAction::TaskTarget,
                    ),
                )
                .into_any_element(),
            );
        }
        let importing_here = ui
            .importing_calendars
            .as_ref()
            .filter(|(ip, _, _)| *ip == p);
        let control = match importing_here {
            Some((_, total, at)) => div()
                .flex()
                .items_center()
                .gap_2()
                .child(caption(t!(
                    "migration-importing-calendar",
                    at = at.load(Ordering::Relaxed) + 1,
                    total = *total
                )))
                .child(self.button(
                    format!("migration-cancel-calendars-{p}"),
                    t!("migration-stop"),
                    "close",
                    act(MigrationAction::CancelImport),
                    false,
                    cx,
                )),
            None => div().child(self.button(
                format!("migration-import-calendars-{p}"),
                t!("migration-import-calendars"),
                "calendar",
                act(MigrationAction::ImportCalendars(p)),
                false,
                cx,
            )),
        };
        out.push(div().flex().justify_end().child(control).into_any_element());
        out
    }

    fn sync_rows(&self, cx: &Context<Self>) -> Rows {
        let ui = &self.migration;
        let c = self.colors();
        let act = |a: MigrationAction| Action::Migration(a);
        let config = self.backend.settings_sync();
        let mut choices = vec![(
            t!("migration-sync-off-choice").to_owned(),
            act(MigrationAction::SyncThrough(String::new())),
            !config.on(),
        )];
        choices.extend(
            self.accounts
                .iter()
                .filter(|a| Backend::shares_lists(a))
                .map(|a| {
                    (
                        a.email.clone(),
                        act(MigrationAction::SyncThrough(a.id.clone())),
                        a.id == config.account,
                    )
                }),
        );
        let rows = Rows::new()
            .row(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("migration-sync-caption")),
            )
            .row(self.setting(
                t!("migration-sync-through"),
                t!("migration-sync-through-caption"),
                self.dropdown("migration-sync-account", choices, cx),
            ));
        self.shown_with(
            rows,
            config.on(),
            t!("migration-sync-through"),
            |mut rows| {
                if let Some(problem) = ui.sync_status.problem {
                    rows = rows.row(
                        div()
                            .id("migration-sync-problem")
                            .debug_selector(|| "migration-sync-problem".into())
                            .role(Role::Alert)
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.danger))
                            .child(problem.to_string()),
                    );
                }
                rows = rows.row(self.sync_encryption(&config, ui.sync_status.problem, cx));
                let groups = Group::ALL
                    .into_iter()
                    .filter(|g| config.encrypted || !g.sealed_only());
                for group in groups {
                    let (title, caption) = match group {
                        Group::Appearance => (
                            t!("migration-sync-appearance"),
                            t!("migration-sync-appearance-caption"),
                        ),
                        Group::Reading => (
                            t!("migration-sync-reading"),
                            t!("migration-sync-reading-caption"),
                        ),
                        Group::Organizing => (
                            t!("migration-sync-organizing"),
                            t!("migration-sync-organizing-caption"),
                        ),
                        Group::Workspaces => (
                            t!("migration-sync-workspaces"),
                            t!("migration-sync-workspaces-caption"),
                        ),
                        Group::Cleanup => (
                            t!("migration-sync-cleanup"),
                            t!("migration-sync-cleanup-caption"),
                        ),
                        Group::LocalAi => (
                            t!("migration-sync-local-ai"),
                            t!("migration-sync-local-ai-caption"),
                        ),
                        Group::Junk => {
                            (t!("migration-sync-junk"), t!("migration-sync-junk-caption"))
                        }
                        Group::Notebooks => (
                            t!("migration-sync-notebooks"),
                            t!("migration-sync-notebooks-caption"),
                        ),
                    };
                    // Notes too many to share, said where they're chosen.
                    let caption: String = if group == Group::Notebooks && ui.notebooks_left_out > 0
                    {
                        t!(
                            "migration-sync-notebooks-left-out",
                            count = ui.notebooks_left_out
                        )
                    } else {
                        caption.to_owned()
                    };
                    let on = config.groups.contains(&group);
                    rows = rows.row(self.switch_setting(
                        title,
                        &caption,
                        format!("migration-sync-{group:?}").to_lowercase(),
                        on,
                        act(MigrationAction::SyncGroup(group)),
                        cx,
                    ));
                }
                let last = if ui.sync_status.at > 0 {
                    chrono::DateTime::from_timestamp(ui.sync_status.at, 0)
                        .map(|d| {
                            t!(
                                "migration-sync-last",
                                when = d
                                    .with_timezone(&chrono::Local)
                                    .format("%Y-%m-%d %H:%M")
                                    .to_string()
                            )
                        })
                        .unwrap_or_default()
                } else {
                    t!("migration-sync-not-yet").to_owned()
                };
                rows.row(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(180.))
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(last),
                        )
                        .child(self.button(
                            "migration-sync-now",
                            if ui.busy {
                                t!("migration-working")
                            } else {
                                t!("migration-sync-now")
                            },
                            "refresh",
                            act(MigrationAction::SyncNow),
                            false,
                            cx,
                        )),
                )
            },
        )
    }
}

impl MailApp {
    /// Settings Sync's encryption: the passphrase, set, changed or turned
    /// off.
    fn sync_encryption(
        &self,
        config: &settings_sync::SettingsSync,
        problem: Option<SyncProblem>,
        cx: &Context<Self>,
    ) -> Div {
        let ui = &self.migration;
        let c = self.colors();
        let act = |a: MigrationAction| Action::Migration(a);
        let field = div()
            .id("migration-sync-passphrase")
            .debug_selector(|| "migration-sync-passphrase".into())
            .w(px(260.))
            .max_w_full()
            .child(super::field(Input::new(&ui.sync_passphrase), c, false));
        // Encrypted and working: changing it; otherwise (off, or asking
        // for it) setting it.
        let set = !config.encrypted
            || matches!(
                problem,
                Some(SyncProblem::NeedsPassphrase | SyncProblem::WrongPassphrase)
            );
        let mut buttons = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(field)
            .child(self.button(
                "migration-sync-set-passphrase",
                if ui.busy {
                    t!("migration-working")
                } else if set {
                    t!("migration-sync-encrypt")
                } else {
                    t!("migration-sync-change-passphrase")
                },
                "lock",
                act(MigrationAction::SetSyncPassphrase),
                set,
                cx,
            ));
        if config.encrypted {
            buttons = buttons.child(self.button(
                "migration-sync-turn-off-encryption",
                t!("migration-sync-turn-off-encryption"),
                "unlock",
                act(MigrationAction::TurnOffSyncEncryption),
                false,
                cx,
            ));
        }
        self.setting(
            t!("migration-sync-encryption"),
            if config.encrypted {
                t!("migration-sync-encryption-on-caption")
            } else {
                t!("migration-sync-encryption-off-caption")
            },
            buttons,
        )
    }
}

#[cfg(test)]
impl MailApp {
    pub(super) fn migration_status_for_test(&self) -> Option<(bool, String)> {
        self.migration.status.clone()
    }
    pub(super) fn migration_found_for_test(&mut self, found: Vec<FoundProfile>) {
        self.migration.found = found;
        self.migration.scanned = true;
    }
    pub(super) fn migration_registry_for_test(&mut self, registry: Registry) {
        self.migration.registry = Some(registry);
    }
    pub(super) fn migration_sync_passphrase_for_test(&self) -> Entity<InputState> {
        self.migration.sync_passphrase.clone()
    }
    pub(super) fn migration_name_for_test(&self) -> Entity<InputState> {
        self.migration.profile_name.clone()
    }
    pub(super) fn migration_profiles_for_test(&self) -> Vec<crate::manage::profiles::Profile> {
        self.migration
            .registry
            .as_ref()
            .map(Registry::list)
            .unwrap_or_default()
    }
}
