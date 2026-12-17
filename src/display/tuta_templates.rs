//! Settings → the account → Tuta templates, for a Tuta account: its
//! template groups (the user's own and those shared with them), each
//! group's email templates and knowledge base entries, added, changed and
//! removed at Tuta (`manage/tuta_templates.rs`). The composer offers them
//! for mail from the account.
use super::*;
use crate::manage::backend::tuta_templates::Kept;
use crate::sync::caldav::Share;
use crate::sync::dav::Access;

/// The most groups, and templates or entries a group, listed.
const SHOWN: usize = 200;

/// What the editor below the list is changing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Editing {
    /// A template of group `group`: `id` (`None`: a new one).
    Template {
        account: String,
        group: String,
        id: Option<String>,
    },
    Entry {
        account: String,
        group: String,
        id: Option<String>,
    },
}

impl Editing {
    fn account(&self) -> &str {
        match self {
            Editing::Template { account, .. } | Editing::Entry { account, .. } => account,
        }
    }
}

pub(super) struct TutaTemplatesUi {
    /// Each account's, as last read (or why it couldn't be).
    pub read: HashMap<String, Result<Arc<Kept>, String>>,
    /// Accounts at Tuta now.
    pub busy: HashSet<String>,
    pub editing: Option<Editing>,
    /// The group being renamed: (account, group).
    pub renaming: Option<(String, String)>,
    pub group_name: LazyInput,
    pub title: LazyInput,
    pub tag: LazyInput,
    pub language: LazyInput,
    pub keywords: LazyInput,
    /// A template's text in the language chosen, or an entry's description.
    pub text: Entity<TextareaState>,
    /// The group whose sharing is open: (account, group).
    pub sharing: Option<(String, String)>,
    /// Who each group is shared with, as last read, by (account, group).
    pub shares: HashMap<(String, String), Result<Vec<Share>, String>>,
    /// The address to share the open group with.
    pub invitee: LazyInput,
}

impl TutaTemplatesUi {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            read: HashMap::new(),
            busy: HashSet::new(),
            editing: None,
            renaming: None,
            group_name: LazyInput::new(|| t!("tuta-templates-group-name").to_string(), false),
            title: LazyInput::new(|| t!("tuta-templates-title-field").to_string(), false),
            tag: LazyInput::new(|| t!("tuta-templates-tag").to_string(), false),
            language: LazyInput::new(|| t!("tuta-templates-language").to_string(), false),
            keywords: LazyInput::new(|| t!("tuta-templates-keywords").to_string(), false),
            text: textarea(t!("tuta-templates-text"), window, cx),
            sharing: None,
            shares: HashMap::new(),
            invitee: LazyInput::new(|| t!("tuta-templates-invitee").to_string(), false),
        }
    }
    pub(super) fn inputs(&self) -> [&LazyInput; 6] {
        [
            &self.invitee,
            &self.group_name,
            &self.title,
            &self.tag,
            &self.language,
            &self.keywords,
        ]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum TutaTemplatesAction {
    /// Reads the account's templates (again).
    Load(String),
    /// Makes a group named as typed.
    AddGroup(String),
    /// Opens a group's name for changing, or (`None`) closes it.
    RenameGroup(String, Option<String>),
    SaveGroupName(String),
    /// Deletes a group of the account's own, or leaves one shared with it.
    DeleteGroup(String, String),
    /// Opens the editor on a template or entry, or closes it (`None`).
    Edit(Option<Editing>),
    /// Shows the template being edited in another language: the one typed.
    ShowLanguage,
    /// Saves what the editor holds.
    Save,
    DeleteTemplate(String, String, String),
    DeleteEntry(String, String, String),
    /// Accepts (true) or declines an invitation to someone's group (its id).
    Answer(String, String, bool),
    /// Opens a group's sharing, reading who it's shared with, or (`None`)
    /// closes it.
    Share(String, Option<String>),
    /// Invites the address typed to the open group, with this access.
    Invite(Access),
    /// Changes someone's access to the open group (`None`: stops sharing
    /// with them), by their principal.
    SetAccess(String, Option<Access>),
}

impl MailApp {
    fn tuta_templates_of(&self, account: &str) -> Option<&Arc<Kept>> {
        match self.tuta_templates.read.get(account) {
            Some(Ok(k)) => Some(k),
            _ => None,
        }
    }

    /// Runs `job` at Tuta for the account, keeping what it read back.
    fn tuta_templates_job(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>, Account) -> anyhow::Result<Arc<Kept>> + Send + 'static,
        done: &'static str,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if !self.tuta_templates.busy.insert(a.id.clone()) {
            return;
        }
        let key = a.id.clone();
        self.task(
            cx,
            move |b| job(b, a),
            move |this, result, cx| {
                this.tuta_templates.busy.remove(&key);
                match result {
                    Ok(kept) => {
                        this.tuta_templates.read.insert(key, Ok(kept));
                        if !done.is_empty() {
                            this.notice(done, false, cx);
                        }
                    }
                    Err(e) if !this.tuta_templates.read.contains_key(&key) => {
                        this.tuta_templates.read.insert(key, Err(format!("{e:#}")));
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Reads who group `group` is shared with, after changing `change`'s
    /// principal's access to it (`None` access: stops sharing with them).
    fn tuta_shares_job(
        &mut self,
        id: String,
        group: String,
        change: Option<(String, Option<Access>)>,
        cx: &mut Context<Self>,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        if !self.tuta_templates.busy.insert(a.id.clone()) {
            return;
        }
        let key = (id, group.clone());
        let changing = change.is_some();
        self.task(
            cx,
            move |b| match change {
                Some((principal, access)) => {
                    b.tuta_share_template_group(&a, &group, &principal, access)
                }
                None => b.tuta_template_shares(&a, &group),
            },
            move |this, result, cx| {
                this.tuta_templates.busy.remove(&key.0);
                match result {
                    Ok(shares) => {
                        this.tuta_templates.shares.insert(key, Ok(shares));
                        if changing {
                            this.notice(t!("sharing-sharing-changed"), false, cx);
                        }
                    }
                    Err(e) if changing => this.notice(format!("{e:#}"), true, cx),
                    Err(e) => {
                        this.tuta_templates
                            .shares
                            .insert(key, Err(format!("{e:#}")));
                    }
                }
                cx.notify();
            },
        );
    }

    /// Fills the editor with a template's text in `language`, else its first.
    fn show_template_text(&mut self, language: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(Editing::Template {
            account,
            group,
            id: Some(id),
        }) = self.tuta_templates.editing.clone()
        else {
            return;
        };
        let found = self
            .tuta_templates_of(&account)
            .and_then(|k| k.groups.iter().find(|g| g.group == group))
            .and_then(|g| g.templates.iter().find(|t| t.id == id))
            .cloned();
        let Some(t) = found else { return };
        let wanted = language.trim().to_ascii_lowercase();
        let (code, text) = t
            .contents
            .iter()
            .find(|(c, _)| *c == wanted)
            .or_else(|| t.contents.first().filter(|_| wanted.is_empty()))
            .cloned()
            .unwrap_or((wanted, String::new()));
        Self::set(&self.tuta_templates.language, code, w, cx);
        self.tuta_templates
            .text
            .update(cx, |s, cx| s.set_value(text, w, cx));
    }

    pub(super) fn tuta_templates_action(
        &mut self,
        action: TutaTemplatesAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            TutaTemplatesAction::Load(id) => {
                self.tuta_templates_job(&id, cx, |b, a| b.read_tuta_templates(&a), "")
            }
            TutaTemplatesAction::AddGroup(id) => {
                let name = Self::value(&self.tuta_templates.group_name, cx)
                    .trim()
                    .to_owned();
                if name.is_empty() {
                    self.notice(t!("sync-tuta-template-name-it"), true, cx);
                    return;
                }
                Self::set(&self.tuta_templates.group_name, "", w, cx);
                self.tuta_templates_job(
                    &id,
                    cx,
                    move |b, a| b.tuta_create_template_group(&a, &name),
                    t!("tuta-templates-group-added"),
                );
            }
            TutaTemplatesAction::RenameGroup(id, group) => {
                let name = group
                    .as_ref()
                    .and_then(|g| {
                        self.tuta_templates_of(&id)?
                            .groups
                            .iter()
                            .find(|x| x.group == *g)
                            .map(|x| x.name.clone())
                    })
                    .unwrap_or_default();
                Self::set(&self.tuta_templates.group_name, name, w, cx);
                self.tuta_templates.renaming = group.map(|g| (id, g));
                cx.notify();
            }
            TutaTemplatesAction::SaveGroupName(id) => {
                let Some((_, group)) = self
                    .tuta_templates
                    .renaming
                    .take()
                    .filter(|(account, _)| *account == id)
                else {
                    return;
                };
                let name = Self::value(&self.tuta_templates.group_name, cx)
                    .trim()
                    .to_owned();
                Self::set(&self.tuta_templates.group_name, "", w, cx);
                self.tuta_templates_job(
                    &id,
                    cx,
                    move |b, a| b.tuta_rename_template_group(&a, &group, &name),
                    t!("tuta-templates-group-renamed"),
                );
            }
            TutaTemplatesAction::DeleteGroup(id, group) => self.tuta_templates_job(
                &id,
                cx,
                move |b, a| b.tuta_delete_template_group(&a, &group),
                t!("tuta-templates-group-removed"),
            ),
            TutaTemplatesAction::Edit(editing) => {
                let kept = editing
                    .as_ref()
                    .and_then(|e| self.tuta_templates_of(e.account()).cloned());
                let group_of = |group: &str| {
                    kept.as_ref()
                        .and_then(|k| k.groups.iter().find(|g| g.group == group).cloned())
                };
                let (title, tag, keywords) = match &editing {
                    Some(Editing::Template {
                        group,
                        id: Some(id),
                        ..
                    }) => group_of(group)
                        .and_then(|g| g.templates.into_iter().find(|t| t.id == *id))
                        .map(|t| (t.title, t.tag, String::new()))
                        .unwrap_or_default(),
                    Some(Editing::Entry {
                        group,
                        id: Some(id),
                        ..
                    }) => group_of(group)
                        .and_then(|g| g.entries.into_iter().find(|e| e.id == *id))
                        .map(|e| (e.title, e.description, e.keywords.join(", ")))
                        .unwrap_or_default(),
                    _ => Default::default(),
                };
                let entry = matches!(editing, Some(Editing::Entry { .. }));
                Self::set(&self.tuta_templates.title, title, w, cx);
                Self::set(&self.tuta_templates.keywords, keywords, w, cx);
                // An entry's description goes in the text; its tag field is
                // unused.
                let (tag, text) = if entry {
                    (String::new(), tag)
                } else {
                    (tag, String::new())
                };
                Self::set(&self.tuta_templates.tag, tag, w, cx);
                Self::set(
                    &self.tuta_templates.language,
                    crate::i18n::language().to_ascii_lowercase(),
                    w,
                    cx,
                );
                self.tuta_templates
                    .text
                    .update(cx, |s, cx| s.set_value(text, w, cx));
                self.tuta_templates.editing = editing;
                if !entry {
                    let language = crate::i18n::language().to_ascii_lowercase();
                    let shown = self.tuta_templates.editing.as_ref().and_then(|e| match e {
                        Editing::Template {
                            account,
                            group,
                            id: Some(id),
                        } => self
                            .tuta_templates_of(account)?
                            .groups
                            .iter()
                            .find(|g| g.group == *group)?
                            .templates
                            .iter()
                            .find(|t| t.id == *id)
                            .map(|t| t.contents.iter().any(|(c, _)| *c == language)),
                        _ => None,
                    });
                    match shown {
                        Some(true) => self.show_template_text(&language, w, cx),
                        Some(false) => self.show_template_text("", w, cx),
                        None => {}
                    }
                }
                cx.notify();
            }
            TutaTemplatesAction::ShowLanguage => {
                let language = Self::value(&self.tuta_templates.language, cx);
                self.show_template_text(&language, w, cx);
                cx.notify();
            }
            TutaTemplatesAction::Save => {
                let Some(editing) = self.tuta_templates.editing.clone() else {
                    return;
                };
                let title = Self::value(&self.tuta_templates.title, cx);
                let text = self.tuta_templates.text.read(cx).value().to_string();
                match editing {
                    Editing::Template { account, group, id } => {
                        let tag = Self::value(&self.tuta_templates.tag, cx);
                        let language = Self::value(&self.tuta_templates.language, cx)
                            .trim()
                            .to_ascii_lowercase();
                        // The other languages as they are; this one as
                        // written (left empty: taken out).
                        let mut contents: Vec<(String, String)> = id
                            .as_ref()
                            .and_then(|id| {
                                self.tuta_templates_of(&account)?
                                    .groups
                                    .iter()
                                    .find(|g| g.group == group)?
                                    .templates
                                    .iter()
                                    .find(|t| t.id == *id)
                                    .map(|t| t.contents.clone())
                            })
                            .unwrap_or_default();
                        contents.retain(|(c, _)| *c != language);
                        contents.insert(0, (language, text));
                        if let Err(e) =
                            crate::sync::tuta::templates::checked_template(&title, &tag, &contents)
                        {
                            self.notice(format!("{e:#}"), true, cx);
                            return;
                        }
                        self.tuta_templates.editing = None;
                        self.tuta_templates_job(
                            &account,
                            cx,
                            move |b, a| {
                                b.tuta_save_template(
                                    &a,
                                    &group,
                                    id.as_deref(),
                                    &title,
                                    &tag,
                                    &contents,
                                )
                            },
                            t!("tuta-templates-saved"),
                        );
                    }
                    Editing::Entry { account, group, id } => {
                        let keywords = Self::value(&self.tuta_templates.keywords, cx);
                        let words: Vec<String> = keywords.split(',').map(str::to_owned).collect();
                        if let Err(e) =
                            crate::sync::tuta::templates::checked_entry(&title, &text, &words)
                        {
                            self.notice(format!("{e:#}"), true, cx);
                            return;
                        }
                        self.tuta_templates.editing = None;
                        self.tuta_templates_job(
                            &account,
                            cx,
                            move |b, a| {
                                b.tuta_save_entry(
                                    &a,
                                    &group,
                                    id.as_deref(),
                                    &title,
                                    &text,
                                    &keywords,
                                )
                            },
                            t!("tuta-templates-saved"),
                        );
                    }
                }
                cx.notify();
            }
            TutaTemplatesAction::DeleteTemplate(id, group, template) => self.tuta_templates_job(
                &id,
                cx,
                move |b, a| b.tuta_delete_template(&a, &group, &template),
                t!("tuta-templates-removed"),
            ),
            TutaTemplatesAction::Answer(id, invitation, accept) => self.tuta_templates_job(
                &id,
                cx,
                move |b, a| b.tuta_answer_template_invitation(&a, &invitation, accept),
                if accept {
                    t!("tuta-templates-accepted")
                } else {
                    t!("tuta-calendars-declined")
                },
            ),
            TutaTemplatesAction::Share(id, group) => {
                Self::set(&self.tuta_templates.invitee, "", w, cx);
                self.tuta_templates.sharing = group.clone().map(|g| (id.clone(), g));
                if let Some(group) = group {
                    self.tuta_shares_job(id, group, None, cx);
                }
                cx.notify();
            }
            TutaTemplatesAction::Invite(access) => {
                let Some((id, group)) = self.tuta_templates.sharing.clone() else {
                    return;
                };
                let typed = Self::value(&self.tuta_templates.invitee, cx);
                let Some(address) = crate::sync::dav::plain_address(&typed) else {
                    self.notice(t!("tuta-templates-type-an-address"), true, cx);
                    return;
                };
                Self::set(&self.tuta_templates.invitee, "", w, cx);
                self.tuta_shares_job(id, group, Some((address, Some(access))), cx);
            }
            TutaTemplatesAction::SetAccess(principal, access) => {
                let Some((id, group)) = self.tuta_templates.sharing.clone() else {
                    return;
                };
                self.tuta_shares_job(id, group, Some((principal, access)), cx);
            }
            TutaTemplatesAction::DeleteEntry(id, group, entry) => self.tuta_templates_job(
                &id,
                cx,
                move |b, a| b.tuta_delete_entry(&a, &group, &entry),
                t!("tuta-templates-removed"),
            ),
        }
    }

    /// Who a group is shared with, each with their access to change, and
    /// an address to invite.
    fn tuta_template_sharing(
        &self,
        id: &str,
        group: &str,
        busy: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let act = Action::TutaTemplates;
        let muted = |text: String| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let mut out = div()
            .id(SharedString::from(format!("tuta-tg-sharing-{group}")))
            .flex()
            .flex_col()
            .gap_2()
            .pl_4();
        match self
            .tuta_templates
            .shares
            .get(&(id.to_owned(), group.to_owned()))
        {
            None => out = out.child(muted(t!("sharing-reading").to_owned())),
            Some(Err(e)) => out = out.child(muted(e.clone())),
            Some(Ok(shares)) if shares.is_empty() => {
                out = out.child(muted(t!("sharing-not-shared-with-anyone").to_owned()))
            }
            Some(Ok(shares)) => {
                for (i, share) in shares.iter().take(SHOWN).enumerate() {
                    let mut l = div()
                        .id(SharedString::from(format!("tuta-tg-shared-{i}")))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .text_size(c.ts(12.))
                        .child(div().child(share.name.clone()));
                    for (j, access) in [Access::Read, Access::ReadWrite, Access::Share]
                        .into_iter()
                        .enumerate()
                    {
                        let on = share.access == access;
                        l = l.child(self.button(
                            format!("tuta-tg-shared-{i}-{j}"),
                            super::sharing::access_label(access),
                            if on { "check" } else { "" },
                            act(TutaTemplatesAction::SetAccess(
                                share.principal.clone(),
                                Some(access),
                            )),
                            false,
                            cx,
                        ));
                    }
                    out = out.child(l.child(self.button(
                        format!("tuta-tg-shared-{i}-remove"),
                        t!("sharing-remove"),
                        "trash",
                        act(TutaTemplatesAction::SetAccess(
                            share.principal.clone(),
                            None,
                        )),
                        false,
                        cx,
                    )));
                }
            }
        }
        let mut invite =
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(div().w(px(220.)).child(field(
                    Input::new(self.tuta_templates.invitee.shown(cx)),
                    c,
                    busy,
                )));
        for (j, access) in [Access::Read, Access::ReadWrite, Access::Share]
            .into_iter()
            .enumerate()
        {
            invite = invite.child(self.button(
                format!("tuta-tg-invite-{j}"),
                super::sharing::access_label(access),
                "plus",
                act(TutaTemplatesAction::Invite(access)),
                false,
                cx,
            ));
        }
        out.child(muted(t!("tuta-templates-invite-caption").to_owned()))
            .child(invite)
    }

    pub(super) fn tuta_templates_rows(&self, a: &Account, cx: &Context<Self>) -> Rows {
        if !a.tuta() {
            return Rows::new();
        }
        let c = self.colors();
        let id = a.id.clone();
        let act = Action::TutaTemplates;
        let busy = self.tuta_templates.busy.contains(&id);
        let read = self.tuta_templates.read.get(&id);
        let reload = self
            .button(
                format!("tuta-templates-reload-{id}"),
                if busy {
                    t!("settings-looking")
                } else if read.is_some() {
                    t!("proton-extras-refresh")
                } else {
                    t!("proton-extras-show")
                },
                "refresh",
                act(TutaTemplatesAction::Load(id.clone())),
                false,
                cx,
            )
            .border_1()
            .border_color(rgb(c.border));
        let kept = match read {
            None => {
                return Rows::new().row(self.setting_row(
                    t!("tuta-templates-title"),
                    t!("tuta-templates-caption"),
                    reload,
                ));
            }
            Some(Err(e)) => {
                return Rows::new().row(self.setting_row(t!("tuta-templates-title"), e, reload));
            }
            Some(Ok(k)) => k.clone(),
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
            t!("tuta-templates-title"),
            t!("tuta-templates-caption"),
            reload,
        ));
        if !kept.invitations.is_empty() {
            let mut waiting = div().flex().flex_col().gap_2();
            for (i, inv) in kept.invitations.iter().take(SHOWN).enumerate() {
                waiting = waiting.child(
                    line(format!("tuta-tg-invitation-{i}"))
                        .child(div().font_weight(FontWeight::MEDIUM).child(t!(
                            "tuta-calendars-invitation",
                            name = inv.name.clone(),
                            from = inv.from.clone()
                        )))
                        .child(muted(t!(
                            "tuta-calendars-invitation-access",
                            access = super::sharing::access_label(inv.access)
                        )))
                        .child(self.button(
                            format!("tuta-tg-accept-{i}"),
                            t!("tuta-calendars-accept"),
                            "check",
                            act(TutaTemplatesAction::Answer(
                                id.clone(),
                                inv.id.clone(),
                                true,
                            )),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("tuta-tg-decline-{i}"),
                            t!("tuta-calendars-decline"),
                            "",
                            act(TutaTemplatesAction::Answer(
                                id.clone(),
                                inv.id.clone(),
                                false,
                            )),
                            false,
                            cx,
                        )),
                );
            }
            rows = rows.row(self.setting(
                t!("tuta-templates-invitations"),
                t!("tuta-templates-invitations-caption"),
                waiting,
            ));
        }
        if kept.groups.is_empty() {
            rows = rows.row(muted(t!("tuta-templates-none").to_owned()));
        }
        let renaming = self.tuta_templates.renaming.as_ref();
        for (gi, g) in kept.groups.iter().take(SHOWN).enumerate() {
            let mut heading = line(format!("tuta-tg-{gi}"))
                .child(div().font_weight(FontWeight::MEDIUM).child(g.name.clone()));
            if !g.owned {
                heading = heading.child(muted(
                    if g.writable {
                        t!("tuta-templates-shared")
                    } else {
                        t!("tuta-templates-shared-read-only")
                    }
                    .to_owned(),
                ));
            }
            if g.owned {
                heading = heading.child(self.button(
                    format!("tuta-tg-rename-{gi}"),
                    t!("tuta-templates-rename"),
                    "",
                    act(TutaTemplatesAction::RenameGroup(
                        id.clone(),
                        Some(g.group.clone()),
                    )),
                    false,
                    cx,
                ));
            }
            let sharing = self
                .tuta_templates
                .sharing
                .as_ref()
                .is_some_and(|(acc, grp)| *acc == id && *grp == g.group);
            if g.shares {
                heading = heading.child(self.button(
                    format!("tuta-tg-share-{gi}"),
                    t!("sharing-share"),
                    if sharing { "check" } else { "" },
                    act(TutaTemplatesAction::Share(
                        id.clone(),
                        (!sharing).then(|| g.group.clone()),
                    )),
                    false,
                    cx,
                ));
            }
            heading = heading.child(self.button(
                format!("tuta-tg-delete-{gi}"),
                if g.owned {
                    t!("proton-extras-remove")
                } else {
                    t!("tuta-templates-leave")
                },
                "trash",
                act(TutaTemplatesAction::DeleteGroup(
                    id.clone(),
                    g.group.clone(),
                )),
                false,
                cx,
            ));
            let mut body = div().flex().flex_col().gap_2().child(heading);
            if renaming.is_some_and(|(acc, grp)| *acc == id && *grp == g.group) {
                body = body.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(div().w(px(220.)).child(field(
                            Input::new(self.tuta_templates.group_name.shown(cx)),
                            c,
                            busy,
                        )))
                        .child(self.button(
                            format!("tuta-tg-save-name-{gi}"),
                            t!("server-extras-save"),
                            "check",
                            act(TutaTemplatesAction::SaveGroupName(id.clone())),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("tuta-tg-cancel-name-{gi}"),
                            t!("proton-extras-cancel"),
                            "",
                            act(TutaTemplatesAction::RenameGroup(id.clone(), None)),
                            false,
                            cx,
                        )),
                );
            }
            if sharing && g.shares {
                body = body.child(self.tuta_template_sharing(&id, &g.group, busy, cx));
            }
            for (i, t) in g.templates.iter().take(SHOWN).enumerate() {
                let languages = t
                    .contents
                    .iter()
                    .map(|(code, _)| code.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                let mut l = line(format!("tuta-tg-{gi}-t-{i}"))
                    .child(div().child(t.title.clone()))
                    .child(muted(if t.tag.is_empty() {
                        languages
                    } else {
                        format!("#{} · {languages}", t.tag)
                    }));
                if g.writable {
                    l = l
                        .child(self.button(
                            format!("tuta-tg-{gi}-edit-t-{i}"),
                            t!("proton-extras-edit"),
                            "",
                            act(TutaTemplatesAction::Edit(Some(Editing::Template {
                                account: id.clone(),
                                group: g.group.clone(),
                                id: Some(t.id.clone()),
                            }))),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("tuta-tg-{gi}-remove-t-{i}"),
                            t!("proton-extras-remove"),
                            "trash",
                            act(TutaTemplatesAction::DeleteTemplate(
                                id.clone(),
                                g.group.clone(),
                                t.id.clone(),
                            )),
                            false,
                            cx,
                        ));
                }
                body = body.child(l);
            }
            for (i, e) in g.entries.iter().take(SHOWN).enumerate() {
                let mut l = line(format!("tuta-tg-{gi}-e-{i}"))
                    .child(div().child(e.title.clone()))
                    .child(muted(e.keywords.join(", ")));
                if g.writable {
                    l = l
                        .child(self.button(
                            format!("tuta-tg-{gi}-edit-e-{i}"),
                            t!("proton-extras-edit"),
                            "",
                            act(TutaTemplatesAction::Edit(Some(Editing::Entry {
                                account: id.clone(),
                                group: g.group.clone(),
                                id: Some(e.id.clone()),
                            }))),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("tuta-tg-{gi}-remove-e-{i}"),
                            t!("proton-extras-remove"),
                            "trash",
                            act(TutaTemplatesAction::DeleteEntry(
                                id.clone(),
                                g.group.clone(),
                                e.id.clone(),
                            )),
                            false,
                            cx,
                        ));
                }
                body = body.child(l);
            }
            if g.writable {
                body = body.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_2()
                        .child(self.button(
                            format!("tuta-tg-{gi}-new-t"),
                            t!("tuta-templates-new-template"),
                            "plus",
                            act(TutaTemplatesAction::Edit(Some(Editing::Template {
                                account: id.clone(),
                                group: g.group.clone(),
                                id: None,
                            }))),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            format!("tuta-tg-{gi}-new-e"),
                            t!("tuta-templates-new-entry"),
                            "plus",
                            act(TutaTemplatesAction::Edit(Some(Editing::Entry {
                                account: id.clone(),
                                group: g.group.clone(),
                                id: None,
                            }))),
                            false,
                            cx,
                        )),
                );
            }
            rows = rows.row(body);
        }

        // The editor.
        if let Some(editing) = self
            .tuta_templates
            .editing
            .as_ref()
            .filter(|e| e.account() == id)
        {
            let entry = matches!(editing, Editing::Entry { .. });
            let mut form = div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().w(px(280.)).child(field(
                    Input::new(self.tuta_templates.title.shown(cx)),
                    c,
                    busy,
                )));
            if entry {
                form = form.child(field(
                    Input::new(self.tuta_templates.keywords.shown(cx)),
                    c,
                    busy,
                ));
            } else {
                form = form
                    .child(div().w(px(180.)).child(field(
                        Input::new(self.tuta_templates.tag.shown(cx)),
                        c,
                        busy,
                    )))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(div().w(px(120.)).child(field(
                                Input::new(self.tuta_templates.language.shown(cx)),
                                c,
                                busy,
                            )))
                            .when(
                                matches!(editing, Editing::Template { id: Some(_), .. }),
                                |d| {
                                    d.child(self.button(
                                        format!("tuta-tg-show-language-{id}"),
                                        t!("tuta-templates-show-language"),
                                        "",
                                        act(TutaTemplatesAction::ShowLanguage),
                                        false,
                                        cx,
                                    ))
                                },
                            ),
                    );
            }
            form = form
                .child(div().h(px(140.)).child(
                    textarea_field(Textarea::new(&self.tuta_templates.text), c, busy).h_full(),
                ))
                .child(
                    div()
                        .flex()
                        .gap_2()
                        .child(self.button(
                            format!("tuta-tg-save-{id}"),
                            t!("server-extras-save"),
                            "check",
                            act(TutaTemplatesAction::Save),
                            true,
                            cx,
                        ))
                        .child(self.button(
                            format!("tuta-tg-cancel-{id}"),
                            t!("proton-extras-cancel"),
                            "",
                            act(TutaTemplatesAction::Edit(None)),
                            false,
                            cx,
                        )),
                );
            rows = rows.row(self.setting(
                if entry {
                    t!("tuta-templates-entry-editor")
                } else {
                    t!("tuta-templates-template-editor")
                },
                if entry {
                    t!("tuta-templates-entry-editor-caption")
                } else {
                    t!("tuta-templates-template-editor-caption")
                },
                form,
            ));
        }

        // A new group.
        if self.tuta_templates.renaming.is_none() {
            rows = rows.row(
                self.setting(
                    t!("tuta-templates-new-group"),
                    t!("tuta-templates-new-group-caption"),
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(div().w(px(220.)).child(field(
                            Input::new(self.tuta_templates.group_name.shown(cx)),
                            c,
                            busy,
                        )))
                        .child(self.button(
                            format!("tuta-tg-add-{id}"),
                            t!("tuta-templates-add-group"),
                            "plus",
                            act(TutaTemplatesAction::AddGroup(id.clone())),
                            false,
                            cx,
                        )),
                ),
            );
        }
        rows
    }
}

#[cfg(test)]
#[path = "tuta_templates_tests.rs"]
mod tests;
