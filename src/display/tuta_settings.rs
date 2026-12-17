//! Settings → the account → Tuta, for a Tuta account: its addresses (the
//! primary one and its aliases, each with its sender name), new aliases,
//! the signatures Tuta's apps write with, the mail-account properties they
//! go by, and the customer's custom domains for administrators
//! (`manage/tuta_addresses.rs`); its labels' colours, names and deletion
//! (`manage/tuta_labels.rs`), and whether mail moved to Spam is reported
//! (`manage/tuta_reports.rs`, whose Report Spam and Report Phishing are a
//! message's menu entries here too).
use super::*;
use crate::manage::backend::tuta_reports::Report;
use crate::manage::label_colors as lc;
use crate::sync::tuta::addresses::{AccountSettings, PropertyChange, Resolved, SignatureChoice};
use crate::sync::tuta::reports::{MAX_REPORTED, ReportMoved};
use safe_email_bridge::ids::IdTuple;
use safe_email_bridge::manage::DomainCheck;

/// The most addresses, signatures and domains shown.
const SHOWN: usize = 200;

/// What a Tuta account's Settings read.
#[derive(Default)]
pub(super) struct Panel {
    pub settings: Option<Result<AccountSettings, String>>,
    pub loading: bool,
    pub busy: bool,
}

pub(super) struct TutaSettingsUi {
    pub panels: HashMap<String, Panel>,
    /// Each domain's last DNS check, by (account, domain).
    pub checks: HashMap<(String, String), Result<DomainCheck, String>>,
    pub alias: LazyInput,
    pub sender_name: LazyInput,
    pub signature_name: LazyInput,
    pub signature_html: LazyInput,
    pub domain: LazyInput,
    pub label_name: LazyInput,
    /// The label being renamed: (account, its path).
    pub renaming: Option<(String, String)>,
    /// Mail moved to Spam that the person is asked to report: (account,
    /// the mails as they were before the move).
    pub asked: Option<(String, Vec<Mail>)>,
    /// A report from a message's menu is moving it: that move isn't asked
    /// about.
    pub reporting: bool,
    /// The address whose sender name is being edited: (account, address).
    pub naming: Option<(String, String)>,
    /// The signature being edited: (account, its id).
    pub editing: Option<(String, IdTuple)>,
}

impl Default for TutaSettingsUi {
    fn default() -> Self {
        Self {
            panels: HashMap::new(),
            checks: HashMap::new(),
            alias: LazyInput::new(|| t!("tuta-settings-new-alias").to_string(), false),
            sender_name: LazyInput::new(|| t!("tuta-settings-sender-name").to_string(), false),
            signature_name: LazyInput::new(
                || t!("tuta-settings-signature-name").to_string(),
                false,
            ),
            signature_html: LazyInput::new(
                || t!("tuta-settings-signature-html").to_string(),
                false,
            ),
            domain: LazyInput::new(|| "example.org".to_string(), false),
            label_name: LazyInput::new(|| t!("tuta-settings-label-name").to_string(), false),
            renaming: None,
            asked: None,
            reporting: false,
            naming: None,
            editing: None,
        }
    }
}

impl TutaSettingsUi {
    pub(super) fn inputs(&self) -> [&LazyInput; 6] {
        [
            &self.alias,
            &self.sender_name,
            &self.signature_name,
            &self.signature_html,
            &self.domain,
            &self.label_name,
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum TutaAction {
    /// Reads the account's Tuta settings (again).
    Load(String),
    /// Adds the alias typed, at a domain.
    AddAlias(String, String),
    /// Turns an alias off or on.
    AliasEnabled(String, String, bool),
    MakePrimary(String, String),
    /// Opens an address's sender name for editing, or closes it.
    NameAddress(String, Option<String>),
    SaveName(String),
    Property(String, PropertyChange),
    /// The signature for new mail, or (true) replies; `None` there: as new
    /// mail.
    ChooseSignature(String, bool, Option<SignatureChoice>),
    /// Opens a signature for editing, or closes it.
    EditSignature(String, Option<IdTuple>),
    /// Saves the signature being edited, or adds the one typed.
    SaveSignature(String),
    DeleteSignature(String, IdTuple),
    /// Makes the signature Tuta's apps write new mail with this account's
    /// signature in Picacho.
    UseSignature(String),
    AddDomain(String),
    CheckDomain(String, String),
    RemoveDomain(String, String),
    /// A domain's catch-all mailbox (its mail group), or none.
    CatchAll(String, String, Option<String>),
    /// Gives a label (account, path) a colour, or none.
    LabelColor(String, String, Option<u32>),
    /// Opens a label's name for editing, or closes it.
    RenameLabel(String, Option<String>),
    SaveLabelName(String),
    DeleteLabel(String, String),
    /// Whether mail moved to Spam is reported.
    ReportMoved(String, ReportMoved),
    /// Reports a message (its row) and moves it to Spam.
    Report(String, Report),
    /// Reports the mail just moved to Spam that the person was asked
    /// about (`TutaSettingsUi::asked`), for this account.
    ReportAsked(String),
}

/// What a DNS record type number says (Appendix A.36).
fn record_kind(kind: u64) -> &'static str {
    match kind {
        0 => "MX",
        1 => "SPF (TXT)",
        2 => "DKIM (CNAME)",
        3 => "DMARC (TXT)",
        4 => "MTA-STS (CNAME)",
        5 => "TXT",
        _ => "DNS",
    }
}

/// A domain check as lines: its result, then what is missing or wrong.
pub(super) fn check_lines(domain: &str, check: &DomainCheck) -> Vec<String> {
    let mut out = vec![match check.result {
        0 if check.missing.is_empty() && check.invalid.is_empty() => {
            t!("tuta-settings-dns-ok").to_owned()
        }
        0 => t!("tuta-settings-dns-incomplete").to_owned(),
        1 => t!(
            "manage-tuta-domain-lookup-failed",
            domain = domain.to_owned()
        ),
        _ => t!("manage-tuta-domain-not-found", domain = domain.to_owned()),
    }];
    let line = |r: &safe_email_bridge::manage::DnsRecord| {
        let host = match r.subdomain.as_deref() {
            Some(sub) => format!("{sub}.{domain}"),
            None => domain.to_owned(),
        };
        format!("{} {host} → {}", record_kind(r.record_type), r.value)
    };
    for r in check.missing.iter().take(SHOWN) {
        out.push(t!("tuta-settings-dns-missing", record = line(r)));
    }
    for r in check.invalid.iter().take(SHOWN) {
        out.push(t!("tuta-settings-dns-invalid", record = line(r)));
    }
    out
}

/// Tuta mail a move takes to Spam, by account, at most `MAX_REPORTED` of
/// each: mail in Spam already, and other accounts', left out.
pub(super) fn moved_to_spam(accounts: &[Account], before: &[Mail]) -> Vec<(Account, Vec<Mail>)> {
    let mut out: Vec<(Account, Vec<Mail>)> = Vec::new();
    for m in before.iter().filter(|m| m.folder != Folder::Junk) {
        let Some(a) = accounts.iter().find(|a| *a.id == *m.account && a.tuta()) else {
            continue;
        };
        match out.iter_mut().find(|(x, _)| x.id == a.id) {
            Some((_, mails)) => {
                if mails.len() < MAX_REPORTED {
                    mails.push(m.clone());
                }
            }
            None => out.push((a.clone(), vec![m.clone()])),
        }
    }
    out
}

impl MailApp {
    fn load_tuta_settings(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.tuta_ui.panels.entry(a.id.clone()).or_default();
        if panel.loading {
            return;
        }
        panel.loading = true;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| b.tuta_account_settings(&a),
            move |this, result, cx| {
                this.tuta_ui.panels.entry(key.clone()).or_default().loading = false;
                match result {
                    Ok((settings, account)) => {
                        // Tuta's label colours where Picacho has none.
                        let mut adopted = false;
                        for l in &settings.labels {
                            if let Some(color) = l.color
                                && this.labels.color_of(&l.path).is_none()
                            {
                                adopted |= this.labels.set(&l.path, color).unwrap_or(false);
                            }
                        }
                        this.tuta_ui.panels.entry(key).or_default().settings = Some(Ok(settings));
                        if adopted {
                            this.save_labels(cx);
                        }
                        this.account_saved(account, cx);
                    }
                    Err(e) => {
                        this.tuta_ui.panels.entry(key).or_default().settings =
                            Some(Err(format!("{e:#}")));
                    }
                }
                cx.notify();
            },
        );
    }

    /// Runs `job` for the account at Tuta, then reads its settings again;
    /// `done` says what was done. A job that changed the account returns it.
    fn tuta_job(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>, Account) -> anyhow::Result<Option<Account>> + Send + 'static,
        done: &'static str,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.tuta_ui.panels.entry(a.id.clone()).or_default();
        if panel.busy {
            return;
        }
        panel.busy = true;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| job(b, a),
            move |this, result, cx| {
                this.tuta_ui.panels.entry(key.clone()).or_default().busy = false;
                match result {
                    Ok(account) => {
                        if let Some(account) = account {
                            this.account_saved(account, cx);
                        }
                        if !done.is_empty() {
                            this.notice(done, false, cx);
                        }
                        this.load_tuta_settings(&key, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    fn tuta_settings_of(&self, id: &str) -> Option<&AccountSettings> {
        match self
            .tuta_ui
            .panels
            .get(id)
            .and_then(|p| p.settings.as_ref())
        {
            Some(Ok(s)) => Some(s),
            _ => None,
        }
    }

    pub(super) fn tuta_action(
        &mut self,
        action: TutaAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            TutaAction::Load(id) => self.load_tuta_settings(&id, cx),
            TutaAction::AddAlias(id, domain) => {
                let local = Self::value(&self.tuta_ui.alias, cx).trim().to_owned();
                if local.is_empty() {
                    self.notice(t!("tuta-settings-type-the-alias"), true, cx);
                    return;
                }
                Self::set(&self.tuta_ui.alias, "", w, cx);
                self.tuta_job(
                    &id,
                    cx,
                    move |b, a| b.tuta_add_alias(&a, &local, &domain).map(Some),
                    t!("tuta-settings-alias-added"),
                );
            }
            TutaAction::AliasEnabled(id, address, enabled) => self.tuta_job(
                &id,
                cx,
                move |b, a| b.tuta_set_alias_enabled(&a, &address, enabled).map(Some),
                if enabled {
                    t!("tuta-settings-alias-on")
                } else {
                    t!("tuta-settings-alias-off")
                },
            ),
            TutaAction::MakePrimary(id, address) => self.tuta_job(
                &id,
                cx,
                move |b, a| b.tuta_make_primary(&a, &address).map(Some),
                t!("tuta-settings-primary-changed"),
            ),
            TutaAction::NameAddress(id, address) => {
                match address {
                    Some(address) => {
                        let name = self
                            .tuta_settings_of(&id)
                            .and_then(|s| s.addresses.iter().find(|x| x.address == address))
                            .map(|x| x.sender_name.clone())
                            .unwrap_or_default();
                        Self::set(&self.tuta_ui.sender_name, name, w, cx);
                        self.tuta_ui.naming = Some((id, address));
                    }
                    None => self.tuta_ui.naming = None,
                }
                cx.notify();
            }
            TutaAction::SaveName(id) => {
                let Some((account, address)) = self.tuta_ui.naming.clone() else {
                    return;
                };
                if account != id {
                    return;
                }
                let name = Self::value(&self.tuta_ui.sender_name, cx);
                self.tuta_ui.naming = None;
                self.tuta_job(
                    &id,
                    cx,
                    move |b, a| b.tuta_set_sender_name(&a, &address, &name).map(Some),
                    t!("tuta-settings-name-saved"),
                );
            }
            TutaAction::Property(id, change) => self.tuta_job(
                &id,
                cx,
                move |b, a| b.tuta_set_property(&a, &change).map(Some),
                "",
            ),
            TutaAction::ChooseSignature(id, reply, choice) => self.tuta_job(
                &id,
                cx,
                move |b, a| {
                    b.tuta_choose_signature(&a, reply, choice.as_ref())
                        .map(|_| None)
                },
                "",
            ),
            TutaAction::EditSignature(id, signature) => {
                let found = signature.as_ref().and_then(|sig| {
                    self.tuta_settings_of(&id)
                        .and_then(|s| s.signatures.iter().find(|x| x.id == *sig))
                        .cloned()
                });
                let (name, html) = found
                    .as_ref()
                    .map(|s| (s.name.clone(), s.html.clone()))
                    .unwrap_or_default();
                Self::set(&self.tuta_ui.signature_name, name, w, cx);
                Self::set(&self.tuta_ui.signature_html, html, w, cx);
                self.tuta_ui.editing = found.map(|s| (id, s.id));
                cx.notify();
            }
            TutaAction::SaveSignature(id) => {
                let name = Self::value(&self.tuta_ui.signature_name, cx)
                    .trim()
                    .to_owned();
                let html = Self::value(&self.tuta_ui.signature_html, cx);
                if name.is_empty() {
                    self.notice(t!("sync-tuta-name-the-signature"), true, cx);
                    return;
                }
                let editing = self
                    .tuta_ui
                    .editing
                    .take()
                    .filter(|(account, _)| *account == id)
                    .map(|(_, sig)| sig);
                Self::set(&self.tuta_ui.signature_name, "", w, cx);
                Self::set(&self.tuta_ui.signature_html, "", w, cx);
                self.tuta_job(
                    &id,
                    cx,
                    move |b, a| {
                        match &editing {
                            Some(sig) => b.tuta_update_signature(&a, sig, &name, &html),
                            None => b.tuta_create_signature(&a, &name, &html),
                        }
                        .map(|_| None)
                    },
                    t!("tuta-settings-signature-saved"),
                );
            }
            TutaAction::DeleteSignature(id, sig) => self.tuta_job(
                &id,
                cx,
                move |b, a| b.tuta_delete_signature(&a, &sig).map(|_| None),
                t!("tuta-settings-signature-removed"),
            ),
            TutaAction::UseSignature(id) => {
                let Some(resolved) = self.tuta_settings_of(&id).map(|s| s.resolved(false)) else {
                    return;
                };
                let mut options = self.compose_options.clone();
                match resolved {
                    Resolved::Picacho => {
                        options.account_signatures.remove(&id);
                    }
                    // An empty signature of its own: none, not everyone's.
                    Resolved::Nothing => {
                        options.account_signatures.insert(id.clone(), String::new());
                    }
                    Resolved::Html(html) => {
                        options.account_signatures.insert(id.clone(), html);
                    }
                }
                self.save_compose_options(options, cx);
                self.notice(t!("tuta-settings-signature-used"), false, cx);
            }
            TutaAction::AddDomain(id) => {
                let name = Self::value(&self.tuta_ui.domain, cx).trim().to_owned();
                if name.is_empty() {
                    return;
                }
                Self::set(&self.tuta_ui.domain, "", w, cx);
                self.tuta_job(
                    &id,
                    cx,
                    move |b, a| b.tuta_add_domain(&a, &name).map(|_| None),
                    t!("tuta-settings-domain-added"),
                );
            }
            TutaAction::CheckDomain(id, domain) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let key = (id, domain.clone());
                self.task(
                    cx,
                    move |b| b.tuta_check_domain(&a, &domain),
                    move |this, result, cx| {
                        this.tuta_ui
                            .checks
                            .insert(key, result.map_err(|e| format!("{e:#}")));
                        cx.notify();
                    },
                );
            }
            TutaAction::RemoveDomain(id, domain) => {
                self.tuta_ui.checks.remove(&(id.clone(), domain.clone()));
                self.tuta_job(
                    &id,
                    cx,
                    move |b, a| b.tuta_remove_domain(&a, &domain).map(|_| None),
                    t!("tuta-settings-domain-removed"),
                );
            }
            TutaAction::CatchAll(id, domain, group) => self.tuta_job(
                &id,
                cx,
                move |b, a| {
                    b.tuta_catch_all(&a, &domain, group.as_deref())
                        .map(|_| None)
                },
                t!("tuta-settings-catch-all-saved"),
            ),
            TutaAction::LabelColor(id, path, color) => {
                // Picacho's own label colours show it too.
                match color {
                    Some(c) => {
                        let _ = self.labels.set(&path, c);
                    }
                    None => {
                        self.labels.remove(&path);
                    }
                }
                self.save_labels(cx);
                self.tuta_job(
                    &id,
                    cx,
                    move |b, a| b.tuta_label_color(&a, &path, color).map(|_| None),
                    "",
                );
            }
            TutaAction::RenameLabel(id, path) => {
                match path {
                    Some(path) => {
                        let leaf = path.rsplit('/').next().unwrap_or(&path).to_owned();
                        Self::set(&self.tuta_ui.label_name, leaf, w, cx);
                        self.tuta_ui.renaming = Some((id, path));
                    }
                    None => self.tuta_ui.renaming = None,
                }
                cx.notify();
            }
            TutaAction::SaveLabelName(id) => {
                let Some((account, path)) = self.tuta_ui.renaming.clone() else {
                    return;
                };
                if account != id {
                    return;
                }
                let leaf = Self::value(&self.tuta_ui.label_name, cx).trim().to_owned();
                self.tuta_ui.renaming = None;
                self.rename_tuta_label(id, path, leaf, cx);
            }
            TutaAction::DeleteLabel(id, path) => self.tuta_job(
                &id,
                cx,
                move |b, a| b.tuta_delete_label(&a, &path).map(|_| None),
                t!("tuta-settings-label-deleted"),
            ),
            TutaAction::ReportMoved(id, to) => self.tuta_job(
                &id,
                cx,
                move |b, a| b.tuta_set_report_moved(&a, to).map(|_| None),
                "",
            ),
            TutaAction::Report(row, report) => self.report_tuta(row, report, cx),
            TutaAction::ReportAsked(id) => {
                let Some((_, mails)) = self.tuta_ui.asked.take().filter(|(acc, _)| *acc == id)
                else {
                    return;
                };
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| b.tuta_report(&a, &mails, Report::Spam),
                    |this, result, cx| match result {
                        Ok(_) => this.notice(t!("tuta-reported-spam"), false, cx),
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
        }
    }

    /// After mail is moved to Spam: where a Tuta account's setting says to
    /// ask, asks whether to report it (once a move; the first account's,
    /// should a move span several Tuta accounts asking).
    pub(super) fn ask_tuta_report(
        &mut self,
        before: &[Mail],
        change: &Change,
        cx: &mut Context<Self>,
    ) {
        if self.tuta_ui.reporting || *change != Change::Move(Folder::Junk) {
            return;
        }
        for (a, mails) in moved_to_spam(&self.accounts, before) {
            let id = a.id.clone();
            self.task(
                cx,
                move |b| b.tuta_report_moved(&a),
                move |this, result, cx| {
                    if result.ok() != Some(ReportMoved::Ask) || this.modal.is_some() {
                        return;
                    }
                    let count = mails.len();
                    this.tuta_ui.asked = Some((id.clone(), mails));
                    if let Action::Ask(confirm) = Self::ask(
                        &t!("tuta-report-asked-title", count = count),
                        t!("tuta-report-asked-body").to_owned(),
                        t!("tuta-report-asked-report"),
                        Action::Tuta(TutaAction::ReportAsked(id)),
                    ) {
                        this.modal = Some(Modal::Confirm(confirm));
                        this.anim += 1;
                    }
                    cx.notify();
                },
            );
        }
    }

    /// Renames a label at Tuta; Picacho's colour for it follows its name.
    fn rename_tuta_label(
        &mut self,
        id: String,
        path: String,
        leaf: String,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.tuta_ui.panels.entry(a.id.clone()).or_default();
        if panel.busy {
            return;
        }
        panel.busy = true;
        self.task(
            cx,
            move |b| b.tuta_rename_label(&a, &path, &leaf).map(|new| (path, new)),
            move |this, result, cx| {
                this.tuta_ui.panels.entry(id.clone()).or_default().busy = false;
                match result {
                    Ok((old, new)) => {
                        if let Some(color) = this.labels.color_of(&old)
                            && old != new
                        {
                            this.labels.remove(&old);
                            let _ = this.labels.set(&new, color);
                            this.save_labels(cx);
                        }
                        this.notice(t!("tuta-settings-label-renamed"), false, cx);
                        this.load_tuta_settings(&id, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Reports a Tuta message as spam or phishing, and moves it to Spam as
    /// any move there goes.
    fn report_tuta(&mut self, row: String, report: Report, cx: &mut Context<Self>) {
        let Some(m) = self.messages.find(&row).map(|m| m.to_mail()) else {
            return;
        };
        let Some(a) = self.account_of(&m).filter(|a| a.tuta()) else {
            return;
        };
        let in_spam = m.folder == Folder::Junk;
        self.task(
            cx,
            move |b| b.tuta_report(&a, std::slice::from_ref(&m), report),
            move |this, result, cx| match result {
                Ok(_) => this.notice(
                    match report {
                        Report::Spam => t!("tuta-reported-spam"),
                        Report::Phishing => t!("tuta-reported-phishing"),
                    },
                    false,
                    cx,
                ),
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
        if !in_spam {
            self.tuta_ui.reporting = true;
            self.apply(vec![row], Change::Move(Folder::Junk), cx);
            self.tuta_ui.reporting = false;
        }
    }

    /// A Tuta message's Report Spam and Report Phishing, for its menu.
    pub(super) fn tuta_report_entries(&self, m: &MailRow) -> Vec<Entry> {
        let tuta = self
            .accounts
            .iter()
            .any(|a| *a.id == *m.account && a.tuta());
        if !tuta || matches!(m.folder, Folder::Drafts | Folder::Sent) {
            return Vec::new();
        }
        vec![
            entry(
                t!("tuta-report-spam"),
                "spam",
                Action::Tuta(TutaAction::Report(m.id.to_string(), Report::Spam)),
            ),
            entry(
                t!("tuta-report-phishing"),
                "shield",
                Action::Tuta(TutaAction::Report(m.id.to_string(), Report::Phishing)),
            ),
        ]
    }

    /// Settings → the account → Tuta.
    pub(super) fn tuta_settings_rows(&self, a: &Account, cx: &Context<Self>) -> Rows {
        if !a.tuta() {
            return Rows::new();
        }
        let c = self.colors();
        let id = a.id.clone();
        let act = |t: TutaAction| Action::Tuta(t);
        let panel = self.tuta_ui.panels.get(&a.id);
        let busy = panel.is_some_and(|p| p.busy || p.loading);
        let reload = self
            .button(
                format!("tuta-reload-{id}"),
                if panel.is_some_and(|p| p.loading) {
                    t!("settings-looking")
                } else if panel.is_some_and(|p| p.settings.is_some()) {
                    t!("proton-extras-refresh")
                } else {
                    t!("proton-extras-show")
                },
                "refresh",
                act(TutaAction::Load(id.clone())),
                false,
                cx,
            )
            .border_1()
            .border_color(rgb(c.border));
        let s = match panel.and_then(|p| p.settings.as_ref()) {
            None => {
                return Rows::new().row(self.setting_row(
                    t!("tuta-settings-title"),
                    t!("tuta-settings-caption"),
                    reload,
                ));
            }
            Some(Err(e)) => {
                return Rows::new().row(self.setting_row(t!("tuta-settings-title"), e, reload));
            }
            Some(Ok(s)) => s,
        };
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let line = |key: String| {
            div()
                .id(SharedString::from(key))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .text_size(c.ts(12.))
        };
        let mut rows = Rows::new().row(self.setting_row(
            t!("tuta-settings-title"),
            t!("tuta-settings-caption"),
            reload,
        ));

        // Addresses.
        let default_sender = s
            .properties
            .default_sender
            .as_deref()
            .or_else(|| s.addresses.first().map(|x| x.address.as_str()))
            .unwrap_or_default();
        let mut list = div().flex().flex_col().gap_2();
        for (i, x) in s.addresses.iter().take(SHOWN).enumerate() {
            let mut l = line(format!("tuta-address-{i}")).child(
                div()
                    .font_weight(FontWeight::MEDIUM)
                    .when(!x.enabled, |d| d.text_color(rgb(c.muted)))
                    .child(x.address.clone()),
            );
            if !x.sender_name.is_empty() {
                l = l.child(muted(x.sender_name.clone()));
            }
            if x.primary {
                l = l.child(muted(t!("tuta-settings-primary").to_owned()));
            } else if !x.enabled {
                l = l.child(muted(t!("tuta-settings-turned-off").to_owned()));
            }
            if x.enabled && x.address.eq_ignore_ascii_case(default_sender) {
                l = l.child(muted(t!("tuta-settings-default-sender").to_owned()));
            }
            l = l.child(self.button(
                format!("tuta-name-{i}"),
                t!("tuta-settings-sender-name"),
                "",
                act(TutaAction::NameAddress(id.clone(), Some(x.address.clone()))),
                false,
                cx,
            ));
            if x.enabled && !x.address.eq_ignore_ascii_case(default_sender) {
                l = l.child(self.button(
                    format!("tuta-default-{i}"),
                    t!("tuta-settings-make-default-sender"),
                    "",
                    act(TutaAction::Property(
                        id.clone(),
                        PropertyChange::DefaultSender(x.address.clone()),
                    )),
                    false,
                    cx,
                ));
            }
            if x.enabled && !x.primary {
                l = l.child(self.button(
                    format!("tuta-primary-{i}"),
                    t!("tuta-settings-make-primary"),
                    "",
                    act(TutaAction::MakePrimary(id.clone(), x.address.clone())),
                    false,
                    cx,
                ));
            }
            if !x.primary {
                l = l.child(self.button(
                    format!("tuta-alias-enabled-{i}"),
                    if x.enabled {
                        t!("tuta-settings-turn-off")
                    } else {
                        t!("tuta-settings-turn-on")
                    },
                    "",
                    act(TutaAction::AliasEnabled(
                        id.clone(),
                        x.address.clone(),
                        !x.enabled,
                    )),
                    false,
                    cx,
                ));
            }
            list = list.child(l);
            let naming = self
                .tuta_ui
                .naming
                .as_ref()
                .is_some_and(|(acc, ad)| *acc == id && *ad == x.address);
            if naming {
                list = list.child(
                    div()
                        .pl_4()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .border_l_2()
                        .border_color(rgb(c.border))
                        .child(div().w(px(200.)).child(field(
                            Input::new(self.tuta_ui.sender_name.shown(cx)),
                            c,
                            busy,
                        )))
                        .child(self.button(
                            format!("tuta-save-name-{i}"),
                            t!("server-extras-save"),
                            "check",
                            act(TutaAction::SaveName(id.clone())),
                            true,
                            cx,
                        ))
                        .child(self.button(
                            format!("tuta-cancel-name-{i}"),
                            t!("proton-extras-cancel"),
                            "",
                            act(TutaAction::NameAddress(id.clone(), None)),
                            false,
                            cx,
                        )),
                );
            }
        }
        rows = rows.row(self.setting(
            t!("tuta-settings-addresses"),
            t!("tuta-settings-addresses-caption"),
            list,
        ));

        // A new alias, at one of the domains offered.
        let quota = s
            .aliases
            .map(|n| t!("tuta-settings-alias-count", used = n.used, total = n.total))
            .unwrap_or_default();
        let mut new =
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(div().w(px(180.)).child(field(
                    Input::new(self.tuta_ui.alias.shown(cx)),
                    c,
                    busy,
                )));
        for (i, domain) in s.offered_domains().iter().enumerate() {
            new = new.child(self.button(
                format!("tuta-alias-at-{i}"),
                &format!("@{domain}"),
                "",
                act(TutaAction::AddAlias(id.clone(), domain.clone())),
                false,
                cx,
            ));
        }
        rows = rows.row(self.setting(t!("tuta-settings-new-alias-title"), &quota, new));

        // Signatures.
        let choices = |reply: bool| {
            let chosen = if reply {
                s.for_replies.as_ref()
            } else {
                Some(&s.for_new)
            };
            let mut options: Vec<(String, Option<SignatureChoice>)> = Vec::new();
            if reply {
                options.push((t!("tuta-settings-as-new-mail").to_owned(), None));
            }
            options.push((
                t!("tuta-settings-picacho-signature").to_owned(),
                Some(SignatureChoice::Default),
            ));
            options.push((
                t!("tuta-settings-no-signature").to_owned(),
                Some(SignatureChoice::None),
            ));
            let company_chosen = chosen == Some(&SignatureChoice::Company);
            if s.company.is_some() || company_chosen {
                options.push((
                    t!("tuta-settings-company-signature").to_owned(),
                    Some(SignatureChoice::Company),
                ));
            }
            for sig in s.signatures.iter().take(SHOWN) {
                options.push((
                    sig.name.clone(),
                    Some(SignatureChoice::Custom(sig.id.clone())),
                ));
            }
            let mut out = div().flex().flex_wrap().items_center().gap_1();
            for (i, (label, choice)) in options.into_iter().enumerate() {
                let on = choice.as_ref() == chosen;
                out = out.child(self.button(
                    format!("tuta-signature-{}-{i}", if reply { "reply" } else { "new" }),
                    &label,
                    if on { "check" } else { "" },
                    act(TutaAction::ChooseSignature(id.clone(), reply, choice)),
                    false,
                    cx,
                ));
            }
            out
        };
        rows = rows
            .row(self.setting(
                t!("tuta-settings-signature-new"),
                t!("tuta-settings-signature-new-caption"),
                choices(false),
            ))
            .row(self.setting(t!("tuta-settings-signature-replies"), "", choices(true)))
            .row(self.setting_row(
                t!("tuta-settings-use-signature"),
                t!("tuta-settings-use-signature-caption"),
                self.button(
                    format!("tuta-use-signature-{id}"),
                    t!("tuta-settings-use"),
                    "",
                    act(TutaAction::UseSignature(id.clone())),
                    false,
                    cx,
                ),
            ));
        let mut signatures = div().flex().flex_col().gap_2();
        for (i, sig) in s.signatures.iter().take(SHOWN).enumerate() {
            signatures = signatures.child(
                line(format!("tuta-sig-{i}"))
                    .child(
                        div()
                            .font_weight(FontWeight::MEDIUM)
                            .child(sig.name.clone()),
                    )
                    .child(self.button(
                        format!("tuta-edit-sig-{i}"),
                        t!("proton-extras-edit"),
                        "",
                        act(TutaAction::EditSignature(id.clone(), Some(sig.id.clone()))),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        format!("tuta-remove-sig-{i}"),
                        t!("proton-extras-remove"),
                        "trash",
                        act(TutaAction::DeleteSignature(id.clone(), sig.id.clone())),
                        false,
                        cx,
                    )),
            );
        }
        let editing = self
            .tuta_ui
            .editing
            .as_ref()
            .is_some_and(|(acc, _)| *acc == id);
        let mut buttons = div().flex().gap_2().child(self.button(
            format!("tuta-save-sig-{id}"),
            if editing {
                t!("server-extras-save")
            } else {
                t!("tuta-settings-add-signature")
            },
            if editing { "check" } else { "plus" },
            act(TutaAction::SaveSignature(id.clone())),
            false,
            cx,
        ));
        if editing {
            buttons = buttons.child(self.button(
                format!("tuta-cancel-sig-{id}"),
                t!("proton-extras-cancel"),
                "",
                act(TutaAction::EditSignature(id.clone(), None)),
                false,
                cx,
            ));
        }
        signatures = signatures.child(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().w(px(240.)).child(field(
                    Input::new(self.tuta_ui.signature_name.shown(cx)),
                    c,
                    busy,
                )))
                .child(field(
                    Input::new(self.tuta_ui.signature_html.shown(cx)),
                    c,
                    busy,
                ))
                .child(buttons),
        );
        rows = rows.row(self.setting(
            t!("tuta-settings-signatures"),
            t!("tuta-settings-signatures-caption"),
            signatures,
        ));

        // What Tuta's apps go by.
        let p = &s.properties;
        rows = rows
            .row(self.switch_setting(
                t!("tuta-settings-plaintext"),
                t!("tuta-settings-plaintext-caption"),
                format!("tuta-plaintext-{id}"),
                p.plaintext_only,
                act(TutaAction::Property(
                    id.clone(),
                    PropertyChange::PlaintextOnly(!p.plaintext_only),
                )),
                cx,
            ))
            .row(self.switch_setting(
                t!("tuta-settings-automatic-contacts"),
                t!("tuta-settings-apps-caption"),
                format!("tuta-contacts-{id}"),
                p.automatic_contacts,
                act(TutaAction::Property(
                    id.clone(),
                    PropertyChange::AutomaticContacts(!p.automatic_contacts),
                )),
                cx,
            ));

        // Mail moved to Spam: reported or not.
        let mut report = div().flex().flex_wrap().items_center().gap_1();
        for (i, (choice, label)) in [
            (ReportMoved::Ask, t!("tuta-settings-report-ask")),
            (
                ReportMoved::Automatically,
                t!("tuta-settings-report-always"),
            ),
            (ReportMoved::Never, t!("tuta-settings-report-never")),
        ]
        .into_iter()
        .enumerate()
        {
            report = report.child(self.button(
                format!("tuta-report-moved-{i}"),
                label,
                if s.report_moved == choice {
                    "check"
                } else {
                    ""
                },
                act(TutaAction::ReportMoved(id.clone(), choice)),
                false,
                cx,
            ));
        }
        rows = rows.row(self.setting(
            t!("tuta-settings-report-moved"),
            t!("tuta-settings-report-moved-caption"),
            report,
        ));

        // Labels: their colours, names, and deleting them.
        let mut labels = div().flex().flex_col().gap_1();
        if s.labels.is_empty() {
            labels = labels.child(muted(t!("tuta-settings-no-labels").to_owned()));
        }
        for (i, l) in s.labels.iter().take(SHOWN).enumerate() {
            let mut row = line(format!("tuta-label-{i}"))
                .child(
                    div()
                        .size(px(10.))
                        .rounded_full()
                        .bg(rgb(l.color.unwrap_or(c.muted))),
                )
                .child(div().min_w(px(120.)).child(l.path.clone()));
            for (j, swatch) in lc::PALETTE.iter().enumerate() {
                row = row.child(
                    div()
                        .id(SharedString::from(format!("tuta-color-{i}-{j}")))
                        .role(Role::Button)
                        .aria_label(SharedString::from(t!(
                            "tuta-settings-label-color",
                            label = l.path.clone()
                        )))
                        .size(px(14.))
                        .rounded_full()
                        .cursor_pointer()
                        .bg(rgb(swatch.color))
                        .when(l.color == Some(swatch.color), |d| {
                            d.border_2().border_color(rgb(c.text))
                        })
                        .on_click({
                            let action = act(TutaAction::LabelColor(
                                id.clone(),
                                l.path.clone(),
                                Some(swatch.color),
                            ));
                            cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx))
                        }),
                );
            }
            if l.color.is_some() {
                row = row.child(self.button(
                    format!("tuta-uncolor-{i}"),
                    t!("tuta-settings-no-color"),
                    "",
                    act(TutaAction::LabelColor(id.clone(), l.path.clone(), None)),
                    false,
                    cx,
                ));
            }
            row = row
                .child(self.button(
                    format!("tuta-rename-label-{i}"),
                    t!("proton-extras-rename"),
                    "",
                    act(TutaAction::RenameLabel(id.clone(), Some(l.path.clone()))),
                    false,
                    cx,
                ))
                .child(self.button(
                    format!("tuta-delete-label-{i}"),
                    t!("proton-extras-remove"),
                    "trash",
                    act(TutaAction::DeleteLabel(id.clone(), l.path.clone())),
                    false,
                    cx,
                ));
            labels = labels.child(row);
            let renaming = self
                .tuta_ui
                .renaming
                .as_ref()
                .is_some_and(|(acc, p)| *acc == id && *p == l.path);
            if renaming {
                labels = labels.child(
                    div()
                        .pl_4()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().w(px(180.)).child(field(
                            Input::new(self.tuta_ui.label_name.shown(cx)),
                            c,
                            busy,
                        )))
                        .child(self.button(
                            format!("tuta-save-label-{i}"),
                            t!("server-extras-save"),
                            "check",
                            act(TutaAction::SaveLabelName(id.clone())),
                            true,
                            cx,
                        ))
                        .child(self.button(
                            format!("tuta-cancel-label-{i}"),
                            t!("proton-extras-cancel"),
                            "",
                            act(TutaAction::RenameLabel(id.clone(), None)),
                            false,
                            cx,
                        )),
                );
            }
        }
        rows = rows.row(self.setting(
            t!("tuta-settings-labels"),
            t!("tuta-settings-labels-caption"),
            labels,
        ));

        // Custom domains, for the customer's administrators.
        let Some(domains) = &s.domains else {
            return rows;
        };
        let mut list = div().flex().flex_col().gap_2();
        for (i, d) in domains.iter().take(SHOWN).enumerate() {
            let mut block = div()
                .id(SharedString::from(format!("tuta-domain-{i}")))
                .flex()
                .flex_col()
                .gap_1()
                .text_size(c.ts(12.))
                .child(
                    line(format!("tuta-domain-line-{i}"))
                        .child(div().font_weight(FontWeight::MEDIUM).child(d.name.clone()))
                        .child(self.button(
                            format!("tuta-check-domain-{i}"),
                            t!("proton-extras-check"),
                            "refresh",
                            act(TutaAction::CheckDomain(id.clone(), d.name.clone())),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("tuta-remove-domain-{i}"),
                            t!("proton-extras-remove"),
                            "trash",
                            act(TutaAction::RemoveDomain(id.clone(), d.name.clone())),
                            false,
                            cx,
                        )),
                )
                .child(muted(t!(
                    "tuta-settings-verify-record",
                    record = d.verification.clone()
                )));
            match self.tuta_ui.checks.get(&(id.clone(), d.name.clone())) {
                Some(Ok(check)) => {
                    for text in check_lines(&d.name, check) {
                        block = block.child(muted(text));
                    }
                }
                Some(Err(e)) => block = block.child(muted(e.clone())),
                None => {}
            }
            let mut catch = line(format!("tuta-catch-{i}"))
                .child(muted(t!("proton-extras-catch-all").to_owned()))
                .child(self.button(
                    format!("tuta-catch-none-{i}"),
                    t!("proton-extras-catch-all-none"),
                    if d.catch_all.is_none() { "check" } else { "" },
                    act(TutaAction::CatchAll(id.clone(), d.name.clone(), None)),
                    false,
                    cx,
                ));
            for (j, (group, name)) in s.mailboxes.iter().take(20).enumerate() {
                catch = catch.child(self.button(
                    format!("tuta-catch-{i}-{j}"),
                    name,
                    if d.catch_all.as_deref() == Some(group) {
                        "check"
                    } else {
                        ""
                    },
                    act(TutaAction::CatchAll(
                        id.clone(),
                        d.name.clone(),
                        Some(group.clone()),
                    )),
                    false,
                    cx,
                ));
            }
            list = list.child(block.child(catch));
        }
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().w(px(200.)).child(field(
                    Input::new(self.tuta_ui.domain.shown(cx)),
                    c,
                    busy,
                )))
                .child(self.button(
                    format!("tuta-add-domain-{id}"),
                    t!("proton-extras-add-domain"),
                    "plus",
                    act(TutaAction::AddDomain(id.clone())),
                    false,
                    cx,
                )),
        );
        rows.row(self.setting(
            t!("proton-extras-domains"),
            t!("tuta-settings-domains-caption"),
            list,
        ))
    }
}

#[cfg(test)]
#[path = "tuta_settings_tests.rs"]
mod tests;
