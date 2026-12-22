//! Writing mail: opening composers for new messages, replies and drafts,
//! placing them (floating, maximized, inline or in a window), and sending
//! with a short undo delay. The editor itself is `composer.rs`.
use super::composer::{ComposeWindow, ComposerEvent};
use super::*;
use crate::manage::composing::{self, Signature};

/// What to do with a composer once it is made (`open_composer_then`), or
/// with none when it couldn't be.
pub(super) type ComposerMade =
    Box<dyn FnOnce(&mut MailApp, Option<Entity<Composer>>, &mut Window, &mut Context<MailApp>)>;

/// A message handed to the outbox: waiting out its undo delay, then sent.
pub(super) struct Outgoing {
    pub(super) id: u64,
    pub(super) composer: Entity<Composer>,
    /// Where it was written, to put it back on Undo or failure.
    placement: Placement,
    pub(super) delivering: bool,
    /// Sent, and held by Proton until then: Undo takes it back from Proton.
    pub(super) held_until: Option<std::time::Instant>,
}

/// Floating composer sizes.
const FLOAT_W: f32 = 560.;
const FLOAT_H: f32 = 620.;
const BAR_W: f32 = 280.;
const BAR_H: f32 = 40.;
const GAP: f32 = 12.;

/// `new_compose`'s mode that opens the message itself as a new draft
/// (Edit as New).
pub(super) const EDIT_AS_NEW: u8 = 5;
/// `new_compose`'s mode that answers the message's mailing list, at the
/// address its List-Post header gives (RFC 2369 §3.4).
pub(super) const REPLY_LIST: u8 = 6;

/// Whether `mode` forwards the message (as itself, or as an attachment).
fn forwards(mode: u8) -> bool {
    matches!(mode, 3 | 4)
}

/// The sending address an account's new messages start from, where it
/// isn't the account's own (`Account::default_sender`).
pub(super) fn default_identity(a: &Account) -> Option<&crate::manage::model::Identity> {
    let wanted = a.default_sender.trim();
    if wanted.is_empty() {
        return None;
    }
    a.identities
        .iter()
        .find(|i| i.email.trim().eq_ignore_ascii_case(wanted))
}

/// Part of a message quoted on its own in a reply (a hunk of a patch, to
/// comment under it): as plain text, each line behind `>`, and as
/// Markdown for a formatted reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Excerpt {
    pub(super) plain: String,
    pub(super) markdown: String,
}

impl MailApp {
    /// Starts a new message (mode 0), a reply (1), a reply to all (2), a
    /// forward (3, with the original's attachments), a forward as an
    /// attachment (4) of the open message, the open message itself as a
    /// new draft (`EDIT_AS_NEW`), or a reply to its mailing list
    /// (`REPLY_LIST`).
    pub(super) fn new_compose(&mut self, mode: u8, w: &mut Window, cx: &mut Context<Self>) {
        let original = self.selected_mail();
        self.compose_reply(mode, original, None, w, cx);
    }

    /// Like `new_compose`, answering `original` (when mode > 0), in
    /// `placement` if given rather than where the settings put it.
    pub(super) fn compose_reply(
        &mut self,
        mode: u8,
        original: Option<Mail>,
        placement: Option<Placement>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.compose_with(mode, original, placement, None, None, w, cx);
    }

    /// Answers the open message with `text` (a suggested reply) written in:
    /// a reply (to everyone, if Reply does that) where replies open, ready
    /// to send or go on writing. A reply already open to the message gets
    /// the text instead.
    pub(super) fn reply_with_text(&mut self, text: String, w: &mut Window, cx: &mut Context<Self>) {
        let Some(original) = self.selected_mail() else {
            return;
        };
        if let Some(open) = self.open_answer(&original, false, cx) {
            // Typed into that reply, brought into view as Reply would.
            open.update(cx, |c, cx| {
                c.minimized = false;
                cx.notify();
            });
            match open.read(cx).window {
                Some(handle) => {
                    let _ = handle.update(cx, |_, w, cx| {
                        open.update(cx, |c, cx| c.insert_reply_text(&text, w, cx));
                        w.activate_window();
                    });
                }
                None => {
                    open.update(cx, |c, cx| c.insert_reply_text(&text, w, cx));
                    if open.read(cx).placement == Placement::Inline {
                        self.scroll_reader_to_end(w);
                    }
                }
            }
            cx.notify();
            return;
        }
        let mode = if self.compose_options.default_reply_all {
            2
        } else {
            1
        };
        let end = text.len();
        self.compose_with(mode, Some(original.clone()), None, None, Some(text), w, cx);
        // Writing goes on after the suggested reply, not before it.
        if let Some(open) = self.open_answer(&original, false, cx) {
            match open.read(cx).window {
                Some(handle) => {
                    let _ = handle.update(cx, |_, w, cx| {
                        open.update(cx, |c, cx| c.put_cursor(end, w, cx))
                    });
                }
                None => open.update(cx, |c, cx| c.put_cursor(end, w, cx)),
            }
        }
    }

    /// Answers `original` quoting just `excerpt` (rather than the whole
    /// message), the writer writing under it: a reply (to everyone, if
    /// Reply does that) in `placement`, or where replies open. A reply already open to the
    /// message gets the excerpt where its writer writes, so several hunks
    /// can be quoted and answered in turn.
    pub(super) fn reply_quoting(
        &mut self,
        original: Mail,
        excerpt: Excerpt,
        placement: Option<Placement>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.onboarding {
            return;
        }
        if let Some(open) = self.open_answer(&original, false, cx) {
            open.update(cx, |c, cx| {
                c.minimized = false;
                cx.notify();
            });
            match open.read(cx).window {
                Some(handle) => {
                    let _ = handle.update(cx, |_, w, cx| {
                        open.update(cx, |c, cx| c.insert_excerpt(&excerpt, w, cx));
                        w.activate_window();
                    });
                }
                None => {
                    open.update(cx, |c, cx| c.insert_excerpt(&excerpt, w, cx));
                    if open.read(cx).placement == Placement::Inline {
                        self.scroll_reader_to_end(w);
                    }
                }
            }
            cx.notify();
            return;
        }
        let mode = if self.compose_options.default_reply_all {
            2
        } else {
            1
        };
        self.compose_answer(
            mode,
            Some(original),
            placement,
            None,
            None,
            Some(excerpt),
            w,
            cx,
        );
    }

    /// A new message to `to` (an address list), sent from the account of
    /// the open message, as from a reader's address menu.
    pub(super) fn compose_to(&mut self, to: String, w: &mut Window, cx: &mut Context<Self>) {
        self.compose_with(0, None, None, Some(to), None, w, cx);
    }

    /// A new message from a `mailto:` link (RFC 6068), in Picacho's own
    /// composer: its recipients, Cc, Bcc, subject and body. Other header
    /// fields the link names are left out (§4: In-Reply-To aside, a link
    /// mustn't set what isn't shown).
    pub(super) fn compose_mailto(&mut self, link: &str, w: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = super::links::Mailto::parse(link) else {
            self.notice(t!("compose-that-email-link-isnt-valid"), true, cx);
            return;
        };
        self.compose_link(m, w, cx);
    }

    /// A new message from a `mailto:` link's parts (or a share's, macOS's
    /// Share menu: `tools::open_share`).
    pub(super) fn compose_link(
        &mut self,
        m: super::links::Mailto,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.compose_with(0, None, None, Some(m.to.clone()), None, w, cx);
        // The composer just opened is the newest.
        if let Some(composer) = self.composers.last().cloned() {
            composer.update(cx, |c, cx| {
                // The link's Cc and Bcc, with the sender's automatic ones.
                if !m.cc.is_empty() || !m.bcc.is_empty() {
                    if !m.cc.is_empty() {
                        c.draft.cc = m.cc.clone();
                    }
                    if !m.bcc.is_empty() {
                        c.draft.bcc = m.bcc.clone();
                    }
                    c.apply_auto_copies();
                }
                if !m.subject.is_empty() {
                    c.draft.subject = m.subject.clone();
                }
                if !m.body.is_empty() && !c.draft.formatted {
                    c.draft.body = format!("{}{}", m.body, c.draft.body);
                }
                if !m.in_reply_to.is_empty() {
                    c.draft.reply_id = m.in_reply_to.clone();
                }
                c.reload_fields(w, cx);
                // A formatted draft gets the link's text written in.
                if !m.body.is_empty() && c.draft.formatted {
                    c.insert_reply_text(&m.body, w, cx);
                }
                cx.notify();
            });
        }
    }

    /// `intro` (a suggested reply) starts the body, above the signature and
    /// quote.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn compose_with(
        &mut self,
        mode: u8,
        original: Option<Mail>,
        placement: Option<Placement>,
        to: Option<String>,
        intro: Option<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.compose_answer(mode, original, placement, to, intro, None, w, cx);
    }

    /// `compose_with`, a reply quoting only `excerpt` where one is given
    /// (`reply_quoting`).
    #[allow(clippy::too_many_arguments)]
    fn compose_answer(
        &mut self,
        mode: u8,
        original: Option<Mail>,
        placement: Option<Placement>,
        to: Option<String>,
        intro: Option<String>,
        excerpt: Option<Excerpt>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.onboarding {
            return;
        }
        if mode == EDIT_AS_NEW {
            if let Some(m) = original {
                self.edit_as_new(m, placement, w, cx);
            }
            return;
        }
        // A list's reply goes where its List-Post header says; mail from no
        // list that takes posts by mail has nowhere to answer.
        let list_post = match (&original, mode) {
            (Some(m), REPLY_LIST) => {
                match crate::manage::list_headers::post_address(m.list_links()) {
                    Some(to) => Some(to),
                    None => {
                        self.notice(t!("compose-no-list-to-reply-to"), true, cx);
                        return;
                    }
                }
            }
            (None, REPLY_LIST) => return,
            _ => None,
        };
        let mut forced = placement;
        let options = self.compose_options.clone();
        let original = original.filter(|_| mode > 0);
        // Asked again to answer a message whose answer of that kind is open
        // (Reply and Reply all are one kind), go back to it rather than start
        // another. A message has one inline answer: asked for the other kind
        // (Reply while forwarding it), open that where new messages open, so
        // it is seen and neither is lost.
        if let Some(m) = &original {
            if let Some(existing) = self.open_answer(m, forwards(mode), cx) {
                let inline = existing.read(cx).placement == Placement::Inline;
                let window = existing.read(cx).window;
                existing.update(cx, |c, cx| {
                    c.minimized = false;
                    c.focus_first(w, cx);
                    cx.notify();
                });
                if inline {
                    self.scroll_reader_to_end(w);
                } else if let Some(window) = window {
                    let _ = window.update(cx, |_, w, _| w.activate_window());
                }
                cx.notify();
                return;
            }
            if self.inline_composer(&m.id).is_some() {
                forced = forced.or(Some(match options.open_in {
                    ComposeOpen::Floating => Placement::Floating,
                    ComposeOpen::Maximized => Placement::Maximized,
                    ComposeOpen::Window => Placement::Window,
                }));
            }
        }
        // Writing to someone from an open message: from the account it came to.
        let account = original
            .as_ref()
            .and_then(|m| self.account_of(m))
            .or_else(|| {
                to.as_ref()
                    .and_then(|_| self.selected_mail())
                    .and_then(|m| self.account_of(&m))
            })
            // All Accounts: the workspace's account to write from, if set.
            .or_else(|| self.workspace_from())
            .or_else(|| self.current_account());
        let own = account
            .as_ref()
            .map(|a| a.email.clone())
            .unwrap_or_default();
        // The sending address's signature, or its mailbox's, or everyone's.
        // An HTML signature's HTML is kept with the draft, for its HTML.
        let sign = |reply: bool, draft: &mut Draft| -> Signature {
            let address = if !draft.send_as.is_empty() {
                draft.send_as.clone()
            } else {
                account
                    .as_ref()
                    .and_then(|a| a.identities.iter().find(|i| i.id == draft.identity))
                    .map(|i| i.email.clone())
                    .unwrap_or_else(|| own.clone())
            };
            if reply && !options.signature_on_replies {
                return Signature::default();
            }
            let signature = options.signature(&draft.account, &address);
            draft.signature_html = signature.html.clone();
            draft.signature = signature.text.clone();
            signature
        };
        let mut draft = Draft {
            id: uuid::Uuid::new_v4().to_string(),
            account: account
                .as_ref()
                .map(|a| a.id.clone())
                .unwrap_or_else(|| "demo".into()),
            formatted: options.formatted && !account.as_ref().is_some_and(|a| a.plain_text_only),
            ..Draft::default()
        };
        // New messages start from the account's default sending address;
        // answers go from the address they were sent to.
        if original.is_none()
            && let Some(i) = account.as_ref().and_then(default_identity)
        {
            draft.identity = i.id.clone();
        }
        // What is written, the signature and the quote, in the order chosen.
        let (signature, quote, forward) = match &original {
            None => (sign(false, &mut draft), String::new(), false),
            Some(m) => {
                let forward = forwards(mode);
                // RFC 9788 §6.1: the real subject, not a hidden one's "...".
                draft.subject = reply_subject(&self.backend.real_subject(m), forward);
                // Marked answered or forwarded once this is sent.
                draft.original = m.id.clone();
                draft.forwarding = forward;
                // RFC 9788 §6.1: as protected as what it answers.
                let start = self.backend.answering(m).start();
                if start.encrypt {
                    draft.encrypt = true;
                    draft.encrypt_subject = start.hide_subject;
                }
                self.backend.label_answer(&mut draft, m);
                // Forwarded as it is, it stays the kind of message it was
                // (RFC 3458 §4).
                if mode == 3 {
                    draft.context = m.context();
                }
                // Answer as the alias the message was sent to.
                let aliases = fwd::sendable(&self.forwarding);
                if let Some(alias) = alias_addressed(m, &aliases) {
                    draft.send_as = alias.email.clone();
                }
                // Sent to one of the account's other addresses: answer as it.
                if draft.send_as.is_empty()
                    && let Some(i) = account.as_ref().and_then(|a| identity_addressed(m, a))
                {
                    draft.identity = i.id.clone();
                }
                // Sent to a plus address of the account's, or of one of its
                // other addresses (you+tag@domain): answer from it, unless
                // its server refused plus addresses (then from the address).
                if draft.send_as.is_empty()
                    && let Some(a) = account.as_ref()
                    && let Some((identity, tag)) = crate::manage::subaddress::reply_tag(m, a)
                {
                    let refused = crate::manage::subaddress::refused_addresses(&self.backend.store);
                    if crate::manage::subaddress::usable(&refused, a, &identity) {
                        draft.plus_tag = tag;
                    }
                    draft.identity = identity;
                }
                // A mailbox kept to its aliases answers its own sent mail as
                // the alias it went out as.
                let mask = self.mask_for(m);
                if draft.send_as.is_empty()
                    && let Some(k) = &mask
                {
                    draft.send_as = k.alias.clone();
                }
                // Nothing quoted names the mailbox behind the alias.
                let masked = |text: &str| match &mask {
                    Some(k) => k.apply(text).into_owned(),
                    None => text.to_owned(),
                };
                let recipients = |list: &str| match &mask {
                    Some(k) => k.recipients(list),
                    None => list.to_owned(),
                };
                let sender = match &mask {
                    Some(k) if k.sent => k.sender(),
                    _ => m.sender.to_string(),
                };
                if !forward {
                    // None of the account's own addresses answer themselves.
                    let mut mine = vec![own.as_str(), draft.send_as.as_str()];
                    if let Some(a) = &account {
                        mine.extend(a.identities.iter().map(|i| i.email.as_str()));
                    }
                    // Nor do their plus addresses (you+tag@domain).
                    let mut mailboxes = vec![own.as_str()];
                    if let Some(a) = &account {
                        mailboxes.extend(a.identities.iter().map(|i| i.email.as_str()));
                    }
                    let (to, cc) = match &list_post {
                        // Only the list: its members get it from there.
                        Some(list) => (list.clone(), String::new()),
                        None => reply_recipients(m, mode == 2, &mine, &mailboxes),
                    };
                    // Reverse aliases show as the contacts they stand for;
                    // sending routes them through the alias again.
                    let (to, cc) = match &mask {
                        Some(k) => (
                            fwd::unreverse(&to, &k.contacts).into_owned(),
                            fwd::unreverse(&cc, &k.contacts).into_owned(),
                        ),
                        None => (to, cc),
                    };
                    draft.to = to;
                    draft.cc = cc;
                    draft.reply_id = m.message_id.clone();
                    draft.references = format!("{} {}", m.references(), m.message_id)
                        .trim()
                        .to_string();
                }
                let quoted = masked(&m.body.clone().unwrap_or_default());
                let quote = if let Some(excerpt) = excerpt.as_ref().filter(|_| !forward) {
                    // Only the part quoted, under the usual attribution.
                    let intro = crate::i18n::in_outgoing(|| {
                        t!("outgoing-wrote", date = date_full(m.date), name = sender)
                    });
                    let part = if draft.formatted {
                        &excerpt.markdown
                    } else {
                        &excerpt.plain
                    };
                    format!("{intro}\n{}", masked(part.trim_end()))
                } else if mode == 4 {
                    // The message itself goes as an attachment.
                    String::new()
                } else if forward {
                    // In the language of mail Picacho writes (Settings).
                    let header = crate::i18n::in_outgoing(|| {
                        let mut lines = vec![
                            t!("outgoing-forwarded-message").to_owned(),
                            t!(
                                "outgoing-forward-header",
                                name = sender,
                                address = masked(&m.from),
                                date = date_full(m.date),
                                subject = m.subject,
                                to = recipients(&m.to),
                            ),
                        ];
                        if !m.cc().is_empty() {
                            lines.push(t!("outgoing-forward-cc", cc = recipients(m.cc())));
                        }
                        lines.join("\n")
                    });
                    format!("{header}\n\n{quoted}")
                } else if options.quote_original {
                    let intro = crate::i18n::in_outgoing(|| {
                        t!("outgoing-wrote", date = date_full(m.date), name = sender)
                    });
                    format!(
                        "{intro}\n{}",
                        quoted
                            .lines()
                            // Nested quotes stay compact: ">>", not "> >".
                            .map(|l| if l.is_empty() || l.starts_with('>') {
                                format!(">{l}")
                            } else {
                                format!("> {l}")
                            })
                            .collect::<Vec<_>>()
                            .join("\n")
                    )
                } else {
                    String::new()
                };
                (sign(true, &mut draft), quote, forward)
            }
        };
        // `intro` (a suggested reply) is written in where the writer writes.
        let parts = if excerpt.is_some() && !forward && !quote.is_empty() {
            // A quoted excerpt is answered under it, as a review is.
            let mut parts = vec![
                composing::Part::Quote(quote),
                composing::Part::Written(intro.unwrap_or_default()),
            ];
            if !signature.text.is_empty() {
                parts.push(composing::Part::Signature);
            }
            parts
        } else {
            composing::arrange(
                &options,
                intro.unwrap_or_default(),
                quote,
                !signature.text.is_empty(),
                forward,
            )
        };
        let delimited = options.signature_delimiter;
        draft.body = composing::render_parts(&parts, &signature, delimited);
        if draft.formatted {
            // The formatted document, with a line to write on, and the
            // signature marked as such (to be found with or without its
            // "-- " line).
            let doc = super::composer::arranged_doc(&parts, &signature, delimited);
            draft.html = crate::manage::richtext::html::to_html(&doc);
        }
        if let Some(to) = to {
            draft.to = to;
        }
        // A mailbox kept to its aliases writes as one of them.
        if draft.send_as.is_empty()
            && draft.identity.is_empty()
            && let Some(alias) =
                fwd::default_alias(&self.forwarding, &self.accounts, &draft.account)
        {
            draft.send_as = alias;
        }
        // An alias is an address of its own: no plus tag goes with it.
        if !draft.send_as.is_empty() {
            draft.plus_tag.clear();
        }
        // The sender's automatic Cc and Bcc, in their fields to be seen.
        let (cc, bcc) = crate::manage::auto_copies::of_sender(account.as_ref(), &draft);
        crate::manage::auto_copies::apply(&mut draft, cc, bcc);
        let placement = forced.unwrap_or(match (&original, options.reply_placement) {
            (Some(_), ReplyPlacement::Inline) if self.reader_visible(w) => Placement::Inline,
            _ => match options.open_in {
                ComposeOpen::Floating => Placement::Floating,
                ComposeOpen::Maximized => Placement::Maximized,
                ComposeOpen::Window => Placement::Window,
            },
        });
        let answers = original
            .as_ref()
            .filter(|_| placement == Placement::Inline)
            .map(|m| m.id.clone());
        // A forward carries the original's attachments, or the original.
        let then: ComposerMade = Box::new(move |this, composer, _, cx| {
            if let (Some(composer), Some(m)) = (composer, original)
                && (mode == 4 || (mode == 3 && m.has_attachments()))
            {
                this.attach_forwarded(composer, m, mode == 4, cx);
            }
        });
        self.open_composer_then(draft, placement, answers, then, w, cx);
    }

    /// Opens `m` as a new draft (Edit as New), where new messages open or
    /// in `placement`: its recipients, subject, text (formatted as it was)
    /// and attachments, ready to change and send again. It answers and
    /// forwards nothing. The message is read (downloaded and decrypted
    /// where needed) off the interface's thread first.
    pub(super) fn edit_as_new(
        &mut self,
        m: Mail,
        placement: Option<Placement>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.onboarding || m.pending {
            return;
        }
        // A draft opens as itself; there is no message of it to read.
        if m.folder == Folder::Drafts && self.drafts.iter().any(|d| d.id == m.id) {
            if let Some(d) = self.drafts.iter().find(|d| d.id == m.id).cloned() {
                self.open_draft(d, w, cx);
            }
            return;
        }
        let Some(account) = self.account_of(&m) else {
            self.notice(t!("compose-this-message-cant-be-edited-as-new"), true, cx);
            return;
        };
        // Asked again while it is being read: it opens once.
        if !self.opening_as_new.insert(m.id.clone()) {
            return;
        }
        // A new id of its own: its files are kept under it from the start.
        let id = uuid::Uuid::new_v4().to_string();
        let backend = self.backend.clone();
        let (a, mail) = (account.clone(), m.clone());
        self.busy += 1;
        cx.notify();
        cx.spawn_in(w, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    // A panic is reported as its error, as `task` does.
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        backend.draft_as_new(&a, &mail, &id)
                    }))
                    .unwrap_or_else(|_| {
                        Err(anyhow::anyhow!(t!(
                            "ui-something-went-wrong-while-doing-this"
                        )))
                    })
                })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.busy = this.busy.saturating_sub(1);
                this.opening_as_new.remove(&m.id);
                match result {
                    Ok(draft) => this.open_as_new(draft, &m, &account, placement, w, cx),
                    Err(e) => this.notice(
                        t!(
                            "compose-the-message-couldnt-be-opened-as-new",
                            e = format!("{e:#}")
                        ),
                        true,
                        cx,
                    ),
                }
                cx.notify();
            });
        })
        .detach();
    }

    /// Opens `draft`, read from `m` by `draft_as_new`, sent from where `m`
    /// came from (your sent mail) or to (mail you received).
    fn open_as_new(
        &mut self,
        mut draft: Draft,
        m: &Mail,
        account: &Account,
        placement: Option<Placement>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let aliases = fwd::sendable(&self.forwarding);
        let from = as_new_from(m, account, &aliases);
        draft.identity = from.identity;
        draft.send_as = from.send_as;
        // Not from a plus address its server refused.
        let refused = crate::manage::subaddress::refused_addresses(&self.backend.store);
        if crate::manage::subaddress::usable(&refused, account, &draft.identity) {
            draft.plus_tag = from.plus_tag;
        }
        let mask = self.mask_for(m);
        if let Some(k) = &mask {
            // A mailbox kept to its aliases sends its own mail again as
            // the alias it went out as, and its reverse aliases show as
            // the contacts they stand for (sending routes them again).
            if k.sent && draft.send_as.is_empty() && draft.identity.is_empty() {
                draft.send_as = k.alias.clone();
            }
            draft.to = fwd::unreverse(&draft.to, &k.contacts).into_owned();
            draft.cc = fwd::unreverse(&draft.cc, &k.contacts).into_owned();
            draft.bcc = fwd::unreverse(&draft.bcc, &k.contacts).into_owned();
        }
        // Where replies go is the sender's own choice: kept for your own
        // mail, never taken from someone else's.
        // So are hidden copies: a Bcc another's message carries (which
        // mail that was delivered shouldn't) would copy someone unseen.
        if !from.own && !mask.as_ref().is_some_and(|k| k.sent) {
            draft.reply_to.clear();
            draft.bcc.clear();
        }
        // RFC 9788 §6.1: what was encrypted stays as protected.
        let start = self.backend.answering(m).start();
        if start.encrypt {
            draft.encrypt = true;
            draft.encrypt_subject = start.hide_subject;
        }
        self.backend.label_answer(&mut draft, m);
        // A mailbox kept to its aliases writes as one of them.
        if draft.send_as.is_empty()
            && draft.identity.is_empty()
            && let Some(alias) =
                fwd::default_alias(&self.forwarding, &self.accounts, &draft.account)
        {
            draft.send_as = alias;
        }
        // An alias is an address of its own: no plus tag goes with it.
        if !draft.send_as.is_empty() {
            draft.plus_tag.clear();
        }
        // The sender's automatic Cc and Bcc, in their fields to be seen.
        let (cc, bcc) = crate::manage::auto_copies::of_sender(Some(account), &draft);
        crate::manage::auto_copies::apply(&mut draft, cc, bcc);
        // A new message: never inline, as it answers nothing.
        let placement = placement.filter(|p| *p != Placement::Inline).unwrap_or(
            match self.compose_options.open_in {
                ComposeOpen::Floating => Placement::Floating,
                ComposeOpen::Maximized => Placement::Maximized,
                ComposeOpen::Window => Placement::Window,
            },
        );
        self.open_composer(draft, placement, None, w, cx);
    }

    /// Opens a saved draft where new messages open.
    pub(super) fn open_draft(&mut self, draft: Draft, w: &mut Window, cx: &mut Context<Self>) {
        // Here, or by the background monitor as the window opened.
        if self.scheduled_sending.contains(&draft.id) || self.backend.sending_scheduled(&draft.id) {
            self.notice(
                t!("compose-this-scheduled-message-is-being-sent"),
                false,
                cx,
            );
            return;
        }
        if let Some(open) = self
            .composers
            .iter()
            .find(|c| c.read(cx).draft.id == draft.id)
            .cloned()
        {
            open.update(cx, |c, cx| {
                c.minimized = false;
                c.focus_first(w, cx);
                cx.notify();
            });
            return;
        }
        let placement = match self.compose_options.open_in {
            ComposeOpen::Floating => Placement::Floating,
            ComposeOpen::Maximized => Placement::Maximized,
            ComposeOpen::Window => Placement::Window,
        };
        self.open_composer(draft, placement, None, w, cx);
    }

    /// Whether the reader is on screen, so an inline reply can be seen.
    fn reader_visible(&self, w: &Window) -> bool {
        self.selected.is_some()
            && !self.reader_collapsed
            && (super::window::content_size(w).width >= px(900.) || self.selected.is_some())
    }

    /// An open composer answering `m`: forwarding it, or replying to it.
    fn open_answer(&self, m: &Mail, forward: bool, cx: &App) -> Option<Entity<Composer>> {
        if forward {
            // Forwards don't name the message; only its inline one is known.
            return self
                .inline_composer(&m.id)
                .filter(|c| c.read(cx).draft.reply_id.is_empty());
        }
        if m.message_id.is_empty() {
            return self
                .inline_composer(&m.id)
                .filter(|c| !c.read(cx).draft.reply_id.is_empty());
        }
        let replies = |c: &&Entity<Composer>| c.read(cx).draft.reply_id == m.message_id;
        // The inline one first: it is where the reader is.
        self.inline_composer(&m.id)
            .filter(|c| replies(&c))
            .or_else(|| self.composers.iter().find(replies).cloned())
    }

    pub(super) fn inline_composer(&self, message: &str) -> Option<Entity<Composer>> {
        let id = self.inline_replies.get(message)?;
        self.composers
            .iter()
            .find(|c| c.entity_id() == *id)
            .cloned()
    }

    /// Creates a composer for `draft` in `placement`.
    pub(super) fn open_composer(
        &mut self,
        draft: Draft,
        placement: Placement,
        answers: Option<String>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_composer_with(draft, placement, answers, None, None, w, cx)
    }

    /// `open_composer`, then `then` with the composer once it is made
    /// (a window of its own opens once this update is over), or with none
    /// if it couldn't be.
    pub(super) fn open_composer_then(
        &mut self,
        draft: Draft,
        placement: Placement,
        answers: Option<String>,
        then: ComposerMade,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_composer_with(draft, placement, answers, None, Some(then), w, cx)
    }

    /// `open_composer`, the recipient rules' state carried from the
    /// composer the draft was in (`rules`, when moved to another place).
    /// A new draft gets every rule; one written before, only the
    /// encryption they require (`Composer::start_rules`).
    #[allow(clippy::too_many_arguments)]
    fn open_composer_with(
        &mut self,
        draft: Draft,
        placement: Placement,
        answers: Option<String>,
        rules: Option<super::composer::RulesState>,
        then: Option<ComposerMade>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Kept before (a saved draft), its format and signature were
        // settled as it was written.
        let fresh = rules.is_none() && !matches!(self.backend.store.draft(&draft.id), Ok(Some(_)));
        // A phone has one window: every composer covers it. An iPad opens
        // one in a window of its own (a scene) where asked to.
        let placement = match placement {
            Placement::Window if self.has_windows() => Placement::Window,
            _ if self.mobile.on => Placement::Maximized,
            placement => placement,
        };
        let answers = answers.filter(|_| placement == Placement::Inline);
        let accounts = self.accounts.clone();
        let aliases = fwd::sendable(&self.forwarding);
        let contacts = self.contacts();
        let options = self.compose_options.clone();
        let colors = self.colors();
        let backend = self.backend.clone();
        if placement == Placement::Window {
            let made: Rc<std::cell::RefCell<Option<Entity<Composer>>>> = Rc::default();
            let out = made.clone();
            let bounds = Bounds::centered(None, size(px(680.), px(640.)), cx);
            let this_weak = cx.weak_entity();
            let opened = cx.open_window(
                window::detached_options(
                    SharedString::from(if draft.subject.is_empty() {
                        t!("compose-new-message").to_string()
                    } else {
                        draft.subject.clone()
                    }),
                    bounds,
                ),
                move |window, cx| {
                    let composer = cx.new(|cx| {
                        Composer::new(
                            draft, placement, accounts, aliases, contacts, options, colors,
                            backend, window, cx,
                        )
                    });
                    composer.update(cx, |c, cx| {
                        c.window = Some(window.window_handle());
                        if let Some(rules) = rules {
                            c.rules = rules;
                        }
                        c.start_rules(fresh, window, cx);
                        c.focus_first(window, cx);
                    });
                    window::detached_opened(window);
                    *out.borrow_mut() = Some(composer.clone());
                    let view = cx.new(|_| ComposeWindow { composer });
                    cx.new(|cx| Root::new(view, window, cx))
                },
            );
            cx.spawn_in(w, async move |this, cx| {
                let handle = opened.await.ok();
                let composer = made.borrow_mut().take();
                let _ = this.update_in(cx, |this, w, cx| {
                    let (Some(handle), Some(composer)) = (handle, composer) else {
                        if let Some(then) = then {
                            then(this, None, w, cx);
                        }
                        return;
                    };
                    // An iPad's scene for it shows the draft again should the
                    // system restore it (it is saved as it is written).
                    if this.mobile.on {
                        let link = crate::display::scenes::SceneLink::Draft {
                            account: composer.read(cx).draft.account.clone(),
                            id: composer.read(cx).draft.id.clone(),
                        };
                        crate::display::scenes::remember(
                            AnyWindowHandle::from(handle).window_id(),
                            None,
                            Some(link.to_link()),
                        );
                    }
                    let app = this_weak.clone();
                    let watched = composer.clone();
                    let _ = handle.update(cx, |_, window, cx| {
                        window.on_window_should_close(cx, move |_, cx| {
                            watched.update(cx, |c, cx| c.save_now(cx));
                            let gone = watched.clone();
                            let _ = app.update(cx, |this, cx| {
                                this.forget_composer(&gone);
                                this.refresh_drafts(cx);
                            });
                            true
                        });
                    });
                    this.adopt_composer(composer.clone(), None, fresh, w, cx);
                    if let Some(then) = then {
                        then(this, Some(composer), w, cx);
                    }
                });
            })
            .detach();
            return;
        }
        let composer = cx.new(|cx| {
            Composer::new(
                draft, placement, accounts, aliases, contacts, options, colors, backend, w, cx,
            )
        });
        let mobile = self.mobile.on;
        composer.update(cx, |c, cx| {
            c.answers = answers.clone();
            c.mobile = mobile;
            if let Some(rules) = rules {
                c.rules = rules;
            }
            c.start_rules(fresh, w, cx);
            c.focus_first(w, cx);
        });
        self.adopt_composer(composer.clone(), answers, fresh, w, cx);
        if let Some(then) = then {
            then(self, Some(composer), w, cx);
        }
    }

    /// Takes in `composer`, just made in a window of its own or in `w`:
    /// its forwarding, writing help (replies suggested for a `fresh`
    /// draft) and events, and the composers' list.
    fn adopt_composer(
        &mut self,
        composer: Entity<Composer>,
        answers: Option<String>,
        fresh: bool,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let services = Self::alias_services(&self.forwarding);
        let alias_only = self.alias_only_accounts();
        let when = self.when.clone();
        // The workspace's directories, asked as recipients are typed.
        let directories = self.backend.live_directory_sources(|id| {
            self.workspace()
                .filter(|w| w.contacts.is_some())
                .is_none_or(|w| w.shows_contacts(id))
        });
        composer.update(cx, |c, _| {
            c.when = when;
            c.directories = directories;
            c.set_forwarding(fwd::sendable(&self.forwarding), services, alias_only)
        });
        // Writing help as Settings says; replies suggested as a new reply
        // opens, where asked for.
        let (assist, replies) = (self.writing.on, self.writing.replies_on_open);
        composer.update(cx, |c, cx| {
            c.set_assist(assist, replies, cx);
            if fresh {
                c.suggest_replies_on_open(cx);
            }
        });
        // The From menu should not offer aliases deleted elsewhere.
        self.refresh_aliases_due(super::views::ALIAS_REFRESH_SOON, cx);
        if let Some(message) = answers {
            self.inline_replies.insert(message, composer.entity_id());
            self.scroll_reader_to_end(w);
        }
        let subscription = cx.subscribe_in(&composer, w, |this, composer, event, w, cx| {
            this.on_composer_event(composer.clone(), event, w, cx)
        });
        self.composer_subscriptions
            .insert(composer.entity_id(), subscription);
        self.composers.push(composer.clone());
        // A reply in a team inbox: the team is told.
        self.team_replies_tick(cx);
        cx.notify();
    }

    fn on_composer_event(
        &mut self,
        composer: Entity<Composer>,
        event: &ComposerEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            ComposerEvent::Send => self.queue_send(composer, cx),
            ComposerEvent::Close => {
                composer.update(cx, |c, cx| c.save_now(cx));
                let account = composer.read(cx).draft.account.clone();
                // A phone's composer covers the screen, so closing it says
                // where the draft went (a desktop's button says Save and
                // close).
                let kept = self.mobile.on && !composer.read(cx).draft.is_empty();
                self.close_composer(&composer, cx);
                self.refresh_drafts(cx);
                self.sync_drafts_soon(&account, cx);
                if kept {
                    self.notice(t!("compose-saved-to-drafts"), false, cx);
                }
            }
            ComposerEvent::Discard => {
                let (id, account) = {
                    let d = &composer.read(cx).draft;
                    (d.id.clone(), d.account.clone())
                };
                // After its saves, in order (`queue_draft_write`).
                let backend = self.backend.clone();
                drop(super::composer::queue_draft_write(move || {
                    backend.discard_draft(&id)
                }));
                self.close_composer(&composer, cx);
                self.refresh_drafts(cx);
                self.sync_drafts_soon(&account, cx);
            }
            ComposerEvent::Place(placement) => self.place_composer(composer, *placement, w, cx),
            ComposerEvent::Saved => self.refresh_drafts(cx),
            ComposerEvent::NewAlias(service, mailbox) => {
                self.handle(Action::NewAliasFor(service.clone(), mailbox.clone()), w, cx);
            }
            ComposerEvent::Schedule(at) => self.schedule_send(composer, *at, cx),
            ComposerEvent::SaveTemplate(t) => self.save_template(t.clone(), cx),
            ComposerEvent::Merge(drafts) => self.merge_send(composer, drafts.clone(), cx),
            ComposerEvent::SaveSnippet(snippet) => self.save_snippet(snippet.clone(), cx),
            ComposerEvent::FullScreen(full) => self.mobile.composer_full = *full,
            ComposerEvent::AssistSettings => {
                self.handle(Action::Settings, w, cx);
                self.handle(Action::SettingsPage(Page::LocalAi), w, cx);
            }
        }
        // A reply closed or sent: the team is told it no longer is.
        if matches!(
            event,
            ComposerEvent::Close | ComposerEvent::Discard | ComposerEvent::Send
        ) {
            self.team_replies_tick(cx);
        }
        cx.notify();
    }

    pub(super) fn save_compose_options(&mut self, options: ComposeOptions, cx: &mut Context<Self>) {
        let before = self.compose_options.clone();
        self.save_preference(
            crate::manage::composing::PREFERENCE,
            &serde_json::to_string(&options).unwrap(),
            cx,
            move |this, cx| this.use_compose_options(before, cx),
        );
        self.use_compose_options(options, cx);
        cx.notify();
    }

    /// Keeps the organization domains typed in Settings, as
    /// `send_checks::parse_domains` reads them.
    pub(super) fn save_internal_domains(&mut self, typed: &str, cx: &mut Context<Self>) {
        let domains = crate::manage::send_checks::parse_domains(typed);
        if domains == self.compose_options.internal_domains {
            return;
        }
        let mut options = self.compose_options.clone();
        options.internal_domains = domains;
        self.save_compose_options(options, cx);
    }

    fn use_compose_options(&mut self, options: ComposeOptions, cx: &mut Context<Self>) {
        for composer in &self.composers {
            composer.update(cx, |c, cx| {
                c.options = options.clone();
                c.compose_options_changed();
                cx.notify();
            });
        }
        self.compose_options = options;
    }

    pub(super) fn refresh_drafts(&mut self, cx: &mut Context<Self>) {
        if self.folder == Folder::Drafts {
            self.load_drafts(cx);
        }
    }
    /// Brings an account's drafts and its server's Drafts folder in step,
    /// in the background; the Drafts list reloads if anything changed.
    pub(super) fn sync_drafts_soon(&mut self, account: &str, cx: &mut Context<Self>) {
        let Some(a) = self.accounts.iter().find(|a| a.id == account).cloned() else {
            return;
        };
        if a.provider == Provider::Pop3
            || self.account_blocked(&a.id)
            || !self.draft_syncs.insert(a.id.clone())
        {
            return;
        }
        self.draft_synced
            .insert(a.id.clone(), std::time::Instant::now());
        let id = a.id.clone();
        self.task(
            cx,
            move |b| {
                // With the drafts saved just before.
                super::composer::wait_for_draft_writes(None);
                b.sync_drafts(&a)
            },
            move |this, result, cx| {
                this.draft_syncs.remove(&id);
                this.account_result(
                    &id,
                    IssueSource::Sync(Folder::Drafts.key().into()),
                    &result,
                    cx,
                );
                if result.is_ok() {
                    this.refresh_drafts(cx);
                }
            },
        );
    }

    /// Moves a composer. Within the main window it only changes how it is
    /// drawn; to or from a window of its own, it is reopened there with the
    /// same draft.
    fn place_composer(
        &mut self,
        composer: Entity<Composer>,
        placement: Placement,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let from = composer.read(cx).placement;
        // A phone keeps composers full screen. An iPad also moves one into
        // a window of its own (a scene) and back, covering the mail window.
        let placement = match placement {
            _ if !self.mobile.on => placement,
            Placement::Maximized => Placement::Maximized,
            Placement::Window if self.has_windows() => Placement::Window,
            _ if from == Placement::Window => Placement::Maximized,
            _ => return,
        };
        let windowed = |p: Placement| p == Placement::Window;
        if !windowed(from) && !windowed(placement) {
            self.inline_replies
                .retain(|_, id| *id != composer.entity_id());
            composer.update(cx, |c, cx| {
                c.placement = placement;
                c.answers = None;
                c.minimized = false;
                c.origin = None;
                c.focus_first(w, cx);
                cx.notify();
            });
            return;
        }
        let (draft, rules) = composer.update(cx, |c, cx| (c.snapshot(cx), c.rules.carried()));
        self.close_composer(&composer, cx);
        self.open_composer_with(draft, placement, None, Some(rules), None, w, cx);
    }

    /// Removes a composer from view, closing its window if it has one.
    pub(super) fn close_composer(&mut self, composer: &Entity<Composer>, cx: &mut App) {
        let window = composer.read(cx).window;
        self.forget_composer(composer);
        if let Some(window) = window {
            let _ = window.update(cx, |_, w, _| w.remove_window());
        }
    }

    fn forget_composer(&mut self, composer: &Entity<Composer>) {
        let id = composer.entity_id();
        self.composers.retain(|c| c.entity_id() != id);
        self.inline_replies.retain(|_, c| *c != id);
        self.composer_subscriptions.remove(&id);
    }

    /// Closes any composer editing a draft that was deleted.
    pub(super) fn drop_composer_for_draft(&mut self, draft: &str, cx: &mut App) {
        let open: Vec<_> = self
            .composers
            .iter()
            .filter(|c| c.read(cx).draft.id == draft)
            .cloned()
            .collect();
        for composer in open {
            self.close_composer(&composer, cx);
        }
    }

    /// Saves every open draft before quitting, and waits for every draft
    /// write queued (`composer::queue_draft_write`) to be done: the app
    /// ends right after. At most `QUIT_WAIT`: a cache held longer than that
    /// (by a sync) doesn't keep Picacho from quitting.
    pub(super) fn persist_draft(&mut self, cx: &mut App) {
        const QUIT_WAIT: Duration = Duration::from_secs(10);
        for composer in self.composers.clone() {
            composer.update(cx, |c, cx| c.save_now(cx));
        }
        if !super::composer::wait_for_draft_writes(Some(QUIT_WAIT)) {
            eprintln!("Picacho: quitting before every draft was saved");
        }
    }

    /// People to suggest as recipients: senders of loaded mail, most recent
    /// first, one entry per address.
    /// People to suggest in a composer's address fields: everyone in the
    /// listed mail, newest first, up to 2,000, not counting your own
    /// addresses. Kept until the list or your addresses change.
    pub(super) fn contacts(&self) -> Rc<Vec<(String, String)>> {
        let mut own: Vec<String> = self
            .accounts
            .iter()
            .flat_map(|a| {
                std::iter::once(a.email.to_lowercase())
                    .chain(a.identities.iter().map(|i| i.email.to_lowercase()))
            })
            .collect();
        own.sort();
        if let Some((revision, addresses, contacts)) = &*self.contacts_cache.borrow()
            && *revision == self.list_revision
            && *addresses == own
        {
            return contacts.clone();
        }
        // The address book first, then people seen in mail.
        // The workspace's address books.
        let mut people = crate::manage::backend::contacts::people(&self.workspace_contacts());
        let mut seen: HashSet<String> = people.iter().map(|(_, e)| e.to_lowercase()).collect();
        seen.extend(own.iter().cloned());
        people.retain(|(_, e)| !own.contains(&e.to_lowercase()));
        // The whole list's, as the list thread gathered them, then the rows
        // held (those come since, and lists made otherwise).
        let held = gather_contacts(
            &self
                .messages
                .held_rows()
                .map(|(_, m)| &**m)
                .collect::<Vec<&Mail>>(),
            &own,
        );
        let owned: HashSet<&str> = own.iter().map(String::as_str).collect();
        people.extend(
            self.list_people
                .iter()
                .flat_map(|p| p.iter().cloned())
                .filter(|(_, e)| !owned.contains(e.to_lowercase().as_str()))
                .chain(held)
                .filter(|(_, e)| seen.insert(e.to_lowercase())),
        );
        let contacts = Rc::new(people);
        *self.contacts_cache.borrow_mut() = Some((self.list_revision, own, contacts.clone()));
        contacts
    }

    /// Brings the end of the reader, where its inline reply is, into view.
    /// The reader asks for it while it is drawn with the reply in it, so
    /// the scroll uses the layout the reply is part of; a few times over,
    /// as the reply sizes itself once it is shown. (Waiting for frames
    /// instead could scroll before the reply was laid out, leaving it
    /// below a long email, out of sight.)
    fn scroll_reader_to_end(&self, w: &mut Window) {
        self.reader_to_end.set(3);
        w.refresh();
    }

    // Sending.

    /// Takes a checked draft from its composer and sends it after the undo
    /// delay. The composer is hidden meanwhile and comes back on Undo or on
    /// failure, with the draft kept.
    fn queue_send(&mut self, composer: Entity<Composer>, cx: &mut Context<Self>) {
        let placement = composer.read(cx).placement;
        composer.update(cx, |c, cx| {
            // Sent again from the Outbox: it goes now, or back there, but
            // isn't left due should this try fail for good.
            if c.draft.outbox.is_some() {
                crate::manage::backend::outbox::take_out(&mut c.draft);
            }
            c.save_now(cx);
            c.sending = true;
            c.error = None;
            cx.notify();
        });
        let window = composer.read(cx).window;
        self.forget_composer(&composer);
        if let Some(window) = window {
            composer.update(cx, |c, _| c.window = None);
            let _ = window.update(cx, |_, w, _| w.remove_window());
        }
        self.outbox_generation += 1;
        let id = self.outbox_generation;
        // Proton holds the message for the undo delay itself (its
        // DelaySendSeconds), Tuta for the end of it (its undo job): it goes
        // that much sooner, and Undo takes it back.
        let server_hold = self.server_hold(&composer, cx);
        self.outbox.push(Outgoing {
            id,
            composer,
            placement,
            delivering: false,
            held_until: None,
        });
        // The composer is gone from where focus was: what became of it.
        announce::announce(cx, t!("compose-sending"), announce::Politeness::Polite);
        let delay = Duration::from_secs(u64::from(
            self.compose_options
                .undo_send_seconds
                .saturating_sub(server_hold),
        ));
        let timer = cx.background_executor().timer(delay);
        cx.spawn(async move |this, cx| {
            timer.await;
            let _ = this.update(cx, |this, cx| this.deliver(id, cx));
        })
        .detach();
        cx.notify();
    }

    fn deliver(&mut self, id: u64, cx: &mut Context<Self>) {
        let Some(out) = self.outbox.iter_mut().find(|o| o.id == id) else {
            return;
        };
        if out.delivering {
            return;
        }
        out.delivering = true;
        let composer = out.composer.clone();
        let draft = composer.update(cx, |c, cx| c.snapshot(cx));
        let Some(a) = self
            .accounts
            .iter()
            .find(|a| a.id == draft.account)
            .or(self.accounts.first())
            .cloned()
        else {
            self.send_failed(
                id,
                t!("compose-connect-an-account-before-sending-your").into(),
                cx,
            );
            return;
        };
        let server_undo = self.server_hold(&composer, cx);
        let draft = Draft {
            account: a.id.clone(),
            server_undo,
            ..draft
        };
        let draft_id = draft.id.clone();
        self.sending = true;
        let account_id = a.id.clone();
        let follow_up = draft.follow_up;
        // Signed or encrypted with a phone's security key, it's asked for.
        self.key_task(
            cx,
            move |b| {
                // Its saves first: sending discards the draft, and a save
                // landing after would bring it back.
                super::composer::wait_for_draft_writes(None);
                b.send_noting(&a, &draft)
            },
            move |this, result, cx| {
                let gone = result
                    .as_ref()
                    .err()
                    .and_then(|e| e.downcast_ref::<fwd::AliasGone>())
                    .cloned();
                let tag_refused = result
                    .as_ref()
                    .err()
                    .and_then(|e| e.downcast_ref::<crate::manage::subaddress::Refused>())
                    .cloned();
                // Nor is a refused plus address: From goes back to the
                // address itself, and sending again sends from it.
                if let (Some(refused), Err(e)) = (tag_refused, &result) {
                    this.plus_tag_refused(id, refused, format!("{e:#}"), cx);
                    this.sending = this.outbox.iter().any(|o| o.delivering);
                    return;
                }
                // A deleted alias is not a problem with the mailbox.
                if gone.is_none() {
                    this.account_result(&account_id, IssueSource::Send, &result, cx);
                }
                match (result, gone) {
                    (Ok(_), _)
                        if server_undo > 0
                            && (crate::manage::backend::proton_extras::held(&draft_id)
                                .is_some()
                                || crate::manage::backend::tuta_send::held(&draft_id)) =>
                    {
                        this.held_by_server(id, server_undo, cx);
                    }
                    (Ok(notes), _) => {
                        // Sent as an alias: its routed addresses are known now.
                        this.alias_routes = fwd::routes(&this.backend.store);
                        this.reverse_contacts =
                            Arc::new(fwd::reverse_contacts(&this.backend.store));
                        this.outbox.retain(|o| o.id != id);
                        if notes.is_empty() && follow_up.is_some() {
                            this.notice(t!("compose-message-sent-waiting"), false, cx);
                        } else if notes.is_empty() {
                            this.notice(t!("compose-message-sent"), false, cx);
                        } else {
                            this.notice(
                                t!("compose-message-sent-2", notes = notes.join(" ")),
                                false,
                                cx,
                            );
                        }
                        this.refresh_drafts(cx);
                        this.sync_drafts_soon(&account_id, cx);
                        // Waited on for a reply: Waiting For lists it.
                        if follow_up.is_some() {
                            this.recheck_follow_ups(cx);
                        }
                    }
                    (Err(_), Some(gone)) => this.alias_gone(id, gone, cx),
                    // Offline, or the server's away: nothing went, and it
                    // waits in the Outbox for a connection.
                    (Err(e), None) if crate::sync::retry::later(&e) => {
                        this.send_to_outbox(id, format!("{e:#}"), cx)
                    }
                    (Err(e), None) => this.send_failed(id, format!("{e:#}"), cx),
                }
                this.sending = this.outbox.iter().any(|o| o.delivering);
            },
        );
        cx.notify();
    }

    /// Sends a mail merge's messages one after another, a moment apart (as
    /// servers limit how fast mail may go), the composer saying how far it
    /// got. Closing the composer doesn't stop it, and what's left is kept:
    /// quitting, the rest go when Picacho starts again. All sent, the draft
    /// goes; otherwise it stays, saying to whom they couldn't be sent.
    fn merge_send(
        &mut self,
        composer: Entity<Composer>,
        drafts: Vec<Draft>,
        cx: &mut Context<Self>,
    ) {
        if self.merge_queue.is_some() {
            composer.update(cx, |c, cx| {
                c.error = Some(t!("compose-merge-already-sending").into());
                cx.notify();
            });
            return;
        }
        let (id, account) = {
            let d = &composer.read(cx).draft;
            (d.id.clone(), d.account.clone())
        };
        let queue = crate::manage::authoring::merge::Queue {
            draft: id,
            account,
            total: drafts.len(),
            remaining: drafts,
            failed: vec![],
        };
        if let Err(e) = queue.save(&self.backend.store) {
            composer.update(cx, |c, cx| {
                c.error = Some(format!("{e:#}"));
                cx.notify();
            });
            return;
        }
        composer.update(cx, |c, cx| {
            c.save_now(cx);
            c.sending = true;
            c.error = None;
            c.merge_progress = Some((0, queue.total));
            cx.notify();
        });
        self.merge_queue = Some(queue);
        self.merge_composer = Some(composer);
        self.merge_next(true, cx);
    }

    /// A mail merge left unfinished when Picacho last stopped: the rest go.
    pub(super) fn resume_merge(&mut self, cx: &mut Context<Self>) {
        if self.merge_queue.is_some() {
            return;
        }
        let Some(queue) = crate::manage::authoring::merge::Queue::load(&self.backend.store) else {
            return;
        };
        let left = queue.remaining.len();
        if left > 0 {
            self.notice(t!("compose-merge-resuming", count = left), false, cx);
        }
        self.merge_composer = self
            .composers
            .iter()
            .find(|c| c.read(cx).draft.id == queue.draft)
            .cloned();
        self.merge_queue = Some(queue);
        self.merge_next(true, cx);
    }

    fn merge_next(&mut self, first: bool, cx: &mut Context<Self>) {
        let Some(queue) = &self.merge_queue else {
            return;
        };
        let Some(d) = queue.remaining.first().cloned() else {
            return self.merge_done(cx);
        };
        let (total, left) = (queue.total, queue.remaining.len());
        let Some(a) = self
            .accounts
            .iter()
            .find(|a| a.id == queue.account)
            .or(self.accounts.first())
            .cloned()
        else {
            // Without an account, nothing more can go.
            let error = t!("compose-connect-an-account-before-sending-your");
            if let Some(q) = &mut self.merge_queue {
                for d in q.remaining.drain(..) {
                    q.failed.push(format!("{} ({error})", d.to));
                }
            }
            return self.merge_done(cx);
        };
        if let Some(c) = &self.merge_composer {
            c.update(cx, |c, cx| {
                c.merge_progress = Some((total - left, total));
                cx.notify();
            });
        }
        // How far, sparingly; how it ended is `merge_done`'s.
        let current = (total - left + 1).min(total);
        announce::progress(
            cx,
            announce::Work::Merge,
            total - left,
            total,
            || t!("composer-merge-sending", current = current, count = total),
            String::new,
        );
        let d = Draft {
            account: a.id.clone(),
            ..d
        };
        let to = d.to.clone();
        self.task(
            cx,
            move |b| {
                if first {
                    super::composer::wait_for_draft_writes(None);
                }
                use crate::manage::authoring::merge::Queue;
                Queue::take(&b.store, &d.id)?;
                let result = b
                    .send_noting(&a, &d)
                    .map(|_| ())
                    .map_err(|e| format!("{e:#}"));
                Queue::done(&b.store, &to, result.clone().err())?;
                Ok((to, result))
            },
            move |this, result, cx| {
                let failure = match result {
                    Ok((_, Ok(()))) => None,
                    Ok((to, Err(e))) => Some(format!("{to} ({e})")),
                    // Keeping the queue failed: stop here, as kept.
                    Err(e) => {
                        this.merge_queue = None;
                        this.merge_composer = None;
                        this.notice(format!("{e:#}"), true, cx);
                        return;
                    }
                };
                let more = this.merge_queue.as_mut().is_some_and(|q| {
                    q.remaining.remove(0);
                    q.failed.extend(failure);
                    !q.remaining.is_empty()
                });
                if !more {
                    return this.merge_next(false, cx);
                }
                cx.spawn(async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(800))
                        .await;
                    let _ = this.update(cx, |this, cx| this.merge_next(false, cx));
                })
                .detach();
            },
        );
    }

    fn merge_done(&mut self, cx: &mut Context<Self>) {
        let Some(queue) = self.merge_queue.take() else {
            return;
        };
        // Its end is said below, as a notice or the composer's error.
        announce::forget(cx, &announce::Work::Merge);
        let composer = self.merge_composer.take();
        let _ = crate::manage::authoring::merge::Queue::clear(&self.backend.store);
        let (count, failed) = (queue.total, queue.failed);
        let open = composer
            .as_ref()
            .is_some_and(|c| self.composers.contains(c));
        if failed.is_empty() {
            let backend = self.backend.clone();
            let id = queue.draft.clone();
            drop(super::composer::queue_draft_write(move || {
                backend.discard_draft(&id)
            }));
            if let Some(c) = &composer {
                self.close_composer(c, cx);
            }
            self.notice(t!("compose-merge-sent", count = count), false, cx);
        } else {
            let sent = count.saturating_sub(failed.len());
            let error = t!(
                "compose-merge-some-failed",
                sent = sent,
                count = count,
                failed = failed.join("; ")
            );
            if let Some(c) = &composer {
                c.update(cx, |c, cx| {
                    c.sending = false;
                    c.merge_progress = None;
                    c.error = Some(error.clone());
                    cx.notify();
                });
            }
            // Closed meanwhile (or after a restart): the draft waits in
            // Drafts, and this says why.
            if !open {
                self.notice(error, true, cx);
            }
        }
        self.refresh_drafts(cx);
        self.sync_drafts_soon(&queue.account, cx);
    }

    /// Puts a checked draft aside to be sent at `at` (Send Later): it is
    /// saved with the time and waits in Drafts.
    fn schedule_send(&mut self, composer: Entity<Composer>, at: i64, cx: &mut Context<Self>) {
        composer.update(cx, |c, cx| {
            c.draft.send_at = Some(at);
            c.draft.send_error.clear();
            c.save_now(cx);
            // A Proton message's password isn't kept with the draft: it
            // waits in the keychain until the message is sent.
            crate::manage::backend::proton_extras::keep_message_password(&c.draft);
        });
        let account = composer.read(cx).draft.account.clone();
        let id = composer.read(cx).draft.id.clone();
        self.scheduled_retry.remove(&id);
        self.close_composer(&composer, cx);
        let when = crate::manage::composing::describe_later(at, chrono::Local::now());
        self.notice(t!("compose-scheduled-to-send", when = when), false, cx);
        self.refresh_drafts(cx);
        self.sync_drafts_soon(&account, cx);
        // Handed to a server that holds it until then, where the account
        // lets it; otherwise it stays scheduled here.
        if let Some(a) = self
            .accounts
            .iter()
            .find(|a| a.id == account && a.server_send_later && !a.activesync())
            .cloned()
        {
            self.scheduled_sending.insert(id.clone());
            let handed = id.clone();
            self.task(
                cx,
                move |b| b.hand_to_server(&a, &handed),
                move |this, result, cx| {
                    match result {
                        Ok(true) => {
                            this.notice(
                                t!("compose-handed-to-the-server-which-sends", when = when),
                                false,
                                cx,
                            );
                            this.recheck_follow_ups(cx);
                        }
                        Ok(false) => {}
                        Err(e) => this.notice(
                            t!(
                                "compose-the-server-couldnt-take-it-picacho",
                                e = format!("{:#}", e),
                                when = when
                            ),
                            true,
                            cx,
                        ),
                    }
                    this.scheduled_sending.remove(&id);
                    this.refresh_drafts(cx);
                },
            );
        }
    }

    /// Sends the scheduled drafts whose time has come, except any open in
    /// a composer (being changed) or already going. With no window open the
    /// background monitor sends them (`manage::background`); ones whose time
    /// passed while Picacho wasn't running go at the next check after it
    /// starts.
    pub(super) fn send_due(&mut self, cx: &mut Context<Self>) {
        // A mail merge Picacho stopped in the middle of goes on.
        self.resume_merge(cx);
        let mut open: HashSet<String> = self
            .composers
            .iter()
            .map(|c| c.read(cx).draft.id.clone())
            .collect();
        open.extend(
            self.outbox
                .iter()
                .map(|o| o.composer.read(cx).draft.id.clone()),
        );
        self.task(
            cx,
            |b| {
                super::composer::wait_for_draft_writes(None);
                b.store.scheduled_drafts()
            },
            move |this, result, cx| {
                let Ok(drafts) = result else {
                    return;
                };
                this.outbox_listed(&drafts, cx);
                let now = chrono::Utc::now().timestamp();
                let moment = std::time::Instant::now();
                // Retry times of drafts no longer scheduled (sent, deleted,
                // unscheduled) aren't kept.
                this.scheduled_retry
                    .retain(|id, _| drafts.iter().any(|d| &d.id == id));
                for d in drafts {
                    let due = d.send_at.is_some_and(|t| t <= now) && d.send_error.is_empty();
                    let waiting = this.scheduled_retry.get(&d.id).is_some_and(|t| *t > moment);
                    if due
                        && !waiting
                        && !open.contains(&d.id)
                        && !this.scheduled_sending.contains(&d.id)
                    {
                        this.send_scheduled(d, cx);
                    }
                }
            },
        );
    }

    pub(super) fn send_scheduled(&mut self, d: Draft, cx: &mut Context<Self>) {
        let outbox = d.outbox.clone();
        let Some(a) = self.accounts.iter().find(|a| a.id == d.account).cloned() else {
            self.schedule_failed(d.id, t!("compose-its-account-was-removed").into(), cx);
            return;
        };
        if self.account_blocked(&a.id) {
            return;
        }
        let id = d.id.clone();
        let account_id = a.id.clone();
        self.scheduled_sending.insert(id.clone());
        self.task(
            cx,
            move |b| {
                super::composer::wait_for_draft_writes(None);
                b.send_scheduled(&a, &d.id)
            },
            move |this, result, cx| {
                this.scheduled_sending.remove(&id);
                match result {
                    // Sent already, or being sent, by the background
                    // monitor; or no longer due.
                    Ok(None) => this.refresh_drafts(cx),
                    Ok(Some((_, notes))) => {
                        this.scheduled_retry.remove(&id);
                        let text = if outbox.is_some() {
                            t!("outbox-message-sent", notes = notes.join(" "))
                        } else {
                            t!("compose-scheduled-message-sent", notes = notes.join(" "))
                        };
                        this.notice(text.trim().to_owned(), false, cx);
                        this.outbox_items.retain(|d| d.id != id);
                        this.alias_routes = fwd::routes(&this.backend.store);
                        this.refresh_drafts(cx);
                        this.sync_drafts_soon(&account_id, cx);
                        this.recheck_follow_ups(cx);
                    }
                    // Offline, or the server's away: nothing went; try again
                    // in a few minutes (one in the Outbox, sooner at first,
                    // noting the try).
                    Err(e) if crate::sync::retry::later(&e) => {
                        let wait = match &outbox {
                            Some(o) => {
                                this.backend.outbox_deferred(&id, &format!("{e:#}"));
                                crate::manage::backend::outbox::retry_after(
                                    o.attempts.saturating_add(1),
                                )
                            }
                            None => Duration::from_secs(5 * 60),
                        };
                        this.scheduled_retry
                            .insert(id, std::time::Instant::now() + wait);
                        this.load_outbox(cx);
                    }
                    Err(e) if outbox.is_some() => this.outbox_failed(id, format!("{e:#}"), cx),
                    Err(e) => this.schedule_failed(id, format!("{e:#}"), cx),
                }
                cx.notify();
            },
        );
    }

    /// A scheduled draft couldn't be sent: it stays in Drafts saying why,
    /// for the person to fix and send.
    fn schedule_failed(&mut self, id: String, error: String, cx: &mut Context<Self>) {
        self.scheduled_retry.remove(&id);
        self.backend.schedule_failed(&id, &error);
        self.notice(
            t!("compose-a-scheduled-message-wasnt-sent-its", error = error),
            true,
            cx,
        );
        self.refresh_drafts(cx);
    }

    /// The alias a message was to be sent as no longer exists: it is
    /// forgotten here, From goes back to the mailbox, and a dialog says so.
    fn alias_gone(&mut self, id: u64, gone: fwd::AliasGone, cx: &mut Context<Self>) {
        let Some(out) = self.outbox.iter().find(|o| o.id == id) else {
            return;
        };
        let composer = out.composer.clone();
        let account = composer.read(cx).draft.account.clone();
        let from = self
            .accounts
            .iter()
            .find(|a| a.id == account)
            .map(|a| a.email.clone())
            .unwrap_or_default();
        composer.update(cx, |c, cx| c.reset_sender(cx));
        let mut changed = false;
        for f in &mut self.forwarding {
            let before = f.aliases.len();
            f.aliases
                .retain(|a| !a.email.eq_ignore_ascii_case(&gone.email));
            changed |= f.aliases.len() != before;
        }
        if changed {
            self.views_changed(cx);
        }
        self.send_failed(
            id,
            t!(
                "compose-from-was-reset-to",
                gone = gone.to_string(),
                from = from
            ),
            cx,
        );
        // It was out of the list of open composers while sending.
        self.update_composer_aliases(cx);
        self.modal = Some(Modal::AliasGone(gone.to_string(), from));
        self.anim += 1;
        // Others may have gone too.
        self.refresh_aliases_due(Duration::ZERO, cx);
    }

    /// The server wouldn't send from the plus address in From: the
    /// composer's From is the address itself again (sending again sends
    /// from it), its open composers learn that the address's plus
    /// addresses were refused, and its error says so with the server's
    /// own answer.
    pub(super) fn plus_tag_refused(
        &mut self,
        id: u64,
        refused: crate::manage::subaddress::Refused,
        error: String,
        cx: &mut Context<Self>,
    ) {
        let Some(out) = self.outbox.iter().find(|o| o.id == id) else {
            return;
        };
        // It was out of the list of open composers while sending.
        let list = crate::manage::subaddress::refused_addresses(&self.backend.store);
        out.composer.update(cx, |c, cx| {
            c.set_plus_refused(list);
            c.drop_refused_tag(cx);
        });
        self.update_composer_refusals(cx);
        self.send_failed(
            id,
            t!(
                "compose-plus-tag-refused",
                error = error,
                from = refused.mailbox
            ),
            cx,
        );
    }

    /// The addresses whose plus addresses were refused, to every open
    /// composer.
    pub(super) fn update_composer_refusals(&mut self, cx: &mut Context<Self>) {
        let refused = crate::manage::subaddress::refused_addresses(&self.backend.store);
        for composer in &self.composers {
            composer.update(cx, |c, cx| {
                c.set_plus_refused(refused.clone());
                cx.notify();
            });
        }
    }

    fn send_failed(&mut self, id: u64, error: String, cx: &mut Context<Self>) {
        let Some(i) = self.outbox.iter().position(|o| o.id == id) else {
            return;
        };
        let out = self.outbox.remove(i);
        out.composer.update(cx, |c, cx| {
            c.sending = false;
            c.error = Some(error);
            cx.notify();
        });
        self.restore_composer(out, cx);
    }

    /// How long of the undo delay the service the message in `composer`
    /// goes through holds it for, in seconds: Proton all of it, Tuta the
    /// end of it (as long as its undo job holds mail), others none.
    pub(super) fn server_hold(&self, composer: &Entity<Composer>, cx: &App) -> u32 {
        let account = &composer.read(cx).draft.account;
        let seconds = self.compose_options.undo_send_seconds;
        match self.accounts.iter().find(|a| &a.id == account) {
            Some(a) if a.provider == Provider::Proton => seconds,
            Some(a) if a.tuta() => seconds.min(crate::sync::tuta::sending::UNDO_SECONDS),
            _ => 0,
        }
    }

    /// A message Proton or Tuta sent and holds for `seconds`: Undo is
    /// offered until then, and it's said to be sent after.
    fn held_by_server(&mut self, id: u64, seconds: u32, cx: &mut Context<Self>) {
        let Some(out) = self.outbox.iter_mut().find(|o| o.id == id) else {
            return;
        };
        let wait = Duration::from_secs(u64::from(seconds));
        out.delivering = false;
        out.held_until = Some(std::time::Instant::now() + wait);
        let timer = cx.background_executor().timer(wait);
        cx.spawn(async move |this, cx| {
            timer.await;
            let _ = this.update(cx, |this, cx| {
                let before = this.outbox.len();
                this.outbox.retain(|o| o.id != id || o.delivering);
                if this.outbox.len() < before {
                    this.notice(t!("compose-message-sent"), false, cx);
                    this.refresh_drafts(cx);
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// Puts a message whose undo delay is still running back in its composer.
    pub(super) fn undo_send(&mut self, id: u64, w: &mut Window, cx: &mut Context<Self>) {
        let Some(i) = self.outbox.iter().position(|o| o.id == id && !o.delivering) else {
            return;
        };
        if self.outbox[i].held_until.is_some() {
            // Taken back from Proton or Tuta first; the composer comes
            // back once it is.
            self.outbox[i].delivering = true;
            let draft = self.outbox[i].composer.read(cx).draft.id.clone();
            self.task(
                cx,
                move |b| b.undo_held_send(&draft),
                move |this, result, cx| {
                    let Some(i) = this.outbox.iter().position(|o| o.id == id) else {
                        return;
                    };
                    match result {
                        Ok(_) => {
                            let out = this.outbox.remove(i);
                            out.composer.update(cx, |c, cx| {
                                c.sending = false;
                                // Saved again here, a draft of its own.
                                c.draft.remote = None;
                                c.draft.uploaded.clear();
                                c.save_now(cx);
                                cx.notify();
                            });
                            this.restore_composer(out, cx);
                        }
                        Err(e) => {
                            this.outbox.remove(i);
                            this.notice(format!("{e:#}"), true, cx);
                        }
                    }
                    cx.notify();
                },
            );
            cx.notify();
            return;
        }
        let out = self.outbox.remove(i);
        out.composer.update(cx, |c, cx| {
            c.sending = false;
            c.focus_first(w, cx);
            cx.notify();
        });
        self.restore_composer(out, cx);
    }

    fn restore_composer(&mut self, out: Outgoing, cx: &mut Context<Self>) {
        let composer = out.composer;
        // A composer from a closed window comes back floating.
        let placement = match out.placement {
            Placement::Window => Placement::Floating,
            p => p,
        };
        let answers = composer.read(cx).answers.clone();
        composer.update(cx, |c, _| {
            c.placement = placement;
            c.minimized = false;
        });
        if let Some(message) = answers.filter(|_| placement == Placement::Inline) {
            self.inline_replies.insert(message, composer.entity_id());
        }
        let subscription = cx.subscribe(&composer, |this, composer, event, cx| {
            match event {
                ComposerEvent::Send => this.queue_send(composer, cx),
                ComposerEvent::Close => {
                    composer.update(cx, |c, cx| c.save_now(cx));
                    let account = composer.read(cx).draft.account.clone();
                    this.close_composer(&composer, cx);
                    this.refresh_drafts(cx);
                    this.sync_drafts_soon(&account, cx);
                }
                ComposerEvent::Discard => {
                    let (id, account) = {
                        let d = &composer.read(cx).draft;
                        (d.id.clone(), d.account.clone())
                    };
                    // After its saves, in order (`queue_draft_write`).
                    let backend = this.backend.clone();
                    drop(super::composer::queue_draft_write(move || {
                        backend.discard_draft(&id)
                    }));
                    this.close_composer(&composer, cx);
                    this.refresh_drafts(cx);
                    this.sync_drafts_soon(&account, cx);
                }
                // Moving needs the window; the next render applies it.
                ComposerEvent::Place(p) => {
                    this.pending_place = Some((composer.entity_id(), *p));
                }
                ComposerEvent::Saved => this.refresh_drafts(cx),
                // Opening Settings needs the window; the next render does it.
                ComposerEvent::NewAlias(service, mailbox) => {
                    this.pending_new_alias = Some((service.clone(), mailbox.clone()));
                }
                ComposerEvent::Schedule(at) => this.schedule_send(composer, *at, cx),
                ComposerEvent::SaveTemplate(t) => this.save_template(t.clone(), cx),
                ComposerEvent::Merge(drafts) => this.merge_send(composer, drafts.clone(), cx),
                ComposerEvent::SaveSnippet(snippet) => this.save_snippet(snippet.clone(), cx),
                ComposerEvent::FullScreen(full) => this.mobile.composer_full = *full,
                // Opening Settings needs the window; the next render does it.
                ComposerEvent::AssistSettings => this.pending_assist_settings = true,
            }
            cx.notify();
        });
        self.composer_subscriptions
            .insert(composer.entity_id(), subscription);
        self.composers.push(composer);
        cx.notify();
    }

    /// Applies a placement change asked for by a composer that was restored
    /// after Undo (its subscription has no window to reopen it with).
    pub(super) fn apply_pending_place(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        let Some((id, placement)) = self.pending_place.take() else {
            return;
        };
        if let Some(composer) = self.composers.iter().find(|c| c.entity_id() == id).cloned() {
            self.place_composer(composer, placement, w, cx);
        }
    }

    // Drawing.

    /// Floating, minimized and maximized composers over the main window.
    pub(super) fn composer_layer(&self, window: &Window, cx: &Context<Self>) -> Vec<AnyElement> {
        let c = self.colors();
        // Composers are placed inside the window's frame, which is smaller
        // than the window while Picacho draws its own decorations.
        let frame = super::window::content_size(window);
        let (vw, vh) = (f32::from(frame.width), f32::from(frame.height));
        let mut right = 16.;
        let mut out = vec![];
        for composer in &self.composers {
            let state = composer.read(cx);
            let (w, h, x, y) = match state.placement {
                Placement::Inline | Placement::Window => continue,
                Placement::Maximized if !state.minimized => {
                    let inset = 20.;
                    out.push(
                        div()
                            .absolute()
                            .inset_0()
                            .top(px(TITLEBAR_HEIGHT))
                            .bg(rgba(0x101c2c55))
                            .occlude()
                            .on_mouse_down(MouseButton::Left, swallow_press)
                            .flex()
                            .p(px(inset))
                            .child(
                                div()
                                    .id(("composer-max", composer.entity_id().as_u64()))
                                    .debug_selector(|| "compose-panel".into())
                                    .size_full()
                                    .rounded(px(radius_lg()))
                                    .border_1()
                                    .border_color(rgb(c.border))
                                    .shadow_2xl()
                                    .overflow_hidden()
                                    .child(composer.clone()),
                            )
                            .into_any_element(),
                    );
                    continue;
                }
                _ if state.minimized => {
                    let w = BAR_W.min(vw - 32.);
                    let x = vw - right - w;
                    right += w + GAP;
                    (w, BAR_H, x, vh - BAR_H)
                }
                _ => {
                    let w = FLOAT_W.min(vw - 32.);
                    let h = FLOAT_H.min(vh - TITLEBAR_HEIGHT - 24.).max(BAR_H);
                    let (x, y) = match state.origin {
                        // Where it was dragged to, on the screen: placed
                        // from the right in a mirrored (right-to-left)
                        // layout, so its left edge stays there.
                        Some(o) => {
                            let (x, y) = clamp_origin(o, w, h, vw, vh);
                            if window.layout_direction().is_rtl() {
                                (vw - w - x, y)
                            } else {
                                (x, y)
                            }
                        }
                        None => {
                            let x = (vw - right - w).max(16.);
                            right += w + GAP;
                            (x, vh - h - 12.)
                        }
                    };
                    (w, h, x, y)
                }
            };
            let minimized = state.minimized;
            out.push(
                div()
                    .id(("composer-float", composer.entity_id().as_u64()))
                    .debug_selector(|| "compose-panel".into())
                    .absolute()
                    .left(px(x))
                    .top(px(y))
                    .w(px(w))
                    .h(px(h))
                    .occlude()
                    .on_mouse_down(MouseButton::Left, swallow_press)
                    .when(minimized, |d| d.rounded_t(px(radius_md())))
                    .when(!minimized, |d| d.rounded(px(radius_lg())))
                    .border_1()
                    .border_color(rgb(c.border))
                    .shadow_2xl()
                    .overflow_hidden()
                    .child(composer.clone())
                    .into_any_element(),
            );
        }
        if let Some(out_toast) = self.outbox_toast(cx) {
            out.push(
                div()
                    .absolute()
                    .bottom_5()
                    .left_5()
                    .child(out_toast)
                    .into_any_element(),
            );
        }
        out
    }

    /// What the composers in their usual places take of the lower right
    /// corner: how far from the right edge their row reaches, and how tall
    /// it is. `(20, 0)` with none there.
    pub(super) fn composer_corner(&self, window: &Window, cx: &Context<Self>) -> (f32, f32) {
        let frame = super::window::content_size(window);
        let (vw, vh) = (f32::from(frame.width), f32::from(frame.height));
        let mut right = 16.;
        let mut tall: f32 = 0.;
        for composer in &self.composers {
            let state = composer.read(cx);
            match state.placement {
                Placement::Inline | Placement::Window => {}
                Placement::Maximized if !state.minimized => {}
                _ if state.minimized => {
                    right += BAR_W.min(vw - 32.) + GAP;
                    tall = tall.max(BAR_H);
                }
                // Moved somewhere by the person: not in the corner's row.
                _ if state.origin.is_some() => {}
                _ => {
                    let h = FLOAT_H.min(vh - TITLEBAR_HEIGHT - 24.).max(BAR_H);
                    right += FLOAT_W.min(vw - 32.) + GAP;
                    tall = tall.max(h + 12.);
                }
            }
        }
        if tall == 0. { (20., 0.) } else { (right, tall) }
    }

    /// "Sending…" with Undo while a message waits out its delay. Where it
    /// goes is the caller's: a desktop's lower left corner, or centered
    /// above a phone's bottom bar.
    pub(super) fn outbox_toast(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let last = self.outbox.last()?;
        let (id, waiting) = (last.id, !last.delivering);
        let count = self.outbox.len();
        Some(
            div()
                .id("outbox-toast")
                .debug_selector(|| "outbox-toast".into())
                .h(px(if self.mobile.on {
                    super::mobile::TOUCH + 8.
                } else {
                    44.
                }))
                .pl_4()
                .pr_2()
                .flex()
                .items_center()
                .gap_3()
                .rounded(px(radius_sm()))
                // The notice toast's look, so the two read as one kind.
                .bg(rgb(c.raised))
                .border_1()
                .border_color(rgb(c.border))
                .text_color(rgb(c.text))
                .shadow_lg()
                .text_size(c.ts(13.))
                .child(spinner(14., c.muted))
                .child(if count > 1 {
                    t!("compose-sending-messages", count = count)
                } else {
                    t!("compose-sending").to_string()
                })
                .when(waiting, |d| {
                    d.child(
                        div()
                            .id("undo-send")
                            .debug_selector(|| "undo-send".into())
                            .role(Role::Button)
                            .aria_label(t!("compose-undo"))
                            .px_3()
                            .h(px(if self.mobile.on {
                                super::mobile::TOUCH
                            } else {
                                30.
                            }))
                            .flex()
                            .items_center()
                            .rounded(px(radius_sm()))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.accent))
                            .cursor_pointer()
                            .hover(|s| s.opacity(0.8))
                            .child(t!("compose-undo"))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.handle(Action::UndoSend(id), w, cx)
                            })),
                    )
                })
                .into_any_element(),
        )
    }

    /// Follows the pointer while a floating composer's header is dragged.
    pub(super) fn drag_composer(
        &mut self,
        e: &DragMoveEvent<ComposerDrag>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let id = e.drag(cx).0;
        let Some(composer) = self.composers.iter().find(|c| c.entity_id() == id).cloned() else {
            return;
        };
        // The pointer is in window coordinates; composers are placed in the
        // frame's, which start past the shadow band and borders of a window
        // drawing its own decorations.
        let frame = super::window::content_bounds(w);
        let (vw, vh) = (f32::from(frame.size.width), f32::from(frame.size.height));
        let w_ = FLOAT_W.min(vw - 32.);
        let h_ = FLOAT_H.min(vh - TITLEBAR_HEIGHT - 24.).max(BAR_H);
        composer.update(cx, |c, cx| {
            let p = e.event.position - c.grab - frame.origin;
            let (x, y) = clamp_origin(p, w_, h_, vw, vh);
            c.origin = Some(point(px(x), px(y)));
            cx.notify();
        });
        cx.notify();
    }
}

fn clamp_origin(o: Point<Pixels>, w: f32, h: f32, vw: f32, vh: f32) -> (f32, f32) {
    let x = f32::from(o.x).clamp(0., (vw - w).max(0.));
    let y = f32::from(o.y).clamp(TITLEBAR_HEIGHT, (vh - BAR_H).max(TITLEBAR_HEIGHT));
    let _ = h;
    (x, y)
}

pub(super) use crate::manage::composing::{
    alias_addressed, identity_addressed, reply_recipients, reply_subject,
};

/// Who Edit as New sends a message again as.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct AsNewFrom {
    /// One of the account's other addresses (`Identity::id`).
    pub identity: String,
    /// An alias it sends as (`Draft::send_as`).
    pub send_as: String,
    /// The plus-addressing tag it goes from (`Draft::plus_tag`).
    pub plus_tag: String,
    /// The message is your own: it came from one of your addresses.
    pub own: bool,
}

/// Your own mail (from the account's address, one of its other addresses,
/// or, in Sent, an alias it sends as) goes again from the address it came
/// from. Mail you received goes from the address of yours it was sent to,
/// as a reply would. Aliases only count as the sender in Sent: some
/// services forward mail to you as if the alias had sent it.
pub(super) fn as_new_from(m: &Mail, a: &Account, aliases: &[fwd::SendAlias]) -> AsNewFrom {
    let from = m.from.trim();
    let mut out = AsNewFrom::default();
    if from.is_empty() {
        return out;
    }
    if from.eq_ignore_ascii_case(a.email.trim()) {
        out.own = true;
        return out;
    }
    // Your own, from a plus address of yours: from it again.
    if let Some((identity, tag)) = crate::manage::subaddress::sender_tag(from, a) {
        out.identity = identity;
        out.plus_tag = tag;
        out.own = true;
        return out;
    }
    if let Some(i) = a
        .identities
        .iter()
        .find(|i| i.email.trim().eq_ignore_ascii_case(from))
    {
        out.identity = i.id.clone();
        out.own = true;
        return out;
    }
    if m.folder == Folder::Sent
        && let Some(alias) = aliases.iter().find(|x| x.email.eq_ignore_ascii_case(from))
    {
        out.send_as = alias.email.clone();
        out.own = true;
        return out;
    }
    if let Some(alias) = alias_addressed(m, aliases) {
        out.send_as = alias.email.clone();
        return out;
    }
    if let Some(i) = identity_addressed(m, a) {
        out.identity = i.id.clone();
    }
    // Sent to a plus address of yours: from it, as a reply would be.
    if let Some((identity, tag)) = crate::manage::subaddress::reply_tag(m, a) {
        out.identity = identity;
        out.plus_tag = tag;
    }
    out
}

/// Everyone in `messages`, newest first, up to 2,000, but those in `own`
/// (lowercase). Recipient lists already read are skipped: mail from lists
/// is sent to the same few addresses over and over, and parsing every
/// list of tens of thousands of messages took most of the time.
pub(super) fn gather_contacts(
    messages: &[impl crate::manage::model::Listing],
    own: &[String],
) -> Vec<(String, String)> {
    let own: HashSet<&str> = own.iter().map(String::as_str).collect();
    let mut by_date: Vec<&Mail> = messages
        .iter()
        .map(|m| &**m)
        .filter(|m| !m.pending)
        .collect();
    by_date.sort_by_key(|m| std::cmp::Reverse(m.date));
    let mut people = People::default();
    for m in by_date {
        if !people.add(m, &own) {
            break;
        }
    }
    people.into_vec()
}

/// The most people `People` gathers.
const MOST_GATHERED: usize = 2000;

/// The people of mail (`gather_contacts`), gathered a message at a time,
/// the newest first: a long list's, as its rows are read.
#[derive(Default)]
pub(super) struct People {
    seen: HashSet<String>,
    /// Address lists read already (hashed): a list's people once.
    lists_read: HashSet<u64>,
    out: Vec<(String, String)>,
}

impl People {
    /// Gathers `m`'s sender and recipients but `own` addresses; false once
    /// there are enough.
    pub(super) fn add(&mut self, m: &Mail, own: &HashSet<&str>) -> bool {
        if self.out.len() >= MOST_GATHERED {
            return false;
        }
        if m.pending {
            return true;
        }
        let mut people = vec![(m.sender.to_string(), m.from.to_string())];
        for list in [m.to.as_str(), m.cc()] {
            use std::hash::BuildHasher;
            let hashed =
                std::hash::BuildHasherDefault::<std::hash::DefaultHasher>::default().hash_one(list);
            if !self.lists_read.insert(hashed) {
                continue;
            }
            if let Ok(parsed) = crate::sync::smtp::recipients(list) {
                people.extend(
                    parsed
                        .into_iter()
                        .map(|(name, email)| (name.unwrap_or_else(|| email.clone()), email)),
                );
            }
        }
        for (name, email) in people {
            let key = email.to_lowercase();
            if email.contains('@') && !own.contains(key.as_str()) && self.seen.insert(key) {
                self.out.push((name, email));
            }
        }
        self.out.len() < MOST_GATHERED
    }
    pub(super) fn into_vec(self) -> Vec<(String, String)> {
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn subjects_gain_one_prefix() {
        assert_eq!(reply_subject("Plans", false), "Re: Plans");
        assert_eq!(reply_subject("RE: Plans", false), "RE: Plans");
        assert_eq!(reply_subject("Fw: Plans", true), "Fw: Plans");
        assert_eq!(reply_subject("Re: Plans", true), "Fwd: Re: Plans");
    }

    /// Contacts come out as gathering every message's recipients would:
    /// newest first, each once with its first name, never your own.
    #[test]
    fn contacts_skip_lists_already_read_and_come_out_the_same() {
        let own = vec!["me@example.com".to_owned()];
        let mut messages = Vec::new();
        for i in 0..60 {
            let mut m = Mail {
                id: i.to_string(),
                from: format!("sender{}@x.com", i % 7).into(),
                sender: format!("Sender {}", i % 7).into(),
                to: if i % 3 == 0 {
                    "Me <me@example.com>".into()
                } else {
                    format!("Ana <ana@x.com>, bo{}@x.com", i % 4).into()
                },
                date: i as i64 * if i % 2 == 0 { 1 } else { -1 },
                ..Mail::default()
            };
            if i % 5 == 0 {
                m.set_cc("Cy <cy@x.com>, ME@example.com, not an address");
            }
            messages.push(m);
        }
        let old = |messages: &[Mail]| {
            let mut seen = HashSet::new();
            let mut out = vec![];
            let mut by_date: Vec<&Mail> = messages.iter().filter(|m| !m.pending).collect();
            by_date.sort_by_key(|m| std::cmp::Reverse(m.date));
            for m in by_date {
                let mut people = vec![(m.sender.to_string(), m.from.to_string())];
                for list in [m.to.as_str(), m.cc()] {
                    if let Ok(parsed) = crate::sync::smtp::recipients(list) {
                        people.extend(
                            parsed
                                .into_iter()
                                .map(|(n, e)| (n.unwrap_or_else(|| e.clone()), e)),
                        );
                    }
                }
                for (name, email) in people {
                    let key = email.to_lowercase();
                    if email.contains('@') && key != "me@example.com" && seen.insert(key) {
                        out.push((name, email));
                    }
                }
            }
            out
        };
        assert_eq!(gather_contacts(&refs(&messages), &own), old(&messages));
    }

    #[test]
    fn reply_all_copies_everyone_but_you() {
        let mut m = Mail {
            from: "ana@example.com".into(),
            sender: "Ana".into(),
            to: "me@example.com, Bo <bo@example.com>".into(),
            ..Mail::default()
        };
        m.set_cc("cy@example.com, ana@example.com");
        assert_eq!(
            reply_recipients(&m, false, &["me@example.com"], &[]),
            ("Ana <ana@example.com>".into(), String::new())
        );
        let (to, cc) = reply_recipients(&m, true, &["ME@example.com"], &[]);
        assert_eq!(to, "Ana <ana@example.com>");
        assert_eq!(cc, "Bo <bo@example.com>, cy@example.com");
        // Replying to your own sent message goes to its recipients.
        let sent = Mail {
            from: "me@example.com".into(),
            to: "bo@example.com".into(),
            ..Mail::default()
        };
        assert_eq!(
            reply_recipients(&sent, false, &["me@example.com"], &[]).0,
            "bo@example.com"
        );
    }

    /// Your plus addresses are you: never answered, and your own mail
    /// from one is answered to its recipients.
    #[test]
    fn replies_never_go_to_your_plus_addresses() {
        let mut m = Mail {
            from: "ana@example.org".into(),
            sender: "Ana".into(),
            to: "Me <ME+shop@example.com>, bo@example.org, desk+x@shop.example".into(),
            ..Mail::default()
        };
        m.set_cc("me+other@example.com, cy@example.org");
        let mailboxes = ["me@example.com", "desk@shop.example"];
        let (to, cc) = reply_recipients(&m, true, &["me@example.com"], &mailboxes);
        assert_eq!(to, "Ana <ana@example.org>");
        assert_eq!(cc, "bo@example.org, cy@example.org");
        // Others' plus addresses are theirs.
        m.to = "you+shop@example.com".into();
        m.set_cc("");
        let (_, cc) = reply_recipients(&m, true, &["me@example.com"], &mailboxes);
        assert_eq!(cc, "you+shop@example.com");
        // Sent from a plus address of yours: to its recipients.
        let sent = Mail {
            from: "me+shop@example.com".into(),
            to: "orders@shop.example, me+shop@example.com".into(),
            ..Mail::default()
        };
        let (to, _) = reply_recipients(&sent, false, &["me@example.com"], &mailboxes);
        assert_eq!(to, "orders@shop.example");
    }

    #[test]
    fn replies_go_where_reply_to_asks_and_never_to_your_alias() {
        // How addy.io forwards: from the alias, replies to a routed address.
        let m = Mail {
            from: "shop@me.anonaddy.com".into(),
            sender: "Ana".into(),
            reply_to: "shop+ana=example.org@me.anonaddy.com".into(),
            to: "shop@me.anonaddy.com, bo@example.com".into(),
            ..Mail::default()
        };
        let own = ["me@example.com", "shop@me.anonaddy.com"];
        let (to, cc) = reply_recipients(&m, true, &own, &[]);
        assert_eq!(to, "shop+ana=example.org@me.anonaddy.com");
        assert_eq!(cc, "bo@example.com");
        let aliases = [fwd::SendAlias {
            email: "shop@me.anonaddy.com".into(),
            note: String::new(),
            service: fwd::ForwardingService::Addy,
            deliver_to: None,
        }];
        assert_eq!(
            alias_addressed(&m, &aliases).map(|a| a.email.as_str()),
            Some("shop@me.anonaddy.com")
        );
        assert!(alias_addressed(&Mail::default(), &aliases).is_none());
    }

    /// Edit as New sends your own mail again from the address it came
    /// from, and mail you got from the address of yours it was sent to;
    /// an alias counts as the sender only in Sent.
    #[test]
    fn edit_as_new_sends_from_where_the_mail_came_from_or_to() {
        let mut a = Account::new(Provider::Imap);
        a.email = "me@example.com".into();
        a.identities = vec![crate::manage::model::Identity {
            id: "work".into(),
            email: "Me@Work.example".into(),
            ..Default::default()
        }];
        let aliases = [fwd::SendAlias {
            email: "shop@me.anonaddy.com".into(),
            note: String::new(),
            service: fwd::ForwardingService::Addy,
            deliver_to: None,
        }];
        let mail = |folder, from: &str, to: &str| Mail {
            folder,
            from: from.into(),
            to: to.into(),
            ..Mail::default()
        };
        // Your own, from the mailbox's address.
        let own = as_new_from(
            &mail(Folder::Sent, "ME@example.com", "ana@example.org"),
            &a,
            &aliases,
        );
        assert_eq!(
            own,
            AsNewFrom {
                own: true,
                ..Default::default()
            }
        );
        // From one of its other addresses, wherever it is kept.
        let work = as_new_from(
            &mail(Folder::Archive, "me@work.example", "ana@example.org"),
            &a,
            &aliases,
        );
        assert_eq!(work.identity, "work");
        assert!(work.own && work.send_as.is_empty());
        // Sent as an alias.
        let alias = as_new_from(
            &mail(Folder::Sent, "shop@me.anonaddy.com", "ana@example.org"),
            &a,
            &aliases,
        );
        assert_eq!(alias.send_as, "shop@me.anonaddy.com");
        assert!(alias.own);
        // Forwarded to you as if from the alias: not your own, but
        // written from the alias it came to.
        let forwarded = as_new_from(
            &mail(
                Folder::Inbox,
                "shop@me.anonaddy.com",
                "shop@me.anonaddy.com",
            ),
            &a,
            &aliases,
        );
        assert!(!forwarded.own);
        assert_eq!(forwarded.send_as, "shop@me.anonaddy.com");
        // Someone's mail to your work address: from it, not as your own.
        let got = as_new_from(
            &mail(Folder::Inbox, "rae@example.org", "Me <me@work.example>"),
            &a,
            &aliases,
        );
        assert_eq!(
            got,
            AsNewFrom {
                identity: "work".into(),
                ..Default::default()
            }
        );
        // To the mailbox itself: from the mailbox.
        assert_eq!(
            as_new_from(
                &mail(Folder::Inbox, "rae@example.org", "me@example.com"),
                &a,
                &aliases
            ),
            AsNewFrom::default()
        );
        // Your own from a plus address, and others' mail to one: from it.
        let tagged = as_new_from(
            &mail(Folder::Sent, "me+shop@example.com", "ana@example.org"),
            &a,
            &aliases,
        );
        assert_eq!(
            tagged,
            AsNewFrom {
                plus_tag: "shop".into(),
                own: true,
                ..Default::default()
            }
        );
        assert_eq!(
            as_new_from(
                &mail(Folder::Inbox, "rae@example.org", "me+news@work.example"),
                &a,
                &aliases
            ),
            AsNewFrom {
                identity: "work".into(),
                plus_tag: "news".into(),
                ..Default::default()
            }
        );
    }
}
