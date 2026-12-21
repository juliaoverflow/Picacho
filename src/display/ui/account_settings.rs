use super::*;

impl MailApp {
    /// Selection mode is "something is selected", or turned on from the
    /// list's Select button; the bulk toolbar animates in as it starts.
    pub(super) fn sync_selecting(&mut self) {
        let now = !self.selection.is_empty() || self.select_mode;
        if now && !self.selecting {
            self.select_anim += 1;
        }
        self.selecting = now;
    }
    /// Opens a standard mailbox of the current account from the menu bar.
    pub(super) fn go(&mut self, folder: Folder, w: &mut Window, cx: &mut Context<Self>) {
        if self.onboarding || self.modal.is_some() {
            return;
        }
        let id = self.account.clone().unwrap_or_default();
        self.handle(Action::OpenMailbox(id, folder.into()), w, cx);
    }
    pub(super) fn set_sync(
        &mut self,
        id: String,
        sync: SyncSettings,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.accounts.iter_mut().find(|a| a.id == id) else {
            return;
        };
        let window = a.sync.days != sync.days;
        let events =
            (a.sync.proton_events_seconds != sync.proton_events_seconds).then(|| a.id.clone());
        let push = a.sync.proton_push != sync.proton_push;
        let subscribed = a.sync.subscribed_only != sync.subscribed_only;
        a.sync = sync;
        let account = a.clone();
        let saved = account.clone();
        // What changes with the settings follows once they're saved.
        self.write_in_order_in(
            w,
            cx,
            move |b| b.store.save_account(&saved),
            move |this, result, w, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                    return;
                }
                this.sync_settings_saved(id, account, window, events, push, subscribed, w, cx);
            },
        );
    }
    #[allow(clippy::too_many_arguments)]
    pub(super) fn sync_settings_saved(
        &mut self,
        id: String,
        account: Account,
        window: bool,
        events: Option<String>,
        push: bool,
        subscribed: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let offline = account.sync.offline_days;
        // A new sync window applies at the next sync; run it now for the open account.
        if window && self.account.as_ref() == Some(&id) {
            self.open_mailbox(Some(id), self.mailbox(), w, cx);
        }
        // A wider offline range starts downloading now (or a narrower one
        // lets go of what fell out of it); any change recounts.
        if offline != OFFLINE_WHEN_OPENED || account.sync.offline_trim {
            self.download_account(account.clone(), cx);
        }
        // Proton's event watcher restarts at the new pace (or stops).
        if let Some(id) = events {
            self.backend.stop_watching(&id);
            self.watch_inboxes();
        }
        // Proton's pushes start, stop, or take this account in or out.
        if push {
            self.backend.reconcile_proton_push();
        }
        // The folder list changes with the subscriptions shown.
        if subscribed {
            self.check_inbox(account, cx);
        }
        self.refresh_counts(cx);
    }
    /// Looks up the JMAP accounts shared with `id`'s sign-in.
    pub(super) fn find_shared(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if !self.shared_looking.insert(id.clone()) {
            return;
        }
        self.task(
            cx,
            move |b| b.jmap_shared(&a),
            move |this, result, cx| {
                this.shared_looking.remove(&id);
                this.jmap_shared
                    .insert(id, result.map_err(|e| format!("{e:#}")));
                cx.notify();
            },
        );
    }
    /// Adds the JMAP account `jmap_id` shared with `owner`'s sign-in.
    pub(super) fn add_shared(
        &mut self,
        owner: String,
        jmap_id: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == owner).cloned() else {
            return;
        };
        let key = format!("{owner}:{jmap_id}");
        if !self.shared_looking.insert(key.clone()) {
            return;
        }
        self.task(
            cx,
            move |b| b.add_jmap_shared(&a, &jmap_id, &name),
            move |this, result, cx| {
                this.shared_looking.remove(&key);
                match result {
                    Ok(added) => {
                        if let Some(Ok(list)) = this.jmap_shared.get_mut(&owner) {
                            list.retain(|(id, _)| *id != added.jmap_account);
                        }
                        this.accounts.push(added.clone());
                        this.sync_tree();
                        this.load_avatar(added.clone(), cx);
                        this.watch_inboxes();
                        this.notice(t!("ui-added-2", label = added.label()), false, cx);
                        this.refresh_counts(cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }
    /// Whether the outgoing server being set up takes TLS from the start:
    /// as chosen, else by its port.
    pub(super) fn setup_smtp_tls(&self, cx: &App) -> bool {
        let port = Self::value(&self.form[SMTP_PORT], cx)
            .trim()
            .parse()
            .unwrap_or(0);
        crate::manage::model::smtp_implicit_tls(self.smtp_tls, port)
    }
    /// Whether the address being edited's own outgoing server takes TLS
    /// from the start: as chosen, else by its port.
    pub(super) fn identity_tls(&self, cx: &App) -> bool {
        let port = Self::value(&self.identity_inputs[4], cx)
            .trim()
            .parse()
            .unwrap_or(0);
        crate::manage::model::smtp_implicit_tls(
            self.identity_edit.as_ref().and_then(|e| e.tls),
            port,
        )
    }
    /// Opens the form for a new sending address of `account`, or for
    /// changing one (`id`).
    pub(super) fn start_identity(
        &mut self,
        account: String,
        id: Option<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let existing = id.as_ref().and_then(|id| {
            self.accounts
                .iter()
                .find(|a| a.id == account)?
                .identity(id)
                .cloned()
        });
        let i = existing.clone().unwrap_or_default();
        let server = i.smtp.clone().unwrap_or_default();
        let values = [
            i.email.clone(),
            i.name.clone(),
            i.reply_to.clone(),
            server.host.clone(),
            if server.port == 0 {
                "587".into()
            } else {
                server.port.to_string()
            },
            server.username.clone(),
            String::new(),
            i.auto_cc.clone(),
            i.auto_bcc.clone(),
        ];
        for (input, value) in self.identity_inputs.clone().iter().zip(values) {
            Self::set(input, value, w, cx);
        }
        self.identity_edit = Some(settings::IdentityEdit {
            account,
            id: existing.map(|i| i.id),
            tls: server.tls,
            own_server: i.smtp.is_some(),
            delegation: i.delegation,
            copy_to_mailbox: i.copy_to_mailbox,
            had_password: i.smtp.is_some(),
            saving: false,
            error: None,
        });
        let first = self.identity_inputs[0].clone();
        first.update(cx, |s, cx| s.focus(w, cx));
    }
    /// Checks and saves the sending address being edited, signing in to
    /// its own server first if it has one.
    pub(super) fn save_identity(&mut self, cx: &mut Context<Self>) {
        let Some(edit) = self.identity_edit.clone() else {
            return;
        };
        if edit.saving {
            return;
        }
        let value = |i: usize| Self::value(&self.identity_inputs[i], cx).trim().to_owned();
        let smtp = if edit.own_server {
            let port = match value(4).parse::<u16>() {
                Ok(p) if p > 0 => p,
                _ => {
                    self.identity_failed(t!("ui-enter-a-port-between-1-and").into(), cx);
                    return;
                }
            };
            Some(crate::manage::model::OutgoingServer {
                host: value(3),
                port,
                username: value(5),
                tls: edit.tls,
            })
        } else {
            None
        };
        let identity = crate::manage::model::Identity {
            id: edit
                .id
                .clone()
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            email: value(0),
            name: value(1),
            reply_to: value(2),
            auto_cc: value(7),
            auto_bcc: value(8),
            smtp,
            delegation: edit.delegation,
            copy_to_mailbox: edit.copy_to_mailbox
                && edit.delegation != crate::manage::model::Delegation::Own,
        };
        if let Err(e) = identity.validate() {
            self.identity_failed(e.to_string(), cx);
            return;
        }
        let password = Self::value(&self.identity_inputs[6], cx).to_string();
        if edit.own_server && password.is_empty() && !edit.had_password {
            self.identity_failed(t!("ui-enter-the-password-for-its-outgoing").into(), cx);
            return;
        }
        if let Some(e) = &mut self.identity_edit {
            e.saving = true;
            e.error = None;
        }
        let account = edit.account.clone();
        let password = (!password.is_empty()).then_some(password);
        // Keeping a shared mailbox's copies in its own Sent Items through
        // Microsoft Graph needs Microsoft's leave first, asked for in the
        // browser (once); Exchange Web Services needs nothing more.
        let grant = self
            .accounts
            .iter()
            .find(|a| a.id == account)
            .filter(|a| {
                identity.copy_to_mailbox
                    && crate::manage::delegation::can_copy_to_mailbox(a, &identity)
            })
            .cloned();
        self.task(
            cx,
            move |b| {
                if let Some(a) = &grant {
                    b.allow_shared_sent_copies(
                        a,
                        Arc::new(std::sync::atomic::AtomicBool::new(false)),
                    )?;
                }
                b.save_identity(&account, identity, password)
            },
            move |this, result, cx| match result {
                Ok(a) => {
                    this.identity_edit = None;
                    this.account_saved(a, cx);
                    this.notice(t!("ui-address-saved"), false, cx);
                }
                Err(e) => this.identity_failed(format!("{e:#}"), cx),
            },
        );
    }
    /// Asks Exchange for the shared mailboxes `account` may open, for
    /// Settings to offer adding.
    pub(super) fn find_shared_mailboxes(&mut self, account: String, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        if self
            .shared_mailboxes
            .as_ref()
            .is_some_and(|s| s.account == account && s.loading)
        {
            return;
        }
        self.shared_mailboxes = Some(settings::SharedMailboxes {
            account: account.clone(),
            loading: true,
            found: None,
        });
        self.task(
            cx,
            move |b| b.ews_shared_mailboxes(&a),
            move |this, result, cx| {
                if let Some(s) = this
                    .shared_mailboxes
                    .as_mut()
                    .filter(|s| s.account == account)
                {
                    s.loading = false;
                    s.found = Some(result.map_err(|e| format!("{e:#}")));
                }
                cx.notify();
            },
        );
    }
    pub(super) fn identity_failed(&mut self, error: String, cx: &mut Context<Self>) {
        if let Some(e) = &mut self.identity_edit {
            e.saving = false;
            e.error = Some(error);
        }
        cx.notify();
    }
    pub(super) fn remove_identity(&mut self, account: String, id: String, cx: &mut Context<Self>) {
        if self
            .identity_edit
            .as_ref()
            .is_some_and(|e| e.id.as_deref() == Some(id.as_str()))
        {
            self.identity_edit = None;
        }
        self.task(
            cx,
            move |b| b.remove_identity(&account, &id),
            |this, result, cx| match result {
                Ok(a) => this.account_saved(a, cx),
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }
    /// Takes an account as the backend saved it, here and in open composers.
    /// Takes the sending addresses, name, default sender and plain-text
    /// setting a check saved, keeping what else the window has changed.
    pub(super) fn take_sending_addresses(&mut self, saved: Account, cx: &mut Context<Self>) {
        let Some(mut a) = self.accounts.iter().find(|x| x.id == saved.id).cloned() else {
            return;
        };
        a.name = saved.name;
        a.identities = saved.identities;
        a.default_sender = saved.default_sender;
        a.plain_text_only = saved.plain_text_only;
        self.account_saved(a, cx);
    }
    pub(super) fn account_saved(&mut self, a: Account, cx: &mut Context<Self>) {
        if let Some(existing) = self.accounts.iter_mut().find(|x| x.id == a.id) {
            *existing = a;
        }
        let accounts = self.accounts.clone();
        for composer in self.composers.clone() {
            composer.update(cx, |c, cx| {
                c.set_accounts(accounts.clone());
                cx.notify();
            });
        }
        cx.notify();
    }
    /// Saves an account's nickname; an empty one goes back to its name.
    /// Changes an account's settings and saves them.
    pub(in crate::display) fn edit_account(
        &mut self,
        id: &str,
        edit: impl FnOnce(&mut Account),
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.accounts.iter_mut().find(|a| a.id == id) else {
            return;
        };
        edit(a);
        let saved = a.clone();
        self.write_in_order(
            cx,
            move |b| b.store.save_account(&saved),
            |this, result, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                }
            },
        );
        cx.notify();
    }
    /// Asks the account's server how much of its storage is used.
    pub(super) fn load_quota(&mut self, id: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if a.provider == Provider::Pop3 || a.incoming_host.is_empty() || self.account_blocked(id) {
            return;
        }
        let id = id.to_owned();
        self.task(
            cx,
            move |b| {
                let quota = b.quota(&a);
                // Not worth failing Storage over.
                let jmap = b.jmap_access(&a).ok().flatten();
                quota.map(|q| (q, jmap))
            },
            move |this, result, cx| {
                if let Ok((quota, jmap)) = result {
                    this.quotas.insert(id.clone(), quota);
                    if let Some(url) = jmap {
                        this.jmap_access.insert(id, url);
                    }
                    cx.notify();
                }
            },
        );
    }
    pub(in crate::display) fn set_nickname(
        &mut self,
        id: &str,
        nickname: &str,
        cx: &mut Context<Self>,
    ) {
        let nickname = nickname.trim();
        let Some(a) = self.accounts.iter_mut().find(|a| a.id == id) else {
            return;
        };
        if a.nickname == nickname {
            return;
        }
        a.nickname = nickname.to_owned();
        self.save_account_soon(id, cx);
        cx.notify();
    }
    /// Saves account `id` (changed here already) once typing pauses; see
    /// `account_unsaved`.
    /// Keeps what is typed in `input` in a text setting of the account the
    /// page shows (`field`), saved once typing pauses or leaves the field.
    pub(super) fn account_text_field(
        input: &Entity<InputState>,
        field: fn(&mut Account) -> &mut String,
        cx: &mut Context<Self>,
    ) -> Subscription {
        cx.subscribe(input, move |this, input, e, cx| match e {
            InputEvent::Change => {
                if let Some(id) = this.nickname_for.clone() {
                    let value = input.read(cx).value().trim().to_owned();
                    if let Some(a) = this.accounts.iter_mut().find(|a| a.id == id)
                        && *field(a) != value
                    {
                        *field(a) = value;
                        this.save_account_soon(&id, cx);
                    }
                }
            }
            InputEvent::PressEnter { .. } | InputEvent::Blur => this.save_unsaved_account(cx),
            _ => {}
        })
    }
    pub(in crate::display) fn save_account_soon(&mut self, id: &str, cx: &mut Context<Self>) {
        // Another account's change is saved before this one's starts waiting.
        if self.account_unsaved.as_deref().is_some_and(|u| u != id) {
            self.save_unsaved_account(cx);
        }
        self.account_unsaved = Some(id.to_owned());
        self.account_save_revision += 1;
        let revision = self.account_save_revision;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(LOGIN_PAUSE).await;
            let _ = this.update(cx, |this, cx| {
                if this.account_save_revision == revision {
                    this.save_unsaved_account(cx);
                }
            });
        })
        .detach();
    }
    /// Saves the account changed as it was typed, if one waits.
    pub(in crate::display) fn save_unsaved_account(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.account_unsaved.take() else {
            return;
        };
        let Some(a) = self.accounts.iter().find(|a| a.id == id) else {
            return;
        };
        let saved = a.clone();
        // Open composers choose senders with the account as it is now (their
        // automatic Cc and Bcc).
        if !self.composers.is_empty() {
            let accounts = self.accounts.clone();
            for composer in self.composers.clone() {
                composer.update(cx, |c, _| c.set_accounts(accounts.clone()));
            }
        }
        self.write_in_order(
            cx,
            move |b| b.store.save_account(&saved),
            |this, result, cx| {
                if let Err(e) = result {
                    this.notice(format!("{e:#}"), true, cx);
                }
            },
        );
    }
    /// A sign-in field (`field`) on the account page: applied once typed
    /// (a pause, Enter or leaving the field), not on every key: each
    /// change signs the account out, and its connections would sign in
    /// again with half a name, failing until the server throttles or
    /// locks the account.
    pub(super) fn sign_in_text_field(
        input: &Entity<InputState>,
        field: SignInField,
        cx: &mut Context<Self>,
    ) -> Subscription {
        cx.subscribe(input, move |this, input, e, cx| match e {
            InputEvent::Change => {
                let Some(id) = this.nickname_for.clone() else {
                    return;
                };
                let value = input.read(cx).value().trim().to_owned();
                let saved = this.accounts.iter().find(|a| a.id == id);
                if saved.is_none_or(|a| field.value(a) == value) {
                    if this
                        .login_pending
                        .as_ref()
                        .is_some_and(|(_, pending, _)| *pending == field)
                    {
                        this.login_pending = None;
                    }
                    return;
                }
                // Another field's typing applies first.
                if this
                    .login_pending
                    .as_ref()
                    .is_some_and(|(_, pending, _)| *pending != field)
                {
                    this.apply_login(cx);
                }
                this.login_pending = Some((id, field, value));
                this.login_revision += 1;
                let revision = this.login_revision;
                cx.spawn(async move |this, cx| {
                    // The executor's timer, which tests can move on.
                    cx.background_executor().timer(LOGIN_PAUSE).await;
                    let _ = this.update(cx, |this, cx| {
                        if this.login_revision == revision {
                            this.apply_login(cx);
                        }
                    });
                })
                .detach();
            }
            InputEvent::PressEnter { .. } | InputEvent::Blur => this.apply_login(cx),
            _ => {}
        })
    }
    /// Applies a sign-in field being typed (see `login_pending`): saves it
    /// and signs the account's connections out, so the next sign in with it.
    pub(super) fn apply_login(&mut self, cx: &mut Context<Self>) {
        let Some((id, field, value)) = self.login_pending.take() else {
            return;
        };
        if self
            .accounts
            .iter()
            .any(|a| a.id == id && field.value(a) != value)
        {
            self.edit_account(&id, |a| *field.value_mut(a) = value, cx);
            self.backend.reconnect_later(&id);
        }
    }
    /// Shows the open account page's nickname in its field, also after it
    /// was changed elsewhere, unless the field is being typed in.
    pub(in crate::display) fn sync_nickname_input(
        &mut self,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shown = match &self.page {
            Page::Account(id) => self.accounts.iter().find(|a| &a.id == id),
            _ => None,
        };
        let shown = shown.map(|a| {
            (
                a.id.clone(),
                [
                    a.nickname.clone(),
                    a.username.clone(),
                    a.reply_to.clone(),
                    a.auto_cc.clone(),
                    a.auto_bcc.clone(),
                    a.act_as.clone(),
                ],
            )
        });
        // Leaving the page, or another account's: a name being typed for
        // the one shown before applies now.
        if self.login_pending.as_ref().map(|(id, _, _)| id) != shown.as_ref().map(|(id, _)| id) {
            self.apply_login(cx);
        }
        // As a nickname or Reply-To being typed for it.
        if self.account_unsaved.as_ref() != shown.as_ref().map(|(id, _)| id) {
            self.save_unsaved_account(cx);
        }
        let Some((id, mut values)) = shown else {
            self.nickname_for = None;
            return;
        };
        let same = self.nickname_for.as_ref() == Some(&id);
        // What is being typed stays in its field until it applies.
        if same && let Some((_, field, typed)) = &self.login_pending {
            values[field.shown_at()] = typed.clone();
        }
        if !same {
            self.nickname_for = Some(id.clone());
            self.load_quota(&id, cx);
            self.load_account_extras(&id, cx);
        }
        self.populate_filter_inputs(&id, w, cx);
        let inputs = [
            self.nickname_input.clone(),
            self.login_input.clone(),
            self.reply_to_input.clone(),
            self.auto_cc_input.clone(),
            self.auto_bcc_input.clone(),
            self.act_as_input.clone(),
        ];
        for (input, value) in inputs.iter().zip(values) {
            let current = Self::value(input, cx);
            let typing = input.read(cx).focus_handle(cx).is_focused(w);
            if !same || (current.trim() != value && !typing) {
                Self::set(input, value, w, cx);
            }
        }
    }
}
