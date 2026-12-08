//! Redirect in the window: the dialog asking where a message goes, with
//! addresses suggested from contacts as the composer suggests them, and
//! the redirect itself, held back for the composer's Undo delay
//! (Settings → Composing) before it is sent. What is sent, and how, is
//! the backend's (`manage::backend::redirect`).
use super::*;
use crate::manage::backend::redirect::{RedirectRoute, redirect_recipients, redirect_route};
use gpui_component::RopeExt as _;

/// The most addresses suggested at once.
const SUGGESTED: usize = 6;

/// The Redirect dialog's state.
pub(super) struct RedirectDialog {
    /// Where it goes: addresses, separated by commas.
    pub(super) input: Entity<InputState>,
    /// The message being redirected.
    pub(super) mail: Option<Mail>,
    /// Contacts matching the address being typed: (name, address).
    pub(super) suggestions: Vec<(String, String)>,
    /// What was typed for a redirect undone or that failed: (the
    /// message's id, the addresses), put back when it is redirected again.
    kept: Option<(String, String)>,
    /// Redirects waiting out their Undo delay, by token.
    pending: HashMap<u64, Pending>,
    /// The next pending redirect's token.
    next: u64,
}

/// A redirect waiting out its Undo delay.
struct Pending {
    account: Account,
    mail: Mail,
    to: String,
}

impl RedirectDialog {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        Self {
            input: input(t!("redirect-to-placeholder"), false, window, cx),
            mail: None,
            suggestions: Vec::new(),
            kept: None,
            pending: HashMap::new(),
            next: 0,
        }
    }
}

/// `typed` with its last (partly typed) address replaced by `name`'s
/// `email`, ready for the next: "a@x.org, Ann <ann@y.org>, ".
fn with_suggestion(typed: &str, name: &str, email: &str) -> String {
    let kept: Vec<&str> = typed
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    // The last piece is what was being typed, unless the text ended with
    // a comma (nothing being typed).
    let typing = !typed.trim_end().ends_with(',');
    let mut kept = if typing {
        kept[..kept.len().saturating_sub(1)].to_vec()
    } else {
        kept
    };
    let entry = if name.is_empty() || name.eq_ignore_ascii_case(email) {
        email.to_owned()
    } else if name.contains([',', '"', '<', '>', ';', '\\']) {
        format!("\"{}\" <{email}>", name.replace(['"', '\\'], ""))
    } else {
        format!("{name} <{email}>")
    };
    kept.push(&entry);
    format!("{}, ", kept.join(", "))
}

/// The contacts matching the address being typed in `typed` (at least
/// two characters of a name or address), leaving out those already
/// typed: at most `SUGGESTED`.
fn suggestions_for(typed: &str, contacts: &[(String, String)]) -> Vec<(String, String)> {
    let token = typed.rsplit(',').next().unwrap_or("").trim().to_lowercase();
    if token.chars().count() < 2 {
        return Vec::new();
    }
    let chosen = typed.to_lowercase();
    contacts
        .iter()
        .filter(|(name, email)| {
            (name.to_lowercase().contains(&token) || email.to_lowercase().contains(&token))
                && !chosen.contains(&email.to_lowercase())
        })
        .take(SUGGESTED)
        .cloned()
        .collect()
}

impl MailApp {
    /// Opens the Redirect dialog for message `id`. For the message whose
    /// redirect was last undone or failed, with what was typed then.
    pub(super) fn open_redirect(&mut self, id: String, w: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = self
            .messages
            .iter()
            .find(|m| m.id == id)
            .cloned()
            .or_else(|| self.selected_mail().filter(|m| m.id == id))
        else {
            return;
        };
        if m.folder == Folder::Drafts || self.account_of(&m).is_none() {
            return;
        }
        let kept = self
            .redirect
            .kept
            .take()
            .filter(|(kept, _)| *kept == m.id)
            .map(|(_, typed)| typed)
            .unwrap_or_default();
        self.status.clear();
        self.error = false;
        self.redirect.mail = Some(m);
        self.redirect.suggestions.clear();
        self.modal = Some(Modal::Redirect);
        self.anim += 1;
        self.redirect.input.update(cx, |s, cx| {
            s.set_text(kept, w, cx);
            s.focus(w, cx);
        });
        // Typed text puts back no suggestions: they show as one types.
        self.redirect.suggestions.clear();
        cx.notify();
    }

    /// The Redirect field's typing: suggestions as it changes; Enter takes
    /// the first suggestion, or with none, redirects.
    pub(super) fn redirect_input_event(
        &mut self,
        event: &InputEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let typed = Self::value(&self.redirect.input, cx);
                self.redirect.suggestions = suggestions_for(&typed, &self.contacts());
                cx.notify();
            }
            InputEvent::PressEnter { .. } => {
                if self.redirect.suggestions.is_empty() {
                    self.handle(Action::SendRedirect, w, cx);
                } else {
                    self.accept_redirect_suggestion(0, w, cx);
                }
            }
            _ => {}
        }
    }

    /// Puts suggestion `index` in place of the address being typed.
    pub(super) fn accept_redirect_suggestion(
        &mut self,
        index: usize,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((name, email)) = self.redirect.suggestions.get(index).cloned() else {
            return;
        };
        let typed = Self::value(&self.redirect.input, cx);
        let next = with_suggestion(&typed, &name, &email);
        self.redirect.suggestions.clear();
        self.redirect.input.update(cx, |s, cx| {
            s.set_text(next.clone(), w, cx);
            let end = s.text().offset_to_position(next.len());
            s.set_cursor_position(end, w, cx);
            s.focus(w, cx);
        });
        cx.notify();
    }

    /// Redirects as the dialog says: the addresses checked first, then
    /// the dialog closed and the redirect held for the Undo delay.
    pub(super) fn send_redirect(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.modal != Some(Modal::Redirect) {
            return;
        }
        let Some(m) = self.redirect.mail.clone() else {
            return;
        };
        let Some(a) = self.account_of(&m) else {
            self.notice(t!("redirect-account-gone"), true, cx);
            return;
        };
        let typed = Self::value(&self.redirect.input, cx);
        // A mistyped address is said now, with the dialog still open.
        let to = match redirect_recipients(&typed) {
            Ok(to) => to,
            Err(e) => {
                self.notice(format!("{e:#}"), true, cx);
                return;
            }
        };
        self.modal = None;
        self.redirect.suggestions.clear();
        self.focus.focus(w, cx);
        let token = self.redirect.next;
        self.redirect.next += 1;
        self.redirect.pending.insert(
            token,
            Pending {
                account: a,
                mail: m,
                to: typed,
            },
        );
        let delay = self.compose_options.undo_send_seconds;
        if delay == 0 {
            self.deliver_redirect(token, cx);
            return;
        }
        self.notice_undo(
            t!("redirect-redirecting", count = to.len(), to = to.join(", ")),
            Undo::Redirect(token),
            cx,
        );
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(u64::from(delay)))
                .await;
            let _ = this.update(cx, |this, cx| this.deliver_redirect(token, cx));
        })
        .detach();
    }

    /// Undo: the redirect `token` isn't sent, if it hasn't gone yet.
    pub(super) fn cancel_redirect(&mut self, token: u64, cx: &mut Context<Self>) {
        if let Some(p) = self.redirect.pending.remove(&token) {
            // Asked again, the dialog has the addresses typed.
            self.redirect.kept = Some((p.mail.id, p.to));
            self.notice(t!("redirect-canceled"), false, cx);
        }
    }

    /// Redirects still waiting out their Undo delay go now: Picacho is
    /// quitting, and Undo can no longer be asked for. Waited on at most
    /// `QUIT_WAIT`, as draft writes are; a server slower than that doesn't
    /// keep Picacho from quitting.
    pub(super) fn redirect_pending_on_quit(&mut self) {
        const QUIT_WAIT: Duration = Duration::from_secs(10);
        let pending: Vec<Pending> = self.redirect.pending.drain().map(|(_, p)| p).collect();
        if pending.is_empty() {
            return;
        }
        let backend = self.backend.clone();
        let (done, finished) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("picacho-redirect-on-quit".into())
            .spawn(move || {
                for p in pending {
                    if let Err(e) = backend.redirect(&p.account, &p.mail, &p.to) {
                        eprintln!("Picacho: a redirect couldn't be sent while quitting: {e:#}");
                    }
                }
                let _ = done.send(());
            });
        if spawned.is_err() || finished.recv_timeout(QUIT_WAIT).is_err() {
            eprintln!("Picacho: quitting before every redirect was sent");
        }
    }

    /// Sends the redirect `token` (unless undone), then says how it went.
    /// Should it fail, Redirect on the message has what was typed.
    fn deliver_redirect(&mut self, token: u64, cx: &mut Context<Self>) {
        let Some(Pending { account, mail, to }) = self.redirect.pending.remove(&token) else {
            return;
        };
        // The Undo offered no longer applies.
        if matches!(self.undo, Some(Undo::Redirect(t)) if t == token) {
            self.undo = None;
            self.status.clear();
            cx.notify();
        }
        let id = mail.id.clone();
        let typed = to.clone();
        self.task(
            cx,
            move |b| b.redirect(&account, &mail, &to),
            move |this, result, cx| match result {
                Ok(sent) => {
                    if let Some(m) = this.messages.iter_mut().find(|m| m.id == id) {
                        m.forwarded = true;
                    }
                    let to = sent.to.join(", ");
                    let text = if sent.encrypted {
                        t!("redirect-sent-encrypted", count = sent.to.len(), to = to)
                    } else if sent.attached {
                        t!(
                            "redirect-sent-as-attachment",
                            count = sent.to.len(),
                            to = to
                        )
                    } else {
                        t!("redirect-sent", count = sent.to.len(), to = to)
                    };
                    this.notice(text, false, cx);
                    cx.notify();
                }
                Err(e) => {
                    // Kept for another try.
                    this.redirect.kept = Some((id, typed));
                    this.notice(t!("redirect-failed", error = format!("{e:#}")), true, cx);
                }
            },
        );
    }

    /// The Redirect dialog's content: what redirecting does, how this
    /// account does it, and the field for where it goes.
    pub(super) fn redirect_modal(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some(m) = &self.redirect.mail else {
            return div().into_any_element();
        };
        let route = self
            .account_of(m)
            .map(|a| (redirect_route(&a, m), a.service_label()));
        let sender = if m.sender.trim().is_empty() {
            m.from.clone()
        } else {
            m.sender.clone()
        };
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
            .id("redirect")
            .debug_selector(|| "redirect".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(note(
                "redirect-explained",
                t!("redirect-explained", sender = sender).to_owned(),
            ));
        match &route {
            Some((RedirectRoute::Attachment, service)) => {
                body = body.child(
                    note(
                        "redirect-as-attachment",
                        t!("redirect-service-cant", service = *service).to_owned(),
                    )
                    .text_color(rgb(c.warning)),
                );
            }
            // Sent as it is, an encrypted message stays encrypted to this
            // account's key: its new recipients can't open it.
            Some((_, _)) if self.backend.answering(m).encrypted => {
                body = body.child(
                    note(
                        "redirect-stays-encrypted",
                        t!("redirect-stays-encrypted").to_owned(),
                    )
                    .text_color(rgb(c.warning)),
                );
            }
            _ => {}
        }
        let mut field_row = div()
            .id("redirect-to")
            .debug_selector(|| "redirect-to".into())
            .relative()
            .child(
                field(Input::new(&self.redirect.input), c, false)
                    .h(px(if self.mobile.on { mobile::TOUCH } else { 39. }))
                    .text_size(c.ts(13.)),
            );
        if !self.redirect.suggestions.is_empty() {
            let mut list = div()
                .id("redirect-suggestions")
                .debug_selector(|| "redirect-suggestions".into())
                .mt_1()
                .p_1()
                .rounded(px(radius_md()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .flex()
                .flex_col();
            for (i, (name, email)) in self.redirect.suggestions.iter().enumerate() {
                let shown = if name.is_empty() { email } else { name };
                list = list.child(
                    div()
                        .id(("redirect-suggestion", i))
                        .px_2()
                        .py_1()
                        .flex()
                        .items_center()
                        .gap_2()
                        .rounded(px(radius_sm()))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.soft)))
                        .when(i == 0, |d| d.bg(rgb(c.surface)))
                        .child(avatar(&crate::manage::model::initials(shown), 24., i, c))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(div().text_size(c.ts(13.)).truncate().child(shown.clone()))
                                .when(!name.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .text_size(c.ts(11.))
                                            .text_color(rgb(c.muted))
                                            .truncate()
                                            .child(email.clone()),
                                    )
                                }),
                        )
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.handle(Action::RedirectSuggestion(i), w, cx)
                        })),
                );
            }
            field_row = field_row.child(list);
        }
        body.child(field_row).into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{act, frame, open, store};
    use super::*;
    use std::prelude::v1::test;

    /// The labels of a menu's entries.
    fn labels(entries: Vec<Entry>) -> Vec<String> {
        entries
            .into_iter()
            .filter_map(|e| match e {
                Entry::Item { label, .. } => Some(label.to_string()),
                Entry::Separator => None,
            })
            .collect()
    }

    #[gpui::test]
    fn redirect_asks_where_checks_and_can_be_undone(cx: &mut TestAppContext) {
        let store = store();
        let mut a = Account::new(Provider::Imap);
        a.name = "Work".into();
        a.email = "work@example.com".into();
        store.save_account(&a).unwrap();
        let (view, cx) = open(store, cx);
        let mail = |id: &str, folder: Folder| Mail {
            id: id.into(),
            account: a.id.clone(),
            folder,
            from: "ann@example.net".into(),
            sender: "Ann".into(),
            to: "work@example.com".into(),
            subject: "Plans".into(),
            ..Mail::default()
        };
        view.update(cx, |this, cx| {
            this.load_generation += 1;
            this.messages = vec![mail("i1", Folder::Inbox), mail("d1", Folder::Drafts)].into();
            this.filter(cx);
        });
        // Offered for mail that was sent, not for drafts.
        view.read_with(cx, |this, _| {
            assert!(labels(this.mail_entries("i1")).contains(&"Redirect…".to_owned()));
            assert!(!labels(this.mail_entries("d1")).contains(&"Redirect…".to_owned()));
        });
        act(&view, Action::Redirect("d1".into()), cx);
        view.read_with(cx, |this, _| assert!(this.modal.is_none()));
        // The dialog: what redirecting does, and where it goes.
        act(&view, Action::Redirect("i1".into()), cx);
        frame(cx);
        view.read_with(cx, |this, _| assert!(this.modal == Some(Modal::Redirect)));
        for part in [
            "redirect-explained",
            "redirect-to",
            "redirect-send",
            "redirect-cancel",
        ] {
            assert!(cx.debug_bounds(part).is_some(), "{part}");
        }
        // An address that isn't one is said at once; nothing waits to go.
        view.update_in(cx, |this, w, cx| {
            MailApp::set(&this.redirect.input, "bo at example", w, cx);
            this.handle(Action::SendRedirect, w, cx);
            assert!(this.error);
            assert!(this.modal == Some(Modal::Redirect));
            assert!(this.redirect.pending.is_empty());
        });
        // Redirected: the dialog closes and it waits out the Undo delay…
        view.update_in(cx, |this, w, cx| {
            this.compose_options.undo_send_seconds = 30;
            MailApp::set(&this.redirect.input, "Bo <bo@example.org>", w, cx);
            this.handle(Action::SendRedirect, w, cx);
            assert!(this.modal.is_none());
            assert_eq!(this.redirect.pending.len(), 1);
            assert!(matches!(this.undo, Some(Undo::Redirect(_))));
            // …where Undo keeps it from going.
            this.undo(cx);
            assert!(this.redirect.pending.is_empty());
        });
        // Asked again, what was typed is there.
        act(&view, Action::Redirect("i1".into()), cx);
        view.read_with(cx, |this, cx| {
            assert_eq!(
                MailApp::value(&this.redirect.input, cx),
                "Bo <bo@example.org>"
            );
        });
        act(&view, Action::Close, cx);
        view.read_with(cx, |this, _| assert!(this.modal.is_none()));
    }

    #[test]
    fn a_suggestion_takes_the_place_of_what_is_typed() {
        assert_eq!(
            with_suggestion("an", "Ann", "ann@example.org"),
            "Ann <ann@example.org>, "
        );
        assert_eq!(
            with_suggestion("bo@example.net, an", "Ann", "ann@example.org"),
            "bo@example.net, Ann <ann@example.org>, "
        );
        // Nothing being typed after a comma: added after the rest.
        assert_eq!(
            with_suggestion("bo@example.net, ", "", "ann@example.org"),
            "bo@example.net, ann@example.org, "
        );
        // A name that would read as more than one address is quoted.
        assert_eq!(
            with_suggestion("sm", "Smith, \"Ann\"", "ann@example.org"),
            "\"Smith, Ann\" <ann@example.org>, "
        );
    }

    #[test]
    fn suggestions_match_names_and_addresses_not_yet_typed() {
        let contacts = vec![
            ("Ann Smith".to_owned(), "ann@example.org".to_owned()),
            ("Bo".to_owned(), "bo@example.net".to_owned()),
            ("".to_owned(), "annex@example.com".to_owned()),
        ];
        assert!(suggestions_for("a", &contacts).is_empty());
        let found: Vec<_> = suggestions_for("ann", &contacts)
            .into_iter()
            .map(|(_, e)| e)
            .collect();
        assert_eq!(found, ["ann@example.org", "annex@example.com"]);
        let found: Vec<_> = suggestions_for("ann@example.org, an", &contacts)
            .into_iter()
            .map(|(_, e)| e)
            .collect();
        assert_eq!(found, ["annex@example.com"]);
        assert_eq!(suggestions_for("SMITH", &contacts).len(), 1);
    }
}
