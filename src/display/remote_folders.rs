//! Moving a server folder under another and subscribing to folders, where
//! the account's server keeps them that way (moves: JMAP, RFC 8621 §2:
//! `parentId`, `Backend::can_move_folders`; subscriptions: JMAP's
//! `isSubscribed` and IMAP's SUBSCRIBE, `Backend::can_subscribe_folders`):
//!
//! - a folder's menu in the sidebar has Move Folder To…, offering the top
//!   level and the account's other folders that take folders inside them
//!   (not the folder itself, nor those inside it), and a Subscribed check;
//! - Settings → account lists the account's folders, each with a switch
//!   for its subscription, read again from the server when shown; with
//!   Only Subscribed Folders on, the sidebar and folder pickers leave out
//!   the folders not subscribed to, unless none is.
//!
//! A moved folder keeps its mail, favorites, virtual folders and cleanup
//! rules under its new path, as a renamed one does.
use super::*;

/// What the sidebar's folder menus and Settings ask of server folders.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum FolderAction {
    /// Offers where an account's folder can go: (account, folder).
    MoveMenu(String, String),
    /// Moves it inside another of the account's folders, or (`None`) to
    /// the top level.
    Move(String, String, Option<String>),
    /// Subscribes to it, or not.
    Subscribe(String, String, bool),
    /// Reads the account's subscriptions from its server, for Settings.
    LoadSubscriptions(String),
}

/// The account's subscriptions as Settings last read them from the server.
#[derive(Clone, Debug, Default)]
pub(super) struct SubscriptionList {
    pub account: String,
    pub loading: bool,
    pub error: Option<String>,
}

/// Moves and subscription changes on their way to the server.
#[derive(Default)]
pub(super) struct RemoteFolderUi {
    /// Folders being moved: (account, folder).
    moving: HashSet<(String, String)>,
    /// Folders whose subscription is changing, with what it was before,
    /// to put back should the server refuse.
    subscribing: HashMap<(String, String), Option<bool>>,
    /// Settings' list of subscriptions, once shown.
    pub list: Option<SubscriptionList>,
}

/// Whether `other` is `folder` or one of the folders inside it.
pub(super) fn inside_or_same(folder: &str, other: &str) -> bool {
    other == folder
        || other
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// The path of the folder a folder is inside, if any.
pub(super) fn parent_of(name: &str) -> Option<&str> {
    name.rsplit_once('/').map(|(parent, _)| parent)
}

/// Whether, with `subscribed_only`, `folders` hide those not subscribed
/// to: only once at least one is (a server whose folders were never
/// subscribed to shows them all, as for IMAP).
pub(super) fn hides_unsubscribed(subscribed_only: bool, folders: &[RemoteFolder]) -> bool {
    subscribed_only && folders.iter().any(|f| f.subscribed == Some(true))
}

impl MailApp {
    /// The account's server, if it can move this one of its own folders.
    fn movable_account(&self, id: &str, name: &str) -> Option<Account> {
        self.accounts
            .iter()
            .find(|a| a.id == id && Backend::can_move_folders(a))
            .filter(|_| self.folder_deletable(id, name))
            .cloned()
    }

    /// The account's server, if it keeps a subscription on this folder.
    fn subscribable_account(&self, id: &str, name: &str) -> Option<Account> {
        self.accounts
            .iter()
            .find(|a| a.id == id && Backend::can_subscribe_folders(a))
            .filter(|_| {
                self.folders
                    .get(id)
                    .is_some_and(|fs| fs.iter().any(|f| f.name == name))
            })
            .cloned()
    }

    /// Whether the sidebar and folder pickers leave out the account's
    /// folders not subscribed to (Only Subscribed Folders, for a server
    /// that marks each folder's subscription).
    pub(super) fn hides_unsubscribed(&self, account: &str) -> bool {
        self.accounts
            .iter()
            .find(|a| a.id == account)
            .is_some_and(|a| {
                Backend::can_subscribe_folders(a)
                    && hides_unsubscribed(
                        a.sync.subscribed_only,
                        self.folders
                            .get(account)
                            .map(Vec::as_slice)
                            .unwrap_or_default(),
                    )
            })
    }

    /// A folder's entries in its sidebar menu, after Rename: Move Folder
    /// To… and Subscribed, where its server has them. Built for each row
    /// as the sidebar draws, so they look nothing up beyond the folder.
    /// Called only for folders already offered for renaming (the account's
    /// own, listed), so it looks no further than the account.
    pub(super) fn remote_folder_entries(&self, id: &str, name: &str) -> Vec<Entry> {
        let mut entries = Vec::new();
        let Some(a) = self.accounts.iter().find(|a| a.id == id) else {
            return entries;
        };
        if Backend::can_move_folders(a) {
            entries.push(entry(
                t!("remote-folders-move-to"),
                "folder-input",
                Action::RemoteFolders(FolderAction::MoveMenu(id.into(), name.into())),
            ));
        }
        if Backend::can_subscribe_folders(a) {
            // A server that doesn't say counts it as subscribed to.
            let on = self
                .folders
                .get(id)
                .and_then(|fs| fs.iter().find(|f| f.name == name))
                .is_none_or(|f| f.subscribed != Some(false));
            entries.push(checked(
                t!("remote-folders-subscribed"),
                on,
                Action::RemoteFolders(FolderAction::Subscribe(id.into(), name.into(), !on)),
            ));
        }
        entries
    }

    /// Where a folder can be moved: the top level, unless it's there, then
    /// the account's folders that take folders inside them, nested as in
    /// the sidebar, but not the folder itself, those inside it, nor the
    /// one it's in now.
    pub(super) fn move_destinations(&self, id: &str, name: &str) -> Vec<Entry> {
        if self.movable_account(id, name).is_none() {
            return Vec::new();
        }
        let current = parent_of(name);
        let mut entries = Vec::new();
        if current.is_some() {
            entries.push(entry(
                t!("remote-folders-top-level"),
                "arrow-up",
                Action::RemoteFolders(FolderAction::Move(id.into(), name.into(), None)),
            ));
        }
        let inside: Vec<Entry> = self
            .ordered_folders(id)
            .iter()
            .filter(|f| {
                f.nestable && !inside_or_same(name, &f.name) && Some(f.name.as_str()) != current
            })
            .map(|f| {
                // Em spaces indent subfolders beneath their parents.
                let label = format!("{}{}", "\u{2003}".repeat(f.depth), f.label);
                entry(
                    label,
                    "folder",
                    Action::RemoteFolders(FolderAction::Move(
                        id.into(),
                        name.into(),
                        Some(f.name.clone()),
                    )),
                )
            })
            .collect();
        if !entries.is_empty() && !inside.is_empty() {
            entries.push(Entry::Separator);
        }
        entries.extend(inside);
        entries
    }

    pub(super) fn remote_folder_action(
        &mut self,
        action: FolderAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            FolderAction::MoveMenu(id, name) => {
                let entries = self.move_destinations(&id, &name);
                if entries.is_empty() {
                    self.notice(t!("remote-folders-nowhere-to-move"), false, cx);
                } else {
                    self.open_menu_here(entries, w, cx);
                }
            }
            FolderAction::Move(id, name, parent) => self.move_remote_folder(id, name, parent, cx),
            FolderAction::Subscribe(id, name, on) => self.subscribe_remote_folder(id, name, on, cx),
            FolderAction::LoadSubscriptions(id) => self.load_folder_subscriptions(id, cx),
        }
    }

    /// Moves a folder on its server, as chosen from its menu. The sidebar,
    /// favorites, virtual folders and the open folder follow its new path;
    /// a refusal is said in a notice.
    fn move_remote_folder(
        &mut self,
        id: String,
        name: String,
        parent: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.movable_account(&id, &name) else {
            return;
        };
        // Only where the menu offered: the list may have changed since.
        if let Some(p) = &parent
            && (!self.folder_nestable(&id, p) || inside_or_same(&name, p))
        {
            return;
        }
        if parent_of(&name) == parent.as_deref() {
            return;
        }
        if !self
            .remote_folder_ui
            .moving
            .insert((id.clone(), name.clone()))
        {
            return;
        }
        let label = self.folder_label(&id, &name);
        let to = parent.as_ref().map_or_else(
            || t!("remote-folders-top-level").to_owned(),
            |p| self.folder_label(&id, p),
        );
        let moving = name.clone();
        self.task(
            cx,
            move |b| b.move_remote_folder(&a, &moving, parent.as_deref()),
            move |this, result, cx| {
                this.remote_folder_ui
                    .moving
                    .remove(&(id.clone(), name.clone()));
                match result {
                    Ok(change) => {
                        let moved_to = change
                            .moved
                            .iter()
                            .find(|(old, _)| *old == name)
                            .map(|(_, new)| new.clone());
                        this.folders_renamed(&id, &FolderEdit::Rename(name), &change, cx);
                        if let Some(new) = moved_to {
                            this.unplace_folder(&id, &new);
                        }
                        this.notice(
                            t!("remote-folders-moved", label = label, to = to),
                            false,
                            cx,
                        );
                    }
                    Err(e) => this.notice(
                        t!(
                            "remote-folders-couldnt-move",
                            label = label,
                            e = format!("{e:#}")
                        ),
                        true,
                        cx,
                    ),
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    /// Subscribes to a folder on its server, or not. The check shows the
    /// change at once; should the server refuse, it goes back and a notice
    /// says why.
    fn subscribe_remote_folder(
        &mut self,
        id: String,
        name: String,
        on: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.subscribable_account(&id, &name) else {
            return;
        };
        let key = (id.clone(), name.clone());
        if self.remote_folder_ui.subscribing.contains_key(&key) {
            return;
        }
        let before = self.set_subscribed(&id, &name, Some(on));
        self.remote_folder_ui
            .subscribing
            .insert(key.clone(), before);
        let label = self.folder_label(&id, &name);
        let asked = name.clone();
        self.task(
            cx,
            move |b| b.subscribe_remote_folder(&a, &asked, on),
            move |this, result, cx| {
                let before = this
                    .remote_folder_ui
                    .subscribing
                    .remove(&key)
                    .unwrap_or_default();
                match result {
                    Ok(mut folders) => {
                        // Other changes still on their way stay as asked
                        // until their own answer comes.
                        let pending = &this.remote_folder_ui.subscribing;
                        if !pending.is_empty() {
                            let current: HashMap<&str, Option<bool>> = this
                                .folders
                                .get(&id)
                                .into_iter()
                                .flatten()
                                .map(|f| (f.name.as_str(), f.subscribed))
                                .collect();
                            for f in &mut folders {
                                if pending.contains_key(&(id.clone(), f.name.clone()))
                                    && let Some(asked) = current.get(f.name.as_str())
                                {
                                    f.subscribed = *asked;
                                }
                            }
                        }
                        this.folders.insert(id.clone(), folders);
                        if let Some(list) = this
                            .remote_folder_ui
                            .list
                            .as_mut()
                            .filter(|l| l.account == id)
                        {
                            list.error = None;
                        }
                    }
                    Err(e) => {
                        this.set_subscribed(&id, &name, before);
                        this.notice(
                            t!(
                                "remote-folders-couldnt-subscribe",
                                label = label,
                                e = format!("{e:#}")
                            ),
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

    /// Marks a folder subscribed to (or not) in the account's list here;
    /// returns what it said before.
    fn set_subscribed(&mut self, id: &str, name: &str, on: Option<bool>) -> Option<bool> {
        let folder = self
            .folders
            .get_mut(id)
            .and_then(|fs| fs.iter_mut().find(|f| f.name == name));
        match folder {
            Some(f) => std::mem::replace(&mut f.subscribed, on),
            None => None,
        }
    }

    /// Reads the account's subscriptions from its server for Settings'
    /// list, and marks its folders here as the server says.
    fn load_folder_subscriptions(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(a) = self
            .accounts
            .iter()
            .find(|a| a.id == id && Backend::can_subscribe_folders(a))
            .cloned()
        else {
            return;
        };
        if self
            .remote_folder_ui
            .list
            .as_ref()
            .is_some_and(|l| l.account == id && l.loading)
        {
            return;
        }
        self.remote_folder_ui.list = Some(SubscriptionList {
            account: id.clone(),
            loading: true,
            error: None,
        });
        self.task(
            cx,
            move |b| b.subscribed_remote_folders(&a),
            move |this, result, cx| {
                let error = match result {
                    Ok(subscribed) => {
                        let subscribed: HashSet<String> = subscribed.into_iter().collect();
                        let pending = &this.remote_folder_ui.subscribing;
                        if let Some(folders) = this.folders.get_mut(&id) {
                            for f in folders.iter_mut() {
                                // A change on its way stays as asked.
                                if !pending.contains_key(&(id.clone(), f.name.clone())) {
                                    f.subscribed = Some(subscribed.contains(&f.name));
                                }
                            }
                        }
                        None
                    }
                    Err(e) => Some(format!("{e:#}")),
                };
                if let Some(list) = this
                    .remote_folder_ui
                    .list
                    .as_mut()
                    .filter(|l| l.account == id)
                {
                    list.loading = false;
                    list.error = error;
                }
                cx.notify();
            },
        );
        cx.notify();
    }

    /// Settings → account: its folders' subscriptions, for a server that
    /// keeps one on each folder. Listed once asked for (an account may
    /// have thousands of folders), read again from the server each time.
    pub(super) fn folder_subscriptions_setting(
        &self,
        a: &Account,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if !Backend::can_subscribe_folders(a) {
            return None;
        }
        let c = self.colors();
        let list = self
            .remote_folder_ui
            .list
            .as_ref()
            .filter(|l| l.account == a.id);
        let loading = list.is_some_and(|l| l.loading);
        let mut rows = div()
            .id(SharedString::from(format!("folder-subscriptions-{}", a.id)))
            .debug_selector(|| "folder-subscriptions".into())
            .flex()
            .flex_col()
            .gap_1();
        if list.is_some() {
            let folders = self.ordered_folders(&a.id);
            if folders.is_empty() && !loading {
                rows = rows.child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(t!("remote-folders-no-folders")),
                );
            }
            for (i, f) in folders.iter().enumerate() {
                let on = f.subscribed != Some(false);
                rows = rows.child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .pl(px(f.depth as f32 * 16.))
                        .child(icon_el("folder", 14., c.muted))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(c.ts(13.))
                                .child(f.label.clone()),
                        )
                        .child(
                            self.switch(
                                format!("folder-subscribed-{}-{i}", a.id),
                                on,
                                Action::RemoteFolders(FolderAction::Subscribe(
                                    a.id.clone(),
                                    f.name.clone(),
                                    !on,
                                )),
                                cx,
                            )
                            .aria_label(f.label.clone()),
                        ),
                );
            }
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(self.setting(
                    t!("remote-folders-subscriptions"),
                    t!("remote-folders-subscriptions-caption"),
                    div().flex().gap_2().child(self.button(
                        SharedString::from(format!("folder-subscriptions-load-{}", a.id)),
                        if loading {
                            t!("remote-folders-reading")
                        } else if list.is_some() {
                            t!("jmap-extras-read-again")
                        } else {
                            t!("jmap-extras-show")
                        },
                        "refresh",
                        Action::RemoteFolders(FolderAction::LoadSubscriptions(a.id.clone())),
                        false,
                        cx,
                    )),
                ))
                .child(rows)
                .children(list.and_then(|l| l.error.clone()).map(|e| {
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(e)
                }))
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{hides_unsubscribed, inside_or_same, parent_of};
    use crate::manage::model::RemoteFolder;

    #[test]
    fn a_folder_is_not_moved_inside_itself() {
        assert!(inside_or_same("Work", "Work"));
        assert!(inside_or_same("Work", "Work/Clients"));
        assert!(inside_or_same("Work", "Work/Clients/2026"));
        // A sibling whose name starts the same is another folder.
        assert!(!inside_or_same("Work", "Workshop"));
        assert!(!inside_or_same("Work/Clients", "Work"));
        assert_eq!(parent_of("Work/Clients/2026"), Some("Work/Clients"));
        assert_eq!(parent_of("Work"), None);
    }

    #[test]
    fn unsubscribed_folders_hide_only_once_one_is_subscribed() {
        let folder = |name: &str, subscribed| RemoteFolder {
            name: name.into(),
            label: name.into(),
            subscribed,
            ..RemoteFolder::default()
        };
        let none = [folder("A", Some(false)), folder("B", Some(false))];
        assert!(!hides_unsubscribed(true, &none));
        let some = [folder("A", Some(true)), folder("B", Some(false))];
        assert!(hides_unsubscribed(true, &some));
        assert!(!hides_unsubscribed(false, &some));
        // A server that doesn't say hides nothing.
        assert!(!hides_unsubscribed(true, &[folder("A", None)]));
    }
}
