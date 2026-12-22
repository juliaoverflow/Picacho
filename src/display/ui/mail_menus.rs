use super::*;

impl MailApp {
    pub(super) fn mail_entries(&self, id: &str) -> Vec<Entry> {
        if self.folder == Folder::Drafts {
            return vec![
                entry(t!("ui-open-draft"), "compose", Action::Select(id.into())),
                danger(
                    t!("ui-delete-draft"),
                    "trash",
                    Action::DeleteDraft(id.into()),
                ),
            ];
        }
        if self.selection.len() > 1 && self.selection.contains(id) {
            return self.selection_entries();
        }
        let Some(m) = self.messages.find(id) else {
            return vec![];
        };
        let ids = vec![m.id.clone()];
        let group = |g: MailGroup| self.group_entry(Some(&m.id), g);
        let mut entries = Vec::new();
        // A phone has no windows of its own to open a message in (an iPad
        // has: each is a scene).
        if self.has_windows() {
            entries.push(entry(
                t!("ui-open-in-new-window"),
                "popout",
                Action::OpenWindow(m.id.clone()),
            ));
        }
        if !self.mobile.on && self.folder != Folder::Drafts {
            entries.push(entry(
                t!("tabs-open-in-new-tab"),
                "plus",
                Action::Tabs(tabs::TabAction::Message(m.id.clone())),
            ));
        }
        entries.extend([
            Entry::Separator,
            entry(t!("ui-reply"), "reply", Action::ReplyTo(m.id.clone(), 1)),
            entry(
                t!("ui-reply-all"),
                "reply-all",
                Action::ReplyTo(m.id.clone(), 2),
            ),
        ]);
        // Mail from a mailing list that takes posts by mail.
        if crate::manage::list_headers::post_address(m.list_links()).is_some() {
            entries.push(entry(
                t!("ui-reply-list"),
                "reply-list",
                Action::ReplyTo(m.id.clone(), compose::REPLY_LIST),
            ));
        }
        entries.push(entry(
            t!("ui-forward"),
            "forward",
            Action::ReplyTo(m.id.clone(), 3),
        ));
        entries.extend(group(MailGroup::Forward));
        entries.extend([
            Entry::Separator,
            if m.unread {
                entry(
                    t!("ui-mark-as-read-2"),
                    "mail-open",
                    Action::Apply(ids.clone(), Change::Read(true)),
                )
            } else {
                entry(
                    t!("ui-mark-as-unread-2"),
                    "mail",
                    Action::Apply(ids.clone(), Change::Read(false)),
                )
            },
            if m.starred {
                entry(
                    t!("ui-unstar-2"),
                    "star",
                    Action::Apply(ids.clone(), Change::Star(false)),
                )
            } else {
                entry(
                    t!("ui-star-2"),
                    "star",
                    Action::Apply(ids.clone(), Change::Star(true)),
                )
            },
            self.pin_entry(m),
        ]);
        entries.extend(group(MailGroup::StarColor));
        if self
            .account_of(m)
            .is_some_and(|a| a.provider != Provider::Pop3)
        {
            match self.snoozed_until(m) {
                Some(_) => entries.push(entry(
                    t!("ui-unsnooze"),
                    "inbox",
                    Action::Unsnooze(m.account.to_string(), m.message_id.clone()),
                )),
                None if !matches!(m.folder, Folder::Drafts | Folder::Sent) => entries.push(entry(
                    t!("ui-snooze-2"),
                    "snooze",
                    Action::SnoozeMenu(ids.clone()),
                )),
                None => {}
            }
        }
        // Sent mail: be reminded if nobody replies, or stop waiting.
        if self.follow_up_of(m).is_some() {
            entries.push(entry(
                t!("ui-stop-waiting-for-a-reply"),
                "close",
                Action::StopWaiting(m.account.to_string(), m.message_id.trim().to_owned()),
            ));
        } else if m.folder == Folder::Sent && !m.message_id.trim().is_empty() {
            entries.push(entry(
                t!("ui-remind-me-if-no-reply-2"),
                "waiting",
                Action::FollowUpMenu(m.id.clone()),
            ));
        }
        entries.push(Entry::Separator);
        // The one move most likely wanted stays out of the Move submenu:
        // filing it away, or getting it back from where it was filed.
        let (folder, label, icon) = self.first_move(m);
        if m.folder != folder {
            entries.push(entry(
                label,
                icon,
                Action::Apply(ids.clone(), Change::Move(folder)),
            ));
        }
        entries.extend(group(MailGroup::Move));
        entries.extend(self.label_entry(t!("ui-labels"), MoveTarget::Mail(ids.clone())));
        if m.folder != Folder::Trash {
            entries.push(danger(
                t!("ui-move-to-trash-2"),
                "trash",
                Action::Apply(ids.clone(), Change::Move(Folder::Trash)),
            ));
        }
        if matches!(m.folder, Folder::Trash | Folder::Junk) {
            entries.push(danger(
                t!("ui-delete-permanently-2"),
                "trash",
                Action::DeleteForever(ids),
            ));
        }
        entries.push(Entry::Separator);
        for g in [
            MailGroup::Conversation,
            MailGroup::Sender,
            MailGroup::AddTo,
            MailGroup::More,
        ] {
            entries.extend(group(g));
        }
        entries.extend([
            Entry::Separator,
            entry(
                t!("ui-select"),
                "select",
                Action::StartSelecting(m.id.clone()),
            ),
        ]);
        tidy(entries)
    }
    /// The menu for several selected messages.
    fn selection_entries(&self) -> Vec<Entry> {
        let n = fmt_count(self.selection.len());
        let all_starred = self.selection_all(|m| m.starred());
        let mut entries = vec![
            entry(
                t!("ui-mark-as-read", n = n),
                "mail-open",
                Action::ApplySelection(Change::Read(true)),
            ),
            entry(
                t!("ui-mark-as-unread", n = n),
                "mail",
                Action::ApplySelection(Change::Read(false)),
            ),
            if all_starred {
                entry(
                    t!("ui-unstar", n = n),
                    "star",
                    Action::ApplySelection(Change::Star(false)),
                )
            } else {
                entry(
                    t!("ui-star", n = n),
                    "star",
                    Action::ApplySelection(Change::Star(true)),
                )
            },
            entry(t!("ui-snooze", n = n), "snooze", Action::SnoozeMenu(vec![])),
            Entry::Separator,
            entry(
                t!("ui-archive", n = n),
                "archive",
                Action::ApplySelection(Change::Move(Folder::Archive)),
            ),
        ];
        entries.extend(self.group_entry(None, MailGroup::Move));
        entries.extend(self.label_entry(t!("ui-label", n = n), MoveTarget::Selection));
        entries.push(danger(
            t!("ui-move-to-trash", n = n),
            "trash",
            Action::ApplySelection(Change::Move(Folder::Trash)),
        ));
        if self.selection_all(|m| matches!(m.folder, Folder::Trash | Folder::Junk)) {
            entries.push(danger(
                t!("ui-delete-permanently", n = n),
                "trash",
                Action::DeleteForever(self.selection.iter().cloned().collect()),
            ));
        }
        entries.push(Entry::Separator);
        entries.extend(self.group_entry(None, MailGroup::Conversation));
        entries.extend([
            Entry::Separator,
            entry(t!("ui-select-all"), "select", Action::SelectAll),
            entry(t!("ui-clear-selection"), "close", Action::StopSelecting),
        ]);
        tidy(entries)
    }
    /// Where a message most likely goes from its menu: the inbox from where
    /// it was filed or thrown away, the archive from anywhere else.
    fn first_move(&self, m: &Mail) -> (Folder, &'static str, &'static str) {
        if matches!(m.folder, Folder::Archive | Folder::Junk | Folder::Trash) {
            (Folder::Inbox, t!("ui-move-to-inbox-2"), "inbox")
        } else {
            (Folder::Archive, t!("ui-archive-2"), "archive")
        }
    }
    /// `group`'s entry in a message's menu: none when it would be empty, its
    /// one entry when it has one, else the entry that opens it.
    fn group_entry(&self, id: Option<&str>, group: MailGroup) -> Vec<Entry> {
        let inner = self.mail_group(id, group);
        let mut items = inner.iter().filter(|e| matches!(e, Entry::Item { .. }));
        match (items.next(), items.next()) {
            (None, _) => vec![],
            (Some(only), None) => vec![only.clone()],
            _ => vec![entry(
                group.label(),
                group.icon(),
                Action::MailGroup(id.map(str::to_owned), group),
            )],
        }
    }
    /// A submenu of message `id`'s menu (`None`: the selection's).
    pub(super) fn mail_group(&self, id: Option<&str>, group: MailGroup) -> Vec<Entry> {
        let Some(id) = id else {
            return match group {
                MailGroup::Move => self.selection_move_entries(),
                MailGroup::Conversation => self.merge_entry().into_iter().collect(),
                _ => vec![],
            };
        };
        let Some(m) = self.messages.find(id) else {
            return vec![];
        };
        let ids = vec![m.id.clone()];
        let mut entries = Vec::new();
        match group {
            MailGroup::Forward => {
                entries.push(entry(
                    t!("ui-forward-as-attachment"),
                    "paperclip",
                    Action::ReplyTo(m.id.clone(), 4),
                ));
                // A draft is opened as it is, rather than as a new one; it
                // has been sent to nobody, so there's nothing to redirect.
                if m.folder != Folder::Drafts {
                    entries.push(entry(
                        t!("redirect-menu"),
                        "corner-up-right",
                        Action::Redirect(m.id.clone()),
                    ));
                    entries.push(entry(
                        t!("ui-edit-as-new"),
                        "compose",
                        Action::ReplyTo(m.id.clone(), compose::EDIT_AS_NEW),
                    ));
                }
            }
            MailGroup::Move => {
                let (first, ..) = self.first_move(m);
                for (folder, label, icon) in [
                    (Folder::Inbox, t!("ui-move-to-inbox-2"), "inbox"),
                    (Folder::Archive, t!("ui-archive-2"), "archive"),
                    (Folder::Junk, t!("ui-move-to-spam-2"), "spam"),
                ] {
                    if m.folder != folder && folder != first {
                        entries.push(entry(
                            label,
                            icon,
                            Action::Apply(ids.clone(), Change::Move(folder)),
                        ));
                    }
                }
                entries.extend(self.tuta_report_entries(m));
                entries.push(Entry::Separator);
                let target = MoveTarget::Mail(ids.clone());
                entries.extend(self.move_folder_entry(t!("ui-move-to-folder-2"), target.clone()));
                entries.extend(self.copy_folder_entry(t!("ui-copy-to-folder-2"), target.clone()));
                entries.extend(self.cat_entries(m));
                entries.extend(self.local_entries(&target));
            }
            MailGroup::StarColor => entries.extend(self.star_color_entries(m)),
            MailGroup::Conversation => {
                // Its whole conversation, as its server keeps it, wherever
                // filed.
                if self.searches_conversation(m) {
                    entries.push(entry(
                        t!("ui-show-whole-conversation"),
                        "search",
                        Action::SearchConversation(m.id.clone()),
                    ));
                }
                entries.extend(self.conversation_entries(m));
            }
            MailGroup::Sender => {
                if !m.from.is_empty() {
                    entries.push(entry(
                        t!("ui-show-mail-from-sender"),
                        "search",
                        Action::SearchFor(search_term("from", &m.from)),
                    ));
                }
                // Lists and alias services send from one address and take
                // replies at another: find everything that replies there.
                let reply_to = crate::sync::smtp::recipients(&m.reply_to)
                    .ok()
                    .and_then(|list| list.into_iter().next())
                    .map(|(_, email)| email)
                    .filter(|email| !email.eq_ignore_ascii_case(&m.from));
                if let Some(email) = reply_to {
                    entries.push(entry(
                        t!("ui-show-mail-with-this-reply-to"),
                        "search",
                        Action::SearchFor(search_term("reply-to", &email)),
                    ));
                }
                if !m.from.is_empty() {
                    entries.push(entry(
                        t!("ui-select-all-from-sender"),
                        "select",
                        Action::SelectFromSender(m.id.clone()),
                    ));
                }
                entries.extend(self.control_entries(m));
                entries.extend(self.block_entry(m));
                entries.extend(self.abuse_report_entry(m));
                if !m.from.is_empty() {
                    entries.push(Entry::Separator);
                    entries.extend(self.sender_picture_entries(m));
                }
            }
            MailGroup::AddTo => {
                entries.push(entry(
                    t!("tasks-add-to-tasks"),
                    "tasks",
                    Action::Tasks(tasks::TaskAction::FromMail(m.id.clone(), None)),
                ));
                // Its conversation's deadlines and action items, a task each.
                entries.push(entry(
                    t!("tasks-extract-action-items"),
                    "list-checks",
                    Action::Tasks(tasks::TaskAction::Extract(m.id.clone())),
                ));
                // Focus time for it at the next free time (`time_blocks.rs`).
                if self.can_block_time() {
                    entries.push(entry(
                        t!("calendar-views-block-time"),
                        "calendar-plus",
                        Action::Calendar(calendar_views::CalAction::Block(
                            vec![time_blocks::BlockItem::Mail(m.id.clone())],
                            time_blocks::BlockAt::Next,
                        )),
                    ));
                }
                entries.push(entry(
                    t!("notes-add-to-notes"),
                    "sticky-note",
                    Action::Notes(notes::NoteAction::FromMail(m.id.clone(), None)),
                ));
                entries.extend(self.extension_entries(&ids));
            }
            MailGroup::More => {
                entries.extend(self.summary_entries(m));
                let (label, icon) = self.read_aloud_tool(&m.id);
                entries.push(entry(
                    label,
                    icon,
                    Action::ReadAloud(read_aloud::ReadAloudAction::Message(m.id.clone())),
                ));
                entries.push(Entry::Separator);
                entries.extend(self.print_entries(m));
                // Its attachments taken out, to free room (a draft's are
                // changed in the composer).
                if m.has_attachments && m.folder != Folder::Drafts {
                    entries.push(Entry::Separator);
                    entries.push(entry(
                        t!("ui-detach-attachments"),
                        "download",
                        Action::DetachAttachments(m.id.clone(), None),
                    ));
                    entries.push(danger(
                        t!("ui-delete-attachments"),
                        "paperclip",
                        Action::DeleteAttachments(m.id.clone(), None),
                    ));
                }
            }
        }
        tidy(entries)
    }
    fn selection_move_entries(&self) -> Vec<Entry> {
        let n = fmt_count(self.selection.len());
        let target = MoveTarget::Selection;
        let mut entries = vec![
            entry(
                t!("ui-move-to-inbox", n = n),
                "inbox",
                Action::ApplySelection(Change::Move(Folder::Inbox)),
            ),
            entry(
                t!("ui-move-to-spam", n = n),
                "spam",
                Action::ApplySelection(Change::Move(Folder::Junk)),
            ),
            Entry::Separator,
        ];
        entries.extend(self.move_folder_entry(t!("ui-move-to-folder", n = n), target.clone()));
        entries.extend(self.copy_folder_entry(t!("ui-copy-to-folder", n = n), target.clone()));
        entries.extend(self.local_entries(&target));
        tidy(entries)
    }
    /// Every entry of message `id`'s menu, its submenus' in place of the
    /// entries that open them.
    #[cfg(test)]
    pub(super) fn mail_entries_all(&self, id: &str) -> Vec<Entry> {
        self.mail_entries(id)
            .into_iter()
            .flat_map(|e| match e {
                Entry::Item {
                    action: Action::MailGroup(id, group),
                    ..
                } => self.mail_group(id.as_deref(), group),
                e => vec![e],
            })
            .collect()
    }
    pub(super) fn filter_entries(&self) -> Vec<Entry> {
        // The Quick Filter's toggles: each on or off, together; All
        // Messages turns them all off.
        let quick = &self.quick.criteria;
        let mut entries = vec![checked(
            Filter::All.label(),
            !quick.active(),
            Action::QuickFilter(quick_filter::QuickAction::Clear),
        )];
        entries.extend(Filter::TOGGLES.into_iter().map(|f| {
            checked(
                f.label(),
                quick.is_on(f),
                Action::QuickFilter(quick_filter::QuickAction::Toggle(f)),
            )
        }));
        entries.push(checked(
            t!("quick-filter-show-bar"),
            self.quick.shown,
            Action::QuickFilter(quick_filter::QuickAction::ToggleBar),
        ));
        entries.push(Entry::Separator);
        entries.extend(self.sort_direction_entries());
        entries.push(entry(
            t!("list-sort-by", field = self.list_sort.field.label()),
            "",
            Action::SortMenu,
        ));
        entries.extend(self.kept_search_entries());
        entries.extend(self.cat_filter_entries());
        entries.extend(self.org_filter_entries());
        entries
    }
    /// The two ways round the list's field can run, the current one checked.
    pub(super) fn sort_direction_entries(&self) -> [Entry; 2] {
        let sort = self.list_sort;
        let (desc, asc) = sort.field.direction_labels();
        let way = |descending: bool| list_sort::ListSort { descending, ..sort };
        let (first, second) = if sort.field.descending_first() {
            ((desc, true), (asc, false))
        } else {
            ((asc, false), (desc, true))
        };
        [first, second].map(|(label, descending)| {
            checked(
                label,
                sort.descending == descending,
                Action::SortList(way(descending)),
            )
        })
    }
    /// What the list can be sorted by, the current field checked, then
    /// which way round.
    pub(super) fn sort_entries(&self) -> Vec<Entry> {
        let mut entries: Vec<Entry> = list_sort::SortField::ALL
            .into_iter()
            .map(|field| {
                let on = self.list_sort.field == field;
                // Another field starts the way round it's wanted first.
                let sort = if on {
                    self.list_sort
                } else {
                    list_sort::ListSort::by(field)
                };
                checked(field.label(), on, Action::SortList(sort))
            })
            .collect();
        entries.push(Entry::Separator);
        entries.extend(self.sort_direction_entries());
        entries
    }
}
/// `entries` without separators at either end or two in a row.
fn tidy(entries: Vec<Entry>) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::with_capacity(entries.len());
    for e in entries {
        let separator = matches!(e, Entry::Separator);
        if separator && matches!(out.last(), None | Some(Entry::Separator)) {
            continue;
        }
        out.push(e);
    }
    if matches!(out.last(), Some(Entry::Separator)) {
        out.pop();
    }
    out
}
