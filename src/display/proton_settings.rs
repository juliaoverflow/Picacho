//! Proton's own features in the window: an account's Settings → Proton
//! (its addresses, the pm.me address, custom domains and their catch-all,
//! mail settings, Scribe, folder and label colours, labels renamed and
//! deleted, newsletter subscriptions and Easy Switch imports), Tuta's
//! shared mailboxes in a Tuta account's Settings, and in the reader, when
//! a Proton message deletes itself, taking back one Proton or Tuta holds
//! to send later, and opening a password-protected message sent through
//! Proton or Tuta.
use super::*;
use crate::manage::backend::proton_extras::{self as px, ProtonExtras, ProtonSetting};
use crate::manage::label_colors as lc;
use std::cell::RefCell;

/// The most addresses, domains, labels, newsletters and imports listed.
const SHOWN: usize = 200;
/// The most messages whose expiration is remembered.
const MAX_EXPIRIES: usize = 2000;

/// A shared mailbox: the name it is listed by, and its addresses.
type SharedMailbox = (String, Vec<String>);

/// What a Proton account's Settings read.
#[derive(Default)]
pub(super) struct Panel {
    pub extras: Option<Result<ProtonExtras, String>>,
    pub loading: bool,
    pub busy: bool,
}

/// Proton's and Tuta's state in the window.
pub(super) struct ProtonUi {
    pub panels: HashMap<String, Panel>,
    pub new_address: LazyInput,
    pub address_name: LazyInput,
    pub address_signature: LazyInput,
    pub domain: LazyInput,
    pub label_name: LazyInput,
    pub import_email: LazyInput,
    pub import_password: LazyInput,
    pub import_host: LazyInput,
    pub eo_password: LazyInput,
    /// Files picked for a reply to a password-protected message, and the
    /// row of the message with its link.
    pub eo_files: Vec<std::path::PathBuf>,
    pub eo_files_for: String,
    /// The address being edited: (account, address id).
    pub editing: Option<(String, String)>,
    /// The label being renamed: (account, its path).
    pub renaming: Option<(String, String)>,
    /// When open messages delete themselves, by row id, once asked.
    pub expiry: HashMap<String, Option<i64>>,
    /// Each open message's link to a password-protected message, once
    /// looked for, and whether it is Tuta's (else Proton's).
    pub eo_links: RefCell<HashMap<String, Option<(String, bool)>>>,
    pub eo_opening: bool,
    /// A Tuta account's shared mailboxes, or why they couldn't be read.
    pub tuta_shared: HashMap<String, Result<Vec<SharedMailbox>, String>>,
}

impl Default for ProtonUi {
    fn default() -> Self {
        Self {
            panels: HashMap::new(),
            new_address: LazyInput::new(|| t!("proton-extras-new-address").to_string(), false),
            address_name: LazyInput::new(|| t!("proton-extras-display-name").to_string(), false),
            address_signature: LazyInput::new(|| t!("proton-extras-signature").to_string(), false),
            domain: LazyInput::new(|| "example.org".to_string(), false),
            label_name: LazyInput::new(|| t!("proton-extras-label-name").to_string(), false),
            import_email: LazyInput::new(|| t!("proton-extras-import-email").to_string(), false),
            import_password: LazyInput::new(
                || t!("proton-extras-import-password").to_string(),
                true,
            ),
            import_host: LazyInput::new(|| "imap.example.org".to_string(), false),
            eo_password: LazyInput::new(|| t!("proton-extras-eo-password").to_string(), true),
            eo_files: Vec::new(),
            eo_files_for: String::new(),
            editing: None,
            renaming: None,
            expiry: HashMap::new(),
            eo_links: RefCell::new(HashMap::new()),
            eo_opening: false,
            tuta_shared: HashMap::new(),
        }
    }
}

impl ProtonUi {
    pub(super) fn inputs(&self) -> [&LazyInput; 9] {
        [
            &self.new_address,
            &self.address_name,
            &self.address_signature,
            &self.domain,
            &self.label_name,
            &self.import_email,
            &self.import_password,
            &self.import_host,
            &self.eo_password,
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum ProtonAction {
    /// Reads the account's Proton settings (again).
    Load(String),
    /// Makes an address at a domain, of the name typed.
    CreateAddress(String, String),
    /// Activates the account's pm.me address.
    ActivatePremium(String),
    /// Makes an address the one mail is sent from by default.
    MakeDefault(String, String),
    /// Moves an address one place earlier.
    MoveUp(String, String),
    /// Opens an address's name and signature for editing, or closes them.
    EditAddress(String, Option<String>),
    SaveAddress(String),
    AddDomain(String),
    CheckDomain(String, String),
    RemoveDomain(String, String),
    /// A domain's catch-all address, or none.
    CatchAll(String, String, Option<String>),
    Setting(String, ProtonSetting),
    /// A folder's or label's colour, by its path.
    Color(String, String, u32),
    /// Opens a label for renaming, or closes it.
    RenameLabel(String, Option<String>),
    SaveLabelName(String),
    DeleteLabel(String, String),
    Unsubscribe(String, String),
    ArchiveNewsletter(String, String),
    ForgetNewsletter(String, String),
    StartImport(String),
    CancelImport(String, String),
    /// A Tuta account's shared mailboxes, read (again).
    LoadTutaShared(String),
    /// Sends as a shared mailbox's address.
    SendAsShared(String, String),
    /// Opens a password-protected message's link with the password typed.
    OpenEo(String),
    /// Answers a password-protected Proton message with the reply typed.
    ReplyEo(String),
    /// Opens the link to a password-protected message sent through Tuta
    /// with the password typed: the link, and when its message came.
    OpenTutaExternal(String, i64),
    /// Answers that message from its mailbox at Tuta with the reply typed:
    /// the link, and when its message came.
    ReplyTutaExternal(String, i64),
    /// Picks files for a reply to a password-protected message (the row
    /// of the message with its link).
    AttachEoFiles(String),
    /// Leaves a picked file out of that reply (its place).
    RemoveEoFile(usize),
    /// Takes back a message Proton or Tuta holds to send later (its row id).
    CancelScheduled(String),
    /// Messages stop deleting themselves (the row's id).
    KeepMessage(String),
}

impl MailApp {
    pub(super) fn load_proton(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.proton_ui.panels.entry(a.id.clone()).or_default();
        if panel.loading {
            return;
        }
        panel.loading = true;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| b.proton_extras(&a),
            move |this, result, cx| {
                let panel = this.proton_ui.panels.entry(key).or_default();
                panel.loading = false;
                panel.extras = Some(result.map_err(|e| format!("{e:#}")));
                cx.notify();
            },
        );
    }

    fn load_tuta_shared(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let key = a.id.clone();
        self.task(
            cx,
            move |b| b.tuta_shared_mailboxes(&a),
            move |this, result, cx| {
                this.proton_ui
                    .tuta_shared
                    .insert(key, result.map_err(|e| format!("{e:#}")));
                cx.notify();
            },
        );
    }

    /// Runs `job` on the account's Proton session, then reads its settings
    /// again; `done` says what was done.
    fn proton_job(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>, Account) -> anyhow::Result<()> + Send + 'static,
        done: &'static str,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let panel = self.proton_ui.panels.entry(a.id.clone()).or_default();
        if panel.busy {
            return;
        }
        panel.busy = true;
        let key = a.id.clone();
        self.task(
            cx,
            move |b| job(b, a),
            move |this, result, cx| {
                this.proton_ui.panels.entry(key.clone()).or_default().busy = false;
                match result {
                    Ok(()) => {
                        if !done.is_empty() {
                            this.notice(done, false, cx);
                        }
                        this.load_proton(&key, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    fn proton_addresses(&self, id: &str) -> Vec<crate::sync::proton::mail_extras::ProtonAddress> {
        match self
            .proton_ui
            .panels
            .get(id)
            .and_then(|p| p.extras.as_ref())
        {
            Some(Ok(e)) => e.addresses.clone(),
            _ => Vec::new(),
        }
    }

    pub(super) fn proton_action(
        &mut self,
        action: ProtonAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action.clone() {
            ProtonAction::Load(id) => self.load_proton(&id, cx),
            ProtonAction::CreateAddress(id, domain) => {
                let local = Self::value(&self.proton_ui.new_address, cx)
                    .trim()
                    .to_owned();
                if local.is_empty() {
                    self.notice(t!("proton-extras-type-the-name"), true, cx);
                    return;
                }
                Self::set(&self.proton_ui.new_address, "", w, cx);
                self.proton_job(
                    &id,
                    cx,
                    move |b, a| {
                        b.proton_create_address(&a, &local, &domain, &a.name)
                            .map(|_| ())
                    },
                    t!("proton-extras-address-made"),
                );
            }
            ProtonAction::ActivatePremium(id) => self.proton_job(
                &id,
                cx,
                |b, a| b.proton_activate_premium(&a).map(|_| ()),
                t!("proton-extras-address-made"),
            ),
            ProtonAction::MakeDefault(id, address) | ProtonAction::MoveUp(id, address) => {
                let to_front = matches!(action, ProtonAction::MakeDefault(..));
                let mut ids: Vec<String> = self
                    .proton_addresses(&id)
                    .into_iter()
                    .map(|a| a.id)
                    .collect();
                let Some(at) = ids.iter().position(|a| *a == address) else {
                    return;
                };
                if at == 0 {
                    return;
                }
                let moved = ids.remove(at);
                ids.insert(if to_front { 0 } else { at - 1 }, moved);
                self.proton_job(
                    &id,
                    cx,
                    move |b, a| b.proton_order_addresses(&a, &ids),
                    t!("proton-extras-order-saved"),
                );
            }
            ProtonAction::EditAddress(id, address) => {
                match address {
                    Some(address) => {
                        let found = self
                            .proton_addresses(&id)
                            .into_iter()
                            .find(|a| a.id == address);
                        if let Some(found) = found {
                            Self::set(&self.proton_ui.address_name, found.display_name, w, cx);
                            Self::set(&self.proton_ui.address_signature, found.signature, w, cx);
                            self.proton_ui.editing = Some((id, address));
                        }
                    }
                    None => self.proton_ui.editing = None,
                }
                cx.notify();
            }
            ProtonAction::SaveAddress(id) => {
                let Some((account, address)) = self.proton_ui.editing.clone() else {
                    return;
                };
                if account != id {
                    return;
                }
                let name = Self::value(&self.proton_ui.address_name, cx);
                let signature = Self::value(&self.proton_ui.address_signature, cx);
                self.proton_ui.editing = None;
                self.proton_job(
                    &id,
                    cx,
                    move |b, a| b.proton_update_address(&a, &address, &name, &signature),
                    t!("proton-extras-address-saved"),
                );
            }
            ProtonAction::AddDomain(id) => {
                let name = Self::value(&self.proton_ui.domain, cx).trim().to_owned();
                if name.is_empty() {
                    return;
                }
                Self::set(&self.proton_ui.domain, "", w, cx);
                self.proton_job(
                    &id,
                    cx,
                    move |b, a| b.proton_add_domain(&a, &name).map(|_| ()),
                    t!("proton-extras-domain-added"),
                );
            }
            ProtonAction::CheckDomain(id, domain) => self.proton_job(
                &id,
                cx,
                move |b, a| b.proton_check_domain(&a, &domain).map(|_| ()),
                "",
            ),
            ProtonAction::RemoveDomain(id, domain) => self.proton_job(
                &id,
                cx,
                move |b, a| b.proton_remove_domain(&a, &domain),
                t!("proton-extras-domain-removed"),
            ),
            ProtonAction::CatchAll(id, domain, address) => self.proton_job(
                &id,
                cx,
                move |b, a| b.proton_catch_all(&a, &domain, address.as_deref()),
                t!("proton-extras-catch-all-saved"),
            ),
            ProtonAction::Setting(id, setting) => {
                self.proton_job(&id, cx, move |b, a| b.proton_setting(&a, setting), "")
            }
            ProtonAction::Color(id, path, color) => {
                // Shown in Picacho's own label colours too.
                let _ = self.labels.set(&path, color);
                self.save_labels(cx);
                self.proton_job(
                    &id,
                    cx,
                    move |b, a| b.proton_label_color(&a, &path, color).map(|_| ()),
                    "",
                );
            }
            ProtonAction::RenameLabel(id, path) => {
                match path {
                    Some(path) => {
                        let leaf = path.rsplit('/').next().unwrap_or(&path).to_owned();
                        Self::set(&self.proton_ui.label_name, leaf, w, cx);
                        self.proton_ui.renaming = Some((id, path));
                    }
                    None => self.proton_ui.renaming = None,
                }
                cx.notify();
            }
            ProtonAction::SaveLabelName(id) => {
                let Some((account, path)) = self.proton_ui.renaming.clone() else {
                    return;
                };
                if account != id {
                    return;
                }
                let leaf = Self::value(&self.proton_ui.label_name, cx)
                    .trim()
                    .to_owned();
                self.proton_ui.renaming = None;
                self.proton_job(
                    &id,
                    cx,
                    move |b, a| b.proton_rename_label(&a, &path, &leaf),
                    t!("proton-extras-label-renamed"),
                );
            }
            ProtonAction::DeleteLabel(id, path) => self.proton_job(
                &id,
                cx,
                move |b, a| b.proton_delete_label(&a, &path),
                t!("proton-extras-label-deleted"),
            ),
            ProtonAction::Unsubscribe(id, newsletter) => self.proton_job(
                &id,
                cx,
                move |b, a| b.proton_unsubscribe_newsletter(&a, &newsletter),
                t!("proton-extras-unsubscribed"),
            ),
            ProtonAction::ArchiveNewsletter(id, newsletter) => self.proton_job(
                &id,
                cx,
                move |b, a| b.proton_archive_newsletter(&a, &newsletter),
                t!("proton-extras-newsletter-archived"),
            ),
            ProtonAction::ForgetNewsletter(id, newsletter) => self.proton_job(
                &id,
                cx,
                move |b, a| b.proton_forget_newsletter(&a, &newsletter),
                "",
            ),
            ProtonAction::StartImport(id) => {
                let email = Self::value(&self.proton_ui.import_email, cx)
                    .trim()
                    .to_owned();
                let password = Self::value(&self.proton_ui.import_password, cx);
                let host = Self::value(&self.proton_ui.import_host, cx)
                    .trim()
                    .to_owned();
                if email.is_empty() || password.is_empty() {
                    self.notice(t!("proton-extras-import-fill-in"), true, cx);
                    return;
                }
                Self::set(&self.proton_ui.import_password, "", w, cx);
                self.proton_job(
                    &id,
                    cx,
                    move |b, a| {
                        let (host, port) = if host.is_empty() {
                            b.proton_import_source(&a, &email)?
                        } else {
                            match host.rsplit_once(':') {
                                Some((h, p)) if p.parse::<u16>().is_ok() => {
                                    (h.to_owned(), p.parse().unwrap_or(993))
                                }
                                _ => (host, 993),
                            }
                        };
                        b.proton_start_import(&a, &email, &password, &host, port, &a.email)
                    },
                    t!("proton-extras-import-started"),
                );
            }
            ProtonAction::CancelImport(id, importer) => self.proton_job(
                &id,
                cx,
                move |b, a| b.proton_cancel_import(&a, &importer),
                t!("proton-extras-import-cancelled"),
            ),
            ProtonAction::LoadTutaShared(id) => self.load_tuta_shared(&id, cx),
            ProtonAction::SendAsShared(id, address) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id) else {
                    return;
                };
                if a.identities
                    .iter()
                    .any(|i| i.email.eq_ignore_ascii_case(&address))
                {
                    self.notice(t!("proton-extras-already-sends-as"), false, cx);
                    return;
                }
                let identity = crate::manage::model::Identity {
                    id: uuid::Uuid::new_v4().to_string(),
                    email: address,
                    ..Default::default()
                };
                self.task(
                    cx,
                    move |b| b.save_identity(&id, identity, None),
                    move |this, result, cx| match result {
                        Ok(a) => {
                            this.account_saved(a, cx);
                            this.notice(t!("ui-address-saved"), false, cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            ProtonAction::OpenEo(link) => self.open_eo(link, None, w, cx),
            ProtonAction::ReplyEo(link) => self.reply_eo(link, None, w, cx),
            ProtonAction::ReplyTutaExternal(link, near) => self.reply_eo(link, Some(near), w, cx),
            ProtonAction::AttachEoFiles(row) => self.attach_eo_files(row, cx),
            ProtonAction::RemoveEoFile(i) => {
                if i < self.proton_ui.eo_files.len() {
                    self.proton_ui.eo_files.remove(i);
                    cx.notify();
                }
            }
            ProtonAction::OpenTutaExternal(link, near) => self.open_eo(link, Some(near), w, cx),
            ProtonAction::CancelScheduled(row) => {
                let Some(m) = self.selected_ref().filter(|m| m.id == row).cloned() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else {
                    return;
                };
                self.task(
                    cx,
                    move |b| {
                        if a.tuta() {
                            b.tuta_cancel_scheduled(&a, &m)
                        } else {
                            b.proton_cancel_scheduled(&a, &m)
                        }
                    },
                    move |this, result, cx| match result {
                        Ok(()) => {
                            this.notice(t!("proton-extras-taken-back"), false, cx);
                            this.refresh_drafts(cx);
                            this.refresh(cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            ProtonAction::KeepMessage(row) => {
                let Some(m) = self.selected_ref().filter(|m| m.id == row).cloned() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else {
                    return;
                };
                self.task(
                    cx,
                    move |b| b.proton_set_expiration(&a, std::slice::from_ref(&m), None),
                    move |this, result, cx| match result {
                        Ok(()) => {
                            this.proton_ui.expiry.insert(row.clone(), None);
                            this.notice(t!("proton-extras-kept"), false, cx);
                            cx.notify();
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
        }
    }

    /// Opens a password-protected message in a window of its own, with the
    /// password typed; nothing of it is kept. `tuta_near`: the link is
    /// Tuta's, sent about the message nearest that time.
    fn open_eo(
        &mut self,
        link: String,
        tuta_near: Option<i64>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let password = Self::value(&self.proton_ui.eo_password, cx);
        if password.is_empty() || self.proton_ui.eo_opening {
            return;
        }
        // The password stays typed for a reply, which clears it.
        self.proton_ui.eo_opening = true;
        cx.notify();
        cx.spawn_in(w, async move |this, cx| {
            let opened = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let raw = match tuta_near {
                            Some(near) => Backend::open_tuta_external(&link, &password, near)?,
                            None => Backend::open_proton_eo(&link, &password)?,
                        };
                        let mut account = Account::new(Provider::Imap);
                        account.id = String::new();
                        crate::sync::mime::parse_message(
                            &raw,
                            &account,
                            "proton-eo",
                            Folder::Inbox,
                            "",
                            0,
                        )
                    }))
                    .unwrap_or_else(|_| {
                        Err(anyhow::anyhow!(t!(
                            "ui-something-went-wrong-while-doing-this"
                        )))
                    })
                })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.proton_ui.eo_opening = false;
                match opened {
                    Ok(mut mail) => {
                        mail.unread = false;
                        this.show_mail_window(mail, w, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Answers a password-protected message with the reply typed; the
    /// password and the reply are cleared once it went. `tuta_near`: the
    /// link is Tuta's, sent about the message nearest that time, answered
    /// from its mailbox at Tuta.
    fn reply_eo(
        &mut self,
        link: String,
        tuta_near: Option<i64>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.proton_ui.eo_opening {
            return;
        }
        let password = Self::value(&self.proton_ui.eo_password, cx);
        let text = Self::value(&self.eo_reply, cx);
        // Files picked for this message's reply only.
        let shown = self.selected.as_deref().unwrap_or_default();
        let files = if self.proton_ui.eo_files_for == shown {
            self.proton_ui.eo_files.clone()
        } else {
            Vec::new()
        };
        if password.is_empty() {
            self.notice(t!("proton-extras-eo-password-first"), true, cx);
            return;
        }
        self.proton_ui.eo_opening = true;
        cx.notify();
        cx.spawn_in(w, async move |this, cx| {
            let sent = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match tuta_near {
                        Some(near) => {
                            Backend::reply_tuta_external(&link, &password, near, &text, &files)
                        }
                        None => Backend::reply_proton_eo(&link, &password, &text, &files),
                    }))
                    .unwrap_or_else(|_| {
                        Err(anyhow::anyhow!(t!(
                            "ui-something-went-wrong-while-doing-this"
                        )))
                    })
                })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.proton_ui.eo_opening = false;
                match sent {
                    Ok(()) => {
                        Self::set(&this.eo_reply, "", w, cx);
                        this.proton_ui.eo_files.clear();
                        Self::set(&this.proton_ui.eo_password, "", w, cx);
                        let said = if tuta_near.is_some() {
                            t!("proton-extras-eo-replied-tuta")
                        } else {
                            t!("proton-extras-eo-replied")
                        };
                        this.notice(said, false, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Picks files for the reply to the password-protected message `row`
    /// links to; files picked for another message's reply are dropped.
    fn attach_eo_files(&mut self, row: String, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(t!("composer-attach").into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picker.await {
                let _ = this.update(cx, |this, cx| {
                    let ui = &mut this.proton_ui;
                    if ui.eo_files_for != row {
                        ui.eo_files.clear();
                        ui.eo_files_for = row;
                    }
                    for p in paths {
                        if ui.eo_files.len() >= crate::sync::mime::MAX_REPLY_FILES {
                            break;
                        }
                        if p.is_file() && !ui.eo_files.contains(&p) {
                            ui.eo_files.push(p);
                        }
                    }
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// When the open Proton message deletes itself, asked once.
    pub(super) fn check_expiry(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if self.proton_ui.expiry.contains_key(&m.id) {
            return;
        }
        if self.proton_ui.expiry.len() > MAX_EXPIRIES {
            self.proton_ui.expiry.clear();
        }
        self.proton_ui.expiry.insert(m.id.clone(), None);
        let Some(a) = self
            .account_of(m)
            .filter(|a| a.provider == Provider::Proton && !self.account_blocked(&a.id))
        else {
            return;
        };
        let (id, mail) = (m.id.clone(), m.clone());
        self.task(
            cx,
            move |b| b.proton_expirations(&a, std::slice::from_ref(&mail)),
            move |this, result, cx| {
                if let Ok(found) = result
                    && let Some((_, at)) = found.into_iter().next()
                {
                    this.proton_ui.expiry.insert(id, Some(at));
                    cx.notify();
                }
            },
        );
    }

    /// Whether the open message wants its expiration asked for.
    pub(super) fn wants_expiry(&self, m: &Mail) -> bool {
        !self.proton_ui.expiry.contains_key(&m.id)
            && !m.pending
            && self
                .accounts
                .iter()
                .any(|a| *a.id == *m.account && a.provider == Provider::Proton)
    }

    /// The reader's Proton lines: when the message deletes itself, that
    /// Proton holds it to send later, and a password-protected message it
    /// links to.
    pub(super) fn proton_banners(&self, m: &Mail, cx: &Context<Self>) -> Vec<AnyElement> {
        let c = self.colors();
        let mut out = Vec::new();
        if let Some(Some(at)) = self.proton_ui.expiry.get(&m.id) {
            let keep = self.button(
                "proton-keep",
                t!("proton-extras-keep"),
                "",
                Action::Proton(ProtonAction::KeepMessage(m.id.clone())),
                false,
                cx,
            );
            out.push(
                self.banner(
                    "proton-expiry",
                    "clock",
                    BannerStyle::Outlined,
                    t!("proton-extras-deletes-itself", when = date_full(*at)),
                    [keep.into_any_element()],
                )
                .into_any_element(),
            );
        }
        let proton = self
            .accounts
            .iter()
            .any(|a| *a.id == *m.account && a.provider == Provider::Proton);
        let tuta_scheduled = self
            .accounts
            .iter()
            .find(|a| *a.id == *m.account)
            .is_some_and(|a| crate::manage::backend::tuta_send::is_scheduled_row(a, m));
        if tuta_scheduled
            || (proton && m.folder == Folder::Other && &*m.remote_folder == "Scheduled")
        {
            let back = self.button(
                "proton-take-back",
                t!("proton-extras-take-back"),
                "",
                Action::Proton(ProtonAction::CancelScheduled(m.id.clone())),
                false,
                cx,
            );
            out.push(
                self.banner(
                    "proton-scheduled",
                    "clock",
                    BannerStyle::Outlined,
                    if tuta_scheduled {
                        t!("proton-extras-tuta-scheduled")
                    } else {
                        t!("proton-extras-scheduled")
                    },
                    [back.into_any_element()],
                )
                .into_any_element(),
            );
        }
        // Looked for once the message's text is here, then remembered:
        // `render` mustn't scan the text each frame.
        let link = if m.body.is_none() && m.html.is_none() {
            None
        } else {
            let mut links = self.proton_ui.eo_links.borrow_mut();
            if links.len() > MAX_EXPIRIES {
                links.clear();
            }
            links
                .entry(m.id.clone())
                .or_insert_with(|| {
                    let proton = |text: &str| px::eo_link(text).map(|l| (l, false));
                    let tuta = |text: &str| {
                        crate::sync::tuta::sending::external_link(text).map(|l| (l, true))
                    };
                    m.html
                        .as_deref()
                        .and_then(proton)
                        .or_else(|| m.body.as_deref().and_then(proton))
                        .or_else(|| m.html.as_deref().and_then(tuta))
                        .or_else(|| m.body.as_deref().and_then(tuta))
                })
                .clone()
        };
        if let Some((link, tuta)) = link {
            let password = div().w(px(180.)).child(field(
                Input::new(self.proton_ui.eo_password.shown(cx)),
                c,
                self.proton_ui.eo_opening,
            ));
            let open = self.button(
                "proton-eo-open",
                t!("proton-extras-eo-open"),
                "lock",
                Action::Proton(if tuta {
                    ProtonAction::OpenTutaExternal(link.clone(), m.date)
                } else {
                    ProtonAction::OpenEo(link.clone())
                }),
                true,
                cx,
            );
            let mut controls = vec![password.into_any_element(), open.into_any_element()];
            // Proton's and Tuta's pages take replies, with files; so does
            // this.
            controls.push(
                div()
                    .w(px(320.))
                    .child(textarea_field(
                        Textarea::new(&self.eo_reply),
                        c,
                        self.proton_ui.eo_opening,
                    ))
                    .into_any_element(),
            );
            controls.push(
                self.button(
                    "proton-eo-attach",
                    t!("proton-extras-eo-attach"),
                    "paperclip",
                    Action::Proton(ProtonAction::AttachEoFiles(m.id.clone())),
                    false,
                    cx,
                )
                .into_any_element(),
            );
            if self.proton_ui.eo_files_for == m.id {
                for (i, path) in self.proton_ui.eo_files.iter().enumerate() {
                    let name = path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default();
                    controls.push(
                        self.button(
                            SharedString::from(format!("proton-eo-file-{i}")),
                            &t!("proton-extras-eo-remove-file", name = name),
                            "close",
                            Action::Proton(ProtonAction::RemoveEoFile(i)),
                            false,
                            cx,
                        )
                        .into_any_element(),
                    );
                }
            }
            controls.push(
                self.button(
                    "proton-eo-reply",
                    t!("proton-extras-eo-send-reply"),
                    "",
                    Action::Proton(if tuta {
                        ProtonAction::ReplyTutaExternal(link, m.date)
                    } else {
                        ProtonAction::ReplyEo(link)
                    }),
                    false,
                    cx,
                )
                .into_any_element(),
            );
            out.push(
                self.banner(
                    "proton-eo",
                    "lock",
                    BannerStyle::Outlined,
                    t!("proton-extras-eo-banner"),
                    controls,
                )
                .into_any_element(),
            );
        }
        out
    }

    /// A Tuta account's shared mailboxes, in its Settings.
    pub(super) fn tuta_shared_rows(&self, a: &Account, cx: &Context<Self>) -> Option<Div> {
        if !a.tuta() {
            return None;
        }
        let c = self.colors();
        let act = |p: ProtonAction| Action::Proton(p);
        let caption = match self.proton_ui.tuta_shared.get(&a.id) {
            None => t!("proton-extras-tuta-shared-caption").to_owned(),
            Some(Ok(list)) if list.is_empty() => t!("proton-extras-tuta-no-shared").to_owned(),
            Some(Ok(_)) => t!("proton-extras-tuta-shared-caption").to_owned(),
            Some(Err(e)) => e.clone(),
        };
        let mut row = div().flex().flex_col().gap_2().child(self.setting_row(
            t!("proton-extras-tuta-shared"),
            &caption,
            self.button(
                format!("tuta-shared-{}", a.id),
                t!("proton-extras-show"),
                "people",
                act(ProtonAction::LoadTutaShared(a.id.clone())),
                false,
                cx,
            ),
        ));
        if let Some(Ok(list)) = self.proton_ui.tuta_shared.get(&a.id) {
            for (i, (name, addresses)) in list.iter().take(SHOWN).enumerate() {
                let mut line = div()
                    .id(SharedString::from(format!("tuta-shared-{i}")))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(div().font_weight(FontWeight::MEDIUM).child(name.clone()));
                for (j, address) in addresses.iter().take(20).enumerate() {
                    let sends = a
                        .identities
                        .iter()
                        .any(|x| x.email.eq_ignore_ascii_case(address));
                    line = line.child(div().text_color(rgb(c.muted)).child(address.clone()));
                    if !sends {
                        line = line.child(self.button(
                            format!("tuta-send-as-{i}-{j}"),
                            t!("proton-extras-send-as"),
                            "",
                            act(ProtonAction::SendAsShared(a.id.clone(), address.clone())),
                            false,
                            cx,
                        ));
                    }
                }
                row = row.child(line);
            }
        }
        Some(row)
    }

    /// Settings → the account → Proton.
    pub(super) fn proton_settings_rows(&self, a: &Account, cx: &Context<Self>) -> Rows {
        if a.provider != Provider::Proton {
            return Rows::new();
        }
        let c = self.colors();
        let id = a.id.clone();
        let act = |p: ProtonAction| Action::Proton(p);
        let panel = self.proton_ui.panels.get(&a.id);
        let busy = panel.is_some_and(|p| p.busy || p.loading);
        let reload = self
            .button(
                format!("proton-reload-{id}"),
                if panel.is_some_and(|p| p.loading) {
                    t!("settings-looking")
                } else {
                    t!("proton-extras-refresh")
                },
                "refresh",
                act(ProtonAction::Load(id.clone())),
                false,
                cx,
            )
            .border_1()
            .border_color(rgb(c.border));
        let extras = match panel.and_then(|p| p.extras.as_ref()) {
            None => {
                return Rows::new().row(self.setting_row(
                    t!("proton-extras-title"),
                    t!("proton-extras-caption"),
                    reload,
                ));
            }
            Some(Err(e)) => {
                return Rows::new().row(self.setting_row(t!("proton-extras-title"), e, reload));
            }
            Some(Ok(e)) => e,
        };
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut rows = Rows::new().row(self.setting_row(
            t!("proton-extras-title"),
            &extras.problems.join("\n"),
            reload,
        ));

        // Addresses.
        let mut list = div().flex().flex_col().gap_2();
        for (i, address) in extras.addresses.iter().take(SHOWN).enumerate() {
            let mut line = div()
                .id(SharedString::from(format!("proton-address-{i}")))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .text_size(c.ts(12.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .when(!address.enabled, |d| d.text_color(rgb(c.muted)))
                        .child(address.email.clone()),
                );
            if i == 0 {
                line = line.child(muted(t!("proton-extras-default").to_owned()));
            } else {
                line = line
                    .child(self.button(
                        format!("proton-default-{i}"),
                        t!("proton-extras-make-default"),
                        "",
                        act(ProtonAction::MakeDefault(id.clone(), address.id.clone())),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        format!("proton-up-{i}"),
                        t!("proton-extras-move-up"),
                        "",
                        act(ProtonAction::MoveUp(id.clone(), address.id.clone())),
                        false,
                        cx,
                    ));
            }
            line = line.child(self.button(
                format!("proton-edit-address-{i}"),
                t!("proton-extras-edit"),
                "",
                act(ProtonAction::EditAddress(
                    id.clone(),
                    Some(address.id.clone()),
                )),
                false,
                cx,
            ));
            list = list.child(line);
            let editing = self
                .proton_ui
                .editing
                .as_ref()
                .is_some_and(|(acc, ad)| *acc == id && *ad == address.id);
            if editing {
                list = list.child(
                    div()
                        .pl_4()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .border_l_2()
                        .border_color(rgb(c.border))
                        .child(field(
                            Input::new(self.proton_ui.address_name.shown(cx)),
                            c,
                            busy,
                        ))
                        .child(field(
                            Input::new(self.proton_ui.address_signature.shown(cx)),
                            c,
                            busy,
                        ))
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(self.button(
                                    format!("proton-save-address-{i}"),
                                    t!("server-extras-save"),
                                    "check",
                                    act(ProtonAction::SaveAddress(id.clone())),
                                    true,
                                    cx,
                                ))
                                .child(self.button(
                                    format!("proton-cancel-address-{i}"),
                                    t!("proton-extras-cancel"),
                                    "",
                                    act(ProtonAction::EditAddress(id.clone(), None)),
                                    false,
                                    cx,
                                )),
                        ),
                );
            }
        }
        rows = rows.row(self.setting(
            t!("proton-extras-addresses"),
            t!("proton-extras-addresses-caption"),
            list,
        ));
        // A new address, at one of the domains offered.
        let mut new =
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(div().w(px(180.)).child(field(
                    Input::new(self.proton_ui.new_address.shown(cx)),
                    c,
                    busy,
                )));
        for (i, domain) in extras.domains_offered.iter().take(12).enumerate() {
            new = new.child(self.button(
                format!("proton-new-at-{i}"),
                &format!("@{domain}"),
                "",
                act(ProtonAction::CreateAddress(id.clone(), domain.clone())),
                false,
                cx,
            ));
        }
        rows = rows.row(self.setting(
            t!("proton-extras-new-address-title"),
            t!("proton-extras-new-address-caption"),
            new,
        ));
        if let Some(premium) = &extras.premium {
            let local = a.email.split('@').next().unwrap_or_default();
            let have = extras
                .addresses
                .iter()
                .any(|x| x.email.eq_ignore_ascii_case(&format!("{local}@{premium}")));
            if !have {
                rows = rows.row(self.setting_row(
                    &t!(
                        "proton-extras-premium",
                        address = format!("{local}@{premium}")
                    ),
                    "",
                    self.button(
                        format!("proton-premium-{id}"),
                        t!("proton-extras-activate"),
                        "",
                        act(ProtonAction::ActivatePremium(id.clone())),
                        false,
                        cx,
                    ),
                ));
            }
        }

        // Custom domains.
        let mut domains = div().flex().flex_col().gap_2();
        for (i, d) in extras.domains.iter().take(SHOWN).enumerate() {
            let check = |ok: bool, name: &str| format!("{name} {}", if ok { "✓" } else { "✗" });
            let state = [
                check(d.verified, "TXT"),
                check(d.mx, "MX"),
                check(d.spf, "SPF"),
                check(d.dkim, "DKIM"),
                check(d.dmarc, "DMARC"),
            ]
            .join("  ");
            let mut block = div()
                .id(SharedString::from(format!("proton-domain-{i}")))
                .flex()
                .flex_col()
                .gap_1()
                .text_size(c.ts(12.))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(div().font_weight(FontWeight::MEDIUM).child(d.name.clone()))
                        .child(muted(state))
                        .child(self.button(
                            format!("proton-check-domain-{i}"),
                            t!("proton-extras-check"),
                            "refresh",
                            act(ProtonAction::CheckDomain(id.clone(), d.id.clone())),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("proton-remove-domain-{i}"),
                            t!("proton-extras-remove"),
                            "trash",
                            act(ProtonAction::RemoveDomain(id.clone(), d.id.clone())),
                            false,
                            cx,
                        )),
                );
            if !d.verified && !d.verify_code.is_empty() {
                block = block.child(muted(t!(
                    "proton-extras-verify-record",
                    record = d.verify_code.clone()
                )));
            }
            for (host, target) in d.dkim_records.iter().filter(|_| !d.dkim) {
                block = block.child(muted(format!("CNAME {host} → {target}")));
            }
            // The catch-all: one of the domain's addresses, or none.
            let at = format!("@{}", d.name.to_ascii_lowercase());
            let mut catch = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .child(muted(t!("proton-extras-catch-all").to_owned()));
            let current = extras
                .addresses
                .iter()
                .find(|x| x.domain_id == d.id && x.catch_all);
            catch = catch.child(self.button(
                format!("proton-catch-none-{i}"),
                t!("proton-extras-catch-all-none"),
                if current.is_none() { "check" } else { "" },
                act(ProtonAction::CatchAll(id.clone(), d.id.clone(), None)),
                false,
                cx,
            ));
            for (j, x) in extras
                .addresses
                .iter()
                .filter(|x| x.email.to_ascii_lowercase().ends_with(&at))
                .take(20)
                .enumerate()
            {
                catch = catch.child(self.button(
                    format!("proton-catch-{i}-{j}"),
                    &x.email,
                    if x.catch_all { "check" } else { "" },
                    act(ProtonAction::CatchAll(
                        id.clone(),
                        d.id.clone(),
                        Some(x.id.clone()),
                    )),
                    false,
                    cx,
                ));
            }
            domains = domains.child(block.child(catch));
        }
        domains = domains.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(div().w(px(200.)).child(field(
                    Input::new(self.proton_ui.domain.shown(cx)),
                    c,
                    busy,
                )))
                .child(self.button(
                    format!("proton-add-domain-{id}"),
                    t!("proton-extras-add-domain"),
                    "plus",
                    act(ProtonAction::AddDomain(id.clone())),
                    false,
                    cx,
                )),
        );
        rows = rows.row(self.setting(
            t!("proton-extras-domains"),
            t!("proton-extras-domains-caption"),
            domains,
        ));

        // Mail settings.
        let s = &extras.settings;
        let toggle = |title: &str, key: &str, on: bool, setting: ProtonSetting| {
            self.switch_setting(
                title,
                "",
                format!("proton-{key}-{id}"),
                on,
                act(ProtonAction::Setting(id.clone(), setting)),
                cx,
            )
        };
        rows = rows
            .row(toggle(
                t!("proton-extras-sign"),
                "sign",
                s.sign,
                ProtonSetting::Sign(!s.sign),
            ))
            .row(toggle(
                t!("proton-extras-attach-key"),
                "attach-key",
                s.attach_public_key,
                ProtonSetting::AttachPublicKey(!s.attach_public_key),
            ))
            .row(toggle(
                t!("proton-extras-pgp-mime"),
                "pgp-mime",
                s.pgp_mime,
                ProtonSetting::PgpMime(!s.pgp_mime),
            ))
            .row(toggle(
                t!("proton-extras-html-drafts"),
                "html-drafts",
                s.html_drafts,
                ProtonSetting::HtmlDrafts(!s.html_drafts),
            ))
            .row(toggle(
                t!("proton-extras-auto-save-contacts"),
                "auto-contacts",
                s.auto_save_contacts,
                ProtonSetting::AutoSaveContacts(!s.auto_save_contacts),
            ))
            .row(toggle(
                t!("proton-extras-hide-remote-images"),
                "remote-images",
                s.hide_remote_images,
                ProtonSetting::HideRemoteImages(!s.hide_remote_images),
            ))
            .row(toggle(
                t!("proton-extras-conversations"),
                "conversations",
                s.conversations,
                ProtonSetting::Conversations(!s.conversations),
            ))
            .row(toggle(
                t!("proton-extras-categories"),
                "categories",
                s.categories,
                ProtonSetting::Categories(!s.categories),
            ))
            .row(self.switch_setting(
                t!("proton-extras-scribe"),
                t!("proton-extras-scribe-caption"),
                format!("proton-scribe-{id}"),
                s.scribe && px::scribe_on(&self.backend.store, &id),
                act(ProtonAction::Setting(
                    id.clone(),
                    ProtonSetting::Scribe(!(s.scribe && px::scribe_on(&self.backend.store, &id))),
                )),
                cx,
            ))
            .row(
                self.setting(
                    t!("proton-extras-auto-delete"),
                    t!("proton-extras-auto-delete-caption"),
                    self.segmented(
                        &format!("proton-auto-delete-{id}"),
                        [None, Some(30)]
                            .into_iter()
                            .map(|days| {
                                (
                                    match days {
                                        None => t!("proton-extras-never").to_owned(),
                                        Some(_) => t!("proton-extras-after-30-days").to_owned(),
                                    },
                                    act(ProtonAction::Setting(
                                        id.clone(),
                                        ProtonSetting::AutoDelete(days),
                                    )),
                                    s.auto_delete_days.is_some() == days.is_some(),
                                )
                            })
                            .collect(),
                        cx,
                    ),
                ),
            );

        // Folders' and labels' colours; labels renamed and deleted.
        let mut labels = div().flex().flex_col().gap_1();
        for (i, (path, folder, color)) in extras.labels.iter().take(SHOWN).enumerate() {
            if crate::sync::proton::PROTON_PLACES
                .iter()
                .any(|(_, n)| n == path)
            {
                continue;
            }
            let shown = lc::parse_hex(color.trim_start_matches('#'));
            let mut line = div()
                .id(SharedString::from(format!("proton-label-{i}")))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_1()
                .text_size(c.ts(12.))
                .child(
                    div()
                        .size(px(10.))
                        .rounded_full()
                        .bg(rgb(shown.unwrap_or(c.muted))),
                )
                .child(div().min_w(px(120.)).child(path.clone()))
                .child(muted(
                    if *folder {
                        t!("proton-extras-folder")
                    } else {
                        t!("proton-extras-label")
                    }
                    .to_owned(),
                ));
            for (j, swatch) in lc::PALETTE.iter().enumerate() {
                let label = t!("proton-extras-color", label = path.clone());
                line = line.child(
                    div()
                        .id(SharedString::from(format!("proton-color-{i}-{j}")))
                        .role(Role::Button)
                        .aria_label(SharedString::from(label))
                        .size(px(14.))
                        .rounded_full()
                        .cursor_pointer()
                        .bg(rgb(swatch.color))
                        .when(shown == Some(swatch.color), |d| {
                            d.border_2().border_color(rgb(c.text))
                        })
                        .on_click({
                            let action =
                                act(ProtonAction::Color(id.clone(), path.clone(), swatch.color));
                            cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx))
                        }),
                );
            }
            if !folder {
                line = line
                    .child(self.button(
                        format!("proton-rename-label-{i}"),
                        t!("proton-extras-rename"),
                        "",
                        act(ProtonAction::RenameLabel(id.clone(), Some(path.clone()))),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        format!("proton-delete-label-{i}"),
                        t!("proton-extras-remove"),
                        "trash",
                        act(ProtonAction::DeleteLabel(id.clone(), path.clone())),
                        false,
                        cx,
                    ));
            }
            labels = labels.child(line);
            let renaming = self
                .proton_ui
                .renaming
                .as_ref()
                .is_some_and(|(acc, p)| *acc == id && p == path);
            if renaming {
                labels = labels.child(
                    div()
                        .pl_4()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().w(px(180.)).child(field(
                            Input::new(self.proton_ui.label_name.shown(cx)),
                            c,
                            busy,
                        )))
                        .child(self.button(
                            format!("proton-save-label-{i}"),
                            t!("server-extras-save"),
                            "check",
                            act(ProtonAction::SaveLabelName(id.clone())),
                            true,
                            cx,
                        ))
                        .child(self.button(
                            format!("proton-cancel-label-{i}"),
                            t!("proton-extras-cancel"),
                            "",
                            act(ProtonAction::RenameLabel(id.clone(), None)),
                            false,
                            cx,
                        )),
                );
            }
        }
        rows = rows.row(self.setting(
            t!("proton-extras-labels"),
            t!("proton-extras-labels-caption"),
            labels,
        ));

        // Newsletters Proton found.
        let mut newsletters = div().flex().flex_col().gap_1();
        if extras.newsletters.is_empty() {
            newsletters = newsletters.child(muted(t!("proton-extras-no-newsletters").to_owned()));
        }
        for (i, n) in extras.newsletters.iter().take(SHOWN).enumerate() {
            let mut line = div()
                .id(SharedString::from(format!("proton-newsletter-{i}")))
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .text_size(c.ts(12.))
                .child(div().font_weight(FontWeight::MEDIUM).child(n.name.clone()))
                .child(muted(n.sender.clone()))
                .child(muted(t!(
                    "proton-extras-newsletter-counts",
                    received = n.received,
                    unread = n.unread
                )));
            if n.unsubscribed {
                line = line.child(muted(t!("proton-extras-unsubscribed").to_owned()));
            } else if n.one_click {
                line = line.child(self.button(
                    format!("proton-unsubscribe-{i}"),
                    t!("subscriptions-unsubscribe"),
                    "",
                    act(ProtonAction::Unsubscribe(id.clone(), n.id.clone())),
                    false,
                    cx,
                ));
            }
            line = line
                .child(self.button(
                    format!("proton-archive-newsletter-{i}"),
                    t!("proton-extras-archive-all"),
                    "",
                    act(ProtonAction::ArchiveNewsletter(id.clone(), n.id.clone())),
                    false,
                    cx,
                ))
                .child(self.button(
                    format!("proton-forget-newsletter-{i}"),
                    t!("proton-extras-remove"),
                    "",
                    act(ProtonAction::ForgetNewsletter(id.clone(), n.id.clone())),
                    false,
                    cx,
                ));
            newsletters = newsletters.child(line);
        }
        rows = rows.row(self.setting(
            t!("proton-extras-newsletters"),
            t!("proton-extras-newsletters-caption"),
            newsletters,
        ));

        // Easy Switch.
        let mut imports = div().flex().flex_col().gap_2().child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(div().w(px(200.)).child(field(
                    Input::new(self.proton_ui.import_email.shown(cx)),
                    c,
                    busy,
                )))
                .child(div().w(px(160.)).child(field(
                    Input::new(self.proton_ui.import_password.shown(cx)),
                    c,
                    busy,
                )))
                .child(div().w(px(160.)).child(field(
                    Input::new(self.proton_ui.import_host.shown(cx)),
                    c,
                    busy,
                )))
                .child(self.button(
                    format!("proton-import-{id}"),
                    t!("proton-extras-import-start"),
                    "download",
                    act(ProtonAction::StartImport(id.clone())),
                    false,
                    cx,
                )),
        );
        for (i, running) in extras.importing.iter().take(SHOWN).enumerate() {
            imports = imports.child(
                div()
                    .id(SharedString::from(format!("proton-importing-{i}")))
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .child(t!(
                        "proton-extras-importing",
                        account = running.account.clone()
                    ))
                    .child(self.button(
                        format!("proton-cancel-import-{i}"),
                        t!("proton-extras-cancel"),
                        "",
                        act(ProtonAction::CancelImport(id.clone(), running.id.clone())),
                        false,
                        cx,
                    )),
            );
        }
        for report in extras.imports.iter().take(20) {
            imports = imports.child(muted(t!(
                "proton-extras-import-report",
                account = report.account.clone(),
                state = import_state(report.state),
                when = date_full(report.started)
            )));
        }
        rows.row(self.setting(
            t!("proton-extras-easy-switch"),
            t!("proton-extras-easy-switch-caption"),
            imports,
        ))
    }
}

/// What an Easy Switch import's state number says.
fn import_state(state: i64) -> &'static str {
    match state {
        0 => t!("proton-extras-import-queued"),
        1 => t!("proton-extras-import-running"),
        2 => t!("proton-extras-import-done"),
        3 => t!("proton-extras-import-failed"),
        4 => t!("proton-extras-import-paused"),
        5 => t!("proton-extras-import-cancelled-state"),
        _ => t!("proton-extras-import-delayed"),
    }
}
