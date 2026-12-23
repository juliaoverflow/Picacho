use super::*;

impl MailApp {
    /// Reads the open message's original source and its details once.
    pub(super) fn load_details(&mut self, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        if self.details.as_ref().is_some_and(|d| d.id == m.id) {
            return;
        }
        self.details = Some(MessageInfo {
            id: m.id.clone(),
            result: None,
        });
        let Some(account) = self.account_of(&m) else {
            self.details = Some(MessageInfo {
                id: m.id.clone(),
                result: Some(Err(t!("ui-this-messages-account-is-not-available").into())),
            });
            return;
        };
        let id = m.id.clone();
        self.task(
            cx,
            move |b| {
                // A message too large to keep: its headers alone, where the
                // JMAP server reads parts of blobs.
                let raw = match b.original(&account, &m) {
                    Ok(raw) => raw,
                    Err(e) => b.jmap_header_block(&account, &m).ok().flatten().ok_or(e)?,
                };
                // The sender is checked only when asked (Check sender): the
                // lookups reach the sender's DNS and can tell it when the
                // message was opened.
                let mut details = crate::sync::mime::details(&raw, b.decrypts(&account, &raw));
                if b.verdict(&m.id).is_none() && b.smime_verdict(&m.id).is_none() {
                    // Read before this launch: check it again now.
                    let _ = b.read(&account, &m);
                }
                if let Some(verdict) = b.verdict(&m.id) {
                    // With RFC 9788 §4.4.2's From warning when there is one.
                    if let Some((line, good)) = verdict.signature_line() {
                        details.signature_good = good;
                        details.signature = Some(line);
                    }
                }
                if let Some(verdict) = b.smime_verdict(&m.id) {
                    if verdict.decrypted {
                        details.security = crate::sync::mime::Security::EndToEnd;
                    }
                    // With RFC 9788 §4.4.2's From warning when there is one.
                    if let Some((line, good)) = verdict.signature_line() {
                        details.signature_good = good;
                        details.signature = Some(line);
                    }
                    details.signers = encryption::listed_signers(&verdict);
                }
                Ok(Original::new(details, &raw))
            },
            move |this, result, cx| {
                if this.details.as_ref().is_some_and(|d| d.id == id) {
                    this.details = Some(MessageInfo {
                        id,
                        result: Some(result.map(Rc::new).map_err(|e| format!("{e:#}"))),
                    });
                }
                cx.notify();
            },
        );
    }
    /// Checks the open message's sender, once, when asked.
    pub(super) fn check_sender(&mut self, cx: &mut Context<Self>) {
        let Some(original) = self.original_source() else {
            return;
        };
        let Some(id) = self.selected.clone() else {
            return;
        };
        if original.details.checked || self.sender_checking.as_ref() == Some(&id) {
            return;
        }
        self.sender_checking = Some(id.clone());
        let (raw, mut details) = (original.raw.clone(), original.details.clone());
        let message = id.clone();
        // Message ids begin with their account's: its checks go its way
        // (Settings → Network), and with Tor not at all.
        let account = id.split(':').next().unwrap_or_default().to_owned();
        self.task(
            cx,
            move |b| {
                let _route = crate::sync::proxy::scope(&account);
                crate::sync::auth::check(&raw, &mut details);
                // RFC 5280 §6.3, RFC 6960: an S/MIME signer's revocation is
                // asked here, with the sender's other checks, not on reading:
                // asking tells a third party the message was opened. Tests
                // stay off the network.
                if !cfg!(test)
                    && let Ok(fetcher) = crate::manage::smime::revocation::HttpFetcher::new()
                {
                    details.revocation = b.check_revocation(&message, &fetcher);
                }
                // BIMI: the sender's brand logo, now that DMARC is known.
                let brand = if cfg!(test) {
                    None
                } else {
                    b.check_brand(&message, &details)
                };
                details.brand = brand.as_ref().map(|v| v.line());
                let logo = match brand {
                    Some(crate::manage::bimi::Verdict::Shown { path, .. }) => Some(path),
                    _ => None,
                };
                Ok((Original::new(details, &raw), logo))
            },
            move |this, result: anyhow::Result<(Original, Option<std::path::PathBuf>)>, cx| {
                if this.sender_checking.as_ref() == Some(&id) {
                    this.sender_checking = None;
                }
                let result = result.map(|(original, logo)| {
                    this.set_brand(&id, logo);
                    original
                });
                if let (Ok(original), Some(info)) = (result, this.details.as_mut())
                    && info.id == id
                {
                    info.result = Some(Ok(Rc::new(original)));
                }
                cx.notify();
            },
        );
        cx.notify();
    }
    /// Shows (or stops showing) a message's verified brand logo.
    pub(super) fn set_brand(&mut self, id: &str, logo: Option<std::path::PathBuf>) {
        match logo {
            Some(path) => self.brand_marks.insert(id.to_owned(), path),
            None => self.brand_marks.remove(id),
        };
    }
    /// With Settings → Privacy's "Check senders when opening messages",
    /// checks the opened message's sender (and its brand logo), once.
    pub(super) fn check_brand_on_open(&mut self, a: Account, m: Mail, cx: &mut Context<Self>) {
        // Bounded over a long session: past it, a message opened again
        // is checked again.
        if self.brand_checked.len() >= 20_000 {
            // A new set, not `clear`: that keeps the full one's buckets.
            self.brand_checked = HashSet::new();
        }
        if cfg!(test) || !self.brand_auto || !self.brand_checked.insert(m.id.clone()) {
            return;
        }
        let id = m.id.clone();
        self.task(
            cx,
            move |b| {
                let _route = crate::sync::proxy::scope(&a.id);
                let raw = b.original(&a, &m)?;
                let mut details = crate::sync::mime::details(&raw, b.decrypts(&a, &raw));
                crate::sync::auth::check(&raw, &mut details);
                Ok(match b.check_brand(&m.id, &details) {
                    Some(crate::manage::bimi::Verdict::Shown { path, .. }) => Some(path),
                    _ => None,
                })
            },
            move |this, result, cx| {
                if let Ok(logo) = result {
                    this.set_brand(&id, logo);
                    cx.notify();
                }
            },
        );
    }
    pub(super) fn original_source(&self) -> Option<Rc<Original>> {
        let info = self.details.as_ref()?;
        if Some(&info.id) != self.selected.as_ref() {
            return None;
        }
        info.result.as_ref()?.as_ref().ok().cloned()
    }
    pub(super) fn save_original(&mut self, cx: &mut Context<Self>) {
        let (Some(original), Some(m)) = (self.original_source(), self.selected_mail()) else {
            return;
        };
        let stem: String = m
            .subject
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == ' ' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .take(60)
            .collect();
        let name = format!("{}.eml", stem.trim().trim_matches('_').if_empty("message"));
        let start = self.save_start();
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            let raw = original.raw.clone();
            this.task(
                cx,
                move |_| {
                    crate::sys::fs::write(target.path(), &raw)?;
                    target.commit()
                },
                |this, result, cx| match result {
                    Ok(()) => this.notice(t!("ui-raw-message-saved"), false, cx),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            );
        });
    }
    /// The email's own context menu: copy, links and images, and the source.
    pub(super) fn html_menu(&mut self, menu: &HtmlContextMenu, cx: &mut Context<Self>) {
        let mut entries = Vec::new();
        if let Some(text) = &menu.selection {
            entries.push(entry(t!("ui-copy"), "copy", Action::CopyText(text.clone())));
            if let Some(id) = self.selected.clone() {
                entries.push(entry(
                    t!("tasks-add-selection-to-tasks"),
                    "tasks",
                    Action::Tasks(tasks::TaskAction::FromMail(id.clone(), Some(text.clone()))),
                ));
                entries.push(entry(
                    t!("notes-add-selection-to-notes"),
                    "sticky-note",
                    Action::Notes(notes::NoteAction::FromMail(id, Some(text.clone()))),
                ));
            }
        }
        if let Some(link) = &menu.link {
            if !entries.is_empty() {
                entries.push(Entry::Separator);
            }
            let mailto = link.starts_with("mailto:");
            entries.push(entry(
                if mailto {
                    t!("ui-open-email-link")
                } else {
                    t!("ui-open-link-in-browser")
                },
                "external-link",
                Action::OpenEmailLink(link.clone()),
            ));
            entries.push(entry(
                if mailto {
                    t!("ui-copy-email-address")
                } else {
                    t!("ui-copy-link-address")
                },
                "copy",
                Action::CopyText(
                    link.strip_prefix("mailto:")
                        .map(|a| a.split('?').next().unwrap_or(a).to_string())
                        .unwrap_or_else(|| link.clone()),
                ),
            ));
        }
        if let Some(image) = &menu.image {
            if !entries.is_empty() {
                entries.push(Entry::Separator);
            }
            entries.push(entry(
                t!("ui-open-image-in-browser"),
                "external-link",
                Action::OpenEmailLink(image.clone()),
            ));
            entries.push(entry(
                t!("ui-copy-image-address"),
                "copy",
                Action::CopyText(image.clone()),
            ));
            // Never load anything from where it comes from, as a tracker.
            if let Some(site) = crate::manage::spy_pixels::entry_for(image)
                .filter(|site| !self.tracker_list.contains(site))
            {
                entries.push(entry(
                    t!("reading-choices-block-content-from", site = site.clone()),
                    "shield",
                    Action::BlockTrackers(site),
                ));
            }
        }
        if !entries.is_empty() {
            entries.push(Entry::Separator);
        }
        if let Some(body) = self.selected_mail().and_then(|m| m.body.into_option()) {
            entries.push(entry(
                t!("ui-copy-message-text"),
                "copy",
                Action::CopyText(body),
            ));
        }
        entries.push(entry(t!("ui-show-raw"), "code", Action::ShowOriginal));
        entries.push(entry(
            t!("ui-text-encoding"),
            "languages",
            Action::CharsetMenu,
        ));
        if self
            .selected_mail()
            .is_some_and(|m| m.languages().len() > 1)
        {
            entries.push(entry(
                t!("ui-message-language"),
                "languages",
                Action::LanguageMenu,
            ));
        }
        entries.push(entry(
            t!("ui-find-in-message"),
            "search",
            Action::Tools(tools::ToolAction::FindOpen),
        ));
        if let Some(id) = self.selected.clone() {
            // The whole conversation, as one document, where there is one.
            let conversation = self
                .selected_mail()
                .is_some_and(|m| self.has_conversation(&m));
            // A phone or tablet without the system's printing offers none.
            if crate::display::html::print::printing_available() {
                entries.push(entry(
                    t!("ui-print"),
                    "print",
                    Action::Tools(tools::ToolAction::Print(id.clone())),
                ));
                if conversation {
                    entries.push(entry(
                        t!("print-print-conversation"),
                        "print",
                        Action::Tools(tools::ToolAction::PrintConversation(id.clone())),
                    ));
                }
            }
            entries.push(entry(
                t!("ui-save-as-pdf"),
                "download",
                Action::Tools(tools::ToolAction::SavePdf(vec![id.clone()])),
            ));
            if conversation {
                entries.push(entry(
                    t!("print-save-conversation-as-pdf"),
                    "download",
                    Action::Tools(tools::ToolAction::SaveConversationPdf(id.clone())),
                ));
            }
            entries.push(entry(
                t!("print-save-as-html"),
                "code",
                Action::Tools(tools::ToolAction::SaveHtml(vec![id.clone()])),
            ));
            entries.push(entry(
                t!("print-save-as-text"),
                "text",
                Action::Tools(tools::ToolAction::SaveText(vec![id])),
            ));
        }
        // The text zoom, for touch screens that have no ⌘+ and ⌘−.
        entries.push(Entry::Separator);
        let zoom = self.text_zoom();
        if zoom < ZOOM_STEPS[ZOOM_STEPS.len() - 1] {
            entries.push(entry(t!("ui-larger-text"), "zoom-in", Action::TextZoom(1)));
        }
        if zoom > ZOOM_STEPS[0] {
            entries.push(entry(
                t!("ui-smaller-text"),
                "zoom-out",
                Action::TextZoom(-1),
            ));
        }
        if (zoom - 1.).abs() > 0.01 {
            entries.push(entry(
                t!("ui-actual-size"),
                "a-large-small",
                Action::TextZoom(0),
            ));
        }
        // Accounts shared through the same JMAP sign-in copy on the server.
        for (id, label) in self.jmap_copy_targets() {
            entries.push(entry(
                t!("ui-copy-to", label = label),
                "copy",
                Action::CopyToJmapAccount(id),
            ));
        }
        self.open_menu(menu.position, entries, cx);
    }
    /// Where a save dialog starts: Downloads, else home, else the data
    /// directory. Not the data directory first, where the cache (and the
    /// instance's socket) live: a file saved there sat among them.
    pub(in crate::display) fn save_start(&self) -> std::path::PathBuf {
        directories::UserDirs::new()
            .and_then(|d| {
                d.download_dir()
                    .map(std::path::Path::to_path_buf)
                    .or_else(|| Some(d.home_dir().to_path_buf()))
            })
            .filter(|p| p.is_dir())
            .unwrap_or_else(|| self.backend.store.path.clone())
    }
    pub(super) fn save_attachment(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(a) = m.attachments().get(index).cloned() else {
            return;
        };
        let Some(account) = self.account_of(&m) else {
            return;
        };
        let name = safe_file_name(&a.name);
        let start = self.save_start();
        self.ask_save_file(start, &name, cx, move |this, mut target, cx| {
            this.task(
                cx,
                move |b| {
                    let written = b.save_attachment(&account, &m, a.part, &target.chosen())?;
                    crate::manage::backend::opened::mark_from_internet(target.path());
                    target.commit()?;
                    // Remembered only where the file stays.
                    if let Some(path) = target.lasting() {
                        b.note_saved_attachment(&m, a.part, path, &written);
                    }
                    Ok(())
                },
                |this, result, cx| match result {
                    Ok(()) => this.notice(t!("ui-attachment-saved"), false, cx),
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                },
            )
        });
    }
    /// A message as removing its attachments needs it: the listed one,
    /// else its row (a list row may not hold its attachments).
    pub(super) fn mail_for_attachments(&self, id: &str) -> Option<Mail> {
        let listed = self.messages.find(id);
        match listed {
            Some(m) if !m.attachments().is_empty() => Some(m.to_mail()),
            _ => self
                .backend
                .store
                .message(id)
                .ok()
                .flatten()
                .or_else(|| listed.map(|m| m.to_mail())),
        }
    }
    /// Asks before deleting (or detaching, saving each first) attachments
    /// of message `id`: the one at `index`, or all of them.
    pub(super) fn ask_remove_attachments(
        &mut self,
        id: String,
        index: Option<usize>,
        detach: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(m) = self.mail_for_attachments(&id) else {
            return;
        };
        let Some(account) = self.account_of(&m) else {
            return;
        };
        if let Some(why) = self.backend.attachments_removable(&account, &m) {
            self.notice(why, true, cx);
            return;
        }
        // One attachment, or all of them (none listed: all, once read).
        let chosen: Vec<Attachment> = match index {
            Some(i) => match m.attachments().get(i) {
                Some(a) => vec![a.clone()],
                None => return,
            },
            None => m.attachments().to_vec(),
        };
        let count = chosen.len();
        let names = attachment_names(&chosen);
        let freed: u64 = chosen.iter().map(|a| a.size as u64).sum();
        let size = human_size(freed);
        let action = Action::RemoveAttachments(Box::new(m), chosen, detach);
        let ask = if detach {
            Self::ask(
                &t!(
                    "ui-detach-attachments-title",
                    count = count,
                    shown = fmt_count(count)
                ),
                t!("ui-detach-attachments-body", names = names),
                t!("ui-detach-attachments-button"),
                action,
            )
        } else {
            Self::ask(
                &t!(
                    "ui-delete-attachments-title",
                    count = count,
                    shown = fmt_count(count)
                ),
                if freed > 0 {
                    t!(
                        "ui-delete-attachments-body-sized",
                        names = names,
                        size = size
                    )
                } else {
                    t!("ui-delete-attachments-body", names = names)
                },
                t!("ui-delete-attachments-button"),
                action,
            )
        };
        self.handle(ask, w, cx);
    }
    /// Removes `attachments` (none: all) from `m`, as it was listed when
    /// they were chosen, once asked;
    /// detaching asks where they are saved first, a file for one, a folder
    /// for several. The message is shown again as it is now.
    pub(super) fn remove_attachments(
        &mut self,
        m: Mail,
        attachments: Vec<Attachment>,
        detach: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(account) = self.account_of(&m) else {
            return;
        };
        if !detach {
            self.run_remove_attachments(account, m, attachments, None, cx);
            return;
        }
        // One attachment known: saved as a file named for it. Several (or
        // not yet known): into a folder, each under its own name.
        let single = (attachments.len() == 1)
            .then(|| attachments[0].clone())
            .or_else(|| match m.attachments() {
                [only] if attachments.is_empty() => Some(only.clone()),
                _ => None,
            });
        match single {
            Some(a) => {
                let name = safe_file_name(&a.name);
                let start = self.save_start();
                self.ask_save_file(start, &name, cx, move |this, target, cx| {
                    let to = DetachDest::File(target);
                    this.run_remove_attachments(account, m, vec![a], Some(to), cx);
                });
            }
            None => {
                self.ask_save_folder(t!("ui-detach-here").into(), cx, move |this, folder, cx| {
                    let to = DetachDest::Folder(folder);
                    this.run_remove_attachments(account, m, attachments, Some(to), cx);
                });
            }
        }
    }
    /// `remove_attachments`' work, off the window's thread.
    pub(super) fn run_remove_attachments(
        &mut self,
        account: Account,
        m: Mail,
        attachments: Vec<Attachment>,
        to: Option<DetachDest>,
        cx: &mut Context<Self>,
    ) {
        let old = m.id.clone();
        let account_id = account.id.clone();
        self.notice(t!("ui-removing-attachments"), false, cx);
        self.task(
            cx,
            move |b| {
                let (done, place) = match to {
                    Some(mut dest) => {
                        let to = dest.to();
                        let done = b.detach_attachments_then(
                            &account,
                            &m,
                            &attachments,
                            &to,
                            &mut |saved| dest.publish(saved),
                        )?;
                        (done, dest.place())
                    }
                    None => (
                        b.delete_attachments(&account, &m, &attachments)?,
                        String::new(),
                    ),
                };
                // The copy's row read here, not on the window's thread.
                let row = done
                    .id
                    .as_deref()
                    .and_then(|id| b.store.message(id).ok().flatten());
                Ok((done, row, place))
            },
            move |this, result, cx| {
                this.account_result(&account_id, IssueSource::Change, &result, cx);
                match result {
                    Ok((done, row, place)) => {
                        this.after_removing_attachments(&old, done.id.clone(), row, cx);
                        let count = done.names.len();
                        let text = if done.saved.is_empty() {
                            deleted_text(count, done.freed)
                        } else {
                            t!(
                                "ui-attachments-detached",
                                count = count,
                                shown = fmt_count(count),
                                place = place
                            )
                        };
                        let text = if done.unsigned {
                            format!("{text} {}", t!("ui-attachments-signature-removed"))
                        } else {
                            text
                        };
                        let text = if done.in_trash {
                            format!("{text} {}", t!("ui-attachments-original-in-trash"))
                        } else {
                            text
                        };
                        this.notice(text, false, cx);
                    }
                    Err(e) => {
                        this.notice(
                            t!("ui-couldnt-remove-attachments", e = format!("{e:#}")),
                            true,
                            cx,
                        );
                        this.reload_cached(cx);
                    }
                }
                this.refresh_counts(cx);
                // Settings → Storage, where it's shown, measured again.
                this.storage_changed(cx);
            },
        );
    }
    /// The list and reader once message `old` was rewritten as `new`
    /// (`None`: listed with the mailbox's next check) whose row is `row`:
    /// the list read again, and the message shown as it is now where it
    /// was open.
    pub(in crate::display) fn after_removing_attachments(
        &mut self,
        old: &str,
        new: Option<String>,
        row: Option<Mail>,
        cx: &mut Context<Self>,
    ) {
        let was_open = self.selected.as_deref() == Some(old);
        // Its attachments' previews were of the old copy.
        let stale: Vec<(String, usize)> = self
            .image_previews
            .keys()
            .filter(|(m, _)| m == old)
            .cloned()
            .collect();
        for key in stale {
            if let Some(image) = self.image_previews.remove(&key) {
                crate::display::textures::retire_image(image);
            }
        }
        if self.attached_previews.keys().any(|(m, _)| m == old) {
            Rc::make_mut(&mut self.attached_previews).retain(|(m, _), _| m != old);
        }
        // The rewritten copy's row in the old one's place, until the list
        // is read again; gone where it isn't listed here yet.
        match (self.messages.position(old), row) {
            (Some(at), Some(row)) => self.messages.set(at, row.into()),
            (Some(at), None) => {
                self.messages.remove(at);
            }
            _ => {}
        }
        if new.as_deref() != Some(old) {
            self.selection.retain(|id| id != old);
        }
        if was_open {
            self.selected = None;
        }
        self.filter(cx);
        self.reload_cached(cx);
        if was_open && let Some(new) = new {
            self.select(new, cx);
        }
        cx.notify();
    }
}
