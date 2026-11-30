//! What some mail servers add, in an account's Settings and the reader:
//! notes on folders (IMAP METADATA, RFC 5464) and on single messages
//! (ANNOTATE, RFC 5257), the filter run on mail moved to Junk (IMAPSIEVE,
//! RFC 6785), saved searches kept on the server for other apps (FILTERS,
//! RFC 5466), mail waiting at a relay for a domain (ETRN, RFC 1985; ODMR,
//! RFC 2645), and where the account's domain asks for TLS reports
//! (TLS-RPT, RFC 8460). Each shows only where the server offers it.
use super::*;
use crate::manage::model::{Folder, Service};

/// What the reader knows of a message's note.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum NoteState {
    /// Being read, or the server's support being asked.
    Loading,
    /// Read: the note, if it has one.
    Loaded(Option<String>),
    /// The server keeps no notes.
    Unsupported,
}

/// What an account's Settings page has asked its server.
#[derive(Clone, Debug, Default)]
pub(super) struct AccountExtras {
    /// Folders with notes, once shown: (folder, note), or why not.
    pub folder_notes: Option<Result<Vec<(String, String)>, String>>,
    /// The filter run on Junk, once read.
    pub junk_filter: Option<Option<String>>,
    /// Where the domain asks for TLS reports, once checked: the
    /// addresses, none, or why it couldn't be checked.
    pub tls_reports: Option<Result<Option<Vec<String>>, String>>,
    /// Work running for the account.
    pub busy: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ExtraAction {
    /// Lists the account's folders' notes.
    ShowFolderNotes(String),
    /// Saves the filter run on Junk as typed, or removes it.
    SaveJunkFilter(String),
    RemoveJunkFilter(String),
    /// Copies the saved searches to the account's server.
    CopySearches(String),
    /// Keeps the relay domains as typed; asks the relay to send their
    /// mail on (ETRN), or takes it (ODMR).
    SaveRelayDomains(String),
    AskRelay(String),
    TakeRelayed(String),
    /// Looks up where the account's domain asks for TLS reports.
    CheckTlsReports(String),
    /// The open message's note: edit, save as typed, remove, cancel.
    EditNote(String),
    SaveNote,
    RemoveNote,
    CancelNote,
}

/// A note's text as kept: trimmed, none when empty.
fn note_text(text: &str) -> Option<String> {
    let t = text.trim();
    (!t.is_empty()).then(|| t.to_owned())
}

impl MailApp {
    /// After the account's server notes arrived: what its page shows that
    /// needs asking, asked (the filter on Junk).
    pub(super) fn load_server_extras(&mut self, a: &Account, cx: &mut Context<Self>) {
        let offers = self
            .server_notes
            .get(&a.id)
            .is_some_and(|n| n.folder_filters);
        let extras = self.account_extras.entry(a.id.clone()).or_default();
        if !offers || extras.junk_filter.is_some() {
            return;
        }
        extras.junk_filter = Some(None);
        let (account, id) = (a.clone(), a.id.clone());
        self.task(
            cx,
            move |b| b.folder_filter(&account, Folder::Junk),
            move |this, result, cx| {
                if let Ok(found) = result {
                    this.account_extras.entry(id).or_default().junk_filter = Some(found);
                    cx.notify();
                }
            },
        );
    }

    /// Fills the store's record of when senders were first heard from
    /// (for RRVS, RFC 7293) from the mail kept before it was, in the
    /// background, a batch at a time, with pauses for other work.
    pub(super) fn fill_first_heard(&mut self, cx: &mut Context<Self>) {
        let store = self.backend.store.clone();
        cx.spawn(async move |this, cx| {
            loop {
                let store = store.clone();
                let done = cx
                    .background_executor()
                    .spawn(async move { store.fill_first_heard(2_000) })
                    .await;
                let gone = this.update(cx, |this, _| this.retired).unwrap_or(true);
                match done {
                    Ok(n) if n > 0 && !gone => {}
                    Ok(_) => return,
                    Err(e) => {
                        eprintln!(
                            "Picacho: couldn't note when senders were first heard from: {e:#}"
                        );
                        return;
                    }
                }
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(100))
                    .await;
            }
        })
        .detach();
    }

    /// The rows an account's Settings page has for what its servers add.
    pub(super) fn server_extras_rows(&self, a: &Account, cx: &Context<Self>) -> Vec<AnyElement> {
        let c = self.colors();
        let notes = self.server_notes.get(&a.id).cloned().unwrap_or_default();
        let extras = self.account_extras.get(&a.id).cloned().unwrap_or_default();
        let act = |action: ExtraAction| Action::ServerExtras(action);
        let mut rows = Vec::new();
        if notes.folder_notes {
            let caption = match &extras.folder_notes {
                None => t!("server-extras-folder-notes-caption").to_owned(),
                Some(Ok(list)) if list.is_empty() => {
                    t!("server-extras-no-folder-has-a-note").to_owned()
                }
                Some(Ok(_)) => String::new(),
                Some(Err(e)) => e.clone(),
            };
            let mut row = div().flex().flex_col().gap_2().child(self.setting_row(
                t!("server-extras-folder-notes"),
                &caption,
                self.button(
                    format!("folder-notes-{}", a.id),
                    t!("server-extras-show"),
                    "list",
                    act(ExtraAction::ShowFolderNotes(a.id.clone())),
                    false,
                    cx,
                ),
            ));
            if let Some(Ok(list)) = &extras.folder_notes {
                row = row.children(
                    list.iter()
                        .take(200)
                        .enumerate()
                        .map(|(i, (folder, note))| {
                            div()
                                .id(SharedString::from(format!("folder-note-{i}")))
                                .flex()
                                .gap_2()
                                .text_size(c.ts(12.))
                                .child(
                                    div()
                                        .flex_shrink_0()
                                        .font_weight(FontWeight::MEDIUM)
                                        .child(crate::sync::transport::decode_name(folder)),
                                )
                                .child(
                                    div()
                                        .min_w_0()
                                        .text_color(rgb(c.muted))
                                        .whitespace_normal()
                                        .child(note.clone()),
                                )
                        }),
                );
            }
            rows.push(row.into_any_element());
        }
        if notes.folder_filters {
            let caption = match &extras.junk_filter {
                Some(Some(script)) => t!("server-extras-junk-filter-now", script = script.clone()),
                _ => t!("server-extras-junk-filter-caption").to_owned(),
            };
            rows.push(
                self.setting(
                    t!("server-extras-junk-filter"),
                    &caption,
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("junk-filter-name")
                                .debug_selector(|| "junk-filter-name".into())
                                .w(px(200.))
                                .max_w_full()
                                .child(field(Input::new(&self.junk_filter_input), c, extras.busy)),
                        )
                        .child(self.button(
                            format!("junk-filter-save-{}", a.id),
                            t!("server-extras-save"),
                            "check",
                            act(ExtraAction::SaveJunkFilter(a.id.clone())),
                            false,
                            cx,
                        ))
                        .when(matches!(extras.junk_filter, Some(Some(_))), |d| {
                            d.child(self.button(
                                format!("junk-filter-remove-{}", a.id),
                                t!("server-extras-remove"),
                                "close",
                                act(ExtraAction::RemoveJunkFilter(a.id.clone())),
                                false,
                                cx,
                            ))
                        }),
                )
                .into_any_element(),
            );
        }
        if notes.server_searches && self.org.saved_searches.iter().any(|s| !s.scoped()) {
            rows.push(
                self.setting_row(
                    t!("server-extras-saved-searches-on-the-server"),
                    t!("server-extras-saved-searches-caption"),
                    self.button(
                        format!("copy-searches-{}", a.id),
                        t!("server-extras-copy-to-server"),
                        "upload",
                        act(ExtraAction::CopySearches(a.id.clone())),
                        false,
                        cx,
                    ),
                )
                .into_any_element(),
            );
        }
        let (etrn, atrn) = self.backend.relay_offer(&a.id);
        let domains = self.backend.relay_domains(&a.id);
        if etrn || atrn || !domains.is_empty() {
            let caption = if domains.is_empty() {
                t!("server-extras-relay-caption").to_owned()
            } else {
                t!(
                    "server-extras-relay-domains-now",
                    domains = domains.join(", ")
                )
            };
            rows.push(
                self.setting(
                    t!("server-extras-mail-waiting-at-a-relay"),
                    &caption,
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .id("relay-domains")
                                .debug_selector(|| "relay-domains".into())
                                .w(px(220.))
                                .max_w_full()
                                .child(field(
                                    Input::new(&self.relay_domains_input),
                                    c,
                                    extras.busy,
                                )),
                        )
                        .child(self.button(
                            format!("relay-save-{}", a.id),
                            t!("server-extras-save"),
                            "check",
                            act(ExtraAction::SaveRelayDomains(a.id.clone())),
                            false,
                            cx,
                        ))
                        .when(etrn && !domains.is_empty(), |d| {
                            d.child(self.button(
                                format!("relay-ask-{}", a.id),
                                t!("server-extras-ask-to-send-it"),
                                "send",
                                act(ExtraAction::AskRelay(a.id.clone())),
                                false,
                                cx,
                            ))
                        })
                        .when(atrn && a.imap() && !domains.is_empty(), |d| {
                            d.child(self.button(
                                format!("relay-take-{}", a.id),
                                t!("server-extras-take-it-now"),
                                "download",
                                act(ExtraAction::TakeRelayed(a.id.clone())),
                                false,
                                cx,
                            ))
                        }),
                )
                .into_any_element(),
            );
        }
        // Your own domain's: what servers delivering to it are asked.
        if a.service == Service::Other
            && let Some((_, domain)) = a.email.rsplit_once('@')
        {
            let caption = match &extras.tls_reports {
                None => t!("server-extras-tls-reports-caption").to_owned(),
                Some(Ok(Some(to))) => t!("server-extras-tls-reports-go-to", to = to.join(", ")),
                Some(Ok(None)) => t!("server-extras-no-tls-reports", domain = domain.to_owned()),
                Some(Err(e)) => e.clone(),
            };
            rows.push(
                div()
                    .id(SharedString::from(format!("tls-reports-{}", a.id)))
                    .child(self.setting_row(
                        &t!("server-extras-tls-reports-for", domain = domain.to_owned()),
                        &caption,
                        self.button(
                            format!("tls-reports-check-{}", a.id),
                            t!("server-extras-check"),
                            "shield",
                            act(ExtraAction::CheckTlsReports(a.id.clone())),
                            false,
                            cx,
                        ),
                    ))
                    .into_any_element(),
            );
        }
        rows
    }

    /// Reads the open message's note, where its server keeps them: the
    /// server is asked what it offers first, once per account.
    pub(super) fn check_message_note(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if self.message_notes.contains_key(&m.id) {
            return;
        }
        if self.message_notes.len() > 2_000 {
            self.message_notes.clear();
        }
        // Not an IMAP message on the server, its server's offer is known
        // not to include notes, or it can't be asked now.
        let a = self.account_of(m).filter(|a| {
            a.imap()
                && m.uid != 0
                && !m.remote_folder.is_empty()
                && !m.pending
                && !self.account_blocked(&a.id)
                && self.server_notes.get(&a.id).is_none_or(|n| n.message_notes)
        });
        let Some(a) = a else {
            self.message_notes
                .insert(m.id.clone(), NoteState::Unsupported);
            return;
        };
        self.message_notes.insert(m.id.clone(), NoteState::Loading);
        let known = self.server_notes.get(&a.id).cloned();
        let (id, account_id, mail) = (m.id.clone(), a.id.clone(), m.clone());
        self.task(
            cx,
            move |b| {
                let notes = match known {
                    Some(n) => n,
                    None => b.server_notes(&a)?,
                };
                let note = if notes.message_notes {
                    Some(b.message_note(&a, &mail)?)
                } else {
                    None
                };
                Ok((notes, note))
            },
            move |this, result, cx| {
                let state = match result {
                    Ok((notes, note)) => {
                        this.server_notes.entry(account_id).or_insert(notes);
                        match note {
                            Some(n) => NoteState::Loaded(n),
                            None => NoteState::Unsupported,
                        }
                    }
                    // Not read: nothing to show, and the server isn't asked
                    // again for each message (its Settings page asks anew).
                    Err(_) => {
                        this.server_notes.entry(account_id).or_default();
                        NoteState::Unsupported
                    }
                };
                this.message_notes.insert(id, state);
                cx.notify();
            },
        );
    }

    /// The reader's line with the message's note (ANNOTATE), where its
    /// server keeps them.
    pub(super) fn message_note_line(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        let NoteState::Loaded(note) = self.message_notes.get(&m.id)? else {
            return None;
        };
        let c = self.colors();
        let act = |action: ExtraAction| Action::ServerExtras(action);
        if self.note_editing.as_deref() == Some(m.id.as_str()) {
            return Some(
                div()
                    .id("message-note-editor")
                    .mt_3()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("message-note-text")
                            .debug_selector(|| "message-note-text".into())
                            .flex_1()
                            .min_w(px(200.))
                            .child(field(Input::new(&self.message_note_input), c, false)),
                    )
                    .child(self.button(
                        "message-note-save",
                        t!("server-extras-save"),
                        "check",
                        act(ExtraAction::SaveNote),
                        true,
                        cx,
                    ))
                    .when(note.is_some(), |d| {
                        d.child(self.button(
                            "message-note-remove",
                            t!("server-extras-remove"),
                            "trash",
                            act(ExtraAction::RemoveNote),
                            false,
                            cx,
                        ))
                    })
                    .child(self.button(
                        "message-note-cancel",
                        t!("server-extras-cancel"),
                        "",
                        act(ExtraAction::CancelNote),
                        false,
                        cx,
                    ))
                    .into_any_element(),
            );
        }
        Some(match note {
            Some(text) => div()
                .id("message-note")
                .debug_selector(|| "message-note".into())
                .mt_3()
                .px_3()
                .py_2()
                .rounded(px(radius_sm()))
                .bg(rgb(c.raised))
                .flex()
                .items_start()
                .gap_2()
                .text_size(c.ts(12.))
                .child(icon_el("text", 13., c.muted))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .whitespace_normal()
                        .child(text.clone()),
                )
                .child(self.button(
                    "message-note-edit",
                    t!("server-extras-edit"),
                    "",
                    act(ExtraAction::EditNote(m.id.clone())),
                    false,
                    cx,
                ))
                .into_any_element(),
            None => div()
                .mt_3()
                .flex()
                .child(self.button(
                    "message-note-add",
                    t!("server-extras-add-note"),
                    "text",
                    act(ExtraAction::EditNote(m.id.clone())),
                    false,
                    cx,
                ))
                .into_any_element(),
        })
    }

    /// Runs `job` for account `id`, marked busy meanwhile; `done` with its
    /// result, an error as a notice.
    fn extras_job<T: Send + 'static>(
        &mut self,
        id: &str,
        cx: &mut Context<Self>,
        job: impl FnOnce(Arc<Backend>, Account) -> anyhow::Result<T> + Send + 'static,
        done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
            return;
        };
        let extras = self.account_extras.entry(a.id.clone()).or_default();
        if extras.busy {
            return;
        }
        extras.busy = true;
        let id = a.id.clone();
        self.task(
            cx,
            move |b| job(b, a),
            move |this, result, cx| {
                this.account_extras.entry(id).or_default().busy = false;
                match result {
                    Ok(v) => done(this, v, cx),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Handles what the servers add.
    pub(super) fn server_extra_action(
        &mut self,
        action: ExtraAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action.clone() {
            ExtraAction::ShowFolderNotes(id) => {
                let key = id.clone();
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| b.folder_comments(&a),
                    move |this, result, cx| {
                        this.account_extras.entry(key).or_default().folder_notes =
                            Some(result.map_err(|e| format!("{e:#}")));
                        cx.notify();
                    },
                );
            }
            ExtraAction::SaveJunkFilter(id) | ExtraAction::RemoveJunkFilter(id) => {
                let script = match &action {
                    ExtraAction::SaveJunkFilter(_) => {
                        let typed = Self::value(&self.junk_filter_input, cx).trim().to_owned();
                        if typed.is_empty() {
                            self.notice(t!("server-extras-write-the-filters-name"), true, cx);
                            return;
                        }
                        Some(typed)
                    }
                    _ => None,
                };
                Self::set(&self.junk_filter_input, "", w, cx);
                let key = id.clone();
                self.extras_job(
                    &id,
                    cx,
                    {
                        let script = script.clone();
                        move |b, a| b.set_folder_filter(&a, Folder::Junk, script.as_deref())
                    },
                    move |this, (), cx| {
                        this.account_extras.entry(key).or_default().junk_filter =
                            Some(script.clone());
                        this.notice(
                            if script.is_some() {
                                t!("server-extras-junk-filter-saved")
                            } else {
                                t!("server-extras-junk-filter-removed")
                            },
                            false,
                            cx,
                        );
                    },
                );
            }
            ExtraAction::CopySearches(id) => {
                // A virtual folder's folders are this device's to know: a
                // server's search would look in every one of its folders.
                let searches: Vec<_> = self
                    .org
                    .saved_searches
                    .iter()
                    .filter(|s| !s.scoped() && !s.query.is_empty())
                    .cloned()
                    .collect();
                self.extras_job(
                    &id,
                    cx,
                    move |b, a| {
                        let mut kept = 0;
                        for s in &searches {
                            // A name the server can take: words joined.
                            let name: String = s
                                .name
                                .split(|c: char| {
                                    c.is_whitespace() || "/\"*%".contains(c) || c.is_control()
                                })
                                .filter(|w| !w.is_empty())
                                .collect::<Vec<_>>()
                                .join("-");
                            if !name.is_empty()
                                && b.save_server_search(&a, &name, Some(&s.query))?
                            {
                                kept += 1;
                            }
                        }
                        Ok(kept)
                    },
                    |this, kept: usize, cx| {
                        this.notice(t!("server-extras-copied-searches", n = kept), false, cx);
                    },
                );
            }
            ExtraAction::SaveRelayDomains(id) => {
                let domains: Vec<String> = Self::value(&self.relay_domains_input, cx)
                    .split([',', ' ', ';'])
                    .map(|d| d.trim().trim_end_matches('.').to_ascii_lowercase())
                    .filter(|d| !d.is_empty())
                    .collect();
                match self.backend.set_relay_domains(&id, &domains) {
                    Ok(()) => {
                        Self::set(&self.relay_domains_input, "", w, cx);
                        self.notice(t!("server-extras-relay-domains-saved"), false, cx);
                    }
                    Err(e) => self.notice(format!("{e:#}"), true, cx),
                }
            }
            ExtraAction::AskRelay(id) => {
                let domains = self.backend.relay_domains(&id);
                self.extras_job(
                    &id,
                    cx,
                    move |b, a| {
                        for d in &domains {
                            b.request_queue_run(&a, d)?;
                        }
                        Ok(())
                    },
                    |this, (), cx| {
                        this.notice(t!("server-extras-the-relay-is-sending-it"), false, cx);
                    },
                );
            }
            ExtraAction::TakeRelayed(id) => {
                let domains = self.backend.relay_domains(&id);
                self.extras_job(
                    &id,
                    cx,
                    move |b, a| b.retrieve_relayed(&a, &domains),
                    |this, n: usize, cx| {
                        this.notice(t!("server-extras-took-relayed-mail", n = n), false, cx);
                    },
                );
            }
            ExtraAction::CheckTlsReports(id) => {
                let key = id.clone();
                let Some(a) = self.accounts.iter().find(|a| a.id == id).cloned() else {
                    return;
                };
                self.task(
                    cx,
                    move |b| b.tls_reporting(&a),
                    move |this, result, cx| {
                        this.account_extras.entry(key).or_default().tls_reports =
                            Some(result.map_err(|e| format!("{e:#}")));
                        cx.notify();
                    },
                );
            }
            ExtraAction::EditNote(id) => {
                let text = match self.message_notes.get(&id) {
                    Some(NoteState::Loaded(n)) => n.clone().unwrap_or_default(),
                    _ => return,
                };
                Self::set(&self.message_note_input, text, w, cx);
                self.note_editing = Some(id);
            }
            ExtraAction::CancelNote => self.note_editing = None,
            ExtraAction::SaveNote | ExtraAction::RemoveNote => {
                let Some(id) = self.note_editing.take() else {
                    return;
                };
                let Some(m) = self.messages.iter().find(|m| m.id == id).cloned() else {
                    return;
                };
                let Some(a) = self.account_of(&m) else {
                    return;
                };
                let note = match action {
                    ExtraAction::SaveNote => note_text(&Self::value(&self.message_note_input, cx)),
                    _ => None,
                };
                let shown = note.clone();
                self.task(
                    cx,
                    move |b| b.set_message_note(&a, &m, note.as_deref()),
                    move |this, result, cx| match result {
                        Ok(true) => {
                            this.message_notes.insert(id, NoteState::Loaded(shown));
                            cx.notify();
                        }
                        Ok(false) => {
                            this.notice(t!("server-extras-the-server-kept-no-note"), true, cx)
                        }
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
        }
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, two_accounts};
    use super::*;
    use std::prelude::v1::test;

    /// Each row shows where the server offers it; a message's note shows
    /// in the reader, and opens for editing.
    #[gpui::test]
    fn server_extras_show_where_offered(cx: &mut gpui::TestAppContext) {
        let (view, cx, _store) = two_accounts(cx);
        let id = view.read_with(cx, |this, _| this.accounts[0].id.clone());
        let page = |cx: &mut gpui::VisualTestContext| {
            act(&view, Action::Settings, cx);
            act(&view, Action::SettingsPage(Page::Account(id.clone())), cx);
            frame(cx);
        };
        page(cx);
        let folder_notes: &'static str = format!("folder-notes-{id}").leak();
        let ask: &'static str = format!("relay-ask-{id}").leak();
        assert!(cx.debug_bounds(folder_notes).is_none(), "not offered");
        view.update(cx, |this, cx| {
            this.server_notes.insert(
                id.clone(),
                crate::manage::backend::ServerNotes {
                    folder_notes: true,
                    folder_filters: true,
                    ..Default::default()
                },
            );
            this.account_extras.insert(
                id.clone(),
                AccountExtras {
                    folder_notes: Some(Ok(vec![("Spam".into(), "Checked weekly".into())])),
                    junk_filter: Some(Some("report-spam".into())),
                    ..Default::default()
                },
            );
            this.backend
                .set_relay_domains(&id, &["example.org".into()])
                .unwrap();
            cx.notify();
        });
        page(cx);
        assert!(cx.debug_bounds(folder_notes).is_some());
        assert!(cx.debug_bounds("junk-filter-name").is_some());
        // Domains kept, but the server wasn't seen relaying: nothing to ask.
        assert!(cx.debug_bounds("relay-domains").is_some());
        assert!(cx.debug_bounds(ask).is_none());
        assert!(
            view.read_with(cx, |this, _| this
                .backend
                .set_relay_domains(&id, &["not a domain".into()]))
                .is_err()
        );
        act(&view, Action::Close, cx);
        // The reader: a message's note, and editing it.
        let m = view.read_with(cx, |this, _| this.messages[0].id.clone());
        view.update(cx, |this, cx| {
            this.message_notes
                .insert(m.clone(), NoteState::Loaded(Some("Call Bo".into())));
            cx.notify();
        });
        act(&view, Action::Select(m.clone()), cx);
        frame(cx);
        assert!(cx.debug_bounds("message-note").is_some());
        act(
            &view,
            Action::ServerExtras(ExtraAction::EditNote(m.clone())),
            cx,
        );
        frame(cx);
        assert!(cx.debug_bounds("message-note-save").is_some());
        view.read_with(cx, |this, cx| {
            assert_eq!(MailApp::value(&this.message_note_input, cx), "Call Bo");
        });
        act(&view, Action::ServerExtras(ExtraAction::CancelNote), cx);
        frame(cx);
        assert!(cx.debug_bounds("message-note-save").is_none());
    }

    #[test]
    fn notes_are_kept_trimmed() {
        assert_eq!(note_text("  Call Bo \n"), Some("Call Bo".into()));
        assert_eq!(note_text(" \n "), None);
    }
}
