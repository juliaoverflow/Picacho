use super::*;

impl MailApp {
    pub(super) fn close(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        // The command palette is above everything else.
        if self.palette_escape(w, cx) {
            return;
        }
        // A phone goes back one screen at a time (Android's Back, Escape).
        if self.mobile.on && self.mobile_back(w, cx) {
            return;
        }
        if self.menu.take().is_some()
            || self.presets_for.take().is_some()
            || self.model_confirm.take().is_some()
        {
            cx.notify();
            return;
        }
        // The theme editor closes without saving, as its Cancel does.
        if self.theme_editor.is_some() {
            self.theme_action(theme_editor::ThemeAction::Cancel, w, cx);
            return;
        }
        if self.cancel_rename(w, cx) || self.cancel_parcel_edit(w, cx) {
            return;
        }
        // A sharing change waiting to be confirmed is dropped first.
        if self.modal == Some(Modal::MailboxSharing)
            && let Some(o) = &mut self.mailbox_acl.open
            && o.pending.take().is_some()
        {
            cx.notify();
            return;
        }
        if self.modal.is_none() && self.find.open {
            self.tool_action(tools::ToolAction::FindClose, w, cx);
            return;
        }
        if self.modal.is_none() {
            if self.selecting {
                self.selection.clear();
                self.select_mode = false;
                self.sync_selecting();
            } else if self.quick_escape(w, cx) {
                return;
            } else if self.search_open {
                self.close_search(w, cx);
            } else if self.subs_open && self.selected.is_some() {
                self.handle(Action::BackToList, w, cx);
            } else if self.subs_open && self.subs_mail_open() {
                self.close_subscription(w, cx);
            } else if self.summary_open && self.summary_packages && self.summary_search {
                self.search_parcels(false, w, cx);
            } else if self.summary_open && self.summary_receipts && self.receipts_search {
                self.search_receipts(false, w, cx);
            } else if self.summary_open
                && (self.summary_packages
                    || self.summary_receipts
                    || self.summary_digest
                    || self.summary_trips)
            {
                self.summary_packages = false;
                self.summary_receipts = false;
                self.summary_digest = false;
                self.summary_trips = false;
            } else if self.mobile.on || window::content_size(w).width < px(900.) {
                self.selected = None;
                self.read_generation += 1;
            }
            cx.notify();
            return;
        }
        self.cancel.store(true, Ordering::Relaxed);
        self.connecting = false;
        self.sign_in_retry = false;
        self.backend.forget_sign_in();
        self.discovering = false;
        self.setup_generation += 1;
        self.modal = None;
        // A folder's sharing is let go of; a late answer finds it gone.
        self.mailbox_acl.open = None;
        // Its pages are let go of.
        self.print_preview = None;
        self.print_preview_subscription = None;
        // And the attachment preview's, with its renderer.
        self.attachment_preview = None;
        self.attachment_preview_subscription = None;
        self.attachment_preview_item = None;
        self.status.clear();
        self.error = false;
        self.drop_proton_login(cx);
        for i in [PASSWORD, TOTP, MAILBOX_PASSWORD, KEY_PIN] {
            Self::set(&self.form[i], "", w, cx);
        }
        self.focus.focus(w, cx);
        if self.folder == Folder::Drafts {
            self.load_drafts(cx);
        }
        cx.notify();
    }
    pub(super) fn handle(&mut self, action: Action, w: &mut Window, cx: &mut Context<Self>) {
        self.menu = None;
        if self.onboarding
            && matches!(
                action,
                Action::Compose
                    | Action::ComposeTo(_)
                    | Action::Reply(_)
                    | Action::SmartReply(_)
                    | Action::Forward
                    | Action::Settings
            )
        {
            return;
        }
        match action {
            Action::Compose => self.new_compose(0, w, cx),
            Action::ComposeTo(to) => self.compose_to(to, w, cx),
            Action::Reply(all) => {
                let all = all || self.compose_options.default_reply_all;
                self.new_compose(if all { 2 } else { 1 }, w, cx)
            }
            Action::Forward => self.new_compose(3, w, cx),
            Action::Redirect(id) => self.open_redirect(id, w, cx),
            Action::SendRedirect => self.send_redirect(w, cx),
            Action::AbuseReport(action) => self.abuse_action(action, w, cx),
            Action::RedirectSuggestion(i) => self.accept_redirect_suggestion(i, w, cx),
            Action::Refresh => self.refresh_now(cx),
            Action::Select(id) => {
                if self.folder == Folder::Drafts {
                    self.handle(Action::OpenDraft(id), w, cx);
                } else {
                    self.select(id, cx);
                }
            }
            Action::OpenWindow(id) => self.open_message_window(id, w, cx),
            Action::Star(id) => {
                if let Some(m) = self.messages.find(&id) {
                    let star = !m.starred;
                    self.apply(vec![id], Change::Star(star), cx);
                }
            }
            Action::Read(id) => {
                if let Some(m) = self.messages.find(&id) {
                    let read = m.unread;
                    self.apply(vec![id], Change::Read(read), cx);
                }
            }
            Action::Move(f) => {
                if self.selecting && !self.selection.is_empty() {
                    self.handle(Action::ApplySelection(Change::Move(f)), w, cx);
                } else if let Some(id) = self.selected.clone() {
                    self.apply(vec![id], Change::Move(f), cx);
                }
            }
            Action::Apply(ids, change) => self.apply(ids, change, cx),
            Action::ApplySelection(change) => {
                let ids: Vec<String> = self.selection.iter().cloned().collect();
                if change.moves() {
                    self.selection.clear();
                }
                self.apply(ids, change, cx);
            }
            Action::OpenMailbox(id, mailbox) => {
                let account = (!id.is_empty()).then_some(id);
                // Shown already, it is checked again; under the Summary or
                // Subscriptions, which open over the Inbox, it is shown.
                if self.account == account && self.mailbox() == mailbox && self.showing_list() {
                    self.refresh(cx);
                } else {
                    self.open_mailbox(account, mailbox, w, cx);
                }
            }
            Action::ReplyTo(id, mode) => {
                if self.selected.as_ref() != Some(&id) {
                    self.select(id, cx);
                }
                self.new_compose(mode, w, cx);
            }
            Action::DeleteDraft(id) => {
                // Gone from the list at once, with Undo; discarded once
                // Undo is no longer offered (a swipe in Drafts deleted it
                // for good at once).
                self.drop_composer_for_draft(&id, cx);
                self.discarding.insert(id.clone());
                self.drafts.retain(|d| d.id != id);
                if self.folder == Folder::Drafts {
                    self.messages.retain(|m| *m.id != *id);
                    if self.selected.as_ref() == Some(&id) {
                        self.selected = None;
                    }
                    self.filter(cx);
                }
                self.notice_undo(t!("ui-draft-deleted"), Undo::Draft(id.clone()), cx);
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(UNDO_SHOWN + Duration::from_millis(500))
                        .await;
                    let _ = this.update(cx, |this, cx| {
                        if this.discarding.remove(&id) {
                            this.discard_draft_now(&id, cx);
                        }
                    });
                })
                .detach();
            }
            Action::MarkAllRead(id, mailbox) => self.mark_all_read(id, mailbox, cx),
            Action::ExportMailbox(id, mailbox) => self.export_mailbox(id, mailbox, cx),
            Action::ImportMail(id, mailbox) => self.import_mail(id, mailbox, cx),
            action @ (Action::ConnectContacts
            | Action::ConnectContactsInBrowser
            | Action::SyncContacts
            | Action::DisconnectContacts
            | Action::ImportContacts
            | Action::ExportContacts
            | Action::ExportContactsCsv
            | Action::ExportContactsLdif
            | Action::ExportContactsVcard21
            | Action::FindDuplicateContacts
            | Action::MergeContacts(_)
            | Action::MergeAllDuplicates
            | Action::CloseDuplicates
            | Action::ClearImportedContacts
            | Action::NewContact
            | Action::EditContact(_)
            | Action::SaveContact
            | Action::CancelContactEdit
            | Action::RemoveContact(_)
            | Action::ConnectJmapContacts(_)
            | Action::SyncContactsSource(_)
            | Action::RemoveContactsSource(_)
            | Action::LdapOffline(..)
            | Action::LdapLive(..)
            | Action::ToggleContactsKerberos
            | Action::CreateAddressBook
            | Action::ListAddressBooks
            | Action::TutaListInvitation(..)
            | Action::SearchServerContacts
            | Action::RenameAddressBook(_)
            | Action::DeleteAddressBook(_)) => self.contacts_action(action, w, cx),
            Action::LdapPassword(action) => self.ldap_password_action(action, w, cx),
            Action::ServerExtras(action) => self.server_extra_action(action, w, cx),
            Action::Proton(action) => self.proton_action(action, w, cx),
            Action::ProtonSecurity(action) => self.security_action(action, w, cx),
            Action::ProtonDrive(action) => self.drive_action(action, w, cx),
            Action::ProtonPass(action) => self.pass_action(action, w, cx),
            Action::TutaCalendar(action) => self.tuta_calendar_action(action, w, cx),
            Action::DavCalendar(action) => self.dav_calendar_action(action, w, cx),
            Action::Tuta(action) => self.tuta_action(action, w, cx),
            Action::TutaSecurity(action) => self.tuta_security_action(action, w, cx),
            Action::TutaTemplates(action) => self.tuta_templates_action(action, w, cx),
            Action::Team(action) => self.team_action(action, w, cx),
            action @ (Action::OpenSharing(..)
            | Action::CloseSharing
            | Action::FindSharePeople
            | Action::ShareAccess(_)
            | Action::ShareWith(..)
            | Action::WorkingDay(_)
            | Action::SaveWorkingHours
            | Action::ClearWorkingHours
            | Action::RefreshWorkingHours) => self.sharing_action(action, w, cx),
            action @ (Action::LoadServerIdentities(_)
            | Action::RenameServerIdentity(..)
            | Action::RemoveServerIdentity(..)
            | Action::AddServerIdentity(_)
            | Action::EditServerIdentity(..)
            | Action::SaveServerIdentity
            | Action::CloseServerIdentity
            | Action::AddParticipantIdentity(_)
            | Action::RenameParticipantIdentity(..)
            | Action::RemoveParticipantIdentity(..)
            | Action::DefaultParticipantIdentity(..)) => self.server_identity_action(action, w, cx),
            action @ (Action::ImportKeys
            | Action::CreateKey
            | Action::SetKeyExpiry(_)
            | Action::SetKeyVersion(_)
            | Action::RenewKey(_)
            | Action::ImportSetupMessage(_)
            | Action::RemoveKey(_)
            | Action::VerifyKey(_)
            | Action::ToggleAutocryptMutual(_)
            | Action::ResetAutocrypt(_)
            | Action::CheckKey(_)
            | Action::MatchFingerprint(_)
            | Action::ExportPublicKeys
            | Action::SaveRevocationCertificate(_)
            | Action::FindKey
            | Action::ImportCertificates
            | Action::ImportCarriedCertificates(_)
            | Action::AddCrls
            | Action::RemoveCrl(_)
            | Action::RemoveCertificate(_)) => self.encryption_action(action, w, cx),
            action @ (Action::AnswerTask(..)
            | Action::AddTaskFromMail(_)
            | Action::ApplyTaskReply(_)
            | Action::RemoveCancelledTask(_)
            | Action::AddNoteFromMail(_)
            | Action::RemoveCancelledNote(_)
            | Action::SendFreeBusy(_)) => self.imip_action(action, cx),
            action @ (Action::AnswerInvitation(..)
            | Action::PollChoice(..)
            | Action::SendPollVotes(_)
            | Action::PollShareBusy(..)
            | Action::RemoveCancelled(_)
            | Action::AddEventFromMail(_)
            | Action::ProposeTime(_)
            | Action::CancelProposal
            | Action::SendProposal(_)
            | Action::ApplyReply(_)
            | Action::AcceptCounter(_)
            | Action::DeclineCounter(_)
            | Action::TakeInvitationUpdate(_)
            | Action::AnswerRefresh(_)
            | Action::TakeAddedOccurrences(_)
            | Action::ConnectCalendar
            | Action::ConnectCalendarInBrowser
            | Action::SyncCalendar
            | Action::DismissCalendarNotices
            | Action::DisconnectCalendar
            | Action::DefaultCalendar(_)
            | Action::NewEvent
            | Action::EditEvent(..)
            | Action::EventScope(_)
            | Action::EventRepeat(_)
            | Action::SaveEvent
            | Action::CancelEventEdit
            | Action::DeleteEvent(_)
            | Action::EventAlarm(_)
            | Action::EventBusy(_)
            | Action::EventProtonMeet(_)
            | Action::EventTravel(_)
            | Action::EventMore
            | Action::LoadFormattedNotes
            | Action::ConnectJmapCalendar(_)
            | Action::SubscribeCalendarFeed
            | Action::NewFeedInterval(_)
            | Action::FeedInterval(..)
            | Action::AccountNotes(..)
            | Action::PinalBusy(..)
            | Action::ProtonTasks(..)
            | Action::SyncCalendarSource(_)
            | Action::RemoveCalendarSource(_)
            | Action::CreateCalendar
            | Action::RenameCalendar(_)
            | Action::MoveCalendar(..)
            | Action::DeleteCalendar(_)
            | Action::ImportCalendarFile(_)
            | Action::ExportCalendarFile(_)
            | Action::AttachToEvent(_)
            | Action::RemoveEventAttachment(..)
            | Action::ReplaceEventAttachment(..)
            | Action::AddTask
            | Action::CompleteTask(_)
            | Action::EditTask(_)
            | Action::SaveTask
            | Action::CancelTaskEdit
            | Action::DeleteTask(_)
            | Action::ServerScheduling(_)
            | Action::CheckFreeBusy
            | Action::ResendInvitations(_)
            | Action::ListHeld(_)
            | Action::CancelHeld(..)) => self.calendar_action(action, w, cx),
            Action::RefreshAccount(id) if fwd::is_view(&id) => {
                if self.account.as_ref() == Some(&id) && self.showing_list() {
                    self.refresh(cx);
                } else {
                    self.open_mailbox(Some(id), Folder::Inbox.into(), w, cx);
                }
            }
            Action::RefreshAccount(id) => {
                if self.account.as_ref() == Some(&id) && self.showing_list() {
                    self.retry_account(id, cx);
                } else {
                    self.open_mailbox(Some(id.clone()), Folder::Inbox.into(), w, cx);
                    if self.account_blocked(&id) {
                        self.retry_account(id, cx);
                    }
                }
            }
            Action::ToggleAccount(id) | Action::ToggleGroup(id) => self.toggle_node(id),
            Action::AddMenu => {
                let entries = self.create_entries(None);
                self.open_menu(w.mouse_position(), entries, cx);
            }
            Action::NewFolder(parent) => self.new_folder(parent, w, cx),
            Action::NewSeparator(parent) => self.new_separator(parent, w, cx),
            Action::RenameFolder(id) => self.start_rename(id, w, cx),
            Action::DeleteFolder(id) => self.delete_folder(&id),
            Action::DeleteRemoteFolder(id, name) => {
                if self.folder_deletable(&id, &name) {
                    self.modal = Some(Modal::DeleteFolder(id, name));
                    self.anim += 1;
                }
            }
            Action::ConfirmDeleteFolder(id, name) => self.delete_remote_folder(id, name, cx),
            Action::NewRemoteFolder(id, parent) => {
                self.edit_remote_folder(id, FolderEdit::New(parent), w, cx)
            }
            Action::RenameRemoteFolder(id, name) => {
                self.edit_remote_folder(id, FolderEdit::Rename(name), w, cx)
            }
            Action::RemoveSeparator(id) => self.remove_separator(&id),
            Action::ToggleSubfolders(id) => {
                let key = format!("folders:{id}");
                if !self.collapsed.remove(&key) {
                    self.collapsed.insert(key);
                }
                self.save_collapsed();
            }
            Action::ConfirmRemove(id) => {
                self.modal = Some(Modal::RemoveAccount(id));
                self.anim += 1;
            }
            Action::ToggleSidebar => self.set_sidebar_collapsed(!self.sidebar_collapsed, cx),
            Action::ToggleReader => self.set_reader_collapsed(!self.reader_collapsed, cx),
            Action::ChooseAvatar(id) => self.choose_avatar(id, cx),
            Action::AvatarMenu(id) => {
                let entries = self.avatar_entries(&id);
                self.open_menu_here(entries, w, cx);
                return;
            }
            Action::ProviderAvatar(id) => self.provider_avatar(id, cx),
            Action::AvatarPresets(id) => {
                if self.modal == Some(Modal::Settings) || self.settings_window.is_some() {
                    // Over Settings, which stays open where it was.
                    self.menu_anim += 1;
                    self.presets_for = Some(id);
                } else {
                    self.modal = Some(Modal::AvatarPresets(id));
                    self.anim += 1;
                }
            }
            Action::SetPresetAvatar(id, name) => self.preset_avatar(id, name, cx),
            Action::RemoveAvatar(id) => match self.backend.remove_avatar(&id) {
                Ok(()) => {
                    self.avatars.remove(&id);
                }
                Err(e) => self.notice(format!("{e:#}"), true, cx),
            },
            Action::StartSelecting(id) => {
                // A phone picks messages in the list: from a message open
                // over it, go back to the list to show what is picked.
                if self.mobile.on && self.selected.is_some() && !self.mobile.split {
                    self.handle(Action::BackToList, w, cx);
                }
                self.selection.insert(id.clone());
                self.select_anchor = Some(id);
            }
            Action::ToggleSelected(id) => {
                if !self.selection.remove(&id) {
                    self.selection.insert(id.clone());
                }
                self.select_anchor = Some(id);
            }
            Action::SelectAll => {
                if self.folder != Folder::Drafts {
                    let all: HashSet<String> = self
                        .visible
                        .iter()
                        .filter(|&&i| !self.messages.entries()[i].pending())
                        .map(|&i| self.messages.id(i).to_owned())
                        .collect();
                    self.selection = if self.selection == all {
                        HashSet::new()
                    } else {
                        all
                    };
                }
            }
            Action::StopSelecting => {
                self.selection.clear();
                self.select_mode = false;
            }
            Action::ToggleSelectMode => {
                if self.selecting {
                    self.selection.clear();
                    self.select_mode = false;
                } else if self.folder != Folder::Drafts {
                    // Nothing is picked until a message is clicked; the open
                    // one isn't taken for a pick.
                    self.select_mode = true;
                }
            }
            Action::SelectFromSender(id) => {
                if let Some(from) = self
                    .messages
                    .entry_of(&id)
                    .map(|m| m.from.to_lowercase())
                    .filter(|f| !f.is_empty())
                {
                    let entries = self.messages.entries();
                    let ids: Vec<String> = self
                        .visible
                        .iter()
                        .map(|&i| &entries[i])
                        .filter(|m| !m.pending() && m.from.to_lowercase() == from)
                        .map(|m| m.id.to_string())
                        .collect();
                    self.selection.extend(ids);
                    self.select_anchor = Some(id);
                }
            }
            Action::SearchFor(query) => {
                if !self.search_open {
                    self.search_open = true;
                    self.search_anim += 1;
                }
                Self::set(&self.search, &query, w, cx);
                self.search.update(cx, |s, cx| s.focus(w, cx));
                self.apply_filter(cx);
                self.scroll_list_to_top();
            }
            Action::SearchConversation(id) => self.search_conversation(&id, w, cx),
            Action::OpenSearch => {
                if !self.search_open {
                    self.search_open = true;
                    self.search_anim += 1;
                }
                self.search.update(cx, |s, cx| s.focus(w, cx));
            }
            Action::CloseSearch => self.close_search(w, cx),
            Action::SetFilter(f) => self.set_quick_only(f, w, cx),
            Action::QuickFilter(action) => self.quick_filter_action(action, w, cx),
            Action::SortList(sort) => {
                let changed = self.list_sort != sort;
                self.list_sort = sort;
                if changed {
                    self.backend
                        .store
                        .set_preference_soon("sort", &sort.preference());
                }
                self.filter(cx);
                self.list_scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
            Action::SortMenu => {
                let b = self.filter_anchor.get();
                let entries = self.sort_entries();
                self.open_menu(point(b.left(), b.bottom() + px(4.)), entries, cx);
                return;
            }
            Action::FilterMenu => {
                // The searches kept on the open account's server, read the
                // first time: offered here from then on.
                if let Some(a) = self.server_searchable() {
                    self.load_kept_searches(&a.id, false, cx);
                }
                let b = self.filter_anchor.get();
                let entries = self.filter_entries();
                self.open_menu(point(b.left(), b.bottom() + px(4.)), entries, cx);
                return;
            }
            Action::Download => {
                self.download.paused = false;
                self.download(cx);
            }
            Action::Connect => {
                // Adding an account happens in the main window, also when
                // asked from popped-out Settings.
                if let Some(main) = self.main_window
                    && main.window_id() != w.window_handle().window_id()
                {
                    let _ = main.update(cx, |_, w, _| w.activate_window());
                }
                if self.onboarding {
                    self.begin_setup(Step::Provider, w, cx);
                } else {
                    self.modal = Some(Modal::Connect);
                    self.begin_setup(Step::Provider, w, cx);
                }
            }
            Action::Start => self.begin_setup(Step::Provider, w, cx),
            Action::ChooseService(service) => self.choose_service(service, w, cx),
            Action::OpenLink(url) => self.open_external(url, cx),
            Action::JoinMeeting(url) => self.join_meeting(&url, cx),
            Action::Discover => {
                if self.step == Step::Email
                    && (self.onboarding || self.modal == Some(Modal::Connect))
                {
                    self.discover(w, cx);
                }
            }
            Action::RetrySignIn => self.retry_sign_in(cx),
            Action::OpenSubscription(sub) => self.open_subscription(sub, cx),
            Action::CloseSubscription => self.close_subscription(w, cx),
            Action::OpenReadingStream => self.open_reading_stream(cx),
            Action::ToggleReadingHidesInbox => self.toggle_reading_hides_inbox(cx),
            Action::SubscriptionsTab(unsubscribed) => {
                self.subs_tab = if unsubscribed {
                    subscriptions::SubsTab::Unsubscribed
                } else {
                    subscriptions::SubsTab::Subscribed
                };
                self.subs_scroll.scroll_to_item(0, ScrollStrategy::Top);
            }
            Action::ChangeSubscription(sub, change) => self.change_subscription(*sub, change, cx),
            Action::ToggleReadReceipts(id) => {
                self.edit_account(&id, |a| a.read_receipts = !a.read_receipts, cx)
            }
            Action::ToggleDeliveryReceipts(id) => {
                self.edit_account(&id, |a| a.delivery_receipts = !a.delivery_receipts, cx)
            }
            Action::ToggleServerSendLater(id) => {
                self.edit_account(&id, |a| a.server_send_later = !a.server_send_later, cx)
            }
            Action::ToggleTutaContactPasswords(id) => self.edit_account(
                &id,
                |a| a.tuta_contact_passwords = !a.tuta_contact_passwords,
                cx,
            ),
            Action::ToggleRequireTls(id) => {
                self.edit_account(&id, |a| a.require_tls = !a.require_tls, cx)
            }
            Action::SetDeliverWithin(id, hours) => {
                self.edit_account(&id, |a| a.deliver_within_hours = hours, cx)
            }
            Action::SetDeliverLateNotify(id, on) => {
                self.edit_account(&id, |a| a.deliver_late_notify = on, cx)
            }
            Action::ToggleDeliverByTrace(id) => {
                self.edit_account(&id, |a| a.deliver_by_trace = !a.deliver_by_trace, cx)
            }
            Action::SetDsn(id, change) => self.edit_account(
                &id,
                |a| match change {
                    DsnChange::Success => a.dsn.success = !a.dsn.success,
                    DsnChange::Failure => a.dsn.failure = !a.dsn.failure,
                    DsnChange::Delay => a.dsn.delay = !a.dsn.delay,
                    DsnChange::ReturnFull => a.dsn.return_full = !a.dsn.return_full,
                },
                cx,
            ),
            Action::ToggleSetupApi => self.setup_api = !self.setup_api,
            Action::ToggleSetupKerberos => {
                self.setup_kerberos = !self.setup_kerberos;
                self.setup_sso &= !self.setup_kerberos;
            }
            Action::ToggleSetupSso => {
                self.setup_sso = !self.setup_sso;
                self.setup_kerberos &= !self.setup_sso;
                self.find_exchange_issuer(w, cx);
            }
            Action::ToggleSetupBasic => self.setup_basic = !self.setup_basic,
            Action::ToggleEwsBasic(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let on = !a.ews_basic;
                self.task(
                    cx,
                    move |b| b.set_ews_basic(&a, on),
                    move |this, result, cx| match result {
                        Ok(next) => {
                            if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                                *a = next;
                            }
                            this.notice(
                                if on {
                                    t!("ui-signed-in-with-basic-sign-in")
                                } else {
                                    t!("ui-basic-sign-in-is-off")
                                },
                                false,
                                cx,
                            );
                            this.refresh(cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::SwitchToJmap(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let cancel = Arc::new(AtomicBool::new(false));
                self.notice(t!("ui-switching-to-jmap"), false, cx);
                self.task(
                    cx,
                    move |b| b.switch_to_jmap(&a, cancel),
                    move |this, result, cx| match result {
                        Ok(next) => {
                            let id = next.id.clone();
                            if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                                *a = next;
                            }
                            this.jmap_access.remove(&id);
                            // Its mail is listed again, the new way.
                            this.messages.retain(|m| m.account() != id);
                            this.notice(t!("ui-switched-reading-its-mail-again"), false, cx);
                            this.refresh(cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::ToggleApi(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let on = !a.api;
                let cancel = Arc::new(AtomicBool::new(false));
                self.notice(t!("ui-sign-in-in-the-browser-to-switch"), false, cx);
                self.task(
                    cx,
                    move |b| b.switch_api(&a, on, cancel),
                    move |this, result, cx| match result {
                        Ok(next) => {
                            let id = next.id.clone();
                            if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                                *a = next;
                            }
                            // Its mail is listed again, the new way.
                            this.messages.retain(|m| m.account() != id);
                            this.notice(t!("ui-switched-reading-its-mail-again"), false, cx);
                            this.refresh(cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::PinalSealNames(id, on) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| b.set_pinal_seals_names(&a, on),
                    move |this, result, cx| match result {
                        Ok(()) => {
                            let said = if on {
                                t!("zero-access-names-sealed")
                            } else {
                                t!("zero-access-names-readable")
                            };
                            this.notice(said, false, cx)
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::UsePinalAppPassword(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let password = Self::value(&self.za_password_input, cx);
                if password.trim().is_empty() {
                    self.notice(t!("zero-access-not-an-app-password"), true, cx);
                    return;
                }
                Self::set(&self.za_password_input, "", w, cx);
                self.task(
                    cx,
                    move |b| b.use_pinal_app_password(&a, &password),
                    move |this, result, cx| match result {
                        Ok(next) => {
                            let id = next.id.clone();
                            if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                                *a = next;
                            }
                            // Its mail is listed again, the new way.
                            this.messages.retain(|m| m.account() != id);
                            this.notice(t!("ui-switched-reading-its-mail-again"), false, cx);
                            this.refresh(cx);
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::ToggleKerberos(id) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                let on = !a.kerberos;
                self.task(
                    cx,
                    move |b| b.set_kerberos(&a, on),
                    move |this, result, cx| match result {
                        Ok(next) => {
                            if let Some(a) = this.accounts.iter_mut().find(|a| a.id == next.id) {
                                *a = next;
                            }
                            this.notice(
                                if on {
                                    t!("ui-signed-in-with-kerberos")
                                } else {
                                    t!("ui-signing-in-with-your-password-again")
                                },
                                false,
                                cx,
                            );
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::AddIdentity(account) => self.start_identity(account, None, w, cx),
            Action::EditIdentity(account, id) => self.start_identity(account, Some(id), w, cx),
            Action::RemoveIdentity(account, id) => self.remove_identity(account, id, cx),
            Action::ToggleIdentityServer => {
                if let Some(edit) = &mut self.identity_edit {
                    edit.own_server = !edit.own_server;
                }
            }
            Action::SetIdentityDelegation(delegation) => {
                if let Some(edit) = &mut self.identity_edit {
                    edit.delegation = delegation;
                }
            }
            Action::ToggleIdentityCopy => {
                if let Some(edit) = &mut self.identity_edit {
                    edit.copy_to_mailbox = !edit.copy_to_mailbox;
                }
            }
            Action::FindSharedMailboxes(account) => self.find_shared_mailboxes(account, cx),
            Action::AddSharedMailbox(account, email, name) => {
                self.start_identity(account, None, w, cx);
                Self::set(&self.identity_inputs[0], email, w, cx);
                Self::set(&self.identity_inputs[1], name, w, cx);
                if let Some(edit) = &mut self.identity_edit {
                    edit.delegation = crate::manage::model::Delegation::SendAs;
                }
            }
            Action::FindShared(id) => self.find_shared(id, cx),
            Action::AddShared(owner, jmap_id, name) => self.add_shared(owner, jmap_id, name, cx),
            Action::ToggleIdentityTls => {
                let on = self.identity_tls(cx);
                if let Some(edit) = &mut self.identity_edit {
                    edit.tls = Some(!on);
                }
            }
            Action::ToggleSmtpTls => self.smtp_tls = Some(!self.setup_smtp_tls(cx)),
            Action::ToggleIncomingStarttls => {
                self.incoming_starttls = !self.incoming_starttls;
                // The usual port goes with it, unless another was typed.
                let current = Self::value(&self.form[IMAP_PORT], cx);
                let (tls, plain) = if self.provider == Provider::Pop3 {
                    ("995", "110")
                } else {
                    ("993", "143")
                };
                let next = if self.incoming_starttls { plain } else { tls };
                if [tls, plain, ""].contains(&current.trim()) {
                    Self::set(&self.form[IMAP_PORT], next, w, cx);
                }
            }
            Action::SaveIdentity => self.save_identity(cx),
            Action::CancelIdentity => self.identity_edit = None,
            Action::Ask(confirm) => {
                self.modal = Some(Modal::Confirm(confirm));
                self.anim += 1;
            }
            Action::Confirmed => {
                if let Some(Modal::Confirm(confirm)) = self.modal.take() {
                    self.handle((*confirm.action).clone(), w, cx);
                }
            }
            Action::DeleteForever(ids) => {
                if !ids.is_empty() {
                    self.modal = Some(Modal::Erase(Erase::Mail(ids)));
                    self.anim += 1;
                }
            }
            Action::EmptyMailbox(id, folder) => {
                if self.accounts.iter().any(|a| a.id == id) {
                    self.modal = Some(Modal::Erase(Erase::Mailbox(id, folder)));
                    self.anim += 1;
                }
            }
            Action::ConfirmErase(erase) => self.erase(erase, cx),
            Action::LabelMenu(target) => {
                // The account's labels found in the background first, where
                // they aren't known: that reads every message.
                if let Some(a) = self.label_account(&target)
                    && self.backend.store.cached_labels(&a.id).is_none()
                {
                    let store = self.backend.store.clone();
                    let id = a.id.clone();
                    cx.spawn_in(w, async move |this, cx| {
                        cx.background_executor()
                            .spawn(async move { store.labels(&id) })
                            .await
                            .ok();
                        let _ = this.update_in(cx, |this, w, cx| {
                            let entries = this.label_entries(&target);
                            if !entries.is_empty() {
                                this.open_menu_here(entries, w, cx);
                            }
                        });
                    })
                    .detach();
                    return;
                }
                let entries = self.label_entries(&target);
                if !entries.is_empty() {
                    self.open_menu_here(entries, w, cx);
                }
                return;
            }
            Action::NewLabel(target) => {
                self.status.clear();
                self.error = false;
                self.modal = Some(Modal::NewLabel(target));
                self.anim += 1;
                self.label_input.update(cx, |s, cx| {
                    s.set_text("", w, cx);
                    s.focus(w, cx);
                });
            }
            Action::SaveLabel => {
                if let Some(Modal::NewLabel(target)) = self.modal.clone() {
                    let label = Self::value(&self.label_input, cx).trim().to_owned();
                    let ids = self.target_ids(&target);
                    let gmail = self
                        .move_account(&target)
                        .and_then(|(id, _)| self.accounts.iter().find(|a| a.id == id))
                        .is_some_and(|a| a.provider == Provider::Gmail);
                    let checked = if gmail {
                        // Gmail names labels like folders (modified UTF-7).
                        let label = crate::sync::transport::encode_name(&label);
                        crate::sync::transport::gmail_label(&label).map(|_| label)
                    } else {
                        crate::sync::transport::keyword(&label)
                    };
                    match checked {
                        Err(e) => self.notice(e.to_string(), true, cx),
                        Ok(label) => {
                            self.modal = None;
                            self.focus.focus(w, cx);
                            self.apply_target(target, ids, Change::Label(label, true), cx);
                        }
                    }
                }
            }
            Action::MoveMenu(target) => {
                let entries = self.move_folder_entries(&target);
                if !entries.is_empty() {
                    self.open_menu_here(entries, w, cx);
                }
                return;
            }
            Action::CopyMenu(target) => {
                let entries = self.copy_folder_entries(&target);
                if !entries.is_empty() {
                    self.open_menu_here(entries, w, cx);
                }
                return;
            }
            Action::CopyToFolder(target, name) => {
                let ids = self.target_ids(&target);
                self.copy_to_folder(ids, name, cx);
            }
            Action::SubscriptionMenu(sub) => {
                let entries = self.subscription_entries(&sub);
                self.open_menu(w.mouse_position(), entries, cx);
            }
            Action::SetupBack if self.proton_stage.is_some() => self.proton_back(w, cx),
            Action::SetupBack => {
                self.sign_in_retry = false;
                self.backend.forget_sign_in();
                if self.connecting {
                    self.cancel.store(true, Ordering::Relaxed);
                    self.connecting = false;
                }
                self.setup_generation += 1;
                self.discovering = false;
                self.status.clear();
                self.manual = false;
                self.step = match self.step {
                    Step::Credentials if self.service == Service::Other => Step::Email,
                    Step::Credentials | Step::Email => Step::Provider,
                    _ => Step::Welcome,
                };
                self.anim += 1;
                if self.step == Step::Email {
                    self.form[EMAIL].update(cx, |s, cx| s.focus(w, cx));
                }
            }
            Action::Manual => {
                if !self.connecting {
                    self.manual = true;
                    if matches!(self.provider, Provider::Gmail | Provider::Outlook) {
                        self.provider = Provider::Imap;
                    }
                }
            }
            Action::Finish => {
                self.onboarding = false;
                self.step = Step::Welcome;
                self.focus.focus(w, cx);
            }
            #[cfg(feature = "sample-data")]
            Action::Sample => {
                self.onboarding = false;
                self.open_mailbox(self.account.clone(), Folder::Inbox.into(), w, cx);
            }

            Action::BackToList => {
                self.html_view.update(cx, |view, cx| view.clear(cx));
                self.selected = None;
                self.read_generation += 1;
                Self::set(&self.unlock_input, "", w, cx);
                self.focus.focus(w, cx);
            }
            Action::UnlockMail => {
                let Some(m) = self.selected_mail() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else {
                    return;
                };
                if self.unlocking.contains(&a.id) {
                    return;
                }
                let secret = Self::value(&self.unlock_input, cx);
                if secret.is_empty() {
                    self.unlock_errors
                        .insert(a.id, t!("ui-enter-your-password-or-recovery-key").into());
                    self.unlock_input.update(cx, |s, cx| s.focus(w, cx));
                } else {
                    Self::set(&self.unlock_input, "", w, cx);
                    self.unlocking.insert(a.id.clone());
                    self.unlock_errors.remove(&a.id);
                    let id = m.id.clone();
                    self.task(
                        cx,
                        move |b| {
                            let secret = zeroize::Zeroizing::new(secret);
                            b.unlock(&a, &secret)
                        },
                        move |this, result, cx| {
                            this.unlocking.remove(&*m.account);
                            match result {
                                Ok(()) => {
                                    this.locked.remove(&*m.account);
                                    this.unlock_errors.remove(&*m.account);
                                    this.notice(
                                        t!("ui-encrypted-mail-unlocked-on-this-computer"),
                                        false,
                                        cx,
                                    );
                                    if this.selected.as_deref() == Some(id.as_str()) {
                                        this.select(id, cx);
                                    }
                                }
                                Err(e) => {
                                    this.unlock_errors
                                        .insert(m.account.to_string(), e.to_string());
                                }
                            }
                        },
                    );
                }
            }
            Action::LockMail(account) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
                    return;
                };
                self.html_view.update(cx, |view, cx| view.clear(cx));
                self.locked.insert(account);
                if self.encrypted.contains(&*a.id) {
                    // Only rows held have text: those read again have none.
                    self.messages.update_held_where(
                        |m| *m.account == a.id && (m.body.is_some() || m.html.is_some()),
                        |m| {
                            m.body = crate::manage::model::OptText::NONE;
                            m.html = crate::manage::model::OptText::NONE;
                        },
                    );
                }
                self.task(
                    cx,
                    move |b| b.lock_mail(&a),
                    |this, result, cx| match result {
                        Ok(()) => {
                            this.notice(t!("ui-this-computer-forgot-your-mail-key"), false, cx)
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            Action::Settings => {
                if !self.reveal_settings_window(cx) && self.modal != Some(Modal::Settings) {
                    self.settings_scroll.set_offset(point(px(0.), px(0.)));
                    self.settings_find.mark = None;
                    if self.settings_find.searching(cx) {
                        self.settings_search_action(settings_search::FindAction::Clear, w, cx);
                    }
                    self.fwd_reverse = None;
                    self.page = Page::General;
                    self.modal = Some(Modal::Settings);
                    self.anim += 1;
                    self.refresh_default_app(cx);
                }
                self.load_junk_stats(cx);
            }
            Action::RetryAccount(id) => self.retry_account(id, cx),
            Action::DismissIssue(id, source) => self.dismiss_issue(&id, source),
            Action::Reconnect(id) => {
                if self.retrying.contains(&id) {
                    return;
                }
                self.cancel.store(true, Ordering::Relaxed);
                self.connecting = false;
                self.sign_in_retry = false;
                self.backend.forget_sign_in();
                self.status.clear();
                self.drop_proton_login(cx);
                for i in [PASSWORD, TOTP, MAILBOX_PASSWORD, KEY_PIN] {
                    Self::set(&self.form[i], "", w, cx);
                }
                // Signed in as it was: with the browser, or with a token.
                self.reconnect_token = self
                    .accounts
                    .iter()
                    .find(|a| a.id == id)
                    .is_some_and(|a| a.service.token_instead().is_some() && !a.oauth);
                self.modal = Some(Modal::Reconnect(id));
                self.anim += 1;
            }
            Action::SubmitReconnect(id) => self.reconnect(id, w, cx),
            Action::UseToken(on) => self.use_token(on, w, cx),
            Action::ReconnectWithToken(on) => {
                self.reconnect_token = on;
                self.status.clear();
                Self::set(&self.form[PASSWORD], "", w, cx);
            }
            Action::ProtonKey(method) => {
                let reconnect = self.proton_reconnecting();
                self.proton_use_key(method, reconnect, cx)
            }
            Action::TutaApprove => {
                let reconnect = self.proton_reconnecting();
                self.tuta_wait_for_approval(reconnect, cx)
            }
            Action::ProtonMode(service) => {
                if !self.connecting
                    && self.service != service
                    && (service != Service::Proton || self.proton_direct)
                {
                    // A tab of the same step: the form changes in place,
                    // without replaying the step's (and a phone sheet's)
                    // entrance, which are keyed on `anim`.
                    let anim = self.anim;
                    self.choose_service(service, w, cx);
                    self.anim = anim;
                }
            }
            Action::ProtonBack => self.proton_back(w, cx),
            Action::AccountSettings(id) => {
                self.settings_scroll.set_offset(point(px(0.), px(0.)));
                self.fwd_reverse = None;
                self.page = Page::Account(id);
                if !self.reveal_settings_window(cx) && self.modal != Some(Modal::Settings) {
                    self.modal = Some(Modal::Settings);
                    self.anim += 1;
                }
            }
            Action::EditNickname(id, true) => self.start_rename(id, w, cx),
            Action::EditNickname(id, false) => {
                self.handle(Action::AccountSettings(id), w, cx);
                self.sync_nickname_input(w, cx);
                let input = self.nickname_input.clone();
                match self.settings_window {
                    Some(handle) if handle.window_id() != w.window_handle().window_id() => {
                        let _ =
                            handle.update(cx, |_, w, cx| input.update(cx, |s, cx| s.focus(w, cx)));
                    }
                    _ => input.update(cx, |s, cx| s.focus(w, cx)),
                }
            }
            Action::SettingsPage(page) => {
                self.settings_scroll.set_offset(point(px(0.), px(0.)));
                self.settings_find.mark = None;
                self.fwd_reverse = None;
                if page == Page::Forwarding {
                    self.refresh_aliases_due(views::ALIAS_REFRESH_SOON, cx);
                }
                if page == Page::LocalAi {
                    // Who summarizes may have changed (the system's model
                    // downloaded, Apple Intelligence turned on).
                    self.summarizing.planned = None;
                    self.plan_summaries(cx);
                    self.replan_writing(cx);
                }
                if page == Page::Calendar {
                    self.load_meetings(cx);
                    self.load_shared_calendars(cx);
                }
                if page == Page::Privacy {
                    // What programs asked since it was last shown.
                    self.load_agent_activity(cx);
                }
                if page == Page::Network {
                    self.check_network_dns(cx);
                }
                if page == Page::Developer {
                    // Changes made to the keychain outside Picacho since.
                    self.config_action(developer::ConfigAction::Recheck, w, cx);
                    // Config to review, on its subtab.
                    if crate::sync::app_config::outside_change().is_some() {
                        self.dev_action(
                            diagnostics::DevAction::Tab(diagnostics::DevTab::Config),
                            w,
                            cx,
                        );
                    }
                    if self.developer_tab() == diagnostics::DevTab::Logs {
                        self.dev_action(diagnostics::DevAction::RefreshLogs, w, cx);
                    }
                    // Sync Diagnostics: what was recorded since it was
                    // last shown (nothing while it's off).
                    if self.developer_tab() == diagnostics::DevTab::Sync {
                        self.load_diagnostics(cx);
                    }
                }
                if page == Page::ConnectedApps {
                    self.load_dav(cx);
                }
                if page == Page::Backup {
                    self.load_pim_move(cx);
                    self.load_mail_moves(cx);
                }
                if page == Page::Storage {
                    self.load_storage(cx);
                } else {
                    self.leave_storage();
                }
                if page == Page::Organizing {
                    self.load_extensions(cx);
                    self.load_junk_stats(cx);
                    self.load_retention_runs(cx);
                    self.load_known_labels(cx);
                }
                self.page = page;
            }
            Action::About => {
                self.modal = Some(Modal::About);
                self.anim += 1;
            }
            Action::SetAppearance(appearance) => {
                self.appearance = appearance;
                self.dark = match appearance {
                    Appearance::System => system_dark(w),
                    a => a == Appearance::Dark,
                };
                self.apply_theme(w, cx);
                self.backend
                    .store
                    .set_preference_soon("theme", appearance.key());
            }
            Action::SetAccent(accent) => {
                self.accent = accent;
                self.apply_theme(w, cx);
                self.backend
                    .store
                    .set_preference_soon("accent", accent.key());
                crate::manage::widgets::publish_soon(self.backend.store.clone());
            }
            Action::CustomTheme(action) => self.theme_action(action, w, cx),
            Action::SetSync(id, sync) => self.set_sync(id, sync, w, cx),
            Action::SetTranslation(on) => self.set_translation_on(on, cx),
            Action::SetTranslationOwnModels(on) => self.set_translation_own_models(on, cx),
            Action::Translate(id) => self.translate_message(id, cx),
            Action::ShowTranslationOriginal(id, show) => self.show_original(&id, show, cx),
            Action::TranslateAlways(language, on) => self.set_translate_always(&language, on, cx),
            Action::TranslateNever(language, on) => self.set_translate_never(&language, on, cx),
            Action::AllowTranslationService(id, service) => {
                if let Some(service) = translation_service(&service) {
                    self.allow_translation_service(id, service, cx)
                }
            }
            Action::RevokeTranslationService(service) => {
                if let Some(service) = translation_service(&service) {
                    self.revoke_translation_service(service, cx)
                }
            }
            Action::DownloadTranslationModels(id) => self.download_translation_models(id, cx),
            Action::TranslationMenu(menu) => self.translation_menu(menu, w, cx),
            Action::SetTranslationTarget(language) => self.set_translation_target(&language, cx),
            Action::DownloadTranslationLanguage(language) => {
                self.download_translation_language(language, cx)
            }
            Action::DeleteTranslationLanguage(language) => {
                self.delete_translation_language(&language, cx)
            }
            Action::SetLocalAi(on) => self.set_local_ai(on, cx),
            Action::SetHideCodes(on) => self.set_hide_codes(on, cx),
            Action::SetUnderstandDates(on) => self.set_understand_dates(on, cx),
            Action::SetFindParcels(on) => self.set_find_parcels(on, cx),
            Action::SetSuggestReplies(on) => self.set_suggest_replies(on, cx),
            Action::SetSortAi(on) => self.set_sort_ai(on, cx),
            Action::SetSemanticSearch(on) => self.set_semantic_search(on, cx),
            Action::SetAttachmentOcr(on) => self.set_attachment_ocr(on, cx),
            Action::ForgetSortLearning => self.forget_sort_learning(cx),
            Action::SmartReply(intent) => self.smart_reply(intent, w, cx),
            Action::SmartReplyMenu(intent) => {
                let entries = vec![entry(
                    t!("ui-dont-suggest-this"),
                    "ban",
                    Action::DismissSmartReply(intent),
                )];
                self.open_menu_here(entries, w, cx);
                return;
            }
            Action::DismissSmartReply(intent) => self.dismiss_smart_reply(intent, cx),
            Action::ForgetReplyHistory => self.forget_reply_history(cx),
            Action::ShowCodes(id, show) => self.show_codes(id, show, cx),
            Action::CopyCode(id) => self.copy_code(id, cx),
            Action::AskDeleteModel(id) => self.ask_delete_model(id, cx),
            Action::DeleteModel(id) => self.delete_model(id, cx),
            Action::CloseModelSheet => {
                self.model_confirm = None;
            }
            Action::SetBackground(on) => self.set_background(on, cx),
            #[cfg(target_os = "ios")]
            Action::SetInstantNotifications(on) => {
                self.instant_notifications = on;
                crate::manage::apns_push::set_enabled(&self.backend, on);
                cx.notify();
            }
            #[cfg(any(target_os = "linux", target_os = "freebsd"))]
            Action::SetInstantNotifications(on) => {
                self.instant_notifications = on;
                let store = self.backend.store.clone();
                // A quick write; the registrations follow on their own thread.
                cx.background_executor()
                    .spawn(async move { crate::manage::unified_push::set_enabled(&store, on) })
                    .detach();
                cx.notify();
            }
            #[cfg(any(target_os = "windows", target_os = "macos"))]
            Action::SetInstantNotifications(on) => {
                self.instant_notifications = on;
                let store = self.backend.store.clone();
                // A quick write; the registrations follow on their own thread.
                cx.background_executor()
                    .spawn(
                        async move { crate::manage::backend::relay_push::set_enabled(&store, on) },
                    )
                    .detach();
                cx.notify();
            }
            Action::SetLanguage(code) => self.set_language(code, w, cx),
            Action::SetOutgoingLanguage(code) => self.set_outgoing_language(code, cx),
            Action::SetLayoutDirection(code) => self.set_layout_direction(code, cx),
            Action::SetTrayIcon(on) => self.set_tray_icon(on, cx),
            Action::SetAppBadge(on) => self.set_app_badge(on, cx),
            Action::SetStartInBackground(on) => self.set_start_in_background(on, cx),
            Action::SetMotion(m) => {
                self.motion = m;
                self.backend
                    .store
                    .set_preference_soon(motion::Motion::PREFERENCE, m.key());
                self.apply_motion(cx);
            }
            Action::SetContrast(c) => {
                self.contrast = c;
                self.backend
                    .store
                    .set_preference_soon(motion::Contrast::PREFERENCE, c.key());
                self.apply_motion(cx);
            }
            Action::SetProxyBlocksLocalNetwork(on) => {
                self.proxy_blocks_local = on;
                crate::sync::public_net::set_proxy_filters_egress(on);
                self.backend.store.set_preference_soon(
                    crate::sync::public_net::PROXY_PREFERENCE,
                    if on { "true" } else { "false" },
                );
                // Fetches asked for from now on go by it.
                cx.notify();
            }
            Action::SetCleanLinks(on) => {
                self.clean_links = on;
                if on {
                    crate::manage::tracking::warm_up();
                }
                self.backend
                    .store
                    .set_preference_soon("clean_links", if on { "true" } else { "false" });
            }
            Action::SetReadingDefaults(options) => {
                let before = self.reading_defaults;
                self.save_preference(
                    "reading_defaults",
                    &serde_json::to_string(&options).unwrap(),
                    cx,
                    move |this, cx| {
                        this.reading_defaults = before;
                        this.options_cache.borrow_mut().take();
                        this.html_view.update(cx, |view, cx| view.clear(cx));
                    },
                );
                self.reading_defaults = options;
                self.options_cache.borrow_mut().take();
            }
            Action::AllowRemoteFrom(entry) => {
                self.menu = None;
                let mut next = self.remote_senders.clone();
                if next.add(&entry) {
                    self.set_remote_senders(next, cx);
                    self.notice(t!("ui-remote-content-loads-for", sender = entry), false, cx);
                }
            }
            Action::DisallowRemoteFrom(entry) => {
                self.menu = None;
                let mut next = self.remote_senders.clone();
                if next.remove(&entry) {
                    self.set_remote_senders(next, cx);
                }
            }
            Action::BlockTrackers(entry) => {
                self.menu = None;
                let mut next = self.tracker_list.clone();
                if next.add(&entry) {
                    self.set_tracker_list(next, cx);
                    self.notice(
                        t!("reading-choices-content-from-wont-load", site = entry),
                        false,
                        cx,
                    );
                }
            }
            Action::UnblockTrackers(entry) => {
                self.menu = None;
                let mut next = self.tracker_list.clone();
                if next.remove(&entry) {
                    self.set_tracker_list(next, cx);
                }
            }
            Action::AddBlockedTrackers => {
                let typed = self.tracker_input.read(cx).value().to_string();
                let mut next = self.tracker_list.clone();
                if next.add(&typed) {
                    self.set_tracker_list(next, cx);
                    self.tracker_input
                        .update(w, cx, |input, w, cx| input.set_value("", w, cx));
                } else if !typed.trim().is_empty() {
                    self.notice(t!("reading-choices-thats-not-a-site"), true, cx);
                }
            }
            Action::AddRemoteSender => {
                let typed = self.remote_sender_input.read(cx).value().to_string();
                let mut next = self.remote_senders.clone();
                if next.add(&typed) {
                    self.set_remote_senders(next, cx);
                    self.remote_sender_input
                        .update(w, cx, |input, w, cx| input.set_value("", w, cx));
                } else if !typed.trim().is_empty() {
                    self.notice(t!("ui-thats-not-an-address-or-domain"), true, cx);
                }
            }
            Action::RemoteSendersMenu => {
                if let Some(m) = self.selected_mail() {
                    let entries = self.remote_sender_entries(&m);
                    if !entries.is_empty() {
                        self.open_menu_here(entries, w, cx);
                    }
                }
            }
            Action::CharsetMenu => {
                if let Some(m) = self.selected_mail() {
                    let entries = self.charset_entries(&m);
                    self.open_menu_here(entries, w, cx);
                }
            }
            Action::SetCharset(label) => {
                self.menu = None;
                self.set_charset(label, cx);
            }
            Action::LanguageMenu => {
                if let Some(m) = self.selected_mail() {
                    let entries = self.language_entries(&m);
                    self.open_menu_here(entries, w, cx);
                }
            }
            Action::SetMessageLanguage(version) => {
                self.menu = None;
                self.set_message_language(version, cx);
            }
            Action::ChooseClientCertificate(id) => self.choose_client_certificate(id, w, cx),
            Action::RemoveClientCertificate(id) => self.remove_client_certificate(id, cx),
            Action::ChooseSourceCertificate(kind, id) => {
                self.choose_source_certificate(kind, id, w, cx)
            }
            Action::RemoveSourceCertificate(kind, id) => {
                self.remove_source_certificate(kind, id, cx)
            }
            Action::ShowHtml(on) => {
                if let Some(m) = self.selected_mail()
                    && self.reading_options(&m).html != on
                {
                    self.handle(Action::ToggleHtml, w, cx);
                }
            }
            Action::ToggleQuotes => {
                self.quotes_open = !self.quotes_open;
                self.html_view.update(cx, |view, cx| view.clear(cx));
            }
            Action::ExpandThread => self.thread_open = true,
            Action::SetThreadTree(on) => {
                self.thread_tree = on;
                self.thread_open = false;
                self.backend
                    .store
                    .set_preference_soon(THREAD_TREE_PREFERENCE, if on { "true" } else { "false" });
                // A grouped list shows its conversations as trees too.
                self.filter(cx);
            }
            Action::ExpandPatch => self.patch_open = true,
            Action::ToggleListThread(index) => self.toggle_list_thread(index, cx),
            Action::QuoteHunk(hunk) => self.quote_hunk(hunk, w, cx),
            Action::CopyHunk(hunk) => {
                if let Some(m) = self.selected_mail()
                    && let Some(body) = self.plain_patch(&m)
                {
                    let text = body.hunk_text(hunk);
                    if text.is_empty() {
                        return;
                    }
                    cx.write_to_clipboard(ClipboardItem::new_string(text.clone()));
                    // Android's clipboard, now: GPUI's is only the app's own.
                    #[cfg(target_os = "android")]
                    if !crate::android::copy_to_system(&text) {
                        self.notice(t!("reader-hunk-too-large-to-copy"), true, cx);
                        return;
                    }
                    self.notice(t!("reader-hunk-copied"), false, cx);
                }
            }
            Action::ToggleDetails => {
                self.details_open = !self.details_open;
                if self.details_open {
                    self.details_anim += 1;
                    self.details_at = Some(web_time::Instant::now());
                    self.load_details(cx);
                }
            }
            Action::CheckSender => self.check_sender(cx),
            Action::OpenSubscriptions(id) => self.open_subscriptions(id, w, cx),
            Action::OpenSummary(id) => self.open_summary(id, w, cx),
            Action::StopSummaryDownloads => self.stop_summary_downloads(cx),
            Action::ToggleParcel(key) => {
                if !self.summary_expanded.remove(&key) {
                    self.summary_expanded.insert(key);
                }
                cx.notify();
            }
            Action::SummaryPackages(show) => {
                self.summary_packages = show;
                self.summary_receipts = false;
                self.summary_digest = false;
                self.summary_trips = false;
                cx.notify();
            }
            Action::SummaryReceipts(show) => {
                self.summary_receipts = show;
                self.summary_packages = false;
                self.summary_digest = false;
                self.summary_trips = false;
                cx.notify();
            }
            Action::SummaryTrips(show) => {
                self.summary_trips = show;
                self.summary_packages = false;
                self.summary_receipts = false;
                self.summary_digest = false;
                cx.notify();
            }
            Action::TripMenu(key) => self.trip_menu(&key, w, cx),
            Action::SegmentMenu(trip, segment) => self.segment_menu(&trip, &segment, w, cx),
            Action::HideTrip(key, hide) => self.hide_trip(&key, hide, cx),
            Action::ShowHiddenTrips(show) => {
                self.trips_show_hidden = show;
                cx.notify();
            }
            Action::ShowPastTrips(more) => {
                self.trips_past_shown = if more {
                    self.trips_past_shown + trips::PAST_PAGE
                } else {
                    0
                };
                cx.notify();
            }
            Action::AddTripToCalendar(key, segment) => {
                self.add_trip_to_calendar(&key, segment.as_deref(), cx)
            }
            Action::SummaryDigest(show) => {
                self.summary_digest = show;
                self.summary_packages = false;
                self.summary_receipts = false;
                self.summary_trips = false;
                if show {
                    self.load_digests(cx);
                }
                cx.notify();
            }
            Action::ReceiptMenu(key) => self.receipt_menu(&key, w, cx),
            Action::HideReceipt(key, hide) => self.hide_receipt(&key, hide, cx),
            Action::ToggleReceipt(key) => {
                let key = format!("receipt:{key}");
                if !self.summary_expanded.remove(&key) {
                    self.summary_expanded.insert(key);
                }
                cx.notify();
            }
            Action::ShowHiddenReceipts(show) => {
                self.receipts_show_hidden = show;
                cx.notify();
            }
            Action::SearchReceipts(open) => self.search_receipts(open, w, cx),
            Action::OpenParcel(key) => {
                self.summary_packages = true;
                self.summary_receipts = false;
                self.summary_digest = false;
                self.summary_trips = false;
                self.summary_expanded.insert(key);
                cx.notify();
            }
            Action::ParcelMenu(key) => self.parcel_menu(&key, w, cx),
            Action::SetParcelStatus(key, status) => {
                self.override_parcel(&key, |o| o.status = status, cx)
            }
            Action::HideParcel(key, hide) => self.override_parcel(&key, |o| o.hidden = hide, cx),
            Action::EditParcel(key, field) => self.edit_parcel(key, field, w, cx),
            Action::ShowHiddenParcels(show) => {
                self.summary_show_hidden = show;
                cx.notify();
            }
            Action::SearchParcels(open) => self.search_parcels(open, w, cx),
            Action::OpenSummaryMail(account, mailbox, id) => self.open_notified(
                crate::display::notify::Target {
                    account,
                    mailbox,
                    message: Some(id),
                    messages: Vec::new(),
                    action: None,
                    join: None,
                    link: None,
                    reminder: None,
                },
                w,
                cx,
            ),
            Action::Unsubscribe(sub) => self.unsubscribe(sub, w, cx),
            Action::ShowOriginal => self.handle(Action::ShowSource(SourceView::Original), w, cx),
            Action::TextZoom(direction) => {
                self.menu = None;
                self.step_text_zoom(direction, cx);
            }
            Action::ShowSource(view) => {
                self.source_view = view;
                self.load_details(cx);
                self.original_scroll.scroll_to_item(0, ScrollStrategy::Top);
                self.menu = None;
                // Switching between headers, HTML and source keeps the
                // dialog where it is; only opening it animates.
                if self.modal != Some(Modal::Original) {
                    self.modal = Some(Modal::Original);
                    self.anim += 1;
                }
            }
            Action::CopyOriginal => {
                if let Some(raw) = self.original_source() {
                    let view = self.source_view;
                    let Some((text, _)) = raw.view(view) else {
                        return;
                    };
                    cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                    let what = match view {
                        SourceView::Headers => t!("ui-headers"),
                        SourceView::Html => "HTML",
                        SourceView::Original => t!("ui-raw-message"),
                    };
                    // Android's clipboard, now: GPUI's is only the app's own.
                    #[cfg(target_os = "android")]
                    if !crate::android::copy_to_system(text) {
                        self.notice(
                            t!("ui-is-too-large-for-androids-clipboard", what = what),
                            true,
                            cx,
                        );
                        return;
                    }
                    self.notice(t!("ui-copied", what = what), false, cx);
                }
            }
            Action::SaveOriginal => self.save_original(cx),
            Action::CopyText(text) => {
                cx.write_to_clipboard(ClipboardItem::new_string(text));
                self.menu = None;
                if matches!(self.modal, Some(Modal::LinkWarning(_))) {
                    self.modal = None;
                    self.notice(t!("ui-link-copied"), false, cx);
                }
            }
            Action::OpenEmailLink(url) => self.open_email_link(url, cx),
            Action::LinkChoice(choice) => self.choose_link(choice, cx),
            Action::SetLinkWarnings(on) => self.set_link_warnings(on, cx),
            Action::UntrustSite(site) => self.untrust_site(&site, cx),
            Action::SetSenderWarnings(on) => self.set_sender_warnings(on, cx),
            Action::TrustSender(address) => self.trust_sender(&address, cx),
            Action::UntrustSender(address) => self.untrust_sender(&address, cx),
            Action::OpenUrl(url) => {
                self.menu = None;
                if matches!(self.modal, Some(Modal::LinkWarning(_))) {
                    self.modal = None;
                }
                // Addresses can come from an email; only web and email links
                // are handed to the system.
                let url = if self.clean_links {
                    crate::manage::tracking::clean_url(&url).unwrap_or(url)
                } else {
                    url
                };
                match super::super::html::openable_url(&url) {
                    Some(url) => self.open_external(url.as_str(), cx),
                    None => self.notice(t!("ui-picacho-only-opens-web-and-email"), true, cx),
                }
            }
            Action::Reveal(fraction) => {
                self.reveal = Some(fraction.clamp(0., 1.));
                self.reveal_waited = 0;
                self.set_reader_collapsed(false, cx);
            }
            Action::ToggleHtml | Action::ToggleRemote | Action::ToggleEmailTheme => {
                if let Some(m) = self.selected_mail() {
                    if matches!(action, Action::ToggleRemote) {
                        self.flip_switch("toggle-email-remote".into());
                    }
                    let mut options = self.reading_options(&m);
                    match action {
                        Action::ToggleHtml => options.html = !options.html,
                        Action::ToggleEmailTheme => {
                            options.theme = if options.theme.is_dark(self.dark) {
                                EmailTheme::Light
                            } else {
                                EmailTheme::Dark
                            }
                        }
                        _ => options.block_remote = !options.block_remote,
                    }
                    // The remote images switch chose for this message alone,
                    // whoever sent it; the other switches leave that as it was.
                    let chosen = matches!(action, Action::ToggleRemote) || self.remote_chosen(&m);
                    let mut saved = serde_json::to_value(options).unwrap();
                    if chosen {
                        saved[crate::manage::reading::REMOTE_CHOSEN] = true.into();
                    }
                    self.options_cache.borrow_mut().take();
                    // Unsaved, the message reads its options as saved before.
                    self.save_preference(
                        &message_key(&m.account, &m.id),
                        &saved.to_string(),
                        cx,
                        |this, cx| {
                            this.options_cache.borrow_mut().take();
                            this.html_view.update(cx, |view, cx| view.clear(cx));
                        },
                    );
                    self.html_view.update(cx, |view, cx| view.clear(cx));
                }
            }

            // Keyboard Shortcuts is a page of Settings.
            Action::Help => {
                self.settings_scroll.set_offset(point(px(0.), px(0.)));
                self.fwd_reverse = None;
                self.page = Page::Shortcuts;
                if !self.reveal_settings_window(cx) && self.modal != Some(Modal::Settings) {
                    self.modal = Some(Modal::Settings);
                    self.anim += 1;
                }
            }
            Action::Close => self.close(w, cx),
            Action::Theme => {
                let next = if self.dark {
                    Appearance::Light
                } else {
                    Appearance::Dark
                };
                self.handle(Action::SetAppearance(next), w, cx);
            }
            Action::Protocol(p) => {
                if !self.connecting {
                    self.set_protocol(p, w, cx)
                }
            }
            Action::ConnectOnDevice => {
                if self.step == Step::Credentials
                    && (!self.connecting || self.waiting_for_browser())
                {
                    // The browser's sign-in, if one waits, gives way.
                    self.cancel.store(true, Ordering::Relaxed);
                    self.connecting = false;
                    self.connect_with(cx, true);
                }
            }
            Action::ReconnectOnDevice(id) => self.reconnect_on_device(id, cx),
            Action::ChooseSigningKey => {
                if self.waiting_for_browser() {
                    // A key instead: the browser's sign-in gives way.
                    self.cancel.store(true, Ordering::Relaxed);
                    self.connecting = false;
                }
                if !self.connecting {
                    self.choose_signing_key(cx);
                }
            }
            Action::ClearSigningKey => self.setup_signing_key = None,
            Action::JmapBrowser => {
                if !self.connecting && self.provider == Provider::Jmap {
                    // For this sign-in only: the form keeps its password.
                    self.oauth = true;
                    self.connect(cx);
                    self.oauth = false;
                }
            }
            Action::SubmitAccount => {
                if self.step == Step::Credentials
                    && (self.onboarding || self.modal == Some(Modal::Connect))
                {
                    if self.sign_in().typed() {
                        self.connect(cx)
                    } else {
                        // Try the browser again after an error or a closed tab.
                        self.cancel.store(true, Ordering::Relaxed);
                        self.connecting = false;
                        self.connect(cx)
                    }
                }
            }
            Action::Remove(id) => {
                if self.busy > 0 || self.downloading.contains(&id) {
                    self.notice(t!("ui-wait-for-the-current-mail-operation"), true, cx);
                    return;
                }
                self.retrying.insert(id.clone());
                let removed = id.clone();
                self.task(
                    cx,
                    move |b| b.remove_account(&removed),
                    move |this, result, cx| {
                        this.retrying.remove(&id);
                        match result {
                            Ok(()) => {
                                this.accounts.retain(|a| a.id != id);
                                this.forget_mailbox(&id);
                                this.sync_tree();
                                this.account_issues.remove(&id);
                                this.dismissed_issues.remove(&id);
                                this.folders.remove(&id);
                                this.known.remove(&id);
                                this.last_check.remove(&id);
                                this.modal = None;
                                if this.account.as_ref() == Some(&id) {
                                    this.account = this.first_account();
                                    this.update_scope();
                                    this.messages.clear();
                                    this.visible.clear();
                                    this.selected = None;
                                    this.load_generation += 1;
                                    this.filter(cx);
                                    this.reload_cached(cx);
                                    this.refresh(cx);
                                }
                                if this.accounts.is_empty() {
                                    this.onboarding = true;
                                    this.step = Step::Welcome;
                                }
                                this.refresh_counts(cx);
                            }
                            Err(e) => this.notice(format!("{e:#}"), true, cx),
                        }
                    },
                );
            }
            Action::SaveAttachment(i) => self.save_attachment(i, cx),
            Action::DeleteAttachments(id, index) => {
                self.ask_remove_attachments(id, index, false, w, cx)
            }
            Action::DetachAttachments(id, index) => {
                self.ask_remove_attachments(id, index, true, w, cx)
            }
            Action::RemoveAttachments(m, attachments, detach) => {
                self.remove_attachments(*m, attachments, detach, cx)
            }
            Action::PreviewAttachment(i) => self.preview_attachment(i, cx),
            Action::SaveAttachmentToServer(i) => self.save_attachment_to_server(i, cx),
            Action::CheckDelivery => self.check_delivery(cx),
            Action::TrackDelivery(envid) => self.track_delivery(envid, cx),
            Action::CopyToJmapAccount(id) => self.copy_to_jmap_account(id, cx),

            Action::OpenDraft(id) => {
                if let Some(d) = self.drafts.iter().find(|d| d.id == id).cloned() {
                    self.open_draft(d, w, cx);
                }
            }
            Action::UndoSend(id) => self.undo_send(id, w, cx),
            Action::SetComposeOptions(options) => self.save_compose_options(*options, cx),
            Action::SetAllMail(on) => self.set_all_mail(on, cx),
            Action::ForwardingService(service) => {
                if service != self.fwd_service && self.fwd_pass_login.is_some() {
                    self.drop_proton_login(cx);
                }
                self.fwd_service = service;
                self.fwd_error = None;
            }
            Action::ForwardingProtonAccount(id) => {
                if self.fwd_pass_login.as_ref().is_some_and(|p| *p != id) {
                    self.drop_proton_login(cx);
                }
                self.fwd_proton = Some(id);
                self.fwd_error = None;
            }
            Action::ConnectForwarding => self.connect_forwarding(w, cx),
            Action::ConnectFastmailAccount(id) => self.connect_fastmail_account(id, cx),
            Action::SecurityKey(action) => self.security_key_action(action, w, cx),
            Action::SetBrandAuto(on) => match self.backend.set_brand_auto(on) {
                Ok(()) => self.brand_auto = on,
                Err(e) => self.notice(format!("{e:#}"), true, cx),
            },
            Action::SetSenderPictures(source, on) => self.set_sender_source(source, on, cx),
            Action::AllowDirectoryPictures(id) => self.allow_directory_pictures(id, cx),
            Action::SetIconRoute(choice) => self.choose_icon_route(choice, w, cx),
            Action::SaveIconService => self.save_icon_service(cx),
            Action::RefreshSenderPicture(address) => self.refresh_sender_picture(address, cx),
            Action::HideSenderPicture(address, hide) => self.hide_sender_picture(address, hide, cx),
            Action::ClearSenderPictures => self.clear_sender_pictures(cx),
            Action::PassSignIn(id) => self.open_pass_sign_in(id, w, cx),
            Action::SubmitPassSignIn(id) => self.submit_pass_sign_in(id, w, cx),
            Action::RefreshAliases(id) => self.refresh_aliases(id, false, cx),
            Action::RemoveForwarding(id) => self.remove_forwarding(id, cx),
            Action::SetDeliverTo(id, to) => {
                self.edit_forwarding(&id, |f| f.deliver_to = to, cx);
            }
            Action::NewAlias(id) => {
                if self.fwd_creating.take() != Some(id.clone()) {
                    let mailbox = self
                        .forwarding
                        .iter()
                        .find(|f| f.id == id)
                        .and_then(|f| f.deliver_to.clone());
                    self.open_alias_form(id, mailbox, w, cx);
                }
            }
            Action::NewAliasFor(id, mailbox) => self.new_alias_for(id, mailbox, w, cx),
            Action::CreateAlias(id) => self.create_alias(id, cx),
            Action::DomainMenu(id) => {
                if !matches!(self.fwd_options.get(&id), Some(Ok(_))) {
                    self.load_alias_options(id, cx);
                } else {
                    let entries = self.domain_entries(&id);
                    self.open_menu_here(entries, w, cx);
                    return;
                }
            }
            Action::SetAliasDomain(suffix) => self.fwd_domain = Some(suffix),
            Action::PrefixMenu(id) => {
                let entries = self.prefix_entries(&id);
                self.open_menu_here(entries, w, cx);
                return;
            }
            Action::RandomPrefix(format) => self.random_prefix(format, w, cx),
            Action::SetAliasPrefix(prefix) => {
                self.fwd_format = None;
                Self::set(&self.fwd_prefix, prefix, w, cx);
            }
            Action::EditAlias(id, alias, which) => self.edit_alias(id, alias, which, w, cx),
            Action::SaveAliasEdit => self.save_alias_edit(cx),
            Action::CancelAliasEdit => self.fwd_editing = None,
            Action::SetAliasPinned(id, alias, pinned) => {
                self.set_alias_pinned(id, alias, pinned, cx)
            }
            Action::AliasMailboxMenu(id, alias) => {
                let entries = self.alias_mailbox_entries(&id, &alias);
                self.open_menu_here(entries, w, cx);
                return;
            }
            Action::ToggleAliasMailbox(id, alias, mailbox) => {
                self.toggle_alias_mailbox(id, alias, mailbox, cx)
            }
            Action::SetAliasPgp(id, alias, on) => self.set_alias_pgp(id, alias, on, cx),
            Action::ToggleReverseAliases(id, alias) => {
                self.toggle_reverse_aliases(id, alias, w, cx)
            }
            Action::LoadReverseAliases(id, alias) => self.load_reverse_aliases(id, alias, cx),
            Action::ContactMenu(id, alias, contact) => {
                let entries = self.contact_entries(&id, &alias, &contact);
                self.open_menu_here(entries, w, cx);
                return;
            }
            Action::ToggleContactBlock(id, alias, contact) => {
                self.toggle_contact_block(id, alias, contact, cx)
            }
            Action::DeleteContact(id, alias, contact) => {
                self.delete_contact(id, alias, contact, cx)
            }
            Action::AddContact(id, alias) => self.add_contact(id, alias, w, cx),
            Action::AliasPage(id, page) => {
                self.fwd_pages.insert(id, page);
            }
            Action::ContactPage(page) => {
                self.fwd_contact_page = page;
                self.fwd_reverse_scroll.set_offset(point(px(0.), px(0.)));
            }
            Action::SetAliasEnabled(id, alias, on) => self.set_alias_enabled(id, alias, on, cx),
            Action::SetAliasDisplay(id, alias, display) => {
                self.edit_forwarding(
                    &id,
                    |f| {
                        if let Some(a) = f.aliases.iter_mut().find(|a| a.id == alias) {
                            a.display = display;
                        }
                    },
                    cx,
                );
            }
            Action::DeleteAlias(id, alias) => self.delete_alias(id, alias, cx),
            Action::ToggleForwarding(id) => {
                if !self.fwd_open.remove(&id) {
                    self.fwd_open.insert(id);
                }
            }
            Action::ServiceMenu(id) => {
                let entries = self.service_entries(&id);
                self.open_menu_here(entries, w, cx);
            }
            Action::SetAliasesOnly(id, on) => {
                self.edit_forwarding(&id, |f| f.aliases_only = on, cx);
            }
            Action::DeliverMenu(id) => {
                let entries = self.deliver_entries(&id);
                self.open_menu_here(entries, w, cx);
            }
            Action::AliasMenu(id, alias) => {
                let entries = self.alias_entries(&id, &alias);
                self.open_menu_here(entries, w, cx);
            }
            Action::CancelForwardingConfirm => self.fwd_confirm = None,
            Action::AddForwarding => {
                self.fwd_adding = !self.fwd_adding;
                self.fwd_error = None;
                if !self.fwd_adding && self.fwd_pass_login.is_some() {
                    self.drop_proton_login(cx);
                }
                if self.fwd_adding && !self.fwd_service.uses_proton_account() {
                    self.fwd_key.update(cx, |s, cx| s.focus(w, cx));
                }
            }
            Action::PlaceSettings(place) => self.place_settings(place, w, cx),
            Action::ClosePresets => self.presets_for = None,
            Action::Dismiss => {
                self.status.clear();
                self.undo = None;
            }
            Action::Undo => self.undo(cx),
            Action::MailGroup(id, group) => {
                let entries = self.mail_group(id.as_deref(), group);
                if !entries.is_empty() {
                    self.open_menu_here(entries, w, cx);
                }
            }
            Action::SnoozeMenu(ids) => self.snooze_menu(ids, w, cx),
            Action::Unsnooze(account, message_id) => self.unsnooze(account, message_id, cx),
            Action::FollowUpMenu(id) => self.follow_up_menu(id, w, cx),
            Action::StopWaiting(account, message_id) => self.stop_waiting(account, message_id, cx),
            Action::OpenWaiting(id) => self.open_waiting(id, w, cx),
            Action::SearchServer => {
                // A search naming another folder (`in:sent`) looks there.
                self.search_in_named_folder(w, cx);
                self.search_server(cx);
            }
            Action::ClearServerSearch => {
                self.server_search = None;
                self.apply_filter(cx);
            }
            Action::Receipt(id, send) => self.answer_receipt(id, send, cx),
            Action::Filters(action) => self.filter_action(action, w, cx),
            Action::DismissOfflineProblems(queues) => {
                for queue in &queues {
                    let _ = self.backend.dismiss_offline_problems(queue);
                }
                cx.notify();
            }
            Action::Organize(action) => self.org_action(action, w, cx),
            Action::Control(action) => self.control_action(action, w, cx),
            Action::Toolbar(action) => self.toolbar_action(action, w, cx),
            Action::Tasks(action) => self.tasks_action(action, w, cx),
            Action::Notes(action) => self.notes_action(action, w, cx),
            Action::Everywhere(action) => self.everywhere_action(action, w, cx),
            Action::Workspaces(action) => self.workspace_action(action, w, cx),
            Action::Attachments(action) => self.library_action(action, w, cx),
            Action::Local(action) => self.local_action(action, w, cx),
            Action::Extension(action) => self.extension_action(action, w, cx),
            Action::ContactPanel(action) => self.panel_action(action, w, cx),
            Action::Crm(action) => self.crm_action(action, w, cx),
            Action::Items(action) => self.item_action(action, w, cx),
            Action::Categories(action) => self.cat_action(action, w, cx),
            Action::Summary(action) => self.summary_action(action, w, cx),
            Action::Writing(action) => self.writing_action(action, cx),
            Action::Digest(action) => self.digest_action(action, w, cx),
            Action::ReadAloud(action) => self.read_aloud_action(action, w, cx),
            Action::Document(action) => self.document_action(action, cx),
            Action::VoiceNote(action) => self.voice_note_action(action, cx),
            Action::Junk(action) => self.junk_action(action, cx),
            Action::Labels(action) => self.label_action(action, w, cx),
            Action::SettingsSearch(action) => self.settings_search_action(action, w, cx),
            Action::Retention(action) => self.retention_action(action, w, cx),
            Action::Storage(action) => self.storage_action(action, w, cx),
            Action::Outbox(action) => self.outbox_action(action, w, cx),
            Action::AskInbox(action) => self.ask_inbox_action(action, w, cx),
            Action::PatchSeries(action) => self.patch_series_action(action, w, cx),
            Action::OfflinePolicy(action) => self.offline_policy_action(action, w, cx),
            Action::RemoteFolders(action) => self.remote_folder_action(action, w, cx),
            Action::MailboxSharing(action) => self.mailbox_sharing_action(action, w, cx),
            Action::Tools(action) => self.tool_action(action, w, cx),
            Action::Keys(action) => self.key_action(action, cx),
            Action::Templates(action) => self.template_action(action, w, cx),
            Action::ComposeRules(action) => self.rule_action(action, w, cx),
            Action::Cloud(action) => self.cloud_action(action, w, cx),
            Action::Network(action) => self.network_action(action, w, cx),
            Action::Configuration(action) => self.config_action(action, w, cx),
            Action::Developer(action) => self.dev_action(action, w, cx),
            Action::Diagnostics(action) => self.diag_action(action, w, cx),
            Action::Dav(action) => self.dav_action(action, w, cx),
            Action::PimMove(action) => self.pim_move_action(action, cx),
            Action::MailMove(action) => self.mail_move_action(action, cx),
            Action::Certificates(action) => self.certificates_action(action, w, cx),
            Action::Migration(action) => self.migration_action(action, w, cx),
            Action::Calendar(action) => self.cal_action(action, w, cx),
            Action::FindTime(action) => self.find_time_action(action, w, cx),
            Action::Meetings(action) => self.meetings_action(action, w, cx),
            Action::PublicLinks(action) => self.public_links_action(action, w, cx),
            Action::Lock(action) => self.lock_action(action, w, cx),
            Action::Tabs(action) => self.tabs_action(action, w, cx),
            Action::Palette(action) => self.palette_action(action, w, cx),
            Action::Reactions(action) => self.react_action(action, cx),
        }
        // A dialog opened (from the palette, or by a shortcut while it
        // was open) takes the palette's place.
        if self.palette.open && self.modal.is_some() {
            self.close_palette(w, cx);
        }
        self.sync_selecting();
        self.save_tabs(cx);
        cx.notify();
    }
}
