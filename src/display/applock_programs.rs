//! Settings → Privacy → Programs on This Computer: how far programs that
//! ask Picacho through its command line may reach (`manage::automation`'s
//! `AutomationSettings`): Pause Agent Access (the one-click stop), the
//! capability tier, the accounts they see, the folders kept from them,
//! whether sign-in codes and secrets are hidden in what they read, and the
//! hidden folders they may use for files anyway (`allowed_folders`). The
//! organization's policy bounds the tiers offered and may turn the command
//! line off. Agent Activity below it shows the log of what programs asked
//! (`automation::audit`), read off the window's thread when the page
//! opens. Phones have no command line, and show neither.
use super::*;
use crate::manage::automation::{AUDIT_KEPT, AuditEntry, AutomationSettings, Client, Scope};
use crate::manage::model::Folder;

/// Agent Activity's entries shown at first, and added by Show More.
const ACTIVITY_PAGE: usize = 50;

/// The standard folders a person may keep from programs (the virtual
/// ones, Starred and All Mail, are made of these).
const FOLDERS: [Folder; 6] = [
    Folder::Inbox,
    Folder::Sent,
    Folder::Drafts,
    Folder::Archive,
    Folder::Junk,
    Folder::Trash,
];

/// What the page asks for.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::display) enum ProgramsAction {
    SetScope(Scope),
    /// Lets programs see the account with this id, or not.
    SetAccount(String, bool),
    /// Lists the folders of the account with this id (`None`: none).
    ShowFolders(Option<String>),
    /// Shows programs an account's folder (by `Mailbox::key`), or not.
    SetFolder(String, String, bool),
    SetRedactCodes(bool),
    SetRedactSecrets(bool),
    /// Pause Agent Access on (true) or off.
    SetPaused(bool),
    /// Asks for a folder programs may use though its path is hidden.
    AddAllowedFolder,
    /// Lets programs use this folder (as chosen) though it's hidden.
    AllowFolder(std::path::PathBuf),
    /// Takes a folder from those programs may use.
    RemoveAllowedFolder(std::path::PathBuf),
    /// Reads Agent Activity again.
    RefreshActivity,
    /// Shows more of Agent Activity's entries.
    MoreActivity,
    /// Forgets Agent Activity's entries.
    ClearActivity,
}

/// The page's state.
pub(in crate::display) struct ProgramsUi {
    pub(in crate::display) settings: AutomationSettings,
    /// The account whose folders are listed.
    folders_of: Option<String>,
    /// Agent Activity's entries, newest first, as last read.
    pub(in crate::display) activity: Vec<AuditEntry>,
    /// How many of them are shown.
    activity_shown: usize,
    /// They are being read (or forgotten).
    activity_loading: bool,
}

impl ProgramsUi {
    pub(in crate::display) fn new(store: &Store) -> Self {
        Self {
            settings: AutomationSettings::load(store),
            folders_of: None,
            activity: Vec::new(),
            activity_shown: ACTIVITY_PAGE,
            activity_loading: false,
        }
    }
}

/// A time as Agent Activity writes it.
fn when(at: i64) -> String {
    use crate::i18n::dates::Local as _;
    chrono::DateTime::from_timestamp(at, 0)
        .map(|t| t.with_timezone(&chrono::Local).local(t!("dates-full")))
        .unwrap_or_default()
}

/// Who asked, as Agent Activity says it.
fn client_label(client: Client) -> &'static str {
    match client {
        Client::Cli => t!("applock-activity-client-cli"),
        Client::Mcp => t!("applock-activity-client-mcp"),
        Client::Other => t!("applock-activity-client-other"),
    }
}

/// How a request ended, as Agent Activity says it.
fn status_label(entry: &AuditEntry) -> String {
    match entry.status.as_str() {
        "ok" => t!("applock-activity-status-ok").to_owned(),
        "partial" => t!("applock-activity-status-partial").to_owned(),
        "dry_run" => t!("applock-activity-status-dry-run").to_owned(),
        "paused" => t!("applock-activity-status-paused").to_owned(),
        // `encrypted`: written by betas before tiers were opt-in.
        "scope" | "encrypted" => t!("applock-activity-status-scope").to_owned(),
        "policy" => t!("applock-activity-status-policy").to_owned(),
        "locked" => t!("applock-activity-status-locked").to_owned(),
        "no_such_account" => t!("applock-activity-status-no-such-account").to_owned(),
        "no_such_message" => t!("applock-activity-status-no-such-message").to_owned(),
        "declined" => t!("applock-activity-status-declined").to_owned(),
        "confirmation_required" => t!("applock-activity-status-confirmation-required").to_owned(),
        "busy" => t!("applock-activity-status-busy").to_owned(),
        "cancelled" => t!("applock-activity-status-cancelled").to_owned(),
        "bad_request" | "too_large" | "unsupported" => {
            t!("applock-activity-status-unreadable").to_owned()
        }
        code => t!("applock-activity-status-failed", code = code),
    }
}

/// A tier's name, as the page offers it.
fn scope_label(scope: Scope) -> &'static str {
    match scope {
        Scope::Off => t!("applock-programs-scope-off"),
        Scope::ReadMetadata => t!("applock-programs-scope-read-metadata"),
        Scope::ReadBody => t!("applock-programs-scope-read-body"),
        Scope::TriageAndDrafts => t!("applock-programs-scope-triage-and-drafts"),
        Scope::PimWrite => t!("applock-programs-scope-pim-write"),
    }
}

/// What a tier lets programs do, said under the choice.
fn scope_caption(scope: Scope) -> &'static str {
    match scope {
        Scope::Off => t!("applock-programs-scope-off-caption"),
        Scope::ReadMetadata => t!("applock-programs-scope-read-metadata-caption"),
        Scope::ReadBody => t!("applock-programs-scope-read-body-caption"),
        Scope::TriageAndDrafts => t!("applock-programs-scope-triage-and-drafts-caption"),
        Scope::PimWrite => t!("applock-programs-scope-pim-write-caption"),
    }
}

impl MailApp {
    pub(super) fn programs_action(&mut self, action: ProgramsAction, cx: &mut Context<Self>) {
        let mut settings = self.lock.programs.settings.clone();
        match action {
            ProgramsAction::SetScope(scope) => {
                // Only what the organization allows.
                if !crate::manage::policy::current().automation_scope_allowed(scope) {
                    self.notice(t!("applock-programs-scope-not-allowed"), true, cx);
                    return;
                }
                settings.scope = Some(scope);
            }
            ProgramsAction::SetAccount(id, allowed) => {
                let all: Vec<String> = self.accounts.iter().map(|a| a.id.clone()).collect();
                settings.set_account(&id, allowed, &all);
                if !allowed && self.lock.programs.folders_of.as_deref() == Some(id.as_str()) {
                    self.lock.programs.folders_of = None;
                }
            }
            ProgramsAction::ShowFolders(of) => {
                self.lock.programs.folders_of = of;
                cx.notify();
                return;
            }
            ProgramsAction::SetFolder(account, mailbox, shown) => {
                settings.set_mailbox(&account, &mailbox, !shown);
            }
            ProgramsAction::SetRedactCodes(on) => settings.redact_codes = on,
            ProgramsAction::SetRedactSecrets(on) => settings.redact_secrets = on,
            ProgramsAction::SetPaused(on) => settings.paused = on,
            ProgramsAction::AddAllowedFolder => {
                self.ask_allowed_folder(cx);
                return;
            }
            ProgramsAction::AllowFolder(dir) => {
                use crate::manage::attachment_files::MAX_ALLOWED_FOLDERS;
                let rules = crate::manage::automation::path_rules(&self.backend.store);
                let resolved = match rules.allowable_folder(&dir) {
                    Ok(resolved) => resolved,
                    Err(refused) => {
                        let message = t!(
                            "applock-programs-folder-refused",
                            path = refused.path.clone(),
                            reason = refused.reason.code()
                        );
                        self.notice(message, true, cx);
                        return;
                    }
                };
                if !settings.allowed_folders.contains(&resolved)
                    && settings.allowed_folders.len() >= MAX_ALLOWED_FOLDERS
                {
                    let message = t!(
                        "applock-programs-too-many-folders",
                        max = MAX_ALLOWED_FOLDERS
                    );
                    self.notice(message, true, cx);
                    return;
                }
                settings.set_allowed_folder(&resolved, true);
            }
            ProgramsAction::RemoveAllowedFolder(dir) => settings.set_allowed_folder(&dir, false),
            ProgramsAction::RefreshActivity => {
                self.load_agent_activity(cx);
                return;
            }
            ProgramsAction::MoreActivity => {
                let ui = &mut self.lock.programs;
                ui.activity_shown = (ui.activity_shown + ACTIVITY_PAGE).min(AUDIT_KEPT);
                cx.notify();
                return;
            }
            ProgramsAction::ClearActivity => {
                self.clear_agent_activity(cx);
                return;
            }
        }
        let store = self.backend.store.clone();
        if let Err(e) = settings.save(&store) {
            self.notice(
                t!("applock-couldnt-save-the-setting", e = format!("{:#}", e)),
                true,
                cx,
            );
            return;
        }
        self.lock.programs.settings = settings;
        // The command line counts unread mail from the widgets' snapshot
        // while Picacho isn't running: it says what programs may count.
        cx.background_spawn(async move {
            crate::manage::widgets::publish_force(&store);
        })
        .detach();
        cx.notify();
    }

    /// Asks for a folder programs may use though its path is hidden, then
    /// lets them (`ProgramsAction::AllowFolder`).
    fn ask_allowed_folder(&mut self, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(t!("applock-programs-choose-allowed-folder").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(mut dirs))) = picker.await else {
                return;
            };
            if let Some(dir) = dirs.pop() {
                let _ = this.update(cx, |this, cx| {
                    this.programs_action(ProgramsAction::AllowFolder(dir), cx)
                });
            }
        })
        .detach();
    }

    /// Reads Agent Activity's entries off the window's thread (taking in
    /// those the command line noted without the database). Phones have no
    /// command line, and read nothing.
    pub(in crate::display) fn load_agent_activity(&mut self, cx: &mut Context<Self>) {
        if cfg!(any(target_os = "android", target_os = "ios"))
            || self.lock.programs.activity_loading
        {
            return;
        }
        self.lock.programs.activity_loading = true;
        self.task(
            cx,
            |b| crate::manage::automation::audit_log(&b.store, AUDIT_KEPT),
            |this, result, cx| {
                let ui = &mut this.lock.programs;
                ui.activity_loading = false;
                match result {
                    Ok(entries) => {
                        ui.activity = entries;
                        ui.activity_shown = ACTIVITY_PAGE;
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Forgets Agent Activity's entries, off the window's thread.
    fn clear_agent_activity(&mut self, cx: &mut Context<Self>) {
        if self.lock.programs.activity_loading {
            return;
        }
        self.lock.programs.activity_loading = true;
        self.task(
            cx,
            |b| crate::manage::automation::clear_audit_log(&b.store),
            |this, result, cx| {
                let ui = &mut this.lock.programs;
                ui.activity_loading = false;
                match result {
                    Ok(()) => {
                        ui.activity.clear();
                        ui.activity_shown = ACTIVITY_PAGE;
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Agent Activity: the newest requests programs made, with what they
    /// asked for, the account, the profile and how each ended. `None` on
    /// phones, which have no command line.
    pub(super) fn agent_activity_group(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if cfg!(any(target_os = "android", target_os = "ios")) {
            return None;
        }
        let c = self.colors();
        let ui = &self.lock.programs;
        let act = |a: ProgramsAction| Action::Lock(LockAction::Programs(a));
        let outlined = |b: Stateful<Div>| b.border_1().border_color(rgb(c.border));
        let mut buttons = div().flex().flex_wrap().gap_2().child(outlined(self.button(
            "agent-activity-refresh",
            t!("applock-activity-refresh"),
            "",
            act(ProgramsAction::RefreshActivity),
            false,
            cx,
        )));
        if !ui.activity.is_empty() {
            buttons = buttons.child(outlined(self.button(
                "agent-activity-clear",
                t!("applock-activity-clear"),
                "",
                act(ProgramsAction::ClearActivity),
                false,
                cx,
            )));
        }
        let mut rows = Rows::new().row(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    self.setting_label(
                        t!("applock-activity-log"),
                        &t!("applock-activity-caption", kept = AUDIT_KEPT),
                    )
                    .flex_1()
                    .min_w(px(180.)),
                )
                .child(buttons),
        );
        if ui.activity.is_empty() {
            rows = rows.row(
                div()
                    .id("agent-activity-empty")
                    .debug_selector(|| "agent-activity-empty".into())
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(if ui.activity_loading {
                        t!("applock-activity-loading")
                    } else {
                        t!("applock-activity-empty")
                    }),
            );
        }
        for (i, entry) in ui.activity.iter().take(ui.activity_shown).enumerate() {
            let command = if entry.command == crate::manage::automation::UNKNOWN_COMMAND {
                t!("applock-activity-unknown-command")
            } else {
                entry.command.as_str()
            };
            let what = format!("{command} · {}", client_label(entry.client));
            let account = if entry.account.is_empty() {
                t!("applock-activity-all-accounts").to_owned()
            } else {
                entry.account.clone()
            };
            let place = if entry.profile.is_empty() {
                account
            } else {
                t!(
                    "applock-activity-in-profile",
                    account = account,
                    profile = entry.profile.clone()
                )
            };
            let id = SharedString::from(format!("agent-activity-{i}"));
            let selector = id.to_string();
            rows = rows.row(
                div()
                    .id(id)
                    .debug_selector(move || selector)
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .text_size(c.ts(12.))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_x_3()
                            .child(
                                div()
                                    .min_w(px(150.))
                                    .text_color(rgb(c.muted))
                                    .child(when(entry.at)),
                            )
                            .child(div().flex_1().min_w(px(140.)).child(what))
                            .child(
                                div()
                                    .text_color(rgb(if entry.succeeded() {
                                        c.success
                                    } else {
                                        c.danger
                                    }))
                                    .child(status_label(entry)),
                            ),
                    )
                    .child(div().text_color(rgb(c.muted)).child(place)),
            );
        }
        if ui.activity.len() > ui.activity_shown {
            rows = rows.row(div().flex().child(outlined(self.button(
                "agent-activity-more",
                t!("applock-activity-show-more"),
                "",
                act(ProgramsAction::MoreActivity),
                false,
                cx,
            ))));
        }
        Some(
            self.settings_group(t!("applock-activity-title"), rows)
                .into_any_element(),
        )
    }

    /// The page's group: `None` on phones, which have no command line.
    pub(super) fn programs_group(
        &self,
        policy: &crate::manage::policy::Policy,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if cfg!(any(target_os = "android", target_os = "ios")) {
            return None;
        }
        let c = self.colors();
        let caption = |text: &str| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        let ui = &self.lock.programs;
        let chosen = ui.settings.chosen();
        let effective = policy.automation_scope(chosen);
        let act = |a: ProgramsAction| Action::Lock(LockAction::Programs(a));
        let mut rows = Rows::new().row(self.switch_setting(
            t!("applock-programs-pause"),
            if ui.settings.paused {
                t!("applock-programs-pause-on-caption")
            } else {
                t!("applock-programs-pause-caption")
            },
            "programs-pause".into(),
            ui.settings.paused,
            act(ProgramsAction::SetPaused(!ui.settings.paused)),
            cx,
        ));
        if policy.disable_cli_automation {
            rows = rows.row(caption(t!("applock-programs-cli-off-by-organization")));
        }
        if policy.disable_mcp {
            rows = rows.row(caption(t!("applock-programs-mcp-off-by-organization")));
        }
        let choices: Vec<(String, Action, bool)> = Scope::ALL
            .into_iter()
            .filter(|s| policy.automation_scope_allowed(*s))
            .map(|s| {
                (
                    scope_label(s).to_owned(),
                    act(ProgramsAction::SetScope(s)),
                    effective == s,
                )
            })
            .collect();
        rows = rows.row(self.setting(
            t!("applock-programs-scope"),
            scope_caption(effective),
            self.segmented("programs-scope", choices, cx),
        ));
        if policy.allowed_automation_scopes.is_some() {
            rows = rows.row(caption(t!("applock-programs-scopes-by-organization")));
        }
        if effective == Scope::Off {
            return Some(
                self.settings_group(t!("applock-programs-title"), rows)
                    .into_any_element(),
            );
        }
        rows = rows.row(self.setting_label(
            t!("applock-programs-accounts"),
            t!("applock-programs-accounts-caption"),
        ));
        for (i, a) in self.accounts.iter().enumerate() {
            let allowed = ui.settings.allows_account(&a.id);
            let label = a.label().trim();
            let title = if label.is_empty() { &a.email } else { label };
            let mut account = div().flex().flex_col().gap_2().child(self.switch_setting(
                title,
                &a.email,
                format!("programs-account-{i}"),
                allowed,
                act(ProgramsAction::SetAccount(a.id.clone(), !allowed)),
                cx,
            ));
            if allowed {
                let open = ui.folders_of.as_deref() == Some(a.id.as_str());
                account = account.child(
                    div().flex().child(
                        self.button(
                            format!("programs-folders-{i}"),
                            if open {
                                t!("applock-programs-hide-folders")
                            } else {
                                t!("applock-programs-choose-folders")
                            },
                            "",
                            act(ProgramsAction::ShowFolders((!open).then(|| a.id.clone()))),
                            false,
                            cx,
                        )
                        .border_1()
                        .border_color(rgb(c.border)),
                    ),
                );
                if open {
                    account = account.child(self.program_folders(i, a, cx));
                }
            }
            rows = rows.row(account);
        }
        rows = rows
            .row(self.switch_setting(
                t!("applock-programs-hide-codes"),
                t!("applock-programs-hide-codes-caption"),
                "programs-hide-codes".into(),
                ui.settings.redact_codes,
                act(ProgramsAction::SetRedactCodes(!ui.settings.redact_codes)),
                cx,
            ))
            .row(self.switch_setting(
                t!("applock-programs-hide-secrets"),
                t!("applock-programs-hide-secrets-caption"),
                "programs-hide-secrets".into(),
                ui.settings.redact_secrets,
                act(ProgramsAction::SetRedactSecrets(
                    !ui.settings.redact_secrets,
                )),
                cx,
            ));
        if effective >= Scope::ReadBody {
            rows = rows.row(self.allowed_folders(cx));
        }
        rows = rows.row(caption(t!("applock-programs-locked-and-encrypted")));
        Some(
            self.settings_group(t!("applock-programs-title"), rows)
                .into_any_element(),
        )
    }

    /// The hidden folders programs may use for files anyway, each with
    /// Remove, and Add Folder.
    fn allowed_folders(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let act = |a: ProgramsAction| Action::Lock(LockAction::Programs(a));
        let outlined = |b: Stateful<Div>| b.border_1().border_color(rgb(c.border));
        let mut list = div().flex().flex_col().gap_2().child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    self.setting_label(
                        t!("applock-programs-allowed-folders"),
                        t!("applock-programs-allowed-folders-caption"),
                    )
                    .flex_1()
                    .min_w(px(180.)),
                )
                .child(outlined(self.button(
                    "programs-add-allowed-folder",
                    t!("applock-programs-add-allowed-folder"),
                    "",
                    act(ProgramsAction::AddAllowedFolder),
                    false,
                    cx,
                ))),
        );
        for (i, dir) in self
            .lock
            .programs
            .settings
            .allowed_folders
            .iter()
            .enumerate()
        {
            let id = SharedString::from(format!("programs-allowed-folder-{i}"));
            let selector = id.to_string();
            list =
                list.child(
                    div()
                        .id(id)
                        .debug_selector(move || selector)
                        .flex()
                        .items_center()
                        .gap_2()
                        .pl_4()
                        .child(
                            div().flex_1().min_w(px(120.)).text_size(c.ts(12.)).child(
                                crate::manage::automation::clean(&dir.display().to_string()),
                            ),
                        )
                        .child(outlined(self.button(
                            format!("programs-remove-allowed-folder-{i}"),
                            t!("applock-programs-remove-allowed-folder"),
                            "",
                            act(ProgramsAction::RemoveAllowedFolder(dir.clone())),
                            false,
                            cx,
                        ))),
                );
        }
        list
    }

    /// Account `a`'s folders (the `i`th account), each with a switch that
    /// shows it to programs. Folders inside one kept from them are kept
    /// too, and not listed.
    fn program_folders(&self, i: usize, a: &Account, cx: &Context<Self>) -> Div {
        let settings = &self.lock.programs.settings;
        let mut folders: Vec<(String, String, usize)> = FOLDERS
            .iter()
            .map(|f| (f.key().to_owned(), f.label().to_owned(), 0))
            .collect();
        for f in self.folders.get(&a.id).into_iter().flatten() {
            let label = if f.label.trim().is_empty() {
                f.name.clone()
            } else {
                f.label.clone()
            };
            folders.push((format!("remote:{}", f.name), label, f.depth));
        }
        let mut list = div().flex().flex_col().gap_2().pl_4();
        for (j, (key, label, depth)) in folders.into_iter().enumerate() {
            let shown = !settings.excludes_mailbox(&a.id, &key);
            if !shown && !settings.names_mailbox(&a.id, &key) {
                continue;
            }
            list = list.child(
                div()
                    .pl(px(16. * depth.min(8) as f32))
                    .child(self.switch_setting(
                        &label,
                        "",
                        format!("programs-folder-{i}-{j}"),
                        shown,
                        Action::Lock(LockAction::Programs(ProgramsAction::SetFolder(
                            a.id.clone(),
                            key,
                            !shown,
                        ))),
                        cx,
                    )),
            );
        }
        list
    }
}
