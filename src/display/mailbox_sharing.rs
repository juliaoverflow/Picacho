//! Sharing a server folder with other people (IMAP ACL, RFC 4314; a JMAP
//! mailbox's `shareWith`, RFC 9670 §3, its rights as RFC 8621 §2 maps
//! them to ACL letters), from the folder's menu in the sidebar: Sharing…
//! opens a dialog listing who
//! may use it and how (Read, Read & write, Full control, or each right
//! on its own, as the server says it can be given), to change their
//! access, stop sharing, or share with someone new by the name the server
//! knows them by. Without the right to change it (`a`), the dialog says
//! what this sign-in may do there. What is sent, and how, is the
//! backend's (`manage::backend::mailbox_acl`).
use super::*;
use crate::manage::backend::mailbox_acl::{
    self as acl, ANYONE, AclEntry, AclPreset, Grantable, MailboxAcl, RIGHTS,
};

/// The dialog's state, kept with the window.
pub(super) struct AclDialog {
    /// Whom to share with next, as the server names them.
    pub(super) input: Entity<InputState>,
    /// The folder whose sharing is open.
    pub(super) open: Option<OpenAcl>,
    /// Moved on with each request, so an answer for an earlier one (or
    /// another folder) is let go.
    serial: u64,
}

impl AclDialog {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            input: input(t!("mailbox-sharing-who-placeholder"), false, window, cx),
            open: None,
            serial: 0,
        }
    }
}

/// The folder whose sharing is open, and what's known of it.
pub(super) struct OpenAcl {
    pub(super) account: String,
    pub(super) mailbox: Mailbox,
    /// Its name as the sidebar shows it.
    pub(super) label: String,
    /// As the server last said; `None` until read.
    pub(super) acl: Option<MailboxAcl>,
    /// What each identifier can be given (LISTRIGHTS), once asked: `None`
    /// where the server didn't say.
    pub(super) grantable: HashMap<String, Option<Grantable>>,
    /// The entry whose rights are shown one by one.
    pub(super) expanded: Option<String>,
    /// The access those shared with next are given.
    pub(super) access: AclPreset,
    /// A change being sent, or the list being read.
    pub(super) busy: bool,
    /// What an identifier can be given, being asked.
    pub(super) listing: bool,
    pub(super) error: Option<String>,
    /// A change that would take away this sign-in's own right to manage
    /// sharing, waiting to be confirmed.
    pub(super) pending: Option<Change>,
    /// Who is being shared with from the name field (cleared as it's
    /// sent), to name them if the server refuses.
    pub(super) adding: Option<String>,
}

/// One identifier's rights changed: letters (or `+`/`-` changes), or
/// `None` to take its entry away.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Change {
    pub(super) identifier: String,
    pub(super) rights: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum AclAction {
    /// Opens a folder's sharing: (account, folder).
    Open(String, Mailbox),
    /// Reads it from the server again.
    Reload,
    /// The access those shared with next are given.
    NewAccess(AclPreset),
    /// Shares with the identifier typed.
    Add,
    /// Gives an identifier one of the levels of access.
    Set(String, AclPreset),
    /// Stops sharing with an identifier.
    Remove(String),
    /// Shows (or hides) an identifier's rights one by one.
    Expand(String),
    /// Gives or takes away one right (with those the server groups it
    /// with) from an identifier.
    Toggle(String, char),
    /// Sends the change waiting to be confirmed, or drops it.
    Confirm,
    CancelConfirm,
}

/// What a level of access is called.
fn preset_label(p: AclPreset) -> &'static str {
    match p {
        AclPreset::Read => t!("mailbox-sharing-read"),
        AclPreset::Write => t!("mailbox-sharing-write"),
        AclPreset::Manage => t!("mailbox-sharing-manage"),
    }
}

/// What a right lets one do (RFC 4314 §2.1).
fn right_label(r: char) -> &'static str {
    match r {
        'l' => t!("mailbox-sharing-right-lookup"),
        'r' => t!("mailbox-sharing-right-read"),
        's' => t!("mailbox-sharing-right-seen"),
        'w' => t!("mailbox-sharing-right-write"),
        'i' => t!("mailbox-sharing-right-insert"),
        'p' => t!("mailbox-sharing-right-post"),
        'k' => t!("mailbox-sharing-right-create"),
        'x' => t!("mailbox-sharing-right-delete-folder"),
        't' => t!("mailbox-sharing-right-delete-messages"),
        'e' => t!("mailbox-sharing-right-expunge"),
        _ => t!("mailbox-sharing-right-administer"),
    }
}

/// Rights in words: their level of access, else what each lets one do.
fn rights_summary(rights: &str) -> String {
    if let Some(p) = AclPreset::of(rights) {
        return preset_label(p).to_owned();
    }
    let have = acl::effective(rights);
    if have.is_empty() {
        return t!("mailbox-sharing-no-access").to_owned();
    }
    RIGHTS
        .iter()
        .filter(|r| have.contains(r))
        .map(|r| right_label(*r))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The rights an entry would have after `change`.
fn applied(current: &str, change: Option<&str>) -> std::collections::BTreeSet<char> {
    let current = acl::effective(current);
    match change {
        None => Default::default(),
        Some(c) => {
            if let Some(add) = c.strip_prefix('+') {
                let mut out = current;
                out.extend(acl::effective(add));
                out
            } else if let Some(take) = c.strip_prefix('-') {
                let take = acl::effective(take);
                current.into_iter().filter(|r| !take.contains(r)).collect()
            } else {
                acl::effective(c)
            }
        }
    }
}

/// Whether `change` to `entry` (or a new one for `identifier`) would take
/// away the `a` right of `login`, the account's own sign-in: its own entry
/// losing it, or a negative entry for it gaining it.
fn loses_own_admin(
    entry: Option<&AclEntry>,
    identifier: &str,
    change: Option<&str>,
    login: &str,
) -> bool {
    let negative = identifier.starts_with('-');
    let who = identifier.strip_prefix('-').unwrap_or(identifier);
    if login.is_empty() || !who.eq_ignore_ascii_case(login) {
        return false;
    }
    let before = entry.map(|e| e.rights.as_str()).unwrap_or_default();
    let had = acl::effective(before).contains(&'a');
    let has = applied(before, change).contains(&'a');
    if negative { !had && has } else { had && !has }
}

impl MailApp {
    /// Whether one of `id`'s folders can be offered for sharing: a folder
    /// on the server of an IMAP account whose server shares mailboxes, or
    /// of a JMAP account whose server has a directory of people.
    pub(super) fn shares_mailbox(&self, id: &str, mailbox: &Mailbox) -> bool {
        let Some(a) = self.accounts.iter().find(|a| a.id == id) else {
            return false;
        };
        if !self.backend.offers_mailbox_sharing(a) {
            return false;
        }
        match mailbox {
            Mailbox::Standard(f) => !f.is_virtual(),
            Mailbox::Remote(name) => self
                .folders
                .get(id)
                .is_some_and(|fs| fs.iter().any(|f| &f.name == name)),
        }
    }

    pub(super) fn mailbox_sharing_action(
        &mut self,
        action: AclAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            AclAction::Open(id, mailbox) => return self.open_mailbox_sharing(id, mailbox, w, cx),
            AclAction::Reload => self.read_mailbox_sharing(cx),
            AclAction::NewAccess(p) => {
                if let Some(o) = &mut self.mailbox_acl.open {
                    o.access = p;
                }
            }
            AclAction::Add => {
                let typed = Self::value(&self.mailbox_acl.input, cx);
                let Some(o) = &mut self.mailbox_acl.open else {
                    return;
                };
                if o.busy {
                    return;
                }
                let identifier = match acl::identifier(&typed) {
                    Ok(identifier) => identifier,
                    Err(e) => {
                        o.error = Some(format!("{e:#}"));
                        cx.notify();
                        return;
                    }
                };
                let rights = Some(o.access.letters().to_owned());
                self.change_mailbox_sharing(
                    Change {
                        identifier: identifier.clone(),
                        rights,
                    },
                    cx,
                );
                self.sent_typed(&identifier, w, cx);
            }
            AclAction::Set(identifier, p) => {
                let rights = Some(p.letters().to_owned());
                self.change_mailbox_sharing(Change { identifier, rights }, cx);
            }
            AclAction::Remove(identifier) => {
                self.change_mailbox_sharing(
                    Change {
                        identifier,
                        rights: None,
                    },
                    cx,
                );
            }
            AclAction::Expand(identifier) => {
                let Some(o) = &mut self.mailbox_acl.open else {
                    return;
                };
                if o.expanded.as_deref() == Some(identifier.as_str()) {
                    o.expanded = None;
                } else {
                    o.expanded = Some(identifier.clone());
                    if identifier.starts_with('-') {
                        // LISTRIGHTS is about what can be given; rights
                        // taken away are any of them.
                        o.grantable.insert(identifier, None);
                    } else if !o.grantable.contains_key(&identifier) {
                        self.list_grantable(identifier, cx);
                    }
                }
            }
            AclAction::Toggle(identifier, right) => {
                let Some(o) = &self.mailbox_acl.open else {
                    return;
                };
                let Some(entry) = o
                    .acl
                    .iter()
                    .flat_map(|a| &a.entries)
                    .find(|e| e.identifier == identifier)
                else {
                    return;
                };
                let grantable = o.grantable.get(&identifier).cloned().flatten();
                // A right the server says it always has, or can't be
                // given, isn't sent.
                if grantable
                    .as_ref()
                    .is_some_and(|g| g.always(right) || !g.offers(right))
                {
                    return;
                }
                let group = grantable.map_or_else(|| right.to_string(), |g| g.group_of(right));
                let sign = if acl::effective(&entry.rights).contains(&right) {
                    '-'
                } else {
                    '+'
                };
                let rights = Some(format!("{sign}{group}"));
                self.change_mailbox_sharing(Change { identifier, rights }, cx);
            }
            AclAction::Confirm => {
                if let Some(change) = self
                    .mailbox_acl
                    .open
                    .as_mut()
                    .and_then(|o| o.pending.take())
                {
                    let identifier = change.identifier.clone();
                    self.send_mailbox_sharing(change, cx);
                    self.sent_typed(&identifier, w, cx);
                }
            }
            AclAction::CancelConfirm => {
                if let Some(o) = &mut self.mailbox_acl.open {
                    o.pending = None;
                }
            }
        }
        cx.notify();
    }

    /// Opens the dialog for `id`'s `mailbox`, and reads who shares it.
    fn open_mailbox_sharing(
        &mut self,
        id: String,
        mailbox: Mailbox,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.shares_mailbox(&id, &mailbox) {
            return;
        }
        let label = match &mailbox {
            Mailbox::Standard(f) => f.label().to_owned(),
            Mailbox::Remote(name) => self.folder_label(&id, name),
        };
        self.status.clear();
        self.error = false;
        self.mailbox_acl.open = Some(OpenAcl {
            account: id,
            mailbox,
            label,
            acl: None,
            grantable: HashMap::new(),
            expanded: None,
            access: AclPreset::Read,
            busy: false,
            listing: false,
            error: None,
            pending: None,
            adding: None,
        });
        Self::set(&self.mailbox_acl.input, "", w, cx);
        self.modal = Some(Modal::MailboxSharing);
        self.anim += 1;
        self.read_mailbox_sharing(cx);
        cx.notify();
    }

    /// Clears the name field once what was typed (`identifier`) is being
    /// shared with, keeping it to name them if that fails.
    fn sent_typed(&mut self, identifier: &str, w: &mut Window, cx: &mut Context<Self>) {
        let typed = Self::value(&self.mailbox_acl.input, cx);
        let Some(o) = &mut self.mailbox_acl.open else {
            return;
        };
        if o.busy && o.pending.is_none() && typed.trim() == identifier {
            o.adding = Some(identifier.to_owned());
            Self::set(&self.mailbox_acl.input, "", w, cx);
        }
    }

    /// The open folder's account and folder, while its dialog is up.
    fn mailbox_sharing_target(&self) -> Option<(Account, Mailbox)> {
        if self.modal != Some(Modal::MailboxSharing) {
            return None;
        }
        let o = self.mailbox_acl.open.as_ref()?;
        let a = self.accounts.iter().find(|a| a.id == o.account)?.clone();
        Some((a, o.mailbox.clone()))
    }

    /// Whether an answer for request `serial` is still wanted.
    fn mailbox_sharing_current(&self, serial: u64) -> bool {
        self.mailbox_acl.serial == serial
            && self.modal == Some(Modal::MailboxSharing)
            && self.mailbox_acl.open.is_some()
    }

    /// Reads the open folder's sharing from its server.
    fn read_mailbox_sharing(&mut self, cx: &mut Context<Self>) {
        let Some((a, mailbox)) = self.mailbox_sharing_target() else {
            return;
        };
        let Some(o) = &mut self.mailbox_acl.open else {
            return;
        };
        if o.busy {
            return;
        }
        o.busy = true;
        o.error = None;
        self.mailbox_acl.serial += 1;
        let serial = self.mailbox_acl.serial;
        self.task(
            cx,
            move |b| b.mailbox_acl(&a, &mailbox),
            move |this, result, cx| this.mailbox_sharing_read(serial, result, false, cx),
        );
    }

    /// Changes one identifier's rights, asking first where the change
    /// would take away this sign-in's own right to manage sharing.
    fn change_mailbox_sharing(&mut self, change: Change, cx: &mut Context<Self>) {
        let Some((a, _)) = self.mailbox_sharing_target() else {
            return;
        };
        let Some(o) = &mut self.mailbox_acl.open else {
            return;
        };
        if o.busy {
            return;
        }
        let entry = o
            .acl
            .iter()
            .flat_map(|a| &a.entries)
            .find(|e| e.identifier == change.identifier);
        let mine_admin = o
            .acl
            .as_ref()
            .and_then(|a| a.mine.as_deref())
            .is_none_or(acl::administers);
        if mine_admin
            && loses_own_admin(
                entry,
                &change.identifier,
                change.rights.as_deref(),
                a.login(),
            )
        {
            o.pending = Some(change);
            o.error = None;
            return;
        }
        self.send_mailbox_sharing(change, cx);
    }

    /// Sends a change, then shows the folder's sharing as the server has
    /// it after.
    fn send_mailbox_sharing(&mut self, change: Change, cx: &mut Context<Self>) {
        let Some((a, mailbox)) = self.mailbox_sharing_target() else {
            return;
        };
        let Some(o) = &mut self.mailbox_acl.open else {
            return;
        };
        if o.busy {
            return;
        }
        o.busy = true;
        o.error = None;
        o.pending = None;
        self.mailbox_acl.serial += 1;
        let serial = self.mailbox_acl.serial;
        self.task(
            cx,
            move |b| b.set_mailbox_acl(&a, &mailbox, &change.identifier, change.rights.as_deref()),
            move |this, result, cx| this.mailbox_sharing_read(serial, result, true, cx),
        );
    }

    /// Shows the folder's sharing as read (after a change, `changed`).
    fn mailbox_sharing_read(
        &mut self,
        serial: u64,
        result: Result<MailboxAcl>,
        changed: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.mailbox_sharing_current(serial) {
            return;
        }
        let Some(o) = &mut self.mailbox_acl.open else {
            return;
        };
        o.busy = false;
        let adding = o.adding.take();
        match result {
            Ok(read) => {
                // An entry gone (or no longer to be seen) folds up.
                if o.expanded
                    .as_ref()
                    .is_some_and(|x| !read.entries.iter().any(|e| &e.identifier == x))
                {
                    o.expanded = None;
                }
                o.acl = Some(read);
                if changed {
                    self.notice(t!("mailbox-sharing-changed"), false, cx);
                }
            }
            Err(e) => {
                o.error = Some(match adding {
                    Some(name) => t!(
                        "mailbox-sharing-couldnt-share",
                        name = name,
                        e = format!("{e:#}")
                    ),
                    None => format!("{e:#}"),
                })
            }
        }
        cx.notify();
    }

    /// Asks the server what `identifier` can be given in the open folder.
    fn list_grantable(&mut self, identifier: String, cx: &mut Context<Self>) {
        let Some((a, mailbox)) = self.mailbox_sharing_target() else {
            return;
        };
        let Some(o) = &mut self.mailbox_acl.open else {
            return;
        };
        if o.listing {
            return;
        }
        o.listing = true;
        let (account, folder) = (o.account.clone(), o.mailbox.clone());
        let who = identifier.clone();
        self.task(
            cx,
            move |b| b.mailbox_listrights(&a, &mailbox, &who),
            move |this, result, cx| {
                let Some(o) = this
                    .mailbox_acl
                    .open
                    .as_mut()
                    .filter(|o| o.account == account && o.mailbox == folder)
                else {
                    return;
                };
                o.listing = false;
                match result {
                    Ok(g) => {
                        o.grantable.insert(identifier, g);
                    }
                    // Every right offered; the server has its say when one
                    // is changed.
                    Err(e) => {
                        o.grantable.insert(identifier, None);
                        o.error = Some(format!("{e:#}"));
                    }
                }
                cx.notify();
            },
        );
    }

    /// The dialog's body.
    pub(super) fn mailbox_sharing_modal(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some(o) = &self.mailbox_acl.open else {
            return div().into_any_element();
        };
        let a = self.accounts.iter().find(|a| a.id == o.account);
        let email = a.map(|a| a.email.clone()).unwrap_or_default();
        let login = a.map(|a| a.login().to_owned()).unwrap_or_default();
        let note = |id: &'static str, text: String| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .text_size(c.ts(12.))
                .line_height(relative(1.4))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut body = div()
            .id("mailbox-sharing")
            .debug_selector(|| "mailbox-sharing".into())
            .role(Role::Group)
            .aria_label(t!("mailbox-sharing-title"))
            .flex()
            .flex_col()
            .gap_3()
            .child(note(
                "mailbox-sharing-explained",
                t!(
                    "mailbox-sharing-explained",
                    folder = o.label.clone(),
                    email = email
                ),
            ));
        match &o.acl {
            None if o.busy => {
                body = body.child(note(
                    "mailbox-sharing-reading",
                    t!("mailbox-sharing-reading").into(),
                ))
            }
            None => {}
            Some(read) if !read.administers => {
                body = body.child(note(
                    "mailbox-sharing-not-yours",
                    t!("mailbox-sharing-not-yours").into(),
                ));
                if let Some(mine) = &read.mine {
                    body = body.child(note(
                        "mailbox-sharing-yours",
                        t!("mailbox-sharing-your-access", access = rights_summary(mine)),
                    ));
                }
            }
            Some(read) => {
                if read.entries.is_empty() {
                    body = body.child(note(
                        "mailbox-sharing-empty",
                        t!("mailbox-sharing-not-shared").into(),
                    ));
                }
                for (i, entry) in read.entries.iter().enumerate() {
                    body = body.child(self.acl_entry_row(i, entry, o, &login, cx));
                }
                if read.truncated {
                    body = body.child(note(
                        "mailbox-sharing-truncated",
                        t!("mailbox-sharing-truncated", count = read.entries.len()),
                    ));
                }
                body = body.child(self.acl_add_row(o, cx));
            }
        }
        if let Some(change) = &o.pending {
            body = body.child(
                div()
                    .id("mailbox-sharing-confirm")
                    .debug_selector(|| "mailbox-sharing-confirm".into())
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_3()
                    .rounded(px(radius_md()))
                    .border_1()
                    .border_color(rgb(c.warning))
                    .child(div().text_size(c.ts(12.)).line_height(relative(1.4)).child(
                        if change.rights.is_none() {
                            t!("mailbox-sharing-confirm-remove-self")
                        } else {
                            t!("mailbox-sharing-confirm-lose-admin")
                        },
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_2()
                            .child(div().flex_1())
                            .child(self.button(
                                "mailbox-sharing-confirm-cancel",
                                t!("ui-cancel"),
                                "",
                                Action::MailboxSharing(AclAction::CancelConfirm),
                                false,
                                cx,
                            ))
                            .child(self.danger_button(
                                "mailbox-sharing-confirm-ok",
                                t!("mailbox-sharing-change-anyway"),
                                "",
                                Action::MailboxSharing(AclAction::Confirm),
                                cx,
                            )),
                    ),
            );
        }
        if let Some(e) = &o.error {
            body = body.child(
                div()
                    .id("mailbox-sharing-error")
                    .debug_selector(|| "mailbox-sharing-error".into())
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(e.clone()),
            );
        }
        body.when(o.busy, |d| d.opacity(0.7)).into_any_element()
    }

    /// One entry of the list: who, their access, and its buttons; with its
    /// rights one by one when expanded.
    fn acl_entry_row(
        &self,
        i: usize,
        entry: &AclEntry,
        o: &OpenAcl,
        login: &str,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        // A JMAP principal by their name, not their id.
        let named = o
            .acl
            .as_ref()
            .and_then(|acl| acl.names.get(&entry.identifier));
        let who = if let Some(name) = named {
            name.clone()
        } else if entry.who().eq_ignore_ascii_case(ANYONE) {
            t!("mailbox-sharing-anyone").to_owned()
        } else if !login.is_empty() && entry.who().eq_ignore_ascii_case(login) {
            t!("mailbox-sharing-you", name = entry.who().to_owned())
        } else {
            entry.who().to_owned()
        };
        let caption = if entry.negative() {
            t!(
                "mailbox-sharing-denied",
                access = rights_summary(&entry.rights)
            )
        } else {
            rights_summary(&entry.rights)
        };
        let expanded = o.expanded.as_deref() == Some(entry.identifier.as_str());
        let current = AclPreset::of(&entry.rights);
        let mut row = div()
            .id(SharedString::from(format!("acl-entry-{i}")))
            .debug_selector(move || format!("acl-entry-{i}"))
            .flex()
            .flex_col()
            .gap_2()
            .pb_2()
            .border_b_1()
            .border_color(rgb(c.border))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(140.))
                            .flex()
                            .flex_col()
                            .child(div().text_size(c.ts(13.)).truncate().child(who))
                            .child(
                                div()
                                    .text_size(c.ts(11.5))
                                    .text_color(rgb(if entry.negative() {
                                        c.warning
                                    } else {
                                        c.muted
                                    }))
                                    .child(caption),
                            ),
                    )
                    .child(self.button(
                        SharedString::from(format!("acl-rights-{i}")),
                        if expanded {
                            t!("mailbox-sharing-hide-rights")
                        } else {
                            t!("mailbox-sharing-rights")
                        },
                        "",
                        Action::MailboxSharing(AclAction::Expand(entry.identifier.clone())),
                        false,
                        cx,
                    ))
                    .child(
                        self.button(
                            SharedString::from(format!("acl-remove-{i}")),
                            t!("mailbox-sharing-stop"),
                            "close",
                            Action::MailboxSharing(AclAction::Remove(entry.identifier.clone())),
                            false,
                            cx,
                        )
                        .text_color(rgb(c.danger)),
                    ),
            );
        // Levels of access are for what's given; a negative entry's rights
        // are changed one by one.
        if !entry.negative() {
            row = row.child(
                self.segmented(
                    &format!("acl-access-{i}"),
                    AclPreset::ALL
                        .iter()
                        .map(|p| {
                            (
                                preset_label(*p).to_owned(),
                                Action::MailboxSharing(AclAction::Set(
                                    entry.identifier.clone(),
                                    *p,
                                )),
                                current == Some(*p),
                            )
                        })
                        .collect(),
                    cx,
                ),
            );
        }
        if expanded {
            row = row.child(self.acl_rights_editor(i, entry, o, cx));
        }
        row
    }

    /// An entry's rights one by one, each a chip that gives or takes it
    /// away; those the server says it always has, or can't be given, are
    /// shown but not offered.
    fn acl_rights_editor(
        &self,
        i: usize,
        entry: &AclEntry,
        o: &OpenAcl,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let have = acl::effective(&entry.rights);
        let grantable = o.grantable.get(&entry.identifier).and_then(Option::as_ref);
        let asked = o.grantable.contains_key(&entry.identifier);
        let mut chips = div()
            .id(SharedString::from(format!("acl-letters-{i}")))
            .flex()
            .flex_wrap()
            .gap_1();
        for r in RIGHTS {
            let on = have.contains(&r);
            let always = grantable.is_some_and(|g| g.always(r));
            let offered = !asked || grantable.is_none_or(|g| g.offers(r));
            let enabled = offered && !always && !o.busy;
            let selector = format!("acl-right-{i}-{r}");
            let label = right_label(r);
            let identifier = entry.identifier.clone();
            chips = chips.child(
                div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector)
                    .role(Role::CheckBox)
                    .aria_label(label)
                    .aria_toggled(if on { Toggled::True } else { Toggled::False })
                    .px_2()
                    .py(px(3.))
                    .rounded(px(radius_sm()))
                    .border_1()
                    .text_size(c.ts(11.5))
                    .when(on, |d| {
                        d.bg(rgb(c.accent))
                            .border_color(rgb(c.accent))
                            .text_color(rgb(c.on_accent))
                    })
                    .when(!on, |d| {
                        d.border_color(rgb(c.border)).text_color(rgb(c.muted))
                    })
                    .when(!enabled, |d| d.opacity(0.5))
                    .when(enabled, |d| {
                        d.cursor_pointer()
                            .focusable()
                            .tab_stop(true)
                            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.handle(
                                    Action::MailboxSharing(AclAction::Toggle(
                                        identifier.clone(),
                                        r,
                                    )),
                                    w,
                                    cx,
                                )
                            }))
                    })
                    .child(label),
            );
        }
        div()
            .id(SharedString::from(format!("acl-editor-{i}")))
            .flex()
            .flex_col()
            .gap_1()
            .child(chips)
            .when(o.listing && !asked, |d| {
                d.child(
                    div()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.muted))
                        .child(t!("mailbox-sharing-asking")),
                )
            })
            .when(grantable.is_some_and(|g| !g.required.is_empty()), |d| {
                d.child(
                    div()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.muted))
                        .child(t!(
                            "mailbox-sharing-always",
                            access = rights_summary(
                                &grantable.map(|g| g.required.clone()).unwrap_or_default()
                            )
                        )),
                )
            })
    }

    /// Sharing with someone new: their name, their access, and Share.
    fn acl_add_row(&self, o: &OpenAcl, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let typed = Self::value(&self.mailbox_acl.input, cx);
        // A JMAP server shares with people in its directory, found here
        // by name or address.
        let directory = self
            .accounts
            .iter()
            .any(|a| a.id == o.account && a.provider == crate::manage::model::Provider::Jmap);
        let anyone = !directory && typed.trim().eq_ignore_ascii_case(ANYONE);
        div()
            .id("acl-add")
            .debug_selector(|| "acl-add".into())
            .flex()
            .flex_col()
            .gap_2()
            .pt_1()
            .child(
                div()
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!("mailbox-sharing-share-with")),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("acl-who")
                            .debug_selector(|| "acl-who".into())
                            .flex_1()
                            .min_w(px(180.))
                            .child(field(Input::new(&self.mailbox_acl.input), c, o.busy)),
                    )
                    .child(self.button(
                        "acl-share",
                        t!("mailbox-sharing-share"),
                        "plus",
                        Action::MailboxSharing(AclAction::Add),
                        true,
                        cx,
                    )),
            )
            .child(
                self.segmented(
                    "acl-new-access",
                    AclPreset::ALL
                        .iter()
                        .map(|p| {
                            (
                                preset_label(*p).to_owned(),
                                Action::MailboxSharing(AclAction::NewAccess(*p)),
                                o.access == *p,
                            )
                        })
                        .collect(),
                    cx,
                ),
            )
            .child(
                div()
                    .id("acl-who-hint")
                    .text_size(c.ts(11.5))
                    .line_height(relative(1.4))
                    .text_color(rgb(if anyone { c.warning } else { c.muted }))
                    .child(if anyone {
                        t!("mailbox-sharing-anyone-warning")
                    } else if directory {
                        t!("mailbox-sharing-who-hint-directory")
                    } else {
                        t!("mailbox-sharing-who-hint")
                    }),
            )
    }

    /// The dialog's footer: reading it again, and Done.
    pub(super) fn mailbox_sharing_footer(&self, footer: Div, cx: &Context<Self>) -> Div {
        let busy = self.mailbox_acl.open.as_ref().is_some_and(|o| o.busy);
        footer
            .child(
                self.button(
                    "mailbox-sharing-reload",
                    t!("mailbox-sharing-reload"),
                    "refresh",
                    Action::MailboxSharing(AclAction::Reload),
                    false,
                    cx,
                )
                .when(busy, |d| d.opacity(0.7)),
            )
            .child(div().flex_1())
            .child(self.button(
                "mailbox-sharing-done",
                t!("mailbox-sharing-done"),
                "",
                Action::Close,
                true,
                cx,
            ))
    }

    /// The name field's Enter shares with who's typed; typing redraws the
    /// hint under it.
    pub(super) fn mailbox_sharing_input_event(
        &mut self,
        event: &InputEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::PressEnter { .. } => {
                self.handle(Action::MailboxSharing(AclAction::Add), w, cx)
            }
            InputEvent::Change => cx.notify(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, store};
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn rights_read_in_words() {
        assert_eq!(rights_summary("lrs"), t!("mailbox-sharing-read"));
        assert_eq!(
            rights_summary("lrwstipekxacd"),
            t!("mailbox-sharing-manage")
        );
        assert_eq!(rights_summary(""), t!("mailbox-sharing-no-access"));
        assert_eq!(
            rights_summary("lr"),
            format!(
                "{}, {}",
                t!("mailbox-sharing-right-lookup"),
                t!("mailbox-sharing-right-read")
            )
        );
    }

    #[test]
    fn taking_away_ones_own_sharing_is_noticed() {
        let me = AclEntry {
            identifier: "Ana@Example.org".into(),
            rights: "lrswipkxtea".into(),
        };
        let login = "ana@example.org";
        // Losing `a` from one's own entry, in each way.
        assert!(loses_own_admin(Some(&me), &me.identifier, None, login));
        assert!(loses_own_admin(
            Some(&me),
            &me.identifier,
            Some("lrs"),
            login
        ));
        assert!(loses_own_admin(
            Some(&me),
            &me.identifier,
            Some("-a"),
            login
        ));
        // Keeping it.
        assert!(!loses_own_admin(
            Some(&me),
            &me.identifier,
            Some("-w"),
            login
        ));
        assert!(!loses_own_admin(
            Some(&me),
            &me.identifier,
            Some("lrsa"),
            login
        ));
        // Someone else's entry.
        let bo = AclEntry {
            identifier: "bo".into(),
            rights: "lrswipkxtea".into(),
        };
        assert!(!loses_own_admin(Some(&bo), "bo", None, login));
        // A negative entry for oneself that comes to deny `a`.
        assert!(loses_own_admin(None, "-ana@example.org", Some("a"), login));
        assert!(!loses_own_admin(None, "-ana@example.org", Some("w"), login));
        // Without an `a` to begin with, nothing is lost.
        let reader = AclEntry {
            identifier: login.into(),
            rights: "lr".into(),
        };
        assert!(!loses_own_admin(Some(&reader), login, None, login));
        assert_eq!(applied("lrs", Some("+wi")).len(), 5);
        assert_eq!(applied("lrs", Some("-s")).len(), 2);
    }

    /// The window with an IMAP account whose server shares mailboxes, out
    /// of reach (nothing listens on its port, so what's sent fails at
    /// once), signed in without the keychain.
    fn shared_folder(
        cx: &mut gpui::TestAppContext,
    ) -> (Entity<MailApp>, &mut gpui::VisualTestContext, String) {
        let store = store();
        let mut a = Account::new(Provider::Imap);
        a.email = "ana@example.org".into();
        a.incoming_host = "127.0.0.1".into();
        a.incoming_port = 9;
        store.save_account(&a).unwrap();
        store
            .set_preference(&format!("imap_acl:{}", a.id), "1")
            .unwrap();
        let mut backend = Backend::new(store);
        backend.set_test_secret(crate::manage::model::Secret {
            password: "secret".into(),
            ..Default::default()
        });
        let backend = Arc::new(backend);
        cx.executor().allow_parking();
        cx.update(gpui_component::init);
        let mut app = None;
        let window = cx.add_window(|w, cx| {
            let view = cx.new(|cx| MailApp::with_backend(backend, w, cx));
            app = Some(view.clone());
            Root::new(view, w, cx)
        });
        let cx = gpui::VisualTestContext::from_window(window.into(), cx).into_mut();
        cx.run_until_parked();
        (app.unwrap(), cx, a.id)
    }

    #[gpui::test]
    fn folders_offer_sharing_where_the_server_shares(cx: &mut gpui::TestAppContext) {
        let (view, cx, id) = shared_folder(cx);
        let labels = |entries: Vec<Entry>| -> Vec<String> {
            entries
                .into_iter()
                .filter_map(|e| match e {
                    Entry::Item { label, .. } => Some(label.to_string()),
                    Entry::Separator => None,
                })
                .collect()
        };
        let menu = t!("mailbox-sharing-menu").to_owned();
        view.update(cx, |this, _| {
            assert!(this.shares_mailbox(&id, &Mailbox::Standard(Folder::Inbox)));
            assert!(!this.shares_mailbox(&id, &Mailbox::Standard(Folder::Starred)));
            // A folder the account doesn't list isn't offered.
            assert!(!this.shares_mailbox(&id, &Mailbox::Remote("Team".into())));
            assert!(
                labels(this.mailbox_entries(&id, Mailbox::Standard(Folder::Inbox))).contains(&menu)
            );
            assert!(
                !labels(this.mailbox_entries(&id, Mailbox::Standard(Folder::Starred)))
                    .contains(&menu)
            );
            // A server without ACL: not offered.
            this.backend
                .store
                .set_preference(&format!("imap_acl:{id}"), "0")
                .unwrap();
            assert!(!this.shares_mailbox(&id, &Mailbox::Standard(Folder::Inbox)));
            assert!(
                !labels(this.mailbox_entries(&id, Mailbox::Standard(Folder::Inbox)))
                    .contains(&menu)
            );
        });
    }

    #[gpui::test]
    fn the_dialog_lists_who_shares_and_changes_it(cx: &mut gpui::TestAppContext) {
        let (view, cx, id) = shared_folder(cx);
        act(
            &view,
            Action::MailboxSharing(AclAction::Open(
                id.clone(),
                Mailbox::Standard(Folder::Inbox),
            )),
            cx,
        );
        view.update(cx, |this, cx| {
            assert!(this.modal == Some(Modal::MailboxSharing));
            let o = this.mailbox_acl.open.as_mut().unwrap();
            assert_eq!(o.label, Folder::Inbox.label());
            // Read at once: the server is out of reach, which it says.
            assert!(!o.busy);
            assert!(o.acl.is_none());
            assert!(o.error.is_some());
            // What the server would say, put in place of reading it.
            o.busy = false;
            o.error = None;
            o.acl = Some(MailboxAcl {
                mailbox: "INBOX".into(),
                mine: Some("lrswipkxtea".into()),
                administers: true,
                entries: vec![
                    AclEntry {
                        identifier: "ana@example.org".into(),
                        rights: "lrswipkxtea".into(),
                    },
                    AclEntry {
                        identifier: "bo".into(),
                        rights: "lrs".into(),
                    },
                    AclEntry {
                        identifier: "-guest".into(),
                        rights: "w".into(),
                    },
                ],
                truncated: false,
                names: Default::default(),
            });
            o.grantable.insert(
                "bo".into(),
                Some(Grantable {
                    required: "l".into(),
                    groups: vec!["r".into(), "s".into(), "wi".into()],
                }),
            );
            cx.notify();
        });
        frame(cx);
        for part in [
            "mailbox-sharing-explained",
            "acl-entry-0",
            "acl-entry-1",
            "acl-entry-2",
            "acl-access-1-0",
            "acl-remove-1",
            "acl-add",
            "acl-share",
            "acl-new-access-2",
            "mailbox-sharing-done",
            "mailbox-sharing-reload",
        ] {
            assert!(cx.debug_bounds(part).is_some(), "{part}");
        }
        // A negative entry has no levels of access.
        assert!(cx.debug_bounds("acl-access-2-0").is_none());
        // Bo's rights one by one, as the server says they can be given.
        act(
            &view,
            Action::MailboxSharing(AclAction::Expand("bo".into())),
            cx,
        );
        frame(cx);
        assert!(cx.debug_bounds("acl-right-1-l").is_some());
        assert!(cx.debug_bounds("acl-right-1-a").is_some());
        // `l` is always Bo's and `a` can't be given: neither is sent.
        for r in ['l', 'a'] {
            act(
                &view,
                Action::MailboxSharing(AclAction::Toggle("bo".into(), r)),
                cx,
            );
            view.read_with(cx, |this, _| {
                let o = this.mailbox_acl.open.as_ref().unwrap();
                assert!(!o.busy && o.error.is_none(), "{r}")
            });
        }
        // The access new people get.
        act(
            &view,
            Action::MailboxSharing(AclAction::NewAccess(AclPreset::Write)),
            cx,
        );
        view.read_with(cx, |this, _| {
            assert_eq!(
                this.mailbox_acl.open.as_ref().unwrap().access,
                AclPreset::Write
            )
        });
        // A name that can't be sent is said at once.
        view.update_in(cx, |this, w, cx| {
            MailApp::set(&this.mailbox_acl.input, "   ", w, cx);
            this.handle(Action::MailboxSharing(AclAction::Add), w, cx);
            let o = this.mailbox_acl.open.as_ref().unwrap();
            assert!(!o.busy);
            assert_eq!(
                o.error.as_deref(),
                Some(t!("manage-mailbox-acl-name-someone"))
            );
        });
        // Taking away one's own sharing asks first…
        act(
            &view,
            Action::MailboxSharing(AclAction::Set("ana@example.org".into(), AclPreset::Read)),
            cx,
        );
        frame(cx);
        view.read_with(cx, |this, _| {
            let o = this.mailbox_acl.open.as_ref().unwrap();
            assert_eq!(
                o.pending,
                Some(Change {
                    identifier: "ana@example.org".into(),
                    rights: Some("lrs".into())
                })
            );
            assert!(!o.busy);
        });
        assert!(cx.debug_bounds("mailbox-sharing-confirm-ok").is_some());
        // …and can be left as it was.
        act(&view, Action::MailboxSharing(AclAction::CancelConfirm), cx);
        view.read_with(cx, |this, _| {
            assert!(this.mailbox_acl.open.as_ref().unwrap().pending.is_none())
        });
        // Bo's access changed: sent at once (to the server out of reach,
        // which fails, saying so; what was shown stays).
        view.update(cx, |this, _| {
            this.mailbox_acl.open.as_mut().unwrap().error = None
        });
        act(
            &view,
            Action::MailboxSharing(AclAction::Set("bo".into(), AclPreset::Write)),
            cx,
        );
        view.read_with(cx, |this, _| {
            let o = this.mailbox_acl.open.as_ref().unwrap();
            assert!(!o.busy);
            assert!(o.pending.is_none());
            assert!(o.error.is_some());
            assert_eq!(o.acl.as_ref().unwrap().entries.len(), 3);
        });
        // Closing lets the dialog go; a late answer is dropped.
        act(&view, Action::Close, cx);
        view.read_with(cx, |this, _| {
            assert!(this.modal.is_none());
            assert!(this.mailbox_acl.open.is_none());
        });
    }

    #[gpui::test]
    fn without_the_right_to_share_it_says_so(cx: &mut gpui::TestAppContext) {
        let (view, cx, id) = shared_folder(cx);
        act(
            &view,
            Action::MailboxSharing(AclAction::Open(id, Mailbox::Standard(Folder::Inbox))),
            cx,
        );
        view.update(cx, |this, cx| {
            let o = this.mailbox_acl.open.as_mut().unwrap();
            o.busy = false;
            o.error = None;
            o.acl = Some(MailboxAcl {
                mailbox: "INBOX".into(),
                mine: Some("lr".into()),
                administers: false,
                ..Default::default()
            });
            cx.notify();
        });
        frame(cx);
        assert!(cx.debug_bounds("mailbox-sharing-not-yours").is_some());
        assert!(cx.debug_bounds("mailbox-sharing-yours").is_some());
        assert!(cx.debug_bounds("acl-add").is_none());
    }
}
