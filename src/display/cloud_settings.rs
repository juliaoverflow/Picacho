//! Settings → Composing → Large attachments: the cloud storage (Nextcloud,
//! any WebDAV folder, a mail account's Google Drive, OneDrive, Proton Drive
//! or Tuta Drive, Dropbox, an S3-compatible bucket, or a Mac's iCloud
//! Drive) that attachments too large to send by mail are uploaded to and
//! shared from as links (`manage::outgoing`, `manage::cloud`).
use super::*;
use crate::manage::backend::tuta_drive::LinkEdit;
use crate::manage::composing::{CloudKind, CloudStorage};
use crate::manage::outgoing::{CLOUD_LINK_SECRET, CLOUD_SECRET};
use crate::sync::tuta::drive::SharedLink;

/// The most links sent listed at once, newest first.
const LINKS_SHOWN: usize = 50;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum CloudAction {
    Kind(CloudKind),
    /// The mail account whose Drive or OneDrive it is.
    Account(String),
    Expire(u32),
    /// Tuta Drive: whether links need a password.
    LinkPassword(bool),
    /// Tuta Drive: the links sent, read (again).
    LoadLinks,
    /// Copies the link of a file sent (its `list/element`).
    CopyLink(String),
    /// Changes the link of a file sent.
    EditLink(String, LinkEdit),
    /// Ends the link of a file sent.
    Unshare(String),
    Save,
    Check,
    Remove,
}

pub(super) struct CloudUi {
    url: Entity<InputState>,
    user: Entity<InputState>,
    password: Entity<InputState>,
    /// Tuta Drive: the links' password, typed to set or change it.
    link_secret: Entity<InputState>,
    folder: Entity<InputState>,
    public_url: Entity<InputState>,
    /// S3: the bucket, and the region (empty: told from the endpoint).
    bucket: Entity<InputState>,
    region: Entity<InputState>,
    /// The kind chosen, before it is saved.
    kind: CloudKind,
    /// Google Drive and OneDrive: the mail account chosen.
    account: String,
    /// Waiting for the browser's sign-in.
    connecting: bool,
    expire_days: u32,
    link_password: bool,
    /// Tuta Drive's links sent, once read; whether they're being read, and
    /// the file whose link is being changed.
    links: Option<Vec<SharedLink>>,
    links_loading: bool,
    link_busy: Option<String>,
    /// What the last check found: whether it worked, and what it said.
    status: Option<(bool, String)>,
    checking: bool,
}

impl CloudUi {
    pub(super) fn new(saved: &CloudStorage, window: &mut Window, cx: &mut App) -> Self {
        let field =
            |placeholder: &str, value: &str, masked: bool, window: &mut Window, cx: &mut App| {
                let state = input(placeholder, masked, window, cx);
                let value = value.to_owned();
                state.update(cx, |s, cx| s.set_text(value, window, cx));
                state
            };
        Self {
            url: field(
                t!("cloud-settings-server-address"),
                &saved.url,
                false,
                window,
                cx,
            ),
            user: field(
                t!("cloud-settings-user-name"),
                &saved.user,
                false,
                window,
                cx,
            ),
            password: field(t!("cloud-settings-app-password"), "", true, window, cx),
            link_secret: field(t!("cloud-settings-link-password"), "", true, window, cx),
            folder: field(
                t!("cloud-settings-folder"),
                &saved.folder,
                false,
                window,
                cx,
            ),
            public_url: field(
                t!("cloud-settings-public-address"),
                &saved.public_url,
                false,
                window,
                cx,
            ),
            bucket: field(
                t!("cloud-settings-bucket"),
                &saved.bucket,
                false,
                window,
                cx,
            ),
            region: field(
                t!("cloud-settings-region-placeholder"),
                &saved.region,
                false,
                window,
                cx,
            ),
            kind: if saved.kind == CloudKind::None || !saved.kind.available_here() {
                CloudKind::Nextcloud
            } else {
                saved.kind
            },
            expire_days: saved.expire_days,
            link_password: saved.link_password,
            links: None,
            links_loading: false,
            link_busy: None,
            account: saved.account.clone(),
            connecting: false,
            status: None,
            checking: false,
        }
    }
}

impl MailApp {
    /// The storage as the fields say.
    fn typed_cloud(&self, cx: &App) -> CloudStorage {
        let ui = &self.cloud;
        let saved = &self.compose_options.cloud;
        let password_kind = ui.kind.uses_password();
        CloudStorage {
            kind: ui.kind,
            url: if password_kind {
                Self::value(&ui.url, cx).trim().to_owned()
            } else {
                String::new()
            },
            user: match ui.kind {
                k if k.uses_password() => Self::value(&ui.user, cx).trim().to_owned(),
                // The Dropbox account connected (set once connected).
                CloudKind::Dropbox if saved.kind == CloudKind::Dropbox => saved.user.clone(),
                _ => String::new(),
            },
            folder: Self::value(&ui.folder, cx)
                .trim()
                .trim_matches('/')
                .to_owned(),
            public_url: if matches!(ui.kind, CloudKind::WebDav | CloudKind::S3) {
                Self::value(&ui.public_url, cx).trim().to_owned()
            } else {
                String::new()
            },
            expire_days: ui.expire_days,
            account: if ui.kind.uses_account() {
                ui.account.clone()
            } else {
                String::new()
            },
            bucket: if ui.kind == CloudKind::S3 {
                Self::value(&ui.bucket, cx).trim().to_owned()
            } else {
                String::new()
            },
            region: if ui.kind == CloudKind::S3 {
                Self::value(&ui.region, cx).trim().to_owned()
            } else {
                String::new()
            },
            link_password: ui.kind == CloudKind::TutaDrive && ui.link_password,
        }
    }

    /// The link lifetimes `kind` offers, in days (0: no end).
    fn expire_choices(kind: CloudKind) -> &'static [u32] {
        match kind {
            CloudKind::S3 => &[1, 3, 7],
            CloudKind::Nextcloud
            | CloudKind::OneDrive
            | CloudKind::Dropbox
            | CloudKind::ProtonDrive
            | CloudKind::TutaDrive => &[0, 7, 30, 90],
            _ => &[],
        }
    }

    /// Saves `storage` (and `password` in the keychain where one was
    /// typed), disconnecting a Dropbox it replaces.
    fn save_cloud(
        &mut self,
        storage: CloudStorage,
        password: Option<zeroize::Zeroizing<String>>,
        cx: &mut Context<Self>,
    ) {
        let was_dropbox = self.compose_options.cloud.kind == CloudKind::Dropbox
            && storage.kind != CloudKind::Dropbox;
        let mut options = self.compose_options.clone();
        options.cloud = storage;
        self.save_compose_options(options, cx);
        self.cloud.status = None;
        if password.is_none() && !was_dropbox {
            self.notice(t!("cloud-settings-saved"), false, cx);
            return;
        }
        self.task(
            cx,
            move |b| {
                if was_dropbox {
                    b.disconnect_dropbox();
                    crate::manage::store::delete_secret(CLOUD_SECRET)?;
                }
                match password {
                    Some(p) => crate::manage::store::write_secret_text(CLOUD_SECRET, &p),
                    None => Ok(()),
                }
            },
            |this, result, cx| match result {
                Ok(()) => this.notice(t!("cloud-settings-saved"), false, cx),
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// The accounts whose own storage `kind` can be: Gmail accounts for
    /// Google Drive, Outlook accounts using Microsoft Graph for OneDrive.
    fn cloud_accounts(&self, kind: CloudKind) -> Vec<&Account> {
        self.accounts
            .iter()
            .filter(|a| match kind {
                CloudKind::GoogleDrive => {
                    a.provider == Provider::Gmail && a.oauth && a.sso.is_none()
                }
                CloudKind::OneDrive => a.provider == Provider::Outlook && a.graph() && a.oauth,
                CloudKind::ProtonDrive => a.provider == Provider::Proton,
                CloudKind::TutaDrive => a.tuta(),
                _ => false,
            })
            .collect()
    }

    pub(super) fn cloud_action(
        &mut self,
        action: CloudAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            CloudAction::Kind(kind) => {
                self.cloud.kind = kind;
                self.cloud.status = None;
                // A lifetime this storage offers.
                let choices = Self::expire_choices(kind);
                if !choices.is_empty() && !choices.contains(&self.cloud.expire_days) {
                    self.cloud.expire_days = if kind == CloudKind::S3 {
                        crate::manage::cloud::s3::MAX_LINK_DAYS
                    } else {
                        0
                    };
                }
                // The only account that can be, chosen already.
                if kind.uses_account()
                    && !self
                        .cloud_accounts(kind)
                        .iter()
                        .any(|a| a.id == self.cloud.account)
                {
                    self.cloud.account = self
                        .cloud_accounts(kind)
                        .first()
                        .map(|a| a.id.clone())
                        .unwrap_or_default();
                }
            }
            CloudAction::Account(id) => self.cloud.account = id,
            CloudAction::Expire(days) => self.cloud.expire_days = days,
            CloudAction::LinkPassword(on) => self.cloud.link_password = on,
            CloudAction::LoadLinks => self.load_links(cx),
            CloudAction::CopyLink(file) => {
                let storage = self.compose_options.cloud.clone();
                self.cloud.link_busy = Some(file.clone());
                self.task(
                    cx,
                    move |b| b.tuta_drive_link(&storage, &file),
                    |this, result, cx| {
                        this.cloud.link_busy = None;
                        match result {
                            Ok(link) => {
                                cx.write_to_clipboard(ClipboardItem::new_string(link));
                                this.notice(t!("cloud-settings-link-copied"), false, cx);
                            }
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                    },
                );
            }
            CloudAction::EditLink(file, edit) => {
                let storage = self.compose_options.cloud.clone();
                self.cloud.link_busy = Some(file.clone());
                let new_link = !matches!(edit, LinkEdit::Expire(_));
                self.task(
                    cx,
                    move |b| b.tuta_drive_change_link(&storage, &file, edit),
                    move |this, result, cx| {
                        this.cloud.link_busy = None;
                        match result {
                            // A new password makes a new link: it's the one to send.
                            Ok(link) if new_link => {
                                cx.write_to_clipboard(ClipboardItem::new_string(link));
                                this.notice(t!("cloud-settings-link-new-copied"), false, cx);
                            }
                            Ok(_) => this.notice(t!("cloud-settings-link-changed"), false, cx),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                        this.load_links(cx);
                    },
                );
            }
            CloudAction::Unshare(file) => {
                let storage = self.compose_options.cloud.clone();
                self.cloud.link_busy = Some(file.clone());
                self.task(
                    cx,
                    move |b| b.tuta_drive_unshare(&storage, &file),
                    |this, result, cx| {
                        this.cloud.link_busy = None;
                        match result {
                            Ok(()) => this.notice(t!("cloud-settings-link-stopped"), false, cx),
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                        this.load_links(cx);
                    },
                );
            }
            CloudAction::Save if self.cloud.kind.uses_account() => {
                let storage = self.typed_cloud(cx);
                // Tuta Drive's link password: typed to set or change it,
                // else the one kept; links that need one never go without.
                let typed = zeroize::Zeroizing::new(Self::value(&self.cloud.link_secret, cx));
                let kept = self.compose_options.cloud.kind == CloudKind::TutaDrive
                    && self.compose_options.cloud.link_password;
                let link_secret = if storage.link_password {
                    if typed.is_empty() && !kept {
                        self.notice(t!("cloud-settings-needs-link-password"), true, cx);
                        return;
                    }
                    if !typed.is_empty()
                        && let Err(e) = crate::sync::tuta::drive::check_link_password(&typed)
                    {
                        self.notice(format!("{e:#}"), true, cx);
                        return;
                    }
                    (!typed.is_empty()).then_some(typed)
                } else {
                    None
                };
                let Some(a) = self
                    .accounts
                    .iter()
                    .find(|a| a.id == storage.account)
                    .cloned()
                else {
                    self.notice(t!("cloud-settings-choose-an-account"), true, cx);
                    return;
                };
                Self::set(&self.cloud.link_secret, "", w, cx);
                // Access to the storage, asked for in the browser where not
                // given yet; saved once given.
                self.cloud.connecting = true;
                self.cloud.status = None;
                let kind = storage.kind;
                let storage_links_protected = storage.link_password;
                self.task(
                    cx,
                    move |b| {
                        b.connect_cloud(
                            &a,
                            kind,
                            Arc::new(std::sync::atomic::AtomicBool::new(false)),
                        )?;
                        match link_secret {
                            Some(p) => {
                                crate::manage::store::write_secret_text(CLOUD_LINK_SECRET, &p)
                            }
                            // No longer needed; one that can't be removed is never read.
                            None if !storage_links_protected => {
                                let _ = crate::manage::store::delete_secret(CLOUD_LINK_SECRET);
                                Ok(())
                            }
                            None => Ok(()),
                        }
                    },
                    move |this, result, cx| {
                        this.cloud.connecting = false;
                        match result {
                            Ok(()) => {
                                let mut options = this.compose_options.clone();
                                options.cloud = storage;
                                this.save_compose_options(options, cx);
                                this.notice(t!("cloud-settings-saved"), false, cx);
                            }
                            Err(e) => this.cloud.status = Some((false, format!("{e:#}"))),
                        }
                    },
                );
            }
            CloudAction::Save if self.cloud.kind == CloudKind::Dropbox => {
                // Connected in the browser; its token replaces any password.
                let mut storage = self.typed_cloud(cx);
                self.cloud.connecting = true;
                self.cloud.status = None;
                self.task(
                    cx,
                    |b| b.connect_dropbox(Arc::new(std::sync::atomic::AtomicBool::new(false))),
                    move |this, result, cx| {
                        this.cloud.connecting = false;
                        match result {
                            Ok(account) => {
                                storage.user = account;
                                let mut options = this.compose_options.clone();
                                options.cloud = storage;
                                this.save_compose_options(options, cx);
                                this.notice(t!("cloud-settings-saved"), false, cx);
                            }
                            Err(e) => this.cloud.status = Some((false, format!("{e:#}"))),
                        }
                    },
                );
            }
            CloudAction::Save if self.cloud.kind == CloudKind::ICloudDrive => {
                let storage = self.typed_cloud(cx);
                self.save_cloud(storage, None, cx);
            }
            CloudAction::Save => {
                let storage = self.typed_cloud(cx);
                if storage.url.is_empty() || storage.user.is_empty() {
                    self.notice(
                        if storage.kind == CloudKind::S3 {
                            t!("cloud-settings-needs-endpoint-and-key")
                        } else {
                            t!("cloud-settings-needs-address-and-user")
                        },
                        true,
                        cx,
                    );
                    return;
                }
                if storage.kind == CloudKind::S3
                    && let Err(e) = crate::manage::cloud::s3::validate(&storage)
                {
                    self.notice(format!("{e:#}"), true, cx);
                    return;
                }
                let password = zeroize::Zeroizing::new(Self::value(&self.cloud.password, cx));
                // What the keychain kept was Dropbox's token, not a password.
                if password.is_empty() && self.compose_options.cloud.kind == CloudKind::Dropbox {
                    self.notice(t!("cloud-settings-needs-password"), true, cx);
                    return;
                }
                Self::set(&self.cloud.password, "", w, cx);
                let password = (!password.is_empty()).then_some(password);
                self.save_cloud(storage, password, cx);
            }
            CloudAction::Check => {
                let storage = self.typed_cloud(cx);
                let typed = zeroize::Zeroizing::new(Self::value(&self.cloud.password, cx));
                self.cloud.checking = true;
                self.cloud.status = None;
                self.task(
                    cx,
                    move |b| {
                        let password = (!typed.is_empty()).then(|| typed.to_string());
                        b.cloud_sharer(&storage, password.as_deref())?.check()
                    },
                    |this, result, _| {
                        this.cloud.checking = false;
                        this.cloud.status = Some(match result {
                            Ok(()) => (true, t!("cloud-settings-connected").to_owned()),
                            Err(e) => (false, format!("{e:#}")),
                        });
                    },
                );
            }
            CloudAction::Remove => {
                let dropbox = self.compose_options.cloud.kind == CloudKind::Dropbox;
                let mut options = self.compose_options.clone();
                options.cloud = CloudStorage::default();
                self.save_compose_options(options, cx);
                for field in [
                    &self.cloud.url,
                    &self.cloud.user,
                    &self.cloud.password,
                    &self.cloud.link_secret,
                    &self.cloud.folder,
                    &self.cloud.public_url,
                    &self.cloud.bucket,
                    &self.cloud.region,
                ] {
                    Self::set(field, "", w, cx);
                }
                self.cloud.status = None;
                self.task(
                    cx,
                    move |b| {
                        if dropbox {
                            b.disconnect_dropbox();
                        }
                        let _ = crate::manage::store::delete_secret(CLOUD_LINK_SECRET);
                        crate::manage::store::delete_secret(CLOUD_SECRET)
                    },
                    |_, _, _| {},
                );
            }
        }
        cx.notify();
    }

    /// Tuta Drive set up for the first account (one made where there's
    /// none), as a Tuta account, with two links sent; in memory only (the
    /// dev driver's `tutadrive`).
    #[cfg(all(debug_assertions, any(target_os = "macos", target_os = "linux")))]
    pub(super) fn stage_tuta_drive(&mut self) {
        if self.accounts.is_empty() {
            let mut a = Account::new(Provider::Tuta);
            a.id = "sample-tuta".into();
            a.email = "alex@tuta.com".into();
            a.name = "Alex Kim".into();
            self.accounts.push(a);
        }
        let a = &mut self.accounts[0];
        a.provider = Provider::Tuta;
        let account = a.id.clone();
        self.compose_options.cloud = CloudStorage {
            kind: CloudKind::TutaDrive,
            account: account.clone(),
            link_password: true,
            expire_days: 30,
            ..Default::default()
        };
        let now = chrono::Utc::now().timestamp_millis();
        let link = |file: &str, name: &str, days: i64, protected: bool| SharedLink {
            file: file.into(),
            name: name.into(),
            size: 48 << 20,
            folder: "2026-12-16-0a1b2c3d".into(),
            created_ms: now - days * 86_400_000,
            expires_ms: protected.then_some(now + 30 * 86_400_000),
            protected,
        };
        self.cloud.kind = CloudKind::TutaDrive;
        self.cloud.account = account;
        self.cloud.link_password = true;
        self.cloud.expire_days = 30;
        self.cloud.links = Some(vec![
            link("l/1", "Site survey.mov", 1, true),
            link("l/2", "Quarterly report.pdf", 9, false),
        ]);
    }

    /// Reads Tuta Drive's links sent from the storage set up.
    fn load_links(&mut self, cx: &mut Context<Self>) {
        let storage = self.compose_options.cloud.clone();
        self.cloud.links_loading = true;
        self.task(
            cx,
            move |b| b.tuta_drive_links(&storage),
            |this, result, cx| {
                this.cloud.links_loading = false;
                match result {
                    Ok(links) => this.cloud.links = Some(links),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// The links sent from the Tuta Drive set up: each copied again, given
    /// another end or password, or ended.
    fn tuta_links_rows(&self, mut rows: Rows, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let ui = &self.cloud;
        let saved = &self.compose_options.cloud;
        let act = |a: CloudAction| Action::Cloud(a);
        let muted = |text: String| div().text_color(rgb(c.muted)).child(text);
        let day = |ms: i64| {
            chrono::DateTime::from_timestamp_millis(ms)
                .map(|d| {
                    crate::i18n::dates::format(
                        &d.with_timezone(&chrono::Local),
                        t!("dates-month-day-year"),
                    )
                })
                .unwrap_or_default()
        };
        rows = rows.row(self.setting_row(
            t!("cloud-settings-links"),
            t!("cloud-settings-links-caption"),
            self.button(
                "cloud-links-load",
                if ui.links_loading {
                    t!("cloud-settings-links-loading")
                } else if ui.links.is_some() {
                    t!("cloud-settings-links-refresh")
                } else {
                    t!("cloud-settings-links-show")
                },
                "refresh",
                act(CloudAction::LoadLinks),
                false,
                cx,
            ),
        ));
        let Some(links) = &ui.links else {
            return rows;
        };
        if links.is_empty() {
            return rows
                .row(muted(t!("cloud-settings-links-none").to_owned()).text_size(c.ts(12.)));
        }
        let mut list = div().id("cloud-links").flex().flex_col().gap_2();
        for (i, link) in links.iter().take(LINKS_SHOWN).enumerate() {
            let busy = ui.link_busy.as_deref() == Some(link.file.as_str());
            let mut about = vec![t!("cloud-settings-link-sent", date = day(link.created_ms))];
            about.push(match link.expires_ms {
                Some(ms) => t!("cloud-settings-link-ends", date = day(ms)),
                None => t!("cloud-settings-link-no-end").to_owned(),
            });
            if link.protected {
                about.push(t!("cloud-settings-link-protected").to_owned());
            }
            let ends = self
                .dropdown(
                    &format!("cloud-link-end-{i}"),
                    [0, 7, 30, 90]
                        .into_iter()
                        .map(|days| {
                            (
                                if days == 0 {
                                    t!("cloud-settings-never").to_owned()
                                } else {
                                    t!("cloud-settings-days", days = days)
                                },
                                act(CloudAction::EditLink(
                                    link.file.clone(),
                                    LinkEdit::Expire(days),
                                )),
                                false,
                            )
                        })
                        .collect(),
                    cx,
                )
                .max_w(px(160.));
            let ask_new_link = |label: &str, edit: LinkEdit| {
                Self::ask(
                    t!("cloud-settings-link-password-title"),
                    t!(
                        "cloud-settings-link-password-body",
                        name = link.name.clone()
                    ),
                    label,
                    act(CloudAction::EditLink(link.file.clone(), edit)),
                )
            };
            let mut controls = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(self.button(
                    format!("cloud-link-copy-{i}"),
                    t!("cloud-settings-link-copy"),
                    "copy",
                    act(CloudAction::CopyLink(link.file.clone())),
                    false,
                    cx,
                ))
                .child(muted(t!("cloud-settings-link-new-end").to_owned()))
                .child(ends);
            if link.protected {
                controls = controls.child(self.button(
                    format!("cloud-link-unprotect-{i}"),
                    t!("cloud-settings-link-remove-password"),
                    "",
                    ask_new_link(
                        t!("cloud-settings-link-remove-password"),
                        LinkEdit::NoPassword,
                    ),
                    false,
                    cx,
                ));
            } else if saved.link_password {
                controls = controls.child(self.button(
                    format!("cloud-link-protect-{i}"),
                    t!("cloud-settings-link-add-password"),
                    "",
                    ask_new_link(
                        t!("cloud-settings-link-add-password"),
                        LinkEdit::UsePassword,
                    ),
                    false,
                    cx,
                ));
            }
            controls = controls.child(self.button(
                format!("cloud-link-stop-{i}"),
                t!("cloud-settings-link-stop"),
                "trash",
                Self::ask(
                    &t!("cloud-settings-link-stop-title", name = link.name.clone()),
                    t!("cloud-settings-link-stop-body").to_owned(),
                    t!("cloud-settings-link-stop"),
                    act(CloudAction::Unshare(link.file.clone())),
                ),
                false,
                cx,
            ));
            list = list.child(
                div()
                    .id(SharedString::from(format!("cloud-link-{i}")))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .text_size(c.ts(12.))
                    .when(busy, |d| d.opacity(0.5))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(link.name.clone()),
                            )
                            .child(muted(human_size(link.size))),
                    )
                    .child(muted(about.join(" · ")))
                    .child(controls),
            );
        }
        if links.len() > LINKS_SHOWN {
            list = list.child(muted(t!(
                "cloud-settings-links-more",
                count = links.len() - LINKS_SHOWN
            )));
        }
        rows.row(list)
    }

    /// The Large attachments group of Settings → Composing.
    pub(super) fn cloud_settings(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let ui = &self.cloud;
        let saved = &self.compose_options.cloud;
        let act = |a: CloudAction| Action::Cloud(a);
        let kinds = self
            .segmented(
                "cloud-kind",
                [
                    ("Nextcloud", CloudKind::Nextcloud),
                    ("WebDAV", CloudKind::WebDav),
                    ("Google Drive", CloudKind::GoogleDrive),
                    ("OneDrive", CloudKind::OneDrive),
                    ("Proton Drive", CloudKind::ProtonDrive),
                    ("Tuta Drive", CloudKind::TutaDrive),
                    ("Dropbox", CloudKind::Dropbox),
                    ("S3", CloudKind::S3),
                    ("iCloud Drive", CloudKind::ICloudDrive),
                ]
                .into_iter()
                .filter(|(_, kind)| kind.available_here())
                .map(|(label, kind)| {
                    (
                        label.to_owned(),
                        act(CloudAction::Kind(kind)),
                        ui.kind == kind,
                    )
                })
                .collect(),
                cx,
            )
            .max_w(px(560.));
        let text_field = |id: &'static str, state: &Entity<InputState>| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .w(px(300.))
                .max_w_full()
                .child(field(Input::new(state), c, false))
        };
        let state = if saved.configured() {
            let host = saved.host_label(|id| {
                self.accounts
                    .iter()
                    .find(|a| a.id == id)
                    .map(|a| a.email.clone())
            });
            if !crate::manage::policy::current().cloud_allowed(saved.kind) {
                t!("cloud-settings-not-allowed", host = host)
            } else if saved.kind.available_here() {
                t!("cloud-settings-in-use", host = host)
            } else {
                t!("cloud-settings-in-use-elsewhere", host = host)
            }
        } else {
            t!("cloud-settings-not-set-up").to_owned()
        };
        let mut rows = Rows::new().row(
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!("cloud-settings-explained")),
        );
        // The organization's policy may allow only some storages, or none.
        let policy = crate::manage::policy::current();
        if policy.limits_cloud_storage() {
            let none = policy.disable_cloud_storage
                || policy
                    .allowed_cloud_storage
                    .as_ref()
                    .is_some_and(|a| a.iter().all(|k| !k.available_here()));
            rows = rows.row(
                div()
                    .id("cloud-policy")
                    .debug_selector(|| "cloud-policy".into())
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(if none {
                        t!("cloud-settings-turned-off-by-organization")
                    } else {
                        t!("cloud-settings-limited-by-organization")
                    }),
            );
            if none {
                return rows.row(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(state),
                );
            }
        }
        let mut rows = rows.row(self.setting_row(t!("cloud-settings-kind"), "", kinds));
        // What each kind of storage asks for.
        let fields = |mut rows: Rows, kind: CloudKind| -> Rows {
            if kind.uses_account() {
                let accounts = self.cloud_accounts(kind);
                rows = if accounts.is_empty() {
                    rows.row(div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(
                        match kind {
                            CloudKind::GoogleDrive => t!("cloud-settings-no-google-account"),
                            CloudKind::ProtonDrive => t!("cloud-settings-no-proton-account"),
                            CloudKind::TutaDrive => t!("cloud-settings-no-tuta-account"),
                            _ => t!("cloud-settings-no-graph-account"),
                        },
                    ))
                } else {
                    let choices = self
                        .dropdown(
                            "cloud-account",
                            accounts
                                .iter()
                                .map(|a| {
                                    (
                                        a.email.clone(),
                                        act(CloudAction::Account(a.id.clone())),
                                        a.id == ui.account,
                                    )
                                })
                                .collect(),
                            cx,
                        )
                        .max_w(px(460.));
                    rows.row(self.setting_row(
                        t!("cloud-settings-account"),
                        match kind {
                            CloudKind::ProtonDrive => t!("cloud-settings-proton-account-caption"),
                            CloudKind::TutaDrive => t!("cloud-settings-tuta-account-caption"),
                            _ => t!("cloud-settings-account-caption"),
                        },
                        choices,
                    ))
                };
                rows = rows.row(self.setting_row(
                    t!("cloud-settings-folder"),
                    "",
                    text_field("cloud-folder", &ui.folder),
                ));
                if kind == CloudKind::TutaDrive {
                    rows = rows.row(self.switch_setting(
                        t!("cloud-settings-link-password-on"),
                        t!("cloud-settings-link-password-on-caption"),
                        "cloud-link-password-on".into(),
                        ui.link_password,
                        act(CloudAction::LinkPassword(!ui.link_password)),
                        cx,
                    ));
                    rows = self.shown_with(
                        rows,
                        ui.link_password,
                        t!("cloud-settings-link-password-on"),
                        |rows| {
                            rows.row(self.setting_row(
                                t!("cloud-settings-link-password"),
                                if saved.kind == CloudKind::TutaDrive && saved.link_password {
                                    t!("cloud-settings-password-kept")
                                } else {
                                    ""
                                },
                                text_field("cloud-link-password", &ui.link_secret),
                            ))
                        },
                    );
                }
            } else if kind == CloudKind::Dropbox {
                let connected = (saved.kind == CloudKind::Dropbox && saved.configured())
                    .then(|| saved.user.clone());
                let registered =
                    crate::sync::app_config::get(crate::manage::cloud::dropbox::APP_KEY)
                        .is_some_and(|k| !k.trim().is_empty());
                rows =
                    rows.row(self.setting_row(
                        t!("cloud-settings-account"),
                        t!("cloud-settings-dropbox-caption"),
                        div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(
                            match connected {
                                Some(account) => {
                                    t!("cloud-settings-dropbox-connected", account = account)
                                }
                                None if registered => {
                                    t!("cloud-settings-dropbox-not-connected").to_owned()
                                }
                                None => t!("cloud-settings-dropbox-not-registered").to_owned(),
                            },
                        ),
                    ));
                rows = rows.row(self.setting_row(
                    t!("cloud-settings-folder"),
                    t!("cloud-settings-folder-caption"),
                    text_field("cloud-folder", &ui.folder),
                ));
            } else if kind == CloudKind::ICloudDrive {
                rows = rows
                    .row(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("cloud-settings-icloud-explained")),
                    )
                    .row(self.setting_row(
                        t!("cloud-settings-folder"),
                        t!("cloud-settings-folder-caption"),
                        text_field("cloud-folder", &ui.folder),
                    ));
            } else if kind == CloudKind::S3 {
                rows = rows
                    .row(self.setting_row(
                        t!("cloud-settings-endpoint"),
                        t!("cloud-settings-endpoint-caption"),
                        text_field("cloud-url", &ui.url),
                    ))
                    .row(self.setting_row(
                        t!("cloud-settings-bucket"),
                        "",
                        text_field("cloud-bucket", &ui.bucket),
                    ))
                    .row(self.setting_row(
                        t!("cloud-settings-region"),
                        t!("cloud-settings-region-caption"),
                        text_field("cloud-region", &ui.region),
                    ))
                    .row(self.setting_row(
                        t!("cloud-settings-access-key"),
                        "",
                        text_field("cloud-user", &ui.user),
                    ))
                    .row(self.setting_row(
                        t!("cloud-settings-secret-key"),
                        if saved.configured() && saved.kind == CloudKind::S3 {
                            t!("cloud-settings-password-kept")
                        } else {
                            ""
                        },
                        text_field("cloud-password", &ui.password),
                    ))
                    .row(self.setting_row(
                        t!("cloud-settings-folder"),
                        t!("cloud-settings-folder-caption"),
                        text_field("cloud-folder", &ui.folder),
                    ))
                    .row(self.setting_row(
                        t!("cloud-settings-public-address"),
                        t!("cloud-settings-s3-public-address-caption"),
                        text_field("cloud-public", &ui.public_url),
                    ));
            } else {
                rows = rows
                    .row(self.setting_row(
                        if kind == CloudKind::Nextcloud {
                            t!("cloud-settings-server-address")
                        } else {
                            t!("cloud-settings-folder-address")
                        },
                        "",
                        text_field("cloud-url", &ui.url),
                    ))
                    .row(self.setting_row(
                        t!("cloud-settings-user-name"),
                        "",
                        text_field("cloud-user", &ui.user),
                    ))
                    .row(self.setting_row(
                        t!("cloud-settings-app-password"),
                        if saved.configured() && saved.kind.uses_password() {
                            t!("cloud-settings-password-kept")
                        } else {
                            ""
                        },
                        text_field("cloud-password", &ui.password),
                    ))
                    .row(self.setting_row(
                        t!("cloud-settings-folder"),
                        t!("cloud-settings-folder-caption"),
                        text_field("cloud-folder", &ui.folder),
                    ));
            }
            if kind == CloudKind::WebDav {
                rows = rows.row(self.setting_row(
                    t!("cloud-settings-public-address"),
                    t!("cloud-settings-public-address-caption"),
                    text_field("cloud-public", &ui.public_url),
                ));
            }
            let choices = Self::expire_choices(kind);
            if !choices.is_empty() {
                let expire = self
                    .segmented(
                        "cloud-expire",
                        choices
                            .iter()
                            .map(|&days| {
                                (
                                    if days == 0 {
                                        t!("cloud-settings-never").to_owned()
                                    } else {
                                        t!("cloud-settings-days", days = days)
                                    },
                                    act(CloudAction::Expire(days)),
                                    ui.expire_days == days,
                                )
                            })
                            .collect(),
                        cx,
                    )
                    .max_w(px(360.));
                rows = rows.row(self.setting_row(
                    t!("cloud-settings-links-expire"),
                    match kind {
                        CloudKind::S3 => t!("cloud-settings-s3-links-expire-caption"),
                        CloudKind::Dropbox => t!("cloud-settings-dropbox-links-expire-caption"),
                        _ => "",
                    },
                    expire,
                ));
            }
            // After what new links are made with: the links already sent.
            if kind == CloudKind::TutaDrive {
                let managed = saved.kind == CloudKind::TutaDrive && saved.configured();
                rows = self.shown_with(rows, managed, t!("cloud-settings-kind"), |rows| {
                    self.tuta_links_rows(rows, cx)
                });
            }
            rows
        };
        rows = fields(rows, ui.kind);
        // The other kinds' fields, for Settings' search.
        for other in [
            CloudKind::Nextcloud,
            CloudKind::WebDav,
            CloudKind::GoogleDrive,
            CloudKind::OneDrive,
            CloudKind::ProtonDrive,
            CloudKind::TutaDrive,
            CloudKind::Dropbox,
            CloudKind::S3,
            CloudKind::ICloudDrive,
        ] {
            if other != ui.kind && other.available_here() {
                rows = self.shown_with(rows, false, t!("cloud-settings-kind"), |rows| {
                    fields(rows, other)
                });
            }
        }
        let status = match (&ui.status, ui.checking || ui.connecting) {
            // Proton and Tuta Drive: no browser, only a check over the session.
            (_, true)
                if ui.connecting
                    && !matches!(ui.kind, CloudKind::ProtonDrive | CloudKind::TutaDrive) =>
            {
                Some((c.muted, t!("cloud-settings-connecting").to_owned()))
            }
            (_, true) => Some((c.muted, t!("cloud-settings-checking").to_owned())),
            (Some((true, s)), _) => Some((c.accent, s.clone())),
            (Some((false, s)), _) => Some((c.danger, s.clone())),
            (None, false) => None,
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
                        .min_w(px(160.))
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(state),
                )
                .children(
                    status.map(|(color, s)| {
                        div().text_size(c.ts(12.)).text_color(rgb(color)).child(s)
                    }),
                )
                .child(self.button(
                    "cloud-check",
                    t!("cloud-settings-check"),
                    "refresh",
                    act(CloudAction::Check),
                    false,
                    cx,
                ))
                .when(saved.configured(), |d| {
                    d.child(self.button(
                        "cloud-remove",
                        t!("cloud-settings-remove"),
                        "trash",
                        act(CloudAction::Remove),
                        false,
                        cx,
                    ))
                })
                .child(self.button(
                    "cloud-save",
                    if ui.kind.uses_account() || ui.kind == CloudKind::Dropbox {
                        t!("cloud-settings-connect")
                    } else {
                        t!("cloud-settings-save")
                    },
                    "save",
                    act(CloudAction::Save),
                    true,
                    cx,
                )),
        )
    }
}

#[cfg(test)]
#[path = "cloud_settings_tests.rs"]
mod tests;
