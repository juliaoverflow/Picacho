use super::*;

impl MailApp {
    /// Saves a preference without waiting for the cache. If it can't be
    /// saved, says why and calls `undo` to put back what it changed.
    pub(in crate::display) fn save_preference(
        &mut self,
        key: &str,
        value: &str,
        cx: &mut Context<Self>,
        undo: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
    ) {
        let store = self.backend.store.clone();
        let ticket = store.set_preference_soon(key, value);
        let key = key.to_owned();
        cx.spawn(async move |this, cx| {
            let saved = cx
                .background_executor()
                .spawn(async move { store.preference_saved(&key, ticket) })
                .await;
            if let Err(e) = saved {
                let _ = this.update(cx, |this, cx| {
                    this.notice(format!("{e:#}"), true, cx);
                    undo(this, cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }
    pub(super) fn save_collapsed(&self) {
        if let Ok(json) = serde_json::to_string(&self.collapsed) {
            self.backend
                .store
                .set_preference_soon("collapsed_accounts", &json);
        }
    }
    pub(super) fn open_menu(
        &mut self,
        position: Point<Pixels>,
        entries: Vec<Entry>,
        cx: &mut Context<Self>,
    ) {
        // Its own counter: bumping `anim` would replay an open dialog's
        // entrance, as if Settings reloaded under the menu.
        self.menu_anim += 1;
        self.menu = Some(PopupMenu {
            position,
            entries,
            key: self.menu_anim,
            opened: std::time::Instant::now(),
            window: None,
            owner: None,
        });
        // Keyboard and screen reader users land in the menu; Tab moves
        // through its items and Escape closes it.
        self.menu_focus_pending = true;
        cx.notify();
    }
    /// Opens a menu at the pointer in the window it was asked from: the
    /// main window, or popped-out Settings.
    pub(super) fn open_menu_here(
        &mut self,
        entries: Vec<Entry>,
        w: &Window,
        cx: &mut Context<Self>,
    ) {
        self.open_menu(w.mouse_position(), entries, cx);
        let here = w.window_handle().window_id();
        if self.settings_window.is_some_and(|h| h.window_id() == here)
            && let Some(menu) = &mut self.menu
        {
            menu.window = Some(here);
        }
    }
    /// An account's menu. `inline` when it was opened from the expanded
    /// sidebar, which can edit the nickname in place.
    pub(super) fn account_entries(&self, id: &str, inline: bool) -> Vec<Entry> {
        let id = id.to_owned();
        let has_nickname = self
            .accounts
            .iter()
            .any(|a| a.id == id && !a.nickname.is_empty());
        vec![
            entry(
                t!("ui-refresh"),
                "refresh",
                Action::RefreshAccount(id.clone()),
            ),
            entry(
                t!("ui-mark-inbox-as-read"),
                "mail-open",
                Action::MarkAllRead(id.clone(), Folder::Inbox.into()),
            ),
            Entry::Separator,
            entry(
                if self.collapsed.contains(&id) {
                    t!("ui-expand")
                } else {
                    t!("ui-collapse")
                },
                "chevron-down",
                Action::ToggleAccount(id.clone()),
            ),
            entry(
                t!("ui-account-settings"),
                "settings",
                Action::AccountSettings(id.clone()),
            ),
            entry(
                if has_nickname {
                    t!("ui-edit-nickname")
                } else {
                    t!("ui-add-nickname")
                },
                "compose",
                Action::EditNickname(id.clone(), inline),
            ),
            entry(
                t!("ui-change-picture"),
                "user",
                Action::AvatarMenu(id.clone()),
            ),
            Entry::Separator,
            danger(t!("ui-remove-account"), "trash", Action::ConfirmRemove(id)),
        ]
    }
    pub(super) fn mailbox_entries(&self, id: &str, mailbox: Mailbox) -> Vec<Entry> {
        let mut entries = vec![entry(
            t!("ui-open"),
            "inbox",
            Action::OpenMailbox(id.into(), mailbox.clone()),
        )];
        if !self.mobile.on {
            entries.push(entry(
                t!("tabs-open-in-new-tab"),
                "plus",
                Action::Tabs(tabs::TabAction::New(Some((id.into(), mailbox.clone())))),
            ));
        }
        entries.extend([entry(
            t!("ui-refresh"),
            "refresh",
            Action::OpenMailbox(id.into(), mailbox.clone()),
        )]);
        if !matches!(mailbox, Mailbox::Standard(Folder::Drafts | Folder::Starred)) {
            entries.push(entry(
                t!("ui-mark-all-as-read"),
                "mail-open",
                Action::MarkAllRead(id.into(), mailbox.clone()),
            ));
        }
        entries.extend(self.favorite_entries(id, &mailbox));
        if (id == ALL_MAIL || self.accounts.iter().any(|a| a.id == id))
            && mailbox.folder() != Folder::Drafts
        {
            entries.push(entry(
                t!("attachments-browse-attachments"),
                "paperclip",
                Action::Attachments(attachments::LibAction::Open {
                    account: id.into(),
                    mailbox: Some(mailbox.clone()),
                    person: None,
                }),
            ));
        }
        if self.accounts.iter().any(|a| a.id == id) {
            entries.push(Entry::Separator);
            entries.push(entry(
                t!("ui-export-as-mbox"),
                "download",
                Action::ExportMailbox(id.into(), mailbox.clone()),
            ));
            if !mailbox.folder().is_virtual() && mailbox.folder() != Folder::Drafts {
                entries.push(entry(
                    t!("ui-import-messages"),
                    "upload",
                    Action::ImportMail(id.into(), mailbox.clone()),
                ));
            }
            entries.push(entry(
                t!("local-folders-archive-mailbox"),
                "hard-drive-download",
                Action::Local(local_folders::LocalAction::ArchiveMailbox(
                    id.into(),
                    mailbox.clone(),
                )),
            ));
        }
        if self
            .accounts
            .iter()
            .any(|a| a.id == id && a.provider != Provider::Pop3)
            && crate::manage::offline_policy::takes_policy(&mailbox)
        {
            entries.push(entry(
                t!("offline-policy-menu"),
                "download",
                Action::OfflinePolicy(offline_policy::OfflineAction::Edit(
                    id.into(),
                    mailbox.clone(),
                )),
            ));
        }
        if self.accounts.iter().any(|a| a.id == id)
            && crate::manage::backend::retention::takes_rules(&mailbox)
        {
            entries.push(entry(
                t!("retention-cleanup-rule"),
                "clock",
                Action::Retention(retention::RetentionAction::Edit(id.into(), mailbox.clone())),
            ));
        }
        entries.extend(self.team_entry(id, &mailbox));
        if self.shares_mailbox(id, &mailbox) {
            entries.push(entry(
                t!("mailbox-sharing-menu"),
                "share-2",
                Action::MailboxSharing(mailbox_sharing::AclAction::Open(
                    id.into(),
                    mailbox.clone(),
                )),
            ));
        }
        if let Mailbox::Standard(folder @ (Folder::Trash | Folder::Junk)) = mailbox
            && self.accounts.iter().any(|a| a.id == id)
        {
            entries.push(Entry::Separator);
            entries.push(danger(
                if folder == Folder::Trash {
                    t!("ui-empty-trash")
                } else {
                    t!("ui-empty-spam")
                },
                "trash",
                Action::EmptyMailbox(id.into(), folder),
            ));
        }
        // The same entries, in the same order, as top folders have.
        if mailbox == Mailbox::Standard(Folder::Inbox) && self.manages_folders(id) {
            entries.push(Entry::Separator);
            entries.push(entry(
                t!("ui-new-folder"),
                "folder-closed",
                Action::NewRemoteFolder(id.into(), None),
            ));
        }
        if let Mailbox::Remote(name) = mailbox
            && self.folder_deletable(id, &name)
        {
            entries.push(Entry::Separator);
            entries.push(entry(
                t!("ui-rename"),
                "compose",
                Action::RenameRemoteFolder(id.into(), name.clone()),
            ));
            entries.extend(self.remote_folder_entries(id, &name));
            if self.folder_nestable(id, &name) {
                entries.push(Entry::Separator);
                entries.push(entry(
                    t!("ui-new-folder-inside"),
                    "folder-closed",
                    Action::NewRemoteFolder(id.into(), Some(name.clone())),
                ));
            }
            entries.push(Entry::Separator);
            entries.push(danger(
                t!("ui-delete-folder"),
                "trash",
                Action::DeleteRemoteFolder(id.into(), name),
            ));
        }
        entries
    }
    /// Whether the account keeps folders on a server that can make,
    /// rename and delete them.
    pub(super) fn manages_folders(&self, id: &str) -> bool {
        self.accounts
            .iter()
            .any(|a| a.id == id && Backend::can_manage_folders(a))
    }
    /// Whether the server allows folders inside one of the account's own.
    pub(super) fn folder_nestable(&self, id: &str, name: &str) -> bool {
        self.folder_deletable(id, name)
            && self
                .folders
                .get(id)
                .is_some_and(|fs| fs.iter().any(|f| f.name == name && f.nestable))
    }
    /// Whether a server folder can be offered for renaming or deleting:
    /// one of the account's own, on a server that keeps folders. The
    /// server has the last word (subfolders, access rights).
    pub(super) fn folder_deletable(&self, id: &str, name: &str) -> bool {
        let Some(a) = self.accounts.iter().find(|a| a.id == id) else {
            return false;
        };
        Backend::can_manage_folders(a)
            && !(a.provider == Provider::Gmail && name.starts_with("[Gmail]"))
            && self
                .folders
                .get(id)
                .is_some_and(|fs| fs.iter().any(|f| f.name == name))
    }
    /// A folder's name as the sidebar shows it.
    pub(super) fn folder_label(&self, id: &str, name: &str) -> String {
        self.folders
            .get(id)
            .and_then(|fs| fs.iter().find(|f| f.name == name))
            .map_or_else(|| name.to_owned(), |f| f.label.clone())
    }
    /// The Delete Folder dialog: what deleting does on this account's server.
    pub(super) fn delete_folder_modal(&self, id: &str, name: &str) -> AnyElement {
        let c = self.colors();
        let label = self.folder_label(id, name);
        let (email, gmail) = self
            .accounts
            .iter()
            .find(|a| a.id == id)
            .map(|a| (a.email.clone(), a.provider == Provider::Gmail))
            .unwrap_or_default();
        div()
            .id("delete-folder")
            .debug_selector(|| "delete-folder".into())
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_size(c.ts(14.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!("ui-delete", label = label)),
            )
            .child(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(if gmail {
                        t!("ui-the-label-is-removed-from-its", email = email)
                    } else {
                        t!("ui-the-folder-and-the-messages-in", email = email)
                    }),
            )
            .into_any_element()
    }
    /// Deletes a folder on the account's server, as confirmed in the dialog,
    /// and forgets its cached mail. Its view closes if it was open.
    pub(super) fn delete_remote_folder(
        &mut self,
        id: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        if !self.folder_deletable(&id, &name)
            || !self.deleting_folders.insert((id.clone(), name.clone()))
        {
            return;
        }
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            self.deleting_folders.remove(&(id, name));
            return;
        };
        let label = self.folder_label(&id, &name);
        let deleting = name.clone();
        self.task(
            cx,
            move |b| b.delete_remote_folder(&a, &deleting),
            move |this, result, cx| {
                this.deleting_folders.remove(&(id.clone(), name.clone()));
                // The dialog stays up, showing progress, until it is done.
                if this.modal == Some(Modal::DeleteFolder(id.clone(), name.clone())) {
                    this.modal = None;
                }
                match result {
                    Ok(folders) => {
                        // So did it (and those inside it) as a favorite,
                        // and in virtual folders.
                        if this.org.forget_missing(&id, &folders) {
                            this.save_org(cx);
                        }
                        this.folders.insert(id.clone(), folders);
                        // Its cleanup rule went with it.
                        this.reload_retention();
                        this.notice(t!("ui-deleted", label = label), false, cx);
                        // Its view is gone; show the account's inbox.
                        if this.account.as_ref() == Some(&id)
                            && this.mailbox() == Mailbox::Remote(name.clone())
                        {
                            this.show_mailbox_instead(Folder::Inbox.into(), cx);
                        }
                        this.refresh_counts(cx);
                    }
                    Err(e) => this.notice(
                        t!("ui-couldnt-delete", label = label, e = format!("{:#}", e)),
                        true,
                        cx,
                    ),
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    /// Shows another of the open account's mailboxes in place of one that
    /// was deleted or renamed on the server.
    pub(super) fn show_mailbox_instead(&mut self, mailbox: Mailbox, cx: &mut Context<Self>) {
        self.load_generation += 1;
        self.subs_open = false;
        self.waiting_open = false;
        self.leave_summary();
        self.folder = mailbox.folder();
        self.remote = match mailbox {
            Mailbox::Remote(name) => name,
            Mailbox::Standard(_) => String::new(),
        };
        self.update_scope();
        self.selected = None;
        self.messages.clear();
        self.visible.clear();
        self.layout = None;
        self.filter(cx);
        self.reload_cached(cx);
        self.refresh(cx);
        self.save_place();
    }
    /// The sidebar row key of a server folder being named.
    pub(super) fn folder_edit_key(account: &str, edit: &FolderEdit) -> String {
        match edit {
            FolderEdit::New(parent) => {
                format!(
                    "new-folder\u{1f}{account}\u{1f}{}",
                    parent.as_deref().unwrap_or("")
                )
            }
            FolderEdit::Rename(name) => format!("rename-folder\u{1f}{account}\u{1f}{name}"),
        }
    }
    /// Whether this row of the sidebar is being named now.
    pub(super) fn editing_folder(&self, account: &str, edit: &FolderEdit) -> bool {
        self.tree_ui.renaming.as_deref() == Some(Self::folder_edit_key(account, edit).as_str())
    }
    /// A name for a new folder that its neighbours don't have yet: "New
    /// Folder", else "New Folder 2"…
    pub(super) fn new_folder_name(&self, account: &str, parent: Option<&str>) -> String {
        let depth = parent.map_or(0, |p| {
            self.folders
                .get(account)
                .and_then(|fs| fs.iter().find(|f| f.name == p))
                .map_or(0, |f| f.depth + 1)
        });
        let taken = |label: &str| {
            self.folders.get(account).is_some_and(|fs| {
                fs.iter()
                    .any(|f| f.depth == depth && f.label.eq_ignore_ascii_case(label))
            })
        };
        (1..)
            .map(|n| {
                if n == 1 {
                    t!("ui-new-folder").to_owned()
                } else {
                    t!("ui-new-folder-2", n = n)
                }
            })
            .find(|name| !taken(name))
            .unwrap_or_default()
    }
    /// Names a new server folder, or renames one, in place in the sidebar,
    /// just as top folders are: a new one starts as "New Folder" with its
    /// name selected; Enter or clicking away saves, Escape keeps the name.
    pub(super) fn edit_remote_folder(
        &mut self,
        id: String,
        edit: FolderEdit,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let allowed = match &edit {
            FolderEdit::New(None) => self.manages_folders(&id),
            FolderEdit::New(Some(parent)) => self.folder_nestable(&id, parent),
            FolderEdit::Rename(name) => self.folder_deletable(&id, name),
        };
        if !allowed || self.folder_saving.is_some() {
            return;
        }
        // Finish any other name being edited first.
        if self.tree_ui.renaming.is_some() {
            self.commit_rename(w, cx);
        }
        // The row is in the full sidebar, inside the account's open folders.
        if self.sidebar_collapsed {
            self.set_sidebar_collapsed(false, cx);
        }
        for key in [id.clone(), format!("folders:{id}")] {
            if self.collapsed.remove(&key) {
                self.save_collapsed();
            }
        }
        let value = match &edit {
            FolderEdit::Rename(name) => self.folder_label(&id, name),
            FolderEdit::New(parent) => self.new_folder_name(&id, parent.as_deref()),
        };
        self.tree_ui.renaming = Some(Self::folder_edit_key(&id, &edit));
        self.folder_edit = Some((id, edit));
        self.rename_input.update(cx, |s, cx| {
            s.set_placeholder(t!("ui-folder-name"), w, cx);
            s.set_text(value, w, cx);
            s.focus(w, cx);
        });
        // Select the whole name once the field has focus, so typing replaces it.
        w.on_next_frame(|w, cx| w.dispatch_action(Box::new(gpui_component::input::SelectAll), cx));
        cx.notify();
    }
    /// Ends naming a server folder: saves the name typed, or (`cancel`, as
    /// Escape does for top folders) keeps the old name; a new folder is
    /// still made, with its starting name.
    pub(in crate::display) fn finish_remote_folder(
        &mut self,
        cancel: bool,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some((id, edit)) = self.folder_edit.take() else {
            return false;
        };
        let typed = Self::value(&self.rename_input, cx).trim().to_owned();
        let leaf = match &edit {
            FolderEdit::New(parent) if cancel || typed.is_empty() => {
                self.new_folder_name(&id, parent.as_deref())
            }
            FolderEdit::Rename(_) if cancel || typed.is_empty() => return true,
            FolderEdit::Rename(name) if typed == self.folder_label(&id, name) => return true,
            _ => typed,
        };
        self.save_remote_folder(id, edit, leaf, cx);
        true
    }
    /// Makes or renames a server folder. Until the server answers, the
    /// sidebar shows it by its new name; a refusal is said in a notice.
    pub(super) fn save_remote_folder(
        &mut self,
        id: String,
        edit: FolderEdit,
        leaf: String,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        self.folder_saving = Some((id.clone(), edit.clone(), leaf.clone()));
        let job = edit.clone();
        self.task(
            cx,
            move |b| match &job {
                FolderEdit::New(parent) => b.create_remote_folder(&a, parent.as_deref(), &leaf),
                FolderEdit::Rename(name) => b.rename_remote_folder(&a, name, &leaf),
            },
            move |this, result, cx| {
                if this
                    .folder_saving
                    .as_ref()
                    .is_some_and(|(a, e, _)| *a == id && *e == edit)
                {
                    this.folder_saving = None;
                }
                match result {
                    Ok(change) => this.folders_renamed(&id, &edit, &change, cx),
                    Err(e) => {
                        let what = match &edit {
                            FolderEdit::New(_) => t!("ui-create-the-folder"),
                            FolderEdit::Rename(_) => t!("ui-rename-the-folder"),
                        };
                        this.notice(
                            t!("ui-couldnt", what = what, e = format!("{:#}", e)),
                            true,
                            cx,
                        );
                    }
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    /// After a server folder was made, renamed or moved: cleanup rules,
    /// the sidebar's order, favorites, virtual folders and the open folder
    /// follow it (and those inside it) to their new paths.
    pub(super) fn folders_renamed(
        &mut self,
        id: &str,
        edit: &FolderEdit,
        change: &crate::manage::backend::FolderChange,
        cx: &mut Context<Self>,
    ) {
        // Cleanup rules followed a renamed folder.
        self.reload_retention();
        // The folder stays where it was shown while it was named, rather
        // than moving to where its name sorts.
        self.place_folders(id, edit, change);
        // Favorites and virtual folders follow it too.
        if self.org.follow_renames(id, &change.moved) {
            self.save_org(cx);
        }
        self.folders.insert(id.to_owned(), change.folders.clone());
        if let FolderEdit::Rename(_) = edit {
            // An open folder that moved is shown by its new name.
            let showing = self.mailbox();
            let moved = change
                .moved
                .iter()
                .find(|(old, _)| showing == Mailbox::Remote(old.clone()));
            if self.account.as_deref() == Some(id)
                && let Some((_, new)) = moved
            {
                self.show_mailbox_instead(Mailbox::Remote(new.clone()), cx);
            }
        }
        self.refresh_counts(cx);
    }
    /// Folders another client renamed, whose cache followed them
    /// (`Backend::take_renamed_elsewhere`): cleanup rules, favorites and
    /// virtual folders follow them as the store already has them (again,
    /// in case this window saved its own copy meanwhile), and an open
    /// folder that was renamed is shown by its new name.
    pub(super) fn folders_renamed_elsewhere(
        &mut self,
        id: &str,
        moved: &[(String, String)],
        cx: &mut Context<Self>,
    ) {
        self.reload_retention();
        if self.retention.settings.follow_renames(id, moved) {
            let _ = self.retention.settings.save(&self.backend.store);
        }
        if self.org.follow_renames(id, moved) {
            self.save_org(cx);
        }
        if self.account.as_deref() == Some(id)
            && let Mailbox::Remote(showing) = self.mailbox()
        {
            // Oldest first, so a folder renamed twice ends at its last name.
            let now = moved.iter().fold(showing.clone(), |name, (old, new)| {
                if *old == name { new.clone() } else { name }
            });
            if now != showing {
                self.show_mailbox_instead(Mailbox::Remote(now), cx);
            }
        }
        cx.notify();
    }
}
