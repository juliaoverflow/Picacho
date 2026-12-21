//! Emoji reactions in the reader (`manage::reactions`). Under a message:
//! the reactions it got, each emoji once with how many sent it and who on
//! hover, yours marked; clicking one you haven't sent sends it too. A
//! button opens a row of emoji to react with, where Gmail's limits allow
//! (`reactions::offered`), and the composer's whole set behind it. A
//! message that is a reaction says what it reacted with.
use super::*;
use crate::manage::reactions::{self as reacting, Reactions};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::display) enum ReactAction {
    /// Opens or closes the emoji row under a message (its id).
    Picker(String),
    /// The row shows every emoji, or only the first few.
    All(bool),
    /// Reacts to a message (its id) with an emoji.
    Send(String, String),
}

/// What the reader knows of reactions.
#[derive(Default)]
pub(in crate::display) struct ReactionState {
    /// Each message's reactions as read, by its id, with the list
    /// revision they were read at: read again once the list changes.
    read: HashMap<String, (u64, Rc<Reactions>)>,
    /// Messages whose reactions are being read.
    reading: HashSet<String>,
    /// The message whose emoji row is open, and whether it shows them all.
    picker: Option<(String, bool)>,
    /// Reactions being sent: (message id, emoji).
    sending: HashSet<(String, String)>,
}

/// The most messages' reactions kept read.
const MOST_KEPT: usize = 500;

impl MailApp {
    pub(in crate::display) fn react_action(&mut self, action: ReactAction, cx: &mut Context<Self>) {
        match action {
            ReactAction::Picker(id) => {
                let open = self
                    .reactions
                    .picker
                    .as_ref()
                    .is_some_and(|(p, _)| *p == id);
                self.reactions.picker = (!open).then_some((id, false));
            }
            ReactAction::All(all) => {
                if let Some((_, shown)) = &mut self.reactions.picker {
                    *shown = all;
                }
            }
            ReactAction::Send(id, emoji) => self.send_reaction(id, emoji, cx),
        }
        cx.notify();
    }

    /// Whether `m`'s reactions want reading: not read since the list last
    /// changed, nor being read.
    pub(in crate::display) fn reactions_stale(&self, m: &Mail) -> bool {
        !m.pending
            && !m.message_id.trim().is_empty()
            && !self.reactions.reading.contains(&m.id)
            && self
                .reactions
                .read
                .get(&m.id)
                .is_none_or(|(revision, _)| *revision != self.list_revision)
    }

    /// Reads `m`'s reactions, where they want it (`reactions_stale`).
    pub(in crate::display) fn check_reactions(&mut self, m: &Mail, cx: &mut Context<Self>) {
        if !self.reactions_stale(m) {
            return;
        }
        let Some(a) = self.account_of(m) else {
            return;
        };
        if self.reactions.read.len() > MOST_KEPT {
            self.reactions.read.clear();
        }
        self.reactions.reading.insert(m.id.clone());
        let (id, mail, revision) = (m.id.clone(), m.clone(), self.list_revision);
        self.task(
            cx,
            move |b| b.reactions_to(&a, &mail),
            move |this, result, _| {
                this.reactions.reading.remove(&id);
                // Not read: none shown, until the list changes.
                let found = result.unwrap_or_default();
                this.reactions.read.insert(id, (revision, Rc::new(found)));
            },
        );
    }

    /// `m`'s reactions as read; none until they are.
    fn reactions_of(&self, m: &Mail) -> Rc<Reactions> {
        self.reactions
            .read
            .get(&m.id)
            .map(|(_, r)| r.clone())
            .unwrap_or_default()
    }

    /// Whether `m` can be reacted to now (`reactions::offered`).
    fn can_react(&self, m: &Mail, sent: usize) -> bool {
        let Some(a) = self.account_of(m) else {
            return false;
        };
        let aliases: Vec<String> = fwd::sendable(&self.forwarding)
            .into_iter()
            .map(|alias| alias.email)
            .collect();
        reacting::offered(m, &a, &aliases, sent)
    }

    fn send_reaction(&mut self, id: String, emoji: String, cx: &mut Context<Self>) {
        let Some(m) = self
            .selected_mail()
            .filter(|m| m.id == id)
            .or_else(|| self.messages.find(&id).map(|r| r.to_mail()))
        else {
            return;
        };
        let reactions = self.reactions_of(&m);
        let already = reactions.emoji.iter().any(|e| e.mine && e.emoji == emoji);
        if already || !reacting::is_emoji(&emoji) || !self.can_react(&m, reactions.sent) {
            return;
        }
        let Some(a) = self.account_of(&m) else {
            return;
        };
        if !self.reactions.sending.insert((id.clone(), emoji.clone())) {
            return;
        }
        self.reactions.picker = None;
        let with = emoji.clone();
        self.task(
            cx,
            move |b| b.send_reaction(&a, &m, &with),
            move |this, result, cx| {
                this.reactions.sending.remove(&(id.clone(), emoji.clone()));
                match result {
                    // Shown at once; its copy in Sent says so for good once
                    // it's listed.
                    Ok(()) => {
                        if let Some((_, read)) = this.reactions.read.get_mut(&id) {
                            let r = Rc::make_mut(read);
                            r.sent += 1;
                            match r.emoji.iter_mut().find(|e| e.emoji == emoji) {
                                Some(e) => e.mine = true,
                                None => r.emoji.push(reacting::Reacted {
                                    emoji,
                                    people: Vec::new(),
                                    mine: true,
                                }),
                            }
                        }
                    }
                    Err(e) => this.notice(
                        t!("reader-reaction-failed", error = format!("{e:#}")),
                        true,
                        cx,
                    ),
                }
            },
        );
    }

    /// The line under the open message with its reactions, the button to
    /// react and its emoji row; for a reaction, what it reacted with.
    pub(in crate::display) fn reaction_line(
        &self,
        m: &Mail,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let c = self.colors();
        if let Some(r) = m.reaction() {
            let emoji: Vec<&str> = r.emoji.iter().map(|e| &**e).collect();
            return Some(
                div()
                    .id("reacted-with")
                    .debug_selector(|| "reacted-with".into())
                    .mt_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(icon_el("smile", 13., c.muted))
                    .child(t!("reader-reacted", emoji = emoji.join(" ")))
                    .into_any_element(),
            );
        }
        let reactions = self.reactions_of(m);
        let can = self.can_react(m, reactions.sent);
        if reactions.emoji.is_empty() && !can {
            return None;
        }
        let height = if c.touch { mobile::TOUCH } else { 28. };
        let chip = |key: String, label: String, spoken: String, mine: bool| {
            let selector = key.clone();
            div()
                .id(SharedString::from(key))
                .debug_selector(move || selector)
                .role(Role::Button)
                .aria_label(spoken)
                .focusable()
                .tab_stop(true)
                .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                .h(px(height))
                .min_w(px(height))
                .px_2()
                .flex()
                .items_center()
                .justify_center()
                .gap_1()
                .rounded_full()
                .border_1()
                .text_size(c.ts(13.))
                .when(mine, |d| d.border_color(rgb(c.accent)).bg(rgb(c.soft)))
                .when(!mine, |d| d.border_color(rgb(c.border)).bg(rgb(c.bg)))
                .child(label)
        };
        let id = m.id.clone();
        let mut row = div()
            .id("reactions")
            .debug_selector(|| "reactions".into())
            .role(Role::Group)
            .aria_label(t!("reader-reactions"))
            .mt_3()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2();
        for (i, e) in reactions.emoji.iter().enumerate() {
            let count = e.people.len() + usize::from(e.mine);
            let mut who = e.people.clone();
            if e.mine {
                who.push(t!("reader-reaction-you").to_owned());
            }
            let who = who.join(", ");
            let sendable = can
                && !e.mine
                && !self
                    .reactions
                    .sending
                    .contains(&(id.clone(), e.emoji.clone()));
            let send = Action::Reactions(ReactAction::Send(id.clone(), e.emoji.clone()));
            row = row.child(
                chip(
                    format!("reaction-{i}"),
                    format!("{} {count}", e.emoji),
                    t!(
                        "reader-reaction-chip",
                        emoji = e.emoji.clone(),
                        count = count
                    ),
                    e.mine,
                )
                .tooltip(move |w, cx| Tooltip::new(who.clone()).build(w, cx))
                .when(sendable, |d| {
                    d.cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.raised)))
                        .on_click(
                            cx.listener(move |this, _, w, cx| this.handle(send.clone(), w, cx)),
                        )
                }),
            );
        }
        let open = self
            .reactions
            .picker
            .as_ref()
            .filter(|(p, _)| *p == m.id)
            .map(|(_, all)| *all);
        if can {
            let toggle = Action::Reactions(ReactAction::Picker(id.clone()));
            let label = t!("reader-reaction-add");
            row = row.child(
                chip(
                    "reaction-add".into(),
                    String::new(),
                    label.to_owned(),
                    open.is_some(),
                )
                .child(icon_el("smile", 15., c.muted))
                .child(icon_el("plus", 11., c.muted))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.raised)))
                .tooltip(move |w, cx| Tooltip::new(label).build(w, cx))
                .on_click(cx.listener(move |this, _, w, cx| this.handle(toggle.clone(), w, cx))),
            );
        }
        let Some(all) = open.filter(|_| can) else {
            return Some(row.into_any_element());
        };
        let mine: Vec<&str> = reactions
            .emoji
            .iter()
            .filter(|e| e.mine)
            .map(|e| e.emoji.as_str())
            .collect();
        let offered: Vec<&'static str> = if all {
            crate::manage::authoring::emoji::all()
                .map(|e| e.text)
                .collect()
        } else {
            reacting::QUICK.to_vec()
        };
        let mut picker = div()
            .id("reaction-picker")
            .debug_selector(|| "reaction-picker".into())
            .role(Role::Group)
            .aria_label(t!("reader-reaction-add"))
            .mt_2()
            .p_1()
            .flex()
            .flex_wrap()
            .gap_1()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.bg))
            .when(all, |d| d.max_h(px(220.)).overflow_y_scroll());
        for (i, emoji) in offered.into_iter().enumerate() {
            let taken = mine.contains(&emoji);
            let send = Action::Reactions(ReactAction::Send(id.clone(), emoji.to_owned()));
            let selector = format!("reaction-pick-{i}");
            picker = picker.child(
                div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector)
                    .role(Role::Button)
                    .aria_label(emoji)
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                    .size(px(if c.touch { mobile::TOUCH } else { 32. }))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius_sm()))
                    .text_size(c.ts(18.))
                    .child(emoji)
                    .when(taken, |d| d.bg(rgb(c.soft)))
                    .when(!taken, |d| {
                        d.cursor_pointer()
                            .hover(move |s| s.bg(rgb(c.raised)))
                            .on_click(
                                cx.listener(move |this, _, w, cx| this.handle(send.clone(), w, cx)),
                            )
                    }),
            );
        }
        let more = Action::Reactions(ReactAction::All(!all));
        let label = if all {
            t!("reader-reaction-fewer")
        } else {
            t!("reader-reaction-more")
        };
        picker = picker.child(
            div()
                .id("reaction-more")
                .debug_selector(|| "reaction-more".into())
                .role(Role::Button)
                .aria_label(label)
                .focusable()
                .tab_stop(true)
                .h(px(if c.touch { mobile::TOUCH } else { 32. }))
                .px_2()
                .flex()
                .items_center()
                .rounded(px(radius_sm()))
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.raised)).text_color(rgb(c.text)))
                .child(label)
                .on_click(cx.listener(move |this, _, w, cx| this.handle(more.clone(), w, cx))),
        );
        Some(
            div()
                .flex()
                .flex_col()
                .child(row)
                .child(picker)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::two_accounts;
    use super::*;
    use crate::manage::reactions::Reaction;
    use std::prelude::v1::test;

    /// A message to you shows its reactions under it, yours marked, with
    /// the button to react; one from a mailing list offers none; a
    /// reaction says what it reacted with.
    #[gpui::test]
    fn reactions_show_under_the_message(cx: &mut gpui::TestAppContext) {
        let (view, cx, store) = two_accounts(cx);
        let (account, target) = view.update_in(cx, |this, _, _| {
            let a = this.accounts[0].clone();
            let id = this
                .messages
                .entries()
                .iter()
                .find(|m| m.account() == a.id)
                .unwrap()
                .id
                .to_string();
            (a, this.messages.find(&id).unwrap().to_mail())
        });
        let mut target = target;
        target.to = account.email.clone().into();
        target.message_id = "<target@example.com>".into();
        target.set_list_id("");
        target.list_unsubscribe = Default::default();
        target.set_automatic(false);
        let mut reply = Mail {
            id: format!("{}:reaction", account.id),
            account: account.id.as_str().into(),
            from: "bo@example.com".into(),
            sender: "Bo".into(),
            message_id: "<r@example.com>".into(),
            date: target.date + 60,
            ..Mail::default()
        };
        reply.set_reaction(Some(Reaction {
            to: "<target@example.com>".into(),
            emoji: vec!["👍".into()].into(),
        }));
        store
            .save_messages(&[target.clone(), reply.clone()])
            .unwrap();
        view.update_in(cx, |this, _, cx| {
            assert!(this.can_react(&target, 0));
            this.check_reactions(&target, cx);
        });
        cx.run_until_parked();
        view.update_in(cx, |this, _, cx| {
            let r = this.reactions_of(&target);
            assert_eq!(r.emoji.len(), 1);
            assert_eq!(r.emoji[0].people, ["Bo"]);
            assert!(this.reaction_line(&target, cx).is_some());
            this.react_action(ReactAction::Picker(target.id.clone()), cx);
            assert!(this.reactions.picker.is_some());
            this.react_action(ReactAction::Picker(target.id.clone()), cx);
            assert!(this.reactions.picker.is_none());
            let mut listed = target.clone();
            listed.set_list_id("team.example.com");
            assert!(!this.can_react(&listed, 0));
            assert!(this.reaction_line(&reply, cx).is_some());
        });
    }
}
