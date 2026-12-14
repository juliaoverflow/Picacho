//! Reading: the newsletters waiting in the Inbox, gathered from every
//! subscription still subscribed to into one stream of articles, newest
//! first, read one at a time in the Subscriptions view's reader pane.
//! Archiving one takes it out of the Inbox and out of the stream. Where
//! the person chose (off at first), the Inbox leaves those newsletters out.
use super::*;
use crate::manage::subscriptions as subs;

/// Set ("1") while the Inbox leaves out the newsletters Reading lists.
const HIDES_INBOX_PREFERENCE: &str = "reading_hides_inbox";

pub(super) fn hides_inbox(store: &Store) -> bool {
    store.preference(HIDES_INBOX_PREFERENCE).as_deref() == Some("1")
}

/// The most articles the stream lists, across its accounts.
const STREAM_LIMIT: usize = 500;
/// An article card's height; the stream draws only the cards in view.
const STREAM_ROW: f32 = 148.;
/// The stream's column, narrow enough to read down.
const STREAM_WIDTH: f32 = 680.;

impl MailApp {
    /// Whether the Subscriptions view lists mail on its right (one
    /// sender's, or the Reading stream) rather than a placeholder.
    pub(super) fn subs_mail_open(&self) -> bool {
        self.subs_sender.is_some() || self.subs_stream
    }
    /// Whether the list leaves out what Reading lists: the Inbox shown as
    /// itself, not searched, with the switch on.
    pub(super) fn hides_reading(&self, query: &str) -> bool {
        self.reading_hides_inbox
            && self.folder == Folder::Inbox
            && !self.subs_open
            && !self.summary_open
            && self.local_results.is_none()
            && query.is_empty()
    }
    /// Whether Reading lists a message of the list (from a subscription
    /// not unsubscribed from).
    pub(super) fn in_reading(&self, e: &listed::ListEntry) -> bool {
        e.subscription() && !self.unsubscribed.contains(&subs::key(e.account(), &e.from))
    }
    pub(super) fn toggle_reading_hides_inbox(&mut self, cx: &mut Context<Self>) {
        self.reading_hides_inbox = !self.reading_hides_inbox;
        let on = if self.reading_hides_inbox { "1" } else { "0" };
        self.backend
            .store
            .set_preference_soon(HIDES_INBOX_PREFERENCE, on);
        self.filter(cx);
        cx.notify();
    }
    /// Opens `id`'s Reading (an account's, or All Accounts').
    pub(super) fn open_reading(&mut self, id: String, w: &mut Window, cx: &mut Context<Self>) {
        if !(self.subs_open && self.account.as_deref() == Some(id.as_str())) {
            self.open_subscriptions(id, w, cx);
        }
        self.open_reading_stream(cx);
        self.reading_direct = true;
    }
    /// "Reading" under an account, or under All Accounts.
    pub(super) fn reading_nav(&self, id: &str, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let active = self.reading_active(id);
        let action = Action::OpenReading(id.to_owned());
        let selector = format!("nav-{id}-reading");
        div()
            .id(SharedString::from(selector.clone()))
            .debug_selector(|| selector)
            .h(px(30.))
            .pl(px(if self.sidebar_collapsed { 10. } else { 30. }))
            .pr_2()
            .rounded(px(radius_sm()))
            .flex()
            .items_center()
            .gap_2()
            .cursor_pointer()
            .when(active, |d| d.bg(rgb(c.soft)))
            .hover(move |s| s.bg(rgb(if active { c.soft } else { c.surface })))
            .text_color(rgb(if active { c.text } else { c.muted }))
            .child(icon_el(
                "book-open",
                16.,
                if active { c.accent } else { c.muted },
            ))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(c.ts(13.))
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .child(t!("subscriptions-reading")),
            )
            .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
    }
    /// The same in the collapsed sidebar.
    pub(super) fn reading_rail(&self, id: &str, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let active = self.reading_active(id);
        self.rail_button(
            format!("rail-{id}-reading"),
            t!("subscriptions-reading").into(),
            icon_el("book-open", 17., if active { c.accent } else { c.muted }).into_any_element(),
            active,
            Action::OpenReading(id.to_owned()),
            cx,
        )
    }
    fn reading_active(&self, id: &str) -> bool {
        self.subs_open && self.subs_stream && self.account.as_deref() == Some(id)
    }
    /// Lists the Reading stream in place of a subscription's mail.
    pub(super) fn open_reading_stream(&mut self, cx: &mut Context<Self>) {
        if self.subs_stream && self.subs_sender.is_none() {
            return;
        }
        self.html_view.update(cx, |view, cx| view.clear(cx));
        self.load_generation += 1;
        self.read_generation += 1;
        self.subs_sender = None;
        self.subs_stream = true;
        self.reading_direct = false;
        self.subs_return.set(None);
        self.selected = None;
        self.selection.clear();
        self.selecting = false;
        self.messages.clear();
        self.visible.clear();
        self.filter(cx);
        self.scroll_list_to_top();
        self.load_reading_stream(cx);
        self.save_place();
        cx.notify();
    }
    /// Loads the stream's articles into the list, keeping its place and
    /// the open article.
    pub(super) fn load_reading_stream(&mut self, cx: &mut Context<Self>) {
        let unsubscribed = self.unsubscribed.clone();
        let keep = move |m: &Mail| {
            MailSubscription::of(m).is_some_and(|s| !unsubscribed.contains(&s.key()))
        };
        let readying = self.readying(cx);
        let Some(id) = self.account.clone() else {
            // The sample mailbox.
            let mut mails: Vec<Mail> = self
                .demo
                .iter()
                .filter(|m| m.folder == Folder::Inbox && keep(m))
                .map(|m| m.to_mail())
                .collect();
            mails.sort_by_key(|m| std::cmp::Reverse(m.date));
            let rows = self
                .backend
                .with_readable_previews(rows(subs::one_copy_each(mails)));
            self.set_built(readying.build(rows), cx);
            return;
        };
        let accounts = self.subscription_accounts(&id);
        let generation = self.load_generation;
        self.subs_sender_loading = true;
        self.task(
            cx,
            move |b| {
                let rows = b.store.reading_rows(&accounts, STREAM_LIMIT, keep)?;
                Ok(readying.build(b.with_readable_previews(rows)))
            },
            move |this, result, cx| {
                if generation != this.load_generation || !this.subs_stream {
                    return;
                }
                this.subs_sender_loading = false;
                match result {
                    Ok(built) => {
                        this.set_built(built, cx);
                        if this.selected_ref().is_none() {
                            this.selected = None;
                        }
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }
    /// The stream, or an article of it, in the reader's place.
    pub(super) fn reading_pane(
        &self,
        pane: Stateful<Div>,
        corners: Corners<Pixels>,
        single: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if self.selected_ref().is_some() {
            return pane
                .child(self.article_bar(cx))
                .child(
                    div()
                        .flex()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .child(self.reader(corners, false, window, cx)),
                )
                .into_any_element();
        }
        // Back from an article: the stream where it was.
        if let Some(offset) = self.subs_return.take() {
            self.list_scroll.0.borrow().base_handle.set_offset(offset);
        }
        pane.child(self.stream_header(single, cx))
            .child(self.stream_body(cx))
            .into_any_element()
    }
    fn stream_header(&self, single: bool, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let total = self.messages.len();
        let unread = self
            .messages
            .entries()
            .iter()
            .filter(|m| m.unread())
            .count();
        div()
            .px_3()
            .py(px(8.))
            .border_b_1()
            .border_color(rgb(c.border))
            .flex()
            .flex_col()
            .gap(px(4.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(px(32.))
                    .gap_1()
                    .when(single, |d| {
                        d.child(
                            self.button(
                                "reading-back",
                                t!("subscriptions-back-to-subscriptions"),
                                "arrow-left",
                                Action::CloseSubscription,
                                false,
                                cx,
                            )
                            .h(px(30.)),
                        )
                    })
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .pl_1()
                            .text_size(c.ts(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("subscriptions-reading")),
                    )
                    .when(self.subs_sender_loading, |d| d.child(spinner(13., c.muted))),
            )
            .child(
                div()
                    .debug_selector(|| "reading-count".into())
                    .pl_1()
                    .text_size(c.ts(11.))
                    .text_color(rgb(c.muted))
                    .truncate()
                    .child(t!(
                        "subscriptions-reading-articles",
                        count = total,
                        shown = fmt_count(total),
                        unread = fmt_count(unread)
                    )),
            )
            .child(
                div()
                    .pl_1()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("subscriptions-reading-hide-inbox")),
                    )
                    .child(self.switch(
                        "reading-hides-inbox".into(),
                        self.reading_hides_inbox,
                        Action::ToggleReadingHidesInbox,
                        cx,
                    )),
            )
    }
    fn stream_body(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let count = self.visible.len();
        if count == 0 {
            return div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2()
                .p_8()
                .text_size(c.ts(13.))
                .text_color(rgb(c.muted))
                .child(if self.subs_sender_loading {
                    spinner(20., c.muted).into_any_element()
                } else {
                    icon_el("book-open", 28., c.border).into_any_element()
                })
                .child(if self.subs_sender_loading {
                    t!("subscriptions-loading")
                } else {
                    t!("subscriptions-reading-nothing")
                })
                .into_any_element();
        }
        let entity = cx.entity();
        uniform_list("reading-stream", count, move |range, _, cx| {
            entity.update(cx, |this, cx| {
                this.want_rows(range.clone(), cx);
                let cx: &Context<Self> = cx;
                range
                    .filter_map(|i| Some(this.article_card(i, *this.visible.get(i)?, cx)))
                    .collect::<Vec<_>>()
            })
        })
        .track_scroll(&self.list_scroll)
        .flex_1()
        .min_h_0()
        .map(|list| panes::scroll_frame(list, &self.list_scroll))
        .into_any_element()
    }
    /// An article in the stream: who wrote it and when, its subject as a
    /// headline, and how it starts.
    fn article_card(&self, place: usize, index: usize, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Some(m) = self.messages.row(index).filter(|m| !m.pending) else {
            return div().h(px(STREAM_ROW)).w_full().into_any_element();
        };
        let id = m.id.clone();
        let sender = if m.sender.trim().is_empty() {
            m.from.to_string()
        } else {
            m.sender.to_string()
        };
        let subject = if m.subject.trim().is_empty() {
            t!("subscriptions-reading-no-subject").to_owned()
        } else {
            m.subject.to_string()
        };
        let lede = preview(&self.hide_codes(m, &m.snippet));
        let unread = m.unread;
        let selector = format!("article-{place}");
        div()
            .id(SharedString::from(selector.clone()))
            .debug_selector(move || selector)
            .role(Role::ListItem)
            .aria_label(format!("{sender}, {subject}"))
            .h(px(STREAM_ROW))
            .w_full()
            .px_4()
            .flex()
            .justify_center()
            .on_click(
                cx.listener(move |this, _, w, cx| {
                    this.handle(Action::Select(id.to_string()), w, cx)
                }),
            )
            .child(
                div()
                    .w_full()
                    .max_w(px(STREAM_WIDTH))
                    .h_full()
                    .py(px(14.))
                    .px_2()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .cursor_pointer()
                    .rounded(px(radius_md()))
                    .hover(move |s| s.bg(rgb(c.bg)))
                    .when(place > 0, |d| d.border_t_1().border_color(rgb(c.border)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .min_w_0()
                            .text_size(c.ts(11.5))
                            .when(unread, |d| {
                                d.child(div().size(px(7.)).rounded_full().bg(rgb(c.accent)))
                            })
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if unread { c.accent } else { c.muted }))
                                    .child(sender),
                            )
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_color(rgb(c.muted))
                                    .child(date_short(m.date)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(c.ts(17.))
                            .line_height(rems(1.3))
                            .font_weight(if unread {
                                FontWeight::BOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .text_color(rgb(c.text))
                            .line_clamp(2)
                            .child(subject),
                    )
                    .child(
                        div()
                            .text_size(c.ts(13.))
                            .text_color(rgb(c.muted))
                            .line_clamp(2)
                            .child(lede),
                    ),
            )
            .into_any_element()
    }
    /// Over an open article: back to the stream, and Archive, which takes
    /// it out of the Inbox and the stream.
    fn article_bar(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        div()
            .h(px(40.))
            .flex_shrink_0()
            .px_2()
            .flex()
            .items_center()
            .gap_1()
            .border_b_1()
            .border_color(rgb(c.border))
            .child(
                self.button(
                    "reading-article-back",
                    t!("subscriptions-back-to-reading"),
                    "arrow-left",
                    Action::BackToList,
                    false,
                    cx,
                )
                .h(px(30.)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(c.ts(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(c.muted))
                    .child(t!("subscriptions-reading")),
            )
            .child(
                self.button(
                    "reading-article-archive",
                    t!("subscriptions-reading-archive"),
                    "archive",
                    Action::Move(Folder::Archive),
                    false,
                    cx,
                )
                .h(px(30.)),
            )
    }
    /// The button that opens the stream, over the subscriptions.
    pub(super) fn reading_button(&self, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let on = self.subs_stream;
        self.button(
            "subs-reading",
            t!("subscriptions-read"),
            "book-open",
            Action::OpenReadingStream,
            false,
            cx,
        )
        .h(px(28.))
        .text_size(c.ts(12.))
        .when(on, |d| d.bg(rgb(c.soft)).text_color(rgb(c.text)))
    }
}
