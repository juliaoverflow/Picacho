//! What JMAP servers add, in Settings: the sending identities the server
//! keeps (renamed, signed or removed there, so every app sees the change),
//! and what became of messages sent over JMAP (each recipient's delivery,
//! as the server knows it).
use super::*;

/// What a check of a JMAP account found: conversations changed, and sent
/// messages whose delivery changed (by Message-ID) with the new state.
type Refreshed = (
    Option<crate::sync::jmap::ThreadChanges>,
    Option<(Vec<String>, String)>,
);

/// A JMAP account's server identities, as last loaded.
#[derive(Clone, Debug, Default)]
pub(super) struct ServerIdentities {
    pub account: String,
    pub list: Vec<crate::sync::jmap::Identity>,
    pub error: Option<String>,
}

/// A server identity open for editing (RFC 8621 §6: its name, Reply-To,
/// Bcc and signatures), with the fields it's edited in: made when it's
/// opened, gone when it closes.
pub(super) struct IdentityEditor {
    pub account: String,
    pub identity: String,
    pub name: Entity<InputState>,
    pub reply_to: Entity<InputState>,
    pub bcc: Entity<InputState>,
    pub text_signature: Entity<TextareaState>,
    pub html_signature: Entity<TextareaState>,
}

impl IdentityEditor {
    fn open(
        account: &str,
        identity: &crate::sync::jmap::Identity,
        w: &mut Window,
        cx: &mut App,
    ) -> Self {
        let listed = |list: &Option<Vec<crate::sync::jmap::Address>>| {
            list.iter()
                .flatten()
                .map(crate::sync::jmap::Address::display)
                .collect::<Vec<_>>()
                .join(", ")
        };
        let name = input(t!("jmap-extras-name"), false, w, cx);
        let reply_to = input(t!("jmap-extras-reply-to"), false, w, cx);
        let bcc = input(t!("jmap-extras-bcc"), false, w, cx);
        let text_signature =
            super::notes_field::notes_area(t!("jmap-extras-signature-as-text"), w, cx);
        let html_signature =
            super::notes_field::notes_area(t!("jmap-extras-signature-as-html"), w, cx);
        MailApp::set(&name, identity.name.clone(), w, cx);
        MailApp::set(&reply_to, listed(&identity.reply_to), w, cx);
        MailApp::set(&bcc, listed(&identity.bcc), w, cx);
        MailApp::set(&text_signature, identity.text_signature.clone(), w, cx);
        MailApp::set(&html_signature, identity.html_signature.clone(), w, cx);
        Self {
            account: account.to_owned(),
            identity: identity.id.clone(),
            name,
            reply_to,
            bcc,
            text_signature,
            html_signature,
        }
    }
    /// What the editor holds, as a change of the whole identity; an
    /// address list that can't be read says why.
    fn change(&self, cx: &App) -> anyhow::Result<crate::sync::jmap::IdentityChange> {
        Ok(crate::sync::jmap::IdentityChange {
            name: Some(MailApp::value(&self.name, cx).trim().to_owned()),
            reply_to: Some(identity_addresses(&MailApp::value(&self.reply_to, cx))?),
            bcc: Some(identity_addresses(&MailApp::value(&self.bcc, cx))?),
            text_signature: Some(MailApp::value(&self.text_signature, cx)),
            html_signature: Some(MailApp::value(&self.html_signature, cx)),
        })
    }
    /// Its fields, for the phone's keyboard (`keyboard_fields`): the
    /// address lists take addresses.
    pub(super) fn fields(&self, cx: &App) -> Vec<(FocusHandle, bool)> {
        vec![
            (self.name.read(cx).focus_handle(cx), false),
            (self.reply_to.read(cx).focus_handle(cx), true),
            (self.bcc.read(cx).focus_handle(cx), true),
            (self.text_signature.read(cx).focus_handle(cx), false),
            (self.html_signature.read(cx).focus_handle(cx), false),
        ]
    }
}

/// The most addresses an identity's Reply-To or Bcc is given.
const MOST_IDENTITY_ADDRESSES: usize = 50;

/// Addresses typed for an identity's Reply-To or Bcc ("Name <a@b>, c@d"):
/// (name, address) each; none for an empty field.
fn identity_addresses(text: &str) -> anyhow::Result<Vec<(String, String)>> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    let list = crate::sync::smtp::recipients(text)?;
    anyhow::ensure!(
        list.len() <= MOST_IDENTITY_ADDRESSES,
        t!(
            "jmap-extras-too-many-addresses",
            most = MOST_IDENTITY_ADDRESSES
        )
    );
    Ok(list
        .into_iter()
        .map(|(name, address)| (name.unwrap_or_default(), address))
        .collect())
}

impl MailApp {
    /// Settings → account → Sending: the server's own identities, for JMAP
    /// accounts.
    pub(super) fn server_identities_setting(
        &self,
        a: &Account,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if a.provider != crate::manage::model::Provider::Jmap {
            return None;
        }
        let c = self.colors();
        let loaded = self
            .server_identities
            .as_ref()
            .filter(|s| s.account == a.id);
        let mut list = div().flex().flex_col().gap_2();
        if let Some(s) = loaded {
            for (i, identity) in s.list.iter().enumerate() {
                list = list.child(
                    div()
                        .id(SharedString::from(format!("server-identity-{}-{i}", a.id)))
                        .flex()
                        .items_center()
                        .gap_3()
                        .px_3()
                        .py_2()
                        .rounded(px(radius_md()))
                        .border_1()
                        .border_color(rgb(c.border))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(c.ts(13.))
                                        .truncate()
                                        .child(identity.email.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(c.ts(11.5))
                                        .text_color(rgb(c.muted))
                                        .truncate()
                                        .child(if identity.name.is_empty() {
                                            t!("jmap-extras-no-name").to_owned()
                                        } else {
                                            identity.name.clone()
                                        }),
                                )
                                .children(identity_summary(identity).map(|line| {
                                    div()
                                        .text_size(c.ts(11.5))
                                        .text_color(rgb(c.muted))
                                        .truncate()
                                        .child(line)
                                })),
                        )
                        .child(self.button(
                            SharedString::from(format!("server-identity-name-{}-{i}", a.id)),
                            t!("jmap-extras-use-name-below"),
                            "check",
                            Action::RenameServerIdentity(a.id.clone(), identity.id.clone()),
                            false,
                            cx,
                        ))
                        .child(self.button(
                            SharedString::from(format!("server-identity-edit-{}-{i}", a.id)),
                            t!("jmap-extras-edit"),
                            "compose",
                            Action::EditServerIdentity(a.id.clone(), identity.id.clone()),
                            false,
                            cx,
                        ))
                        .when(identity.may_delete, |d| {
                            d.child(self.button(
                                SharedString::from(format!("server-identity-remove-{}-{i}", a.id)),
                                t!("jmap-extras-remove"),
                                "trash",
                                Action::RemoveServerIdentity(a.id.clone(), identity.id.clone()),
                                false,
                                cx,
                            ))
                        }),
                );
                if let Some(editor) = self
                    .server_identity_editor
                    .as_ref()
                    .filter(|e| e.account == a.id && e.identity == identity.id)
                {
                    list = list.child(self.identity_editor(editor, cx));
                }
            }
        }
        Some(
            div()
                .id(SharedString::from(format!("server-identities-{}", a.id)))
                .flex()
                .flex_col()
                .gap_2()
                .child(self.setting(
                    t!("jmap-extras-addresses-on-the-server"),
                    t!("jmap-extras-the-addresses-your-mail-service-lets"),
                    div().flex().gap_2().child(self.button(
                        SharedString::from(format!("server-identities-load-{}", a.id)),
                        if loaded.is_some() {
                            t!("jmap-extras-read-again")
                        } else {
                            t!("jmap-extras-show")
                        },
                        "refresh",
                        Action::LoadServerIdentities(a.id.clone()),
                        false,
                        cx,
                    )),
                ))
                .child(list)
                .when(loaded.is_some(), |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(div().id("server-identity-field").w(px(240.)).child(field(
                                Input::new(self.collection_name.shown(cx)),
                                c,
                                false,
                            )))
                            .child(self.button(
                                SharedString::from(format!("server-identity-add-{}", a.id)),
                                t!("jmap-extras-add-address"),
                                "plus",
                                Action::AddServerIdentity(a.id.clone()),
                                false,
                                cx,
                            )),
                    )
                })
                .children(loaded.and_then(|s| s.error.clone()).map(|e| {
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(e)
                }))
                .into_any_element(),
        )
    }

    /// The editor of a server identity's name, Reply-To, Bcc and
    /// signatures, below its row.
    fn identity_editor(&self, editor: &IdentityEditor, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let labelled = |label: &'static str, field: AnyElement| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(c.muted))
                        .child(label),
                )
                .child(field)
        };
        div()
            .id("server-identity-editor")
            .debug_selector(|| "server-identity-editor".into())
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .child(labelled(
                t!("jmap-extras-name"),
                field(Input::new(&editor.name), c, false).into_any_element(),
            ))
            .child(labelled(
                t!("jmap-extras-reply-to"),
                field(Input::new(&editor.reply_to), c, false).into_any_element(),
            ))
            .child(labelled(
                t!("jmap-extras-bcc"),
                field(Input::new(&editor.bcc), c, false).into_any_element(),
            ))
            .child(labelled(
                t!("jmap-extras-signature-as-text"),
                textarea_field(Textarea::new(&editor.text_signature), c, false).into_any_element(),
            ))
            .child(labelled(
                t!("jmap-extras-signature-as-html"),
                textarea_field(Textarea::new(&editor.html_signature), c, false).into_any_element(),
            ))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(self.button(
                        "server-identity-save",
                        t!("jmap-extras-save"),
                        "check",
                        Action::SaveServerIdentity,
                        true,
                        cx,
                    ))
                    .child(self.button(
                        "server-identity-close",
                        t!("jmap-extras-cancel"),
                        "close",
                        Action::CloseServerIdentity,
                        false,
                        cx,
                    )),
            )
            .into_any_element()
    }

    /// Settings → Calendar: the addresses a JMAP calendar server knows as
    /// yours in invitations (ParticipantIdentity), to add, name, remove
    /// and choose the default of.
    /// `source` is the calendar source's id (`""` the first).
    pub(super) fn participant_identities_setting(
        &self,
        source: &str,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let people = self.backend.participant_identities(source);
        let mut list = div()
            .id(SharedString::from(format!(
                "participant-identities-{source}"
            )))
            .flex()
            .flex_col()
            .gap_2();
        for (i, p) in people.iter().enumerate() {
            list = list.child(
                div()
                    .id(SharedString::from(format!(
                        "participant-identity-{source}-{i}"
                    )))
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(160.))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(c.ts(13.))
                                    .truncate()
                                    .child(p.address.clone()),
                            )
                            .child(
                                div()
                                    .text_size(c.ts(11.5))
                                    .text_color(rgb(c.muted))
                                    .truncate()
                                    .child(match (p.name.is_empty(), p.is_default) {
                                        (true, true) => t!("jmap-extras-default").to_owned(),
                                        (true, false) => t!("jmap-extras-no-name").to_owned(),
                                        (false, true) => {
                                            t!("jmap-extras-name-default", name = p.name.clone())
                                        }
                                        (false, false) => p.name.clone(),
                                    }),
                            ),
                    )
                    .when(!p.is_default, |d| {
                        d.child(self.button(
                            SharedString::from(format!(
                                "participant-identity-default-{source}-{i}"
                            )),
                            t!("jmap-extras-make-default"),
                            "check",
                            Action::DefaultParticipantIdentity(source.to_owned(), p.id.clone()),
                            false,
                            cx,
                        ))
                    })
                    .child(self.button(
                        SharedString::from(format!("participant-identity-name-{source}-{i}")),
                        t!("jmap-extras-use-name-below"),
                        "compose",
                        Action::RenameParticipantIdentity(source.to_owned(), p.id.clone()),
                        false,
                        cx,
                    ))
                    .child(self.button(
                        SharedString::from(format!("participant-identity-remove-{source}-{i}")),
                        t!("jmap-extras-remove"),
                        "trash",
                        Action::RemoveParticipantIdentity(source.to_owned(), p.id.clone()),
                        false,
                        cx,
                    )),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(self.setting(
                t!("jmap-extras-addresses-for-invitations"),
                t!("jmap-extras-addresses-for-invitations-explained"),
                self.button(
                    SharedString::from(format!("participant-identity-add-{source}")),
                    t!("jmap-extras-add-address-in-field"),
                    "plus",
                    Action::AddParticipantIdentity(source.to_owned()),
                    false,
                    cx,
                ),
            ))
            .child(list)
            .into_any_element()
    }

    /// Handles the server identity actions.
    pub(super) fn server_identity_action(
        &mut self,
        action: Action,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let account_of = |this: &Self, id: &str| this.accounts.iter().find(|a| a.id == id).cloned();
        let typed = self.collection_name.read(cx).value().trim().to_owned();
        match action {
            Action::LoadServerIdentities(id) => {
                let Some(a) = account_of(self, &id) else {
                    return;
                };
                self.load_server_identities(a, cx);
            }
            Action::RenameServerIdentity(id, identity) => {
                let Some(a) = account_of(self, &id) else {
                    return;
                };
                let change = crate::sync::jmap::IdentityChange {
                    name: Some(typed),
                    ..Default::default()
                };
                self.collection_name
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                self.server_identity_job(a, cx, move |b, a| {
                    b.update_jmap_identity(a, &identity, &change)
                });
            }
            Action::RemoveServerIdentity(id, identity) => {
                let Some(a) = account_of(self, &id) else {
                    return;
                };
                self.server_identity_job(a, cx, move |b, a| b.destroy_jmap_identity(a, &identity));
            }
            Action::AddServerIdentity(id) => {
                let Some(a) = account_of(self, &id) else {
                    return;
                };
                let name = a.name.clone();
                self.collection_name
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                self.server_identity_job(a, cx, move |b, a| {
                    b.create_jmap_identity(a, &typed, &name).map(drop)
                });
            }
            Action::EditServerIdentity(id, identity) => {
                let found = self
                    .server_identities
                    .as_ref()
                    .filter(|s| s.account == id)
                    .and_then(|s| s.list.iter().find(|i| i.id == identity))
                    .cloned();
                if let Some(found) = found {
                    self.server_identity_editor = Some(IdentityEditor::open(&id, &found, w, cx));
                }
            }
            Action::CloseServerIdentity => self.server_identity_editor = None,
            Action::SaveServerIdentity => {
                let Some(editor) = &self.server_identity_editor else {
                    return;
                };
                let Some(a) = account_of(self, &editor.account) else {
                    return;
                };
                let identity = editor.identity.clone();
                match editor.change(cx) {
                    Ok(change) => {
                        self.server_identity_editor = None;
                        self.server_identity_job(a, cx, move |b, a| {
                            b.update_jmap_identity(a, &identity, &change)
                        });
                    }
                    Err(e) => {
                        if let Some(s) = self.server_identities.as_mut() {
                            s.error = Some(format!("{e:#}"));
                        }
                    }
                }
            }
            Action::AddParticipantIdentity(source) => {
                let name = self
                    .accounts
                    .iter()
                    .find(|a| a.email.eq_ignore_ascii_case(&typed))
                    .map(|a| a.name.clone())
                    .unwrap_or_default();
                self.collection_name
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                self.participant_identity_job(source, cx, move |s| {
                    crate::sync::jscal::create_participant_identity(s, &name, &typed).map(drop)
                });
            }
            Action::RenameParticipantIdentity(source, id) => {
                self.collection_name
                    .update(w, cx, |i, w, cx| i.set_text("", w, cx));
                self.participant_identity_job(source, cx, move |s| {
                    crate::sync::jscal::rename_participant_identity(s, &id, &typed)
                });
            }
            Action::RemoveParticipantIdentity(source, id) => {
                self.participant_identity_job(source, cx, move |s| {
                    crate::sync::jscal::destroy_participant_identity(s, &id)
                });
            }
            Action::DefaultParticipantIdentity(source, id) => {
                self.participant_identity_job(source, cx, move |s| {
                    crate::sync::jscal::set_calendar_default(s, None, Some(&id))
                });
            }
            _ => {}
        }
        cx.notify();
    }

    /// Brings in the rest of an open message's conversation from its
    /// server (`Backend::server_conversation`: a JMAP server's Thread/get,
    /// an IMAP server's THREADID or Gmail's X-GM-THRID search, Gmail's,
    /// Microsoft's, Exchange's and Tuta's own conversations): messages in other
    /// mailboxes, or not listed yet, so the conversation shows whole. Once
    /// per conversation, until the list is replaced.
    pub(super) fn complete_server_thread(&mut self, m: &Mail, cx: &mut Context<Self>) {
        let thread = m.thread_id().to_owned();
        let Some(a) = self.accounts.iter().find(|a| a.id == m.account).cloned() else {
            return;
        };
        if !crate::manage::backend::server_thread::asks_server(&a, &thread)
            || !self.threads_completed.insert(thread.clone())
        {
            return;
        }
        if a.provider == crate::manage::model::Provider::Jmap {
            self.watch_jmap_threads(&m.account, cx);
        }
        let m = m.clone();
        self.task(
            cx,
            move |b| {
                let found = b.server_conversation(&a, &m)?;
                Ok(b.with_readable_previews(found))
            },
            |this, result: anyhow::Result<Vec<Mail>>, cx| {
                let Ok(found) = result else { return };
                let mut added = false;
                for m in found {
                    if !this.messages.contains(&m.id) {
                        this.thread_extras.insert(m.id.clone());
                        this.messages.push(m.into());
                        added = true;
                    }
                }
                if added {
                    this.list_revision += 1;
                    cx.notify();
                }
            },
        );
    }

    /// The reader's delivery line for a message sent over JMAP from here.
    pub(super) fn delivery_line(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        if m.folder != Folder::Sent {
            return None;
        }
        let a = self.accounts.iter().find(|a| a.id == m.account)?;
        if a.provider != crate::manage::model::Provider::Jmap {
            return self.tracking_line(m, None, cx);
        }
        let c = self.colors();
        Some(match self.deliveries.get(&m.id) {
            Some(text) => div()
                .id("delivery-status")
                .mt_3()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text.clone())
                .into_any_element(),
            None => div()
                .mt_3()
                .flex()
                .child(self.button(
                    "delivery-check",
                    t!("jmap-extras-delivery"),
                    "send",
                    Action::CheckDelivery,
                    false,
                    cx,
                ))
                .into_any_element(),
        })
    }

    /// Whether `m` (or, for a delivery report, the message it names by
    /// `envid`) was sent with tracking; asked once per message, off the
    /// window's thread (it reads the database while drawing otherwise):
    /// not until it's known, then drawn again if it is.
    pub(super) fn is_trackable(&self, m: &Mail, envid: Option<&str>, cx: &Context<Self>) -> bool {
        let key = (m.id.clone(), envid.unwrap_or_default().to_owned());
        if let Some(known) = self.trackable.borrow().get(&key) {
            return known.unwrap_or(false);
        }
        {
            let mut cache = self.trackable.borrow_mut();
            if cache.len() > 2_000 {
                cache.clear();
            }
            // Being asked.
            cache.insert(key.clone(), None);
        }
        let backend = self.backend.clone();
        let (m, envid) = (m.clone(), envid.map(str::to_owned));
        cx.spawn(async move |this, cx| {
            let known = cx
                .background_executor()
                .spawn(async move { backend.trackable(&m, envid.as_deref()) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.trackable.borrow_mut().insert(key, Some(known));
                if known {
                    cx.notify();
                }
            });
        })
        .detach();
        false
    }

    /// A Track Delivery button for a message sent with tracking (RFC
    /// 3885), or what the tracking servers said of it.
    pub(super) fn tracking_line(
        &self,
        m: &Mail,
        envid: Option<&str>,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if !self.is_trackable(m, envid, cx) {
            return None;
        }
        let c = self.colors();
        Some(match self.deliveries.get(&m.id) {
            Some(text) => div()
                .id("tracking-status")
                .debug_selector(|| "tracking-status".into())
                .mt_3()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .whitespace_normal()
                .child(text.clone())
                .into_any_element(),
            None => div()
                .mt_3()
                .flex()
                .child(self.button(
                    "delivery-track",
                    t!("jmap-extras-track-delivery"),
                    "send",
                    Action::TrackDelivery(envid.map(str::to_owned)),
                    false,
                    cx,
                ))
                .into_any_element(),
        })
    }

    /// Asks the tracking servers about the open message (`TrackDelivery`).
    pub(super) fn track_delivery(&mut self, envid: Option<String>, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let id = m.id.clone();
        // Bounded over a long session: only the latest answers are kept.
        if self.deliveries.len() >= 256 {
            self.deliveries.clear();
        }
        self.deliveries.insert(
            id.clone(),
            t!("jmap-extras-asking-the-tracking-servers").into(),
        );
        cx.notify();
        self.task(
            cx,
            move |b| b.track_delivery(&m, envid.as_deref()),
            move |this, result, cx| {
                let text = match result {
                    Ok(found) if found.is_empty() => {
                        t!("jmap-extras-no-tracking-server-knows-of-it").to_owned()
                    }
                    Ok(found) => found
                        .iter()
                        .map(|t| {
                            t!(
                                "jmap-extras-tracked-by",
                                status = t.status.summary(),
                                server = t.server.clone()
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(" "),
                    Err(e) => format!("{e:#}"),
                };
                this.deliveries.insert(id.clone(), text);
                cx.notify();
            },
        );
    }

    pub(super) fn check_delivery(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(a) = self.account_of(&m) else { return };
        let id = m.id.clone();
        if !self.delivery_states.contains_key(&a.id) {
            // Changes are asked from now on, with the mail checks.
            self.delivery_states.insert(a.id.clone(), String::new());
            let account = a.clone();
            let key = a.id.clone();
            self.task(
                cx,
                move |b| b.jmap_delivery_changes(&account, ""),
                move |this, result, _| {
                    if let Ok(Some((_, state))) = result {
                        this.delivery_states.insert(key.clone(), state);
                    }
                },
            );
        }
        self.task(
            cx,
            move |b| b.delivery_of(&a, &m),
            move |this, result, cx| {
                let text = match result {
                    Ok(None) => t!("jmap-extras-the-server-no-longer-says-what").to_owned(),
                    Ok(Some(status)) => {
                        let mut parts: Vec<String> = status
                            .delivery
                            .iter()
                            .map(|(to, delivered, _)| {
                                let what = match delivered.as_str() {
                                    "yes" => t!("jmap-extras-delivered"),
                                    "no" => t!("jmap-extras-not-delivered"),
                                    "queued" => t!("jmap-extras-on-its-way"),
                                    _ => t!("jmap-extras-sent-no-report"),
                                };
                                // RFC 8621 §7: their read receipt said they
                                // displayed it.
                                if status.displayed.iter().any(|d| d.eq_ignore_ascii_case(to)) {
                                    format!("{to}: {what}, {}", t!("jmap-extras-read"))
                                } else {
                                    format!("{to}: {what}")
                                }
                            })
                            .collect();
                        if status.undo == "pending" {
                            parts.insert(0, t!("jmap-extras-waiting-to-be-sent").into());
                        }
                        if parts.is_empty() {
                            t!("jmap-extras-sent").into()
                        } else {
                            parts.join(" · ")
                        }
                    }
                    Err(e) => format!("{e:#}"),
                };
                this.deliveries.insert(id.clone(), text);
                cx.notify();
            },
        );
    }

    /// Whether the open message's attachments can be kept in its JMAP
    /// server's files.
    pub(super) fn keeps_server_files(&self, m: &Mail) -> bool {
        self.accounts
            .iter()
            .find(|a| a.id == m.account)
            .is_some_and(|a| self.backend.jmap_keeps_files(a))
    }

    /// Keeps an attachment of the open message in its JMAP server's files.
    pub(super) fn save_attachment_to_server(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(part) = m.attachments().get(index).map(|x| x.part) else {
            return;
        };
        let Some(a) = self.account_of(&m) else { return };
        self.task(
            cx,
            move |b| b.save_attachment_to_server(&a, &m, part),
            |this, result, cx| match result {
                // Where the server shows files on the web, the link is
                // copied, to share.
                Ok(saved) => match saved.web_url {
                    Some(url) => {
                        cx.write_to_clipboard(ClipboardItem::new_string(url));
                        this.notice(
                            t!("jmap-extras-kept-in-server-files-link", name = saved.name),
                            false,
                            cx,
                        );
                    }
                    None => this.notice(
                        t!("jmap-extras-kept-in-server-files", name = saved.name),
                        false,
                        cx,
                    ),
                },
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    pub(super) fn preview_attachment(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(a) = self.account_of(&m) else { return };
        let Some(part) = m.attachments().get(index).map(|x| x.part) else {
            return;
        };
        let key = (m.id.clone(), index);
        self.task(
            cx,
            move |b| b.preview_attached(&a, &m, part),
            move |this, result, cx| {
                let text = result.unwrap_or_else(|e| format!("{e:#}"));
                let previews = std::rc::Rc::make_mut(&mut this.attached_previews);
                if previews.len() >= super::READER_CACHE {
                    *previews = HashMap::new();
                }
                previews.insert(key.clone(), text);
                cx.notify();
            },
        );
    }

    /// Other JMAP accounts sharing the open message's account's sign-in:
    /// (id, label).
    pub(super) fn jmap_copy_targets(&self) -> Vec<(String, String)> {
        let Some(m) = self.selected_mail() else {
            return Vec::new();
        };
        let Some(from) = self.accounts.iter().find(|a| a.id == m.account) else {
            return Vec::new();
        };
        if from.provider != crate::manage::model::Provider::Jmap {
            return Vec::new();
        }
        let owner = |a: &Account| {
            if a.credentials_of.is_empty() {
                a.id.clone()
            } else {
                a.credentials_of.clone()
            }
        };
        let mine = owner(from);
        self.accounts
            .iter()
            .filter(|a| {
                a.id != from.id
                    && a.provider == crate::manage::model::Provider::Jmap
                    && owner(a) == mine
            })
            .map(|a| {
                (
                    a.id.clone(),
                    if a.name.is_empty() {
                        a.email.clone()
                    } else {
                        a.name.clone()
                    },
                )
            })
            .collect()
    }

    pub(super) fn copy_to_jmap_account(&mut self, to: String, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(from) = self.account_of(&m) else {
            return;
        };
        let Some(target) = self.accounts.iter().find(|a| a.id == to).cloned() else {
            return;
        };
        self.task(
            cx,
            move |b| b.copy_between_jmap(&from, &[m], &target, &Mailbox::Standard(Folder::Inbox)),
            |this, result, cx| match result {
                Ok(n) => this.notice(
                    t!("jmap-extras-copied-to-the-other-accounts-inbox", n = n),
                    false,
                    cx,
                ),
                Err(e) => this.notice(format!("{e:#}"), true, cx),
            },
        );
    }

    /// Once per account and session: notes the server's thread state, and
    /// then with each mail check (`refresh_jmap_threads`) asks which
    /// conversations changed (Thread/changes), so an open conversation
    /// that gained messages elsewhere is completed again.
    fn watch_jmap_threads(&mut self, account: &str, cx: &mut Context<Self>) {
        if self.thread_states.contains_key(account) {
            return;
        }
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        self.thread_states.insert(account.to_owned(), String::new());
        let id = account.to_owned();
        self.task(
            cx,
            move |b| b.jmap_thread_changes(&a, ""),
            move |this, result, _| {
                if let Ok(Some((_, _, state))) = result {
                    this.thread_states.insert(id.clone(), state);
                }
            },
        );
    }
    /// With each mail check: conversations that changed on JMAP servers are
    /// completed again when next opened, and sent messages whose delivery
    /// changed show it afresh.
    pub(super) fn refresh_jmap_threads(&mut self, cx: &mut Context<Self>) {
        for (account, since) in self.thread_states.clone() {
            if since.is_empty() {
                continue;
            }
            let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
                continue;
            };
            let deliveries = self.delivery_states.get(&account).cloned();
            self.task(
                cx,
                move |b| {
                    let threads = b.jmap_thread_changes(&a, &since)?;
                    let delivered = match deliveries.filter(|d| !d.is_empty()) {
                        Some(d) => b.jmap_delivery_changes(&a, &d).ok().flatten(),
                        None => None,
                    };
                    Ok((threads, delivered))
                },
                move |this, result: anyhow::Result<Refreshed>, cx| {
                    let Ok((threads, delivered)) = result else {
                        return;
                    };
                    match threads {
                        Some((changed, gone, state)) => {
                            for t in changed.iter().chain(&gone) {
                                this.threads_completed.remove(&format!("jmap:{t}"));
                            }
                            this.thread_states.insert(account.clone(), state);
                        }
                        // Too much changed to say: everything again.
                        None => {
                            this.threads_completed.clear();
                            this.thread_states.remove(&account);
                        }
                    }
                    if let Some((message_ids, state)) = delivered {
                        let bare = |id: &str| {
                            id.trim()
                                .trim_start_matches('<')
                                .trim_end_matches('>')
                                .to_ascii_lowercase()
                        };
                        let wanted: Vec<String> = message_ids.iter().map(|i| bare(i)).collect();
                        // Of the deliveries shown (a few), those of these
                        // messages.
                        let stale: Vec<String> = this
                            .deliveries
                            .keys()
                            .filter(|id| {
                                this.messages
                                    .find(id)
                                    .is_some_and(|m| wanted.contains(&bare(&m.message_id)))
                            })
                            .cloned()
                            .collect();
                        for id in stale {
                            this.deliveries.remove(&id);
                        }
                        this.delivery_states.insert(account.clone(), state);
                    }
                    cx.notify();
                },
            );
        }
    }

    fn load_server_identities(&mut self, a: Account, cx: &mut Context<Self>) {
        let id = a.id.clone();
        self.task(
            cx,
            move |b| b.jmap_identities(&a),
            move |this, result, cx| {
                this.server_identities = Some(match result {
                    Ok(list) => ServerIdentities {
                        account: id.clone(),
                        list,
                        error: None,
                    },
                    Err(e) => ServerIdentities {
                        account: id.clone(),
                        list: Vec::new(),
                        error: Some(format!("{e:#}")),
                    },
                });
                cx.notify();
            },
        );
    }

    /// Changes the calendar server's participant identities off the
    /// window's thread; what went wrong shows as the calendar's error.
    fn participant_identity_job(
        &mut self,
        source: String,
        cx: &mut Context<Self>,
        work: impl FnOnce(&crate::sync::jmap::Session) -> anyhow::Result<()> + Send + 'static,
    ) {
        self.task(
            cx,
            move |b| b.change_participant_identities(&source, work),
            |this, result, cx| {
                this.calendar_error = result.err().map(|e| format!("{e:#}"));
                cx.notify();
            },
        );
    }

    fn server_identity_job(
        &mut self,
        a: Account,
        cx: &mut Context<Self>,
        job: impl FnOnce(&Backend, &Account) -> anyhow::Result<()> + Send + 'static,
    ) {
        let again = a.clone();
        self.task(
            cx,
            move |b| job(&b, &a),
            move |this, result, cx| {
                match result {
                    Ok(()) => this.load_server_identities(again, cx),
                    Err(e) => {
                        if let Some(s) = this.server_identities.as_mut() {
                            s.error = Some(format!("{e:#}"));
                        }
                    }
                }
                cx.notify();
            },
        );
    }
}

/// What an identity sends with besides its name: its Reply-To, Bcc and
/// whether it signs (one line), where it has any of them.
fn identity_summary(identity: &crate::sync::jmap::Identity) -> Option<String> {
    let listed = |list: &Option<Vec<crate::sync::jmap::Address>>| {
        list.iter()
            .flatten()
            .map(|a| a.email().to_owned())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut parts = Vec::new();
    let reply_to = listed(&identity.reply_to);
    if !reply_to.is_empty() {
        parts.push(t!("jmap-extras-replies-to", list = reply_to));
    }
    let bcc = listed(&identity.bcc);
    if !bcc.is_empty() {
        parts.push(t!("jmap-extras-copies-to", list = bcc));
    }
    if !identity.text_signature.trim().is_empty() || !identity.html_signature.trim().is_empty() {
        parts.push(t!("jmap-extras-signs").to_owned());
    }
    (!parts.is_empty()).then(|| parts.join(" · "))
}
