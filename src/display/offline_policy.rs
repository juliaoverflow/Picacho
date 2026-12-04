//! What folders keep for reading offline, in the window
//! (`manage::offline_policy`): an account's page in Settings lists its
//! folders' own policies under its offline range, with the one being
//! edited; a folder's menu in the sidebar opens it (Offline Reading…).
use super::*;
use crate::manage::offline_policy::{self, FolderPolicy, OfflinePolicies, Range};

/// What the window keeps of the folders' policies.
#[derive(Default)]
pub(super) struct OfflineUi {
    /// As saved; read again as Settings opens a policy.
    pub(super) policies: OfflinePolicies,
    /// The policy being edited.
    pub(super) draft: Option<FolderPolicy>,
}

impl OfflineUi {
    pub(super) fn load(store: &Store) -> Self {
        Self {
            policies: OfflinePolicies::load(store),
            draft: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum OfflineAction {
    /// Edits the policy of an account's folder (opening Settings).
    Edit(String, Mailbox),
    SetRange(Range),
    ToggleAttachments,
    ToggleTrim,
    SaveDraft,
    CancelDraft,
    /// The folder goes back to its account's range.
    Remove(String, Mailbox),
}

impl MailApp {
    pub(super) fn offline_policy_action(
        &mut self,
        action: OfflineAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let old = self.offline.policies.clone();
        match action {
            OfflineAction::Edit(id, mailbox) => {
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                if !offline_policy::takes_policy(&mailbox) || a.provider == Provider::Pop3 {
                    return;
                }
                self.offline.policies = OfflinePolicies::load(&self.backend.store);
                let draft = self
                    .offline
                    .policies
                    .policy(&id, &mailbox)
                    .cloned()
                    .unwrap_or_else(|| FolderPolicy::new(&a, mailbox));
                self.offline.draft = Some(draft);
                self.handle(Action::SettingsPage(Page::Account(id)), w, cx);
                if !self.reveal_settings_window(cx) && self.modal != Some(Modal::Settings) {
                    self.modal = Some(Modal::Settings);
                    self.anim += 1;
                }
                cx.notify();
                return;
            }
            OfflineAction::SetRange(range) => {
                if let Some(d) = &mut self.offline.draft {
                    d.range = range;
                }
            }
            OfflineAction::ToggleAttachments => {
                if let Some(d) = &mut self.offline.draft {
                    d.attachments = !d.attachments;
                }
            }
            OfflineAction::ToggleTrim => {
                if let Some(d) = &mut self.offline.draft {
                    d.trim = !d.trim;
                }
            }
            OfflineAction::CancelDraft => self.offline.draft = None,
            OfflineAction::SaveDraft => {
                if let Some(draft) = self.offline.draft.take()
                    && !self.offline.policies.set_policy(draft.clone())
                {
                    self.offline.draft = Some(draft);
                    self.notice(
                        t!(
                            "offline-policy-too-many",
                            count = offline_policy::MAX_POLICIES
                        ),
                        true,
                        cx,
                    );
                }
            }
            OfflineAction::Remove(id, mailbox) => {
                self.offline.policies.remove_policy(&id, &mailbox);
                if self
                    .offline
                    .draft
                    .as_ref()
                    .is_some_and(|d| d.account == id && d.mailbox == mailbox)
                {
                    self.offline.draft = None;
                }
            }
        }
        if self.offline.policies != old {
            self.save_offline_policies(old, cx);
        }
        cx.notify();
    }

    /// Saves the policies (putting back `old` if they can't be), then
    /// downloads what a wider range now takes in, and lets go of what a
    /// narrower one left out.
    fn save_offline_policies(&mut self, old: OfflinePolicies, cx: &mut Context<Self>) {
        let ids: HashSet<&str> = self.accounts.iter().map(|a| a.id.as_str()).collect();
        self.offline.policies.retain_accounts(&ids);
        let Ok(json) = serde_json::to_string(&self.offline.policies) else {
            return;
        };
        let changed: HashSet<String> = old
            .folders
            .iter()
            .chain(&self.offline.policies.folders)
            .map(|p| p.account.clone())
            .collect();
        self.save_preference(offline_policy::PREFERENCE, &json, cx, move |this, cx| {
            this.offline.policies = old;
            cx.notify();
        });
        for a in self.accounts.clone() {
            if changed.contains(&a.id) {
                self.download_account(a, cx);
            }
        }
        self.refresh_counts(cx);
    }

    /// A mailbox's name as the sidebar shows it.
    fn offline_mailbox_label(&self, account: &str, mailbox: &Mailbox) -> String {
        match mailbox {
            Mailbox::Standard(f) => f.label().to_owned(),
            Mailbox::Remote(name) => self.folder_label(account, name),
        }
    }

    /// An account page's rows for its folders' own offline policies: each
    /// one, the one being edited, and the standard folders a policy can
    /// be added for (other folders' from their menu in the sidebar).
    pub(super) fn offline_folder_rows(&self, a: &Account, cx: &Context<Self>) -> Vec<AnyElement> {
        if a.provider == Provider::Pop3 {
            return Vec::new();
        }
        let c = self.colors();
        let act = |x: OfflineAction| Action::OfflinePolicy(x);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let mut rows = Vec::new();
        let mine: Vec<&FolderPolicy> = self
            .offline
            .policies
            .folders
            .iter()
            .filter(|p| p.account == a.id)
            .collect();
        let mut list = div().flex().flex_col().gap_2().child(self.setting_label(
            t!("offline-policy-folders"),
            t!("offline-policy-folders-caption"),
        ));
        for (i, p) in mine.iter().enumerate() {
            let title = self.offline_mailbox_label(&a.id, &p.mailbox);
            list = list.child(
                div()
                    .id(SharedString::from(format!("offline-policy-{}-{i}", a.id)))
                    .debug_selector(move || format!("offline-policy-{i}"))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        self.setting_label(&title, &p.summary())
                            .flex_1()
                            .min_w(px(200.)),
                    )
                    .child(self.button(
                        format!("offline-policy-edit-{}-{i}", a.id),
                        t!("offline-policy-edit"),
                        "",
                        act(OfflineAction::Edit(a.id.clone(), p.mailbox.clone())),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        format!("offline-policy-remove-{}-{i}", a.id),
                        t!("offline-policy-remove"),
                        "x",
                        act(OfflineAction::Remove(a.id.clone(), p.mailbox.clone())),
                        false,
                        cx,
                    )),
            );
        }
        let mut add = div().flex().flex_wrap().items_center().gap_2();
        let mut any = false;
        for folder in [
            Folder::Inbox,
            Folder::Sent,
            Folder::Archive,
            Folder::Junk,
            Folder::Trash,
        ] {
            let mailbox = Mailbox::Standard(folder);
            if self.offline.policies.policy(&a.id, &mailbox).is_some() {
                continue;
            }
            any = true;
            add = add.child(self.button(
                format!("offline-policy-add-{}-{}", a.id, folder.key()),
                folder.label(),
                "plus",
                act(OfflineAction::Edit(a.id.clone(), mailbox)),
                false,
                cx,
            ));
        }
        if any {
            list = list.child(add);
        }
        if mine.is_empty() {
            list = list.child(small(t!("offline-policy-none").to_owned()));
        }
        rows.push(list.into_any_element());
        if let Some(draft) = self.offline.draft.as_ref().filter(|d| d.account == a.id) {
            rows.push(self.offline_editor(draft, cx).into_any_element());
        }
        rows
    }

    /// The policy being edited: how far back, attachments or not, and
    /// whether older downloads are let go.
    fn offline_editor(&self, draft: &FolderPolicy, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let act = |x: OfflineAction| Action::OfflinePolicy(x);
        let title = t!(
            "offline-policy-editing",
            mailbox = self.offline_mailbox_label(&draft.account, &draft.mailbox)
        );
        let ranges = Range::OFFERED
            .into_iter()
            .map(|r| (r.label(), act(OfflineAction::SetRange(r)), draft.range == r))
            .collect();
        let mut editor = div()
            .id("offline-policy-editor")
            .debug_selector(|| "offline-policy-editor".into())
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.accent))
            .child(self.setting_label(&title, ""))
            .child(self.setting(
                t!("offline-policy-keep"),
                "",
                self.segmented("offline-policy-range", ranges, cx),
            ));
        if draft.range != Range::WhenOpened {
            editor = editor.child(self.switch_setting(
                t!("settings-download-attachments-for-offline"),
                t!("settings-download-attachments-for-offline-help"),
                "offline-policy-attachments".into(),
                draft.attachments,
                act(OfflineAction::ToggleAttachments),
                cx,
            ));
        }
        if draft.range.bounded() {
            editor = editor.child(self.switch_setting(
                t!("offline-policy-free-older"),
                t!("offline-policy-free-older-help"),
                "offline-policy-trim".into(),
                draft.trim,
                act(OfflineAction::ToggleTrim),
                cx,
            ));
        }
        editor.child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(self.button(
                    "offline-policy-save",
                    t!("offline-policy-save"),
                    "",
                    act(OfflineAction::SaveDraft),
                    true,
                    cx,
                ))
                .child(self.button(
                    "offline-policy-cancel",
                    t!("offline-policy-cancel"),
                    "",
                    act(OfflineAction::CancelDraft),
                    false,
                    cx,
                )),
        )
    }
}
