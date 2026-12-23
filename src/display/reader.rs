//! Reader view components.
use super::*;

/// Expired mail (RFC 10080): its row's mark and the reader's banner.
#[path = "expiry.rs"]
mod expiry;
pub(super) use expiry::expired_now;
/// Signatures on attached PDFs and XML files.
#[path = "esign.rs"]
pub(super) mod esign;
/// Emoji reactions under a message (RFC 9078, Gmail's).
#[path = "reactions.rs"]
pub(super) mod reactions;
/// Security labels, other writers and kinds of message (RFC 7444, RFC
/// 9057, RFC 3458).
#[path = "sender_fields.rs"]
pub(super) mod sender_fields;

/// What the selection summary keeps between frames (`selection_summary`).
pub(super) struct SelectionCache {
    /// The list revision, list length, selection size and a hash of its ids.
    key: (u64, usize, usize, u64),
    /// The picked messages' places in the list, with their ids.
    places: Vec<(usize, String)>,
    /// Who they are from, as shown.
    who: String,
}

impl MailApp {
    /// Takes the reader's place while several messages are selected: how
    /// many, from whom, and the actions for all of them.
    fn selection_summary(
        &self,
        corners: Corners<Pixels>,
        framed: bool,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let c = self.colors();
        // Which messages are picked, and who they are from, worked out when
        // the list or the selection changes, not on every frame: going
        // through every listed message (thousands) on each hover cost
        // frames. Flags change in place, so they are read each time, from
        // the picked messages alone.
        let key = {
            use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
            let hasher = BuildHasherDefault::<DefaultHasher>::default();
            let ids = self
                .selection
                .iter()
                .fold(0u64, |all, id| all ^ hasher.hash_one(id));
            (
                self.list_revision,
                self.messages.len(),
                self.selection.len(),
                ids,
            )
        };
        let fresh = self.selection_cache.borrow().as_ref().is_some_and(|k| {
            k.key == key
                && k.places
                    .iter()
                    .all(|&(i, ref id)| self.messages.entry(i).is_some_and(|m| *m.id == **id))
        });
        if !fresh {
            let places: Vec<(usize, String)> = self
                .messages
                .entries()
                .iter()
                .enumerate()
                .filter(|(_, m)| self.selection.contains(&*m.id))
                .map(|(i, m)| (i, m.id.to_string()))
                .collect();
            // The senders, most frequent first (counted in a map: a list
            // searched for each message was slow with thousands selected).
            let mut counts: HashMap<&str, (usize, usize)> = HashMap::new();
            // By name where the row is held, else by address: nothing is
            // read for it while drawing.
            for (n, &(i, _)) in places.iter().enumerate() {
                let name = match self.messages.row(i) {
                    Some(m) if !m.sender.trim().is_empty() => m.sender.as_str(),
                    Some(m) => m.from.as_str(),
                    None => self.messages.entries()[i].from.as_str(),
                };
                counts.entry(name).or_insert((0, n)).0 += 1;
            }
            // Ties keep the order they were first seen in, as before.
            let mut senders: Vec<(String, usize, usize)> = counts
                .into_iter()
                .map(|(name, (n, first))| (name.to_owned(), n, first))
                .collect();
            senders.sort_by_key(|(_, count, first)| (std::cmp::Reverse(*count), *first));
            let shown = senders.len().min(3);
            let mut who = senders[..shown]
                .iter()
                .map(|(name, ..)| name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            if senders.len() > shown {
                let more = senders.len() - shown;
                who = t!(
                    "reader-names-and-more",
                    names = who,
                    count = more,
                    shown = fmt_count(more)
                );
            }
            *self.selection_cache.borrow_mut() = Some(SelectionCache { key, places, who });
        }
        let cache = self.selection_cache.borrow();
        let cache = cache.as_ref().expect("made above");
        let picked: Vec<&ListEntry> = cache
            .places
            .iter()
            .filter_map(|&(i, _)| self.messages.entry(i))
            .collect();
        let n = picked.len();
        let unread = picked.iter().filter(|m| m.unread()).count();
        let all_starred = n > 0 && picked.iter().all(|m| m.starred());
        let who = cache.who.clone();
        drop(picked);
        let action = |id: &str, label: &str, icon: &str, change: Change| {
            self.button(
                id.to_owned(),
                label,
                icon,
                Action::ApplySelection(change),
                false,
                cx,
            )
            .w(px(220.))
            .justify_start()
            .bg(rgb(c.bg))
        };
        div()
            .id("reader-pane")
            .role(Role::Main)
            .aria_label(t!("reader-message"))
            .debug_selector(|| "reader-pane".into())
            .relative()
            .flex_1()
            .min_w_0()
            .bg(rgb(c.surface))
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .p_6()
            .when(framed, |d| {
                d.child(
                    div()
                        .absolute()
                        .top(px(10.))
                        .left(px(8.))
                        .child(self.reader_toggle(false, cx)),
                )
            })
            .child(icon_el("select", 36., c.accent))
            .child(
                div()
                    .id("selection-summary")
                    .debug_selector(|| "selection-summary".into())
                    .text_size(c.ts(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!(
                        "reader-messages-selected",
                        shown = fmt_count(n),
                        count = n
                    )),
            )
            .child(
                div()
                    .max_w(px(360.))
                    .text_center()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(if unread > 0 {
                        t!(
                            "reader-unread-from",
                            shown = fmt_count(unread),
                            who = who,
                            count = unread
                        )
                    } else {
                        t!("reader-from", who = who)
                    }),
            )
            .child(
                div()
                    .mt_3()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(if unread > 0 {
                        action(
                            "summary-read",
                            t!("reader-mark-as-read"),
                            "mail-open",
                            Change::Read(true),
                        )
                    } else {
                        action(
                            "summary-unread",
                            t!("reader-mark-as-unread"),
                            "mail",
                            Change::Read(false),
                        )
                    })
                    .child(if all_starred {
                        action(
                            "summary-unstar",
                            t!("reader-unstar"),
                            "star",
                            Change::Star(false),
                        )
                    } else {
                        action(
                            "summary-star",
                            t!("reader-star"),
                            "star",
                            Change::Star(true),
                        )
                    })
                    .when(self.folder != Folder::Archive, |d| {
                        d.child(action(
                            "summary-archive",
                            t!("reader-archive"),
                            "archive",
                            Change::Move(Folder::Archive),
                        ))
                    })
                    .when(self.folder != Folder::Inbox, |d| {
                        d.child(action(
                            "summary-inbox",
                            t!("reader-move-to-inbox"),
                            "inbox",
                            Change::Move(Folder::Inbox),
                        ))
                    })
                    .when(self.folder != Folder::Junk, |d| {
                        d.child(action(
                            "summary-spam",
                            t!("reader-move-to-spam"),
                            "spam",
                            Change::Move(Folder::Junk),
                        ))
                    })
                    .when(self.folder != Folder::Trash, |d| {
                        d.child(action(
                            "summary-trash",
                            t!("reader-move-to-trash"),
                            "trash",
                            Change::Move(Folder::Trash),
                        ))
                    })
                    .when(
                        self.move_folder_entry("", MoveTarget::Selection).is_some(),
                        |d| {
                            d.child(
                                self.button(
                                    "summary-folder",
                                    t!("reader-move-to-folder"),
                                    "folder",
                                    Action::MoveMenu(MoveTarget::Selection),
                                    false,
                                    cx,
                                )
                                .w(px(220.))
                                .justify_start()
                                .bg(rgb(c.bg)),
                            )
                        },
                    )
                    .when(
                        self.copy_folder_entry("", MoveTarget::Selection).is_some(),
                        |d| {
                            d.child(
                                self.button(
                                    "summary-copy-folder",
                                    t!("reader-copy-to-folder"),
                                    "copy",
                                    Action::CopyMenu(MoveTarget::Selection),
                                    false,
                                    cx,
                                )
                                .w(px(220.))
                                .justify_start()
                                .bg(rgb(c.bg)),
                            )
                        },
                    ),
            )
            .child(
                div().mt_2().flex().gap_1().child(
                    self.button(
                        "summary-done",
                        t!("reader-clear-selection"),
                        "",
                        Action::StopSelecting,
                        false,
                        cx,
                    )
                    .text_size(c.ts(12.))
                    .h(px(30.)),
                ),
            )
    }
    /// The message's saved choices or the defaults. The open message's are
    /// read once, not on every frame.
    pub(super) fn reading_options(&self, mail: &Mail) -> ReadingOptions {
        if let Some((id, options)) = &*self.options_cache.borrow()
            && id == &mail.id
        {
            return *options;
        }
        let options = self.read_options(mail);
        *self.options_cache.borrow_mut() = Some((mail.id.clone(), options));
        options
    }
    fn read_options(&self, mail: &Mail) -> ReadingOptions {
        // Mail from a sender allowed in Settings → Reading loads remote
        // content, unless its own switch was turned off for this message.
        let allowed = self.remote_senders.allows(&mail.from);
        let Some(saved) = self.saved_reading(mail) else {
            return ReadingOptions {
                block_remote: self.reading_defaults.block_remote && !allowed,
                ..self.reading_defaults
            };
        };
        let chosen = Self::remote_chosen_in(&saved);
        // Choices saved before emails had a theme follow the default theme.
        let theme = saved
            .get("theme")
            .and_then(|t| serde_json::from_value(t.clone()).ok())
            .unwrap_or(self.reading_defaults.theme);
        let options = serde_json::from_value::<ReadingOptions>(saved)
            .map(|options| ReadingOptions { theme, ..options })
            .unwrap_or(self.reading_defaults);
        ReadingOptions {
            block_remote: options.block_remote && (chosen || !allowed),
            ..options
        }
    }
    /// The message's own saved choices, as saved.
    fn saved_reading(&self, mail: &Mail) -> Option<serde_json::Value> {
        self.backend
            .store
            .preference(&message_key(&mail.account, &mail.id))
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
    }
    fn remote_chosen_in(saved: &serde_json::Value) -> bool {
        saved
            .get(crate::manage::reading::REMOTE_CHOSEN)
            .and_then(serde_json::Value::as_bool)
            .unwrap_or(false)
    }
    /// Whether the message's remote images switch was set for it alone.
    pub(super) fn remote_chosen(&self, mail: &Mail) -> bool {
        self.saved_reading(mail)
            .is_some_and(|saved| Self::remote_chosen_in(&saved))
    }
    /// Whether the open email's body is shown in dark colors.
    pub(super) fn email_dark(&self, options: ReadingOptions) -> bool {
        options.theme.is_dark(self.dark)
    }

    /// Scrolls a just-opened reader to the place picked in the collapsed
    /// reader's preview, once the message has its full height.
    pub(super) fn apply_reveal(&mut self, window: &Window, cx: &mut Context<Self>) {
        let Some(fraction) = self.reveal else {
            return;
        };
        if self.reader_collapsed || Self::pane_animating(self.reader_since) {
            return;
        }
        let max = f32::from(self.reader_scroll.max_offset().y);
        let viewport = f32::from(self.reader_scroll.bounds().size.height);
        if self.html_view.read(cx).is_loading() {
            // Laid out on a later frame.
            window.request_animation_frame();
            return;
        }
        if max <= 0. {
            // Its height can reach the scroll a frame or two after it's laid
            // out. A message that never scrolls (it fits) gives up after a
            // second: it asked for a frame on every frame, for as long as it
            // stayed open.
            self.reveal_waited += 1;
            if self.reveal_waited > 60 {
                self.reveal = None;
            } else {
                window.request_animation_frame();
            }
            return;
        }
        self.reveal = None;
        let target = (fraction * (max + viewport) - viewport * 0.3).clamp(0., max);
        self.reader_scroll.set_offset(point(px(0.), px(-target)));
        cx.notify();
    }

    pub(super) fn reader(
        &self,
        corners: Corners<Pixels>,
        framed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let c = self.colors();
        // Several messages picked: what can be done with all of them.
        if self.selection.len() > 1 && !self.subs_open {
            return self
                .selection_summary(corners, framed, cx)
                .into_any_element();
        }
        let Some(m) = self.selected_ref() else {
            self.html_view.update(cx, |view, cx| view.clear(cx));
            return div()
                .id("reader-pane")
                .role(Role::Main)
                .aria_label(t!("reader-message"))
                .debug_selector(|| "reader-pane".into())
                .relative()
                .flex_1()
                .min_w_0()
                .bg(rgb(c.surface))
                .rounded_bl(corners.bottom_left)
                .rounded_br(corners.bottom_right)
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .text_size(c.ts(13.))
                .text_color(rgb(c.muted))
                .when(framed, |d| {
                    d.child(
                        div()
                            .absolute()
                            .top(px(10.))
                            .left(px(8.))
                            .child(self.reader_toggle(false, cx)),
                    )
                })
                .child(icon_el("mail", 36., c.border))
                .child(t!("reader-no-message-selected"))
                .into_any_element();
        };
        let width = super::window::content_size(window).width;
        let compact = width < px(1180.);
        let single = width < px(900.);
        let toolbar = div()
            .id("reader-toolbar")
            .role(Role::Toolbar)
            .aria_label(t!("reader-message-actions"))
            .debug_selector(|| "reader-toolbar".into())
            .h(px(57.))
            .flex_shrink_0()
            .px_2()
            .flex()
            .items_center()
            .gap_1()
            .border_b_1()
            .border_color(rgb(c.border))
            .when(framed, |d| {
                d.child(self.reader_toggle(false, cx))
                    .child(div().w(px(1.)).h(px(20.)).mx_1().bg(rgb(c.border)))
            })
            .when(single, |d| {
                d.child(self.button(
                    "reader-back",
                    t!("reader-back-to-messages"),
                    "arrow-left",
                    Action::BackToList,
                    false,
                    cx,
                ))
            })
            // Its buttons, as laid out in Settings → Appearance → Toolbars.
            .children(self.reader_tools(m, compact, cx))
            // The contact panel's button, at the edge it opens from.
            .when(!self.mobile.on && !single, |d| {
                d.child(div().w(px(1.)).h(px(20.)).mx_1().bg(rgb(c.border)))
                    .child(self.contact_panel_toggle(cx))
            });
        let panel = self.shows_contact_panel(single);
        if panel {
            self.request_contact_panel(m, m.body.is_some() || m.html.is_some(), cx);
        }
        // The reader's width: the pane's, or the window's less the sidebar
        // with the reader below the list.
        let reader_width = if self.org.layout == crate::manage::organize::ReaderLayout::Below {
            let window = self.window_width.get();
            window - self.layout(window, compact).sidebar
        } else {
            self.reader_shown.get()
        };
        div()
            .id("reader-pane")
            .role(Role::Main)
            .aria_label(t!("reader-message"))
            .debug_selector(|| "reader-pane".into())
            .flex_1()
            .min_w_0()
            .min_h_0()
            .bg(rgb(c.surface))
            .rounded_bl(corners.bottom_left)
            .rounded_br(corners.bottom_right)
            .flex()
            .flex_col()
            .child(toolbar)
            .child(
                div()
                    .relative()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .child(self.reader_body(m, window, cx)),
                    )
                    .when(panel, |d| d.child(self.contact_panel(m, reader_width, cx))),
            )
            .into_any_element()
    }

    /// The open message's scrolling body: subject, sender, banners, the
    /// email itself, attachments and the conversation. The desktop reader
    /// and the phone's reader screen put their own bars around it.
    pub(super) fn reader_body(
        &self,
        m: &Mail,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let compact = self.mobile.on || super::window::content_size(window).width < px(1180.);
        // A mailbox kept to its aliases shows the alias used in its place.
        let mask = self.mask_for(m);
        let (sender, from) = match &mask {
            Some(k) => (
                if k.sent {
                    k.sender()
                } else {
                    m.sender.to_string()
                },
                k.apply(&m.from).into_owned(),
            ),
            None => (m.sender.to_string(), m.from.to_string()),
        };
        let mut content = div()
            .id(SharedString::from(format!("reader-{}", m.id)))
            .track_scroll(&self.reader_scroll)
            .overflow_y_scroll()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .w_full()
            // Narrow readers use narrow margins, wherever the window is.
            .px(px(if self.mobile.on {
                super::mobile::GUTTER
            } else if compact || self.reader_shown.get() < 600. {
                20.
            } else {
                32.
            }))
            .pt_6()
            .pb_10()
            .children(sender_fields::security_label_banner(m, c))
            .child(
                div()
                    .flex()
                    .items_start()
                    .gap_3()
                    .mb_5()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_size(c.ts(23.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .line_height(relative(1.35))
                                    .child(match self.translated_subject(m) {
                                        Some(subject) => (*subject).clone(),
                                        None => self.hide_codes(m, &m.subject).into_owned(),
                                    }),
                            )
                            .children(self.label_chips(m, cx)),
                    )
                    .child(
                        self.button(
                            "reader-star",
                            &shortcuts::tip(
                                if m.starred { "@Unstar" } else { "@Star" },
                                "toggle-star",
                                cx,
                            ),
                            "",
                            Action::Star(m.id.clone()),
                            false,
                            cx,
                        )
                        .child(if m.starred {
                            icon_el("star-filled", 17., organize::star_color(m, c))
                        } else {
                            icon_el("star", 17., c.muted)
                        }),
                    ),
            )
            .children(self.thread_cards(m, true, cx))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .flex_wrap()
                    .mb_6()
                    .child(sender_picture(
                        &m.initials(),
                        self.sender_mark(m, cx),
                        40.,
                        person_index(&m.from),
                        c,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .id("reader-from")
                                    .debug_selector(|| "reader-from".into())
                                    .flex()
                                    .flex_wrap()
                                    .gap_2()
                                    .items_center()
                                    .on_mouse_down(MouseButton::Right, {
                                        let (name, email) = (sender.clone(), from.clone());
                                        let real = m.from.clone();
                                        cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                                            cx.stop_propagation();
                                            let entries =
                                                address_entries(Some(&name), &email, Some(&real));
                                            this.open_menu(e.position, entries, cx)
                                        })
                                    })
                                    .child(
                                        div()
                                            // A long name wraps within the
                                            // reader rather than past it.
                                            .min_w_0()
                                            // On a phone, the size its list
                                            // row named the sender at.
                                            .text_size(px(if c.touch { 17. } else { 13. }))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(sender),
                                    )
                                    .child(
                                        div()
                                            .min_w_0()
                                            .max_w_full()
                                            .text_size(c.ts(11.))
                                            .text_color(rgb(c.muted))
                                            .truncate()
                                            .child(format!("<{from}>")),
                                    )
                                    .when_some(self.sent_alias(m), |d, alias| {
                                        d.child(div().text_size(c.ts(11.)).child(alias_tag(
                                            "reader-sent-alias",
                                            alias,
                                            c,
                                        )))
                                    })
                                    .children(self.context_note(m)),
                            )
                            .children(sender_fields::author_line(
                                sender_fields::author_text(m).map(|t| match &mask {
                                    Some(k) => k.apply(&t).into_owned(),
                                    None => t,
                                }),
                                c,
                            ))
                            .child(self.details_toggle(m, cx)),
                    )
                    .child(
                        div()
                            .text_size(c.ts(10.))
                            .text_color(rgb(c.muted))
                            .child(date_full(m.date)),
                    ),
            )
            .when(self.details_open, |d| d.child(self.details_panel(m, cx)))
            .children(self.device_code_banner(m, cx))
            .children(self.impersonation_banner(m, cx))
            .children(self.tuta_auth_banner(m, cx))
            .children(self.server_spam_banner(m, cx))
            .children(self.expiry_banner(m))
            .children(self.snooze_banner(m, cx))
            .children(self.follow_up_banner(m, cx))
            .children(self.receipt_banner(m, cx))
            .children(self.unsubscribe_banner(m, cx))
            .children(self.proton_banners(m, cx))
            .children(self.translation_banner(m, cx))
            .children(self.summary_banner(m, cx))
            .children(self.signature_banner(
                m,
                super::window::content_size(window).width < px(900.),
                cx,
            ))
            .children(self.team_panel(m, cx));
        let locked = m.body.is_none() && self.locked.contains(&*m.account);
        let options = self.reading_options(m);
        let dark = self.email_dark(options);
        // A full-width reader in a narrow window shows the controls as icons.
        // Beside a phone's list (a tablet), the reader is the window less
        // the list: measured by the window, it showed its labels and ran
        // past its column.
        let mut room = super::window::content_size(window).width;
        if self.mobile.on && self.mobile.split {
            room -= px(super::mobile::SPLIT_LIST);
        }
        if self.mobile.on {
            let insets = self.mobile_insets(window);
            room -= px(insets.left + insets.right);
        }
        let pad = if self.mobile.on {
            super::mobile::GUTTER
        } else if compact || self.reader_shown.get() < 600. {
            20.
        } else {
            32.
        };
        // The labels also go where the row with them is wider than the
        // reader's column: a phone's controls are larger than a desktop's,
        // so a folding phone's reader beside its list had them run past
        // its edge.
        let narrow = room < px(super::panes::READER_MIN)
            || f32::from(room) - 2. * pad < self.rendering_controls_width(m, options, window, cx);
        content = content
            .when(!locked, |d| {
                d.child(self.rendering_controls(m, options, narrow, cx))
            })
            .child(div().h(px(1.)).bg(rgb(c.border)).mb_6())
            .children((!locked).then(|| self.codes_banner(m, cx)).flatten())
            .children(if locked {
                Vec::new()
            } else {
                self.parcel_banners(m, cx)
            })
            .children((!locked).then(|| self.invitation_card(m, cx)).flatten())
            .children((!locked).then(|| self.linked_notes_card(m, cx)).flatten())
            .children(
                (!locked)
                    .then(|| self.delivery_report_card(m, cx))
                    .flatten(),
            )
            .children((!locked).then(|| self.tls_report_card(m)).flatten())
            .children((!locked).then(|| self.dmarc_report_card(m)).flatten())
            .children((!locked).then(|| self.feedback_report_card(m)).flatten())
            .children((!locked).then(|| self.security_key_card(m, cx)).flatten())
            .children((!locked).then(|| self.setup_message_card(m, cx)).flatten())
            .children(
                (!locked)
                    .then(|| self.carried_certificates_card(m, cx))
                    .flatten(),
            );
        // Before its text is here, once (not each frame the spinner turns,
        // copying the message and asking the store whether its source
        // had come); again with its text.
        let unloaded_asked = m.body.is_none()
            && self.reader_asked_unloaded.borrow().as_deref() == Some(m.id.as_str());
        if !locked && !unloaded_asked && !self.invitations.contains_key(&m.id) {
            if m.body.is_none() {
                *self.reader_asked_unloaded.borrow_mut() = Some(m.id.clone());
            }
            let m = m.clone();
            let view = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = view.update(cx, |this, cx| {
                    this.check_invitation(&m, cx);
                    this.check_delivery_report(&m, cx);
                    this.complete_server_thread(&m, cx);
                });
            });
        }
        // Who the person knows, for telling senders who pass for them.
        if self.sender_checks.stale(&self.control.vips) {
            let view = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = view.update(cx, |this, cx| this.read_familiar(cx));
            });
        }
        if !locked && self.device_code_unchecked(m) {
            let m = m.clone();
            let view = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = view.update(cx, |this, cx| this.check_device_code(&m, cx));
            });
        }
        if !locked && self.signed_documents_unchecked(m) {
            let m = m.clone();
            let view = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = view.update(cx, |this, cx| this.check_signed_documents(&m, cx));
            });
        }
        // A team inbox's conversation: its notes and who is replying.
        if self.team_check_due(m) {
            let view = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = view.update(cx, |this, cx| {
                    if let Some(m) = this.selected_ref().cloned() {
                        this.check_team(&m, cx);
                    }
                });
            });
        }
        // When a Proton message deletes itself.
        if !locked && self.wants_expiry(m) {
            let m = m.clone();
            let view = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = view.update(cx, |this, cx| this.check_expiry(&m, cx));
            });
        }
        // A note on the message, where its server keeps them (ANNOTATE).
        if !locked && !self.message_notes.contains_key(&m.id) {
            let m = m.clone();
            let view = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = view.update(cx, |this, cx| this.check_message_note(&m, cx));
            });
        }
        // Its reactions, read again as the list changes.
        if !locked && self.reactions_stale(m) {
            let m = m.clone();
            let view = cx.entity().downgrade();
            cx.defer(move |cx| {
                let _ = view.update(cx, |this, cx| this.check_reactions(&m, cx));
            });
        }
        if self.find.open && !locked {
            content = content.child(self.find_bar(cx));
        }
        // Find in Message shows a plain email as HTML, to mark what it finds.
        let find_plain = (self.find_query(cx).is_some() && !(options.html && m.html.is_some()))
            .then_some(m.body.as_ref())
            .flatten();
        if locked {
            self.html_view.update(cx, |view, cx| view.clear(cx));
            content = content.child(self.unlock_panel(&m.account, cx));
        } else {
            let has_quotes;
            if options.html
                && let Some(html) = m.html.as_ref()
            {
                // Its translation, while shown.
                let translated = self.translated_html(m);
                let html: &String = translated.as_deref().unwrap_or(html);
                // Prepared once for what it's shown with (quotes, alias,
                // hidden codes, Find): every frame (a hover, a scroll, a
                // spinner) otherwise copied and scanned the whole HTML again.
                let query = self.find_query(cx);
                let key = {
                    use std::hash::{Hash, Hasher};
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    (
                        &m.id,
                        html.len(),
                        translated.is_some(),
                        self.quotes_open,
                        mask.as_ref().map(|k| (&k.address, &k.alias)),
                        self.hidden_codes(m).as_slice(),
                        &query,
                        self.find.current,
                    )
                        .hash(&mut h);
                    h.finish()
                };
                let cached = self
                    .prepared_html
                    .borrow()
                    .as_ref()
                    .filter(|(k, ..)| *k == key)
                    .map(|(_, shown, quotes, marked, count)| {
                        (shown.clone(), *quotes, *marked, *count)
                    });
                let (shown, quotes, marked) = match cached {
                    Some((shown, quotes, marked, count)) => {
                        self.find.count.set(count);
                        (shown, quotes, marked)
                    }
                    None => {
                        let hidden = self.html_without_quotes(m, html);
                        let quotes = hidden.is_some();
                        let shown = match &hidden {
                            Some(hidden) if !self.quotes_open => hidden.as_str(),
                            _ => html.as_str(),
                        };
                        let masked = mask.as_ref().map(|k| k.apply(shown));
                        let shown = masked.as_deref().unwrap_or(shown);
                        let shown = self.hide_codes_html(m, shown);
                        let found = self.find_marked(shown.as_ref(), false, cx);
                        let marked = found.is_some();
                        let shown = Rc::new(found.unwrap_or_else(|| shown.into_owned()));
                        *self.prepared_html.borrow_mut() =
                            Some((key, shown.clone(), quotes, marked, self.find.count.get()));
                        (shown, quotes, marked)
                    }
                };
                has_quotes = quotes;
                let policy = self.tracker_policy();
                self.html_view.update(cx, |view, cx| {
                    view.set_tracker_policy(&policy, cx);
                    view.set_content(
                        &shown,
                        &m.inline,
                        &m.account,
                        options.block_remote,
                        dark,
                        self.clean_links,
                        cx,
                    )
                });
                if marked {
                    self.reveal_find(cx);
                }
                content = content.child(self.html_view.clone());
            } else if let Some(text) = find_plain {
                has_quotes = false;
                // Made into HTML and marked once for what's looked for, as
                // the HTML above: every frame did it again.
                let key = {
                    use std::hash::{Hash, Hasher};
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    (
                        "plain",
                        &m.id,
                        text.len(),
                        self.find_query(cx),
                        self.find.current,
                    )
                        .hash(&mut h);
                    h.finish()
                };
                let cached = self
                    .prepared_html
                    .borrow()
                    .as_ref()
                    .filter(|(k, ..)| *k == key)
                    .map(|(_, shown, _, _, count)| (shown.clone(), *count));
                let marked = match cached {
                    Some((shown, count)) => {
                        self.find.count.set(count);
                        shown
                    }
                    None => {
                        // A patch keeps its diff's colors while searched.
                        let marked = match super::patch_view::prepare(text) {
                            Some(patch) => {
                                self.find_marked(&super::patch_view::to_html(&patch), false, cx)
                            }
                            None => self.find_marked(text, true, cx),
                        };
                        let marked = Rc::new(marked.unwrap_or_default());
                        *self.prepared_html.borrow_mut() =
                            Some((key, marked.clone(), false, true, self.find.count.get()));
                        marked
                    }
                };
                let policy = self.tracker_policy();
                self.html_view.update(cx, |view, cx| {
                    view.set_tracker_policy(&policy, cx);
                    view.set_content(
                        &marked,
                        &m.inline,
                        &m.account,
                        options.block_remote,
                        dark,
                        self.clean_links,
                        cx,
                    )
                });
                self.reveal_find(cx);
                content = content.child(self.html_view.clone());
            } else {
                self.html_view.update(cx, |view, cx| view.clear(cx));
                let loading = m.body.is_none() && self.reading.as_ref() == Some(&m.id);
                let (body, quoted) = self.plain_body(m);
                let patch = self.plain_patch(m);
                has_quotes = quoted;
                // Laid out the way its text reads (as `dir="auto"`): a
                // Hebrew message right to left in an English window, an
                // English one left to right in a Hebrew window.
                let body_direction = crate::i18n::text_direction(&body).map(gpui_direction);
                // Plain text takes the email's theme; where that differs from
                // the app's, the text sits on a page of its own color.
                let page = (dark != self.dark).then_some(if dark {
                    (0x1f2023, 0xe8eaed)
                } else {
                    (0xffffff, 0x202124)
                });
                content = content
                    .when(loading, |d| d.child(loading_body(c)))
                    .when(!loading, |d| {
                        d.child(
                            div()
                                .id("plain-body")
                                .debug_selector(|| "plain-body".into())
                                .when_some(body_direction, |d, direction| {
                                    d.layout_direction(direction)
                                })
                                .when_some(page, |d, (bg, fg)| {
                                    d.bg(rgb(bg))
                                        .text_color(rgb(fg))
                                        .rounded(px(radius_sm()))
                                        .px_5()
                                        .py_4()
                                })
                                .children(match &patch {
                                    Some(patch) => self.patch_body(m, patch, cx),
                                    None => vec![self.plain_text_view(
                                        SharedString::from(format!(
                                            "body-{}-{}-{}",
                                            m.id,
                                            self.quotes_open,
                                            self.translated_body(m).is_some()
                                        )),
                                        body.clone(),
                                        cx,
                                    )],
                                }),
                        )
                    });
            }
            if has_quotes {
                content = content.child(div().flex().child(self.quotes_toggle(cx)));
            }
            let previews = self.attached_previews.clone();
            let server_files = !m.attachments().is_empty() && self.keeps_server_files(m);
            for (i, a) in m.attachments().iter().enumerate() {
                // RFC 6532 §3.7: message/global is an attached message too.
                let is_message = a.mime.eq_ignore_ascii_case("message/rfc822")
                    || a.mime.eq_ignore_ascii_case("message/global")
                    || a.name.to_ascii_lowercase().ends_with(".eml");
                let preview = previews.get(&(m.id.clone(), i)).cloned();
                content = content.child(
                    div()
                        .mt_3()
                        .border_1()
                        .border_color(rgb(c.border))
                        .rounded(px(radius_sm()))
                        .p_3()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(icon_el("paperclip", 20., c.muted))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_size(c.ts(12.))
                                .truncate()
                                .child(format!("{}  ·  {}", a.name, human_size(a.size as u64))),
                        )
                        .when(is_message && preview.is_none(), |d| {
                            d.child(self.button(
                                format!("attachment-preview-{i}"),
                                t!("reader-preview"),
                                "preview",
                                Action::PreviewAttachment(i),
                                false,
                                cx,
                            ))
                        })
                        .children(self.attachment_buttons(i, a, cx))
                        .when(server_files, |d| {
                            d.child(self.button(
                                format!("attachment-server-{i}"),
                                t!("reader-keep-on-server"),
                                "upload",
                                Action::SaveAttachmentToServer(i),
                                false,
                                cx,
                            ))
                        })
                        .child(self.button(
                            format!("attachment-{i}"),
                            t!("reader-save"),
                            "download",
                            Action::SaveAttachment(i),
                            false,
                            cx,
                        )),
                );
                content = content.children(self.image_preview(i));
                content = content.children(self.voice_note_player(i, a, cx));
                content = content.children(self.document_signatures(m, i, cx));
                if let Some(text) = preview {
                    content = content.child(
                        div()
                            .id(SharedString::from(format!("attachment-preview-text-{i}")))
                            .mt_1()
                            .p_3()
                            .rounded(px(radius_sm()))
                            .bg(rgb(c.raised))
                            .text_size(c.ts(12.))
                            .whitespace_normal()
                            .children(
                                text.lines()
                                    .map(|l| div().child(l.to_owned()))
                                    .collect::<Vec<_>>(),
                            ),
                    );
                }
            }
            content = content.children(self.delivery_line(m, cx));
            content = content.children(self.keyword_line(m));
            content = content.children(self.message_note_line(m, cx));
            content = content.children(self.reaction_line(m, cx));
            let later = self.thread_cards(m, false, cx);
            if !later.is_empty() {
                content = content.child(div().mt_8().children(later));
            }
            if let Some(reply) = self.inline_composer(&m.id) {
                if self.reader_to_end.get() > 0 {
                    self.reader_to_end.set(self.reader_to_end.get() - 1);
                    self.reader_scroll.scroll_to_bottom();
                    window.refresh();
                }
                content = content.child(
                    div()
                        .id("inline-reply")
                        .debug_selector(|| "inline-reply".into())
                        .mt_8()
                        .rounded(px(radius_lg()))
                        .border_1()
                        .border_color(rgb(c.border))
                        .shadow_sm()
                        .overflow_hidden()
                        .child(reply),
                );
            } else {
                content = content.child(
                    div()
                        .mt_10()
                        .pt_5()
                        .border_t_1()
                        .border_color(rgb(c.border))
                        .flex()
                        // A narrow phone's reader drops Forward to a line
                        // of its own rather than past the edge.
                        .flex_wrap()
                        .gap_2()
                        .child(
                            self.button(
                                "reply-bottom",
                                t!("reader-reply"),
                                "reply",
                                Action::Reply(false),
                                false,
                                cx,
                            )
                            .border_1()
                            .border_color(rgb(c.border)),
                        )
                        .child(
                            self.button(
                                "reply-all-bottom",
                                t!("reader-reply-all-2"),
                                "reply-all",
                                Action::Reply(true),
                                false,
                                cx,
                            )
                            .border_1()
                            .border_color(rgb(c.border)),
                        )
                        // Mail from a mailing list that takes posts by mail.
                        .when(
                            crate::manage::list_headers::post_address(m.list_links()).is_some(),
                            |d| {
                                d.child(
                                    self.button(
                                        "reply-list-bottom",
                                        t!("reader-reply-list-2"),
                                        "reply-list",
                                        Action::ReplyTo(m.id.clone(), super::compose::REPLY_LIST),
                                        false,
                                        cx,
                                    )
                                    .border_1()
                                    .border_color(rgb(c.border)),
                                )
                            },
                        )
                        .child(
                            self.button(
                                "forward-bottom",
                                t!("reader-forward"),
                                "forward",
                                Action::Forward,
                                false,
                                cx,
                            )
                            .border_1()
                            .border_color(rgb(c.border)),
                        ),
                );
                if let Some(chips) = self.smart_reply_chips(m, cx) {
                    content = content.child(chips);
                }
            }
            content = content.child(self.source_links(cx));
        }
        super::panes::scroll_frame(
            // Only a newly opened message fades in. Rebuilding the
            // reader (as when its pane finishes opening) must not
            // replay the fade.
            // A phone's message slides in; fading as well dims it mid-slide.
            if !self.mobile.on && self.open_at.is_some_and(|t| t.elapsed() < OPEN_FADE) {
                content
                    .with_animation(
                        ("reader-enter", self.open_anim),
                        Animation::new(OPEN_FADE).with_easing(|t| 1. - (1. - t).powi(3)),
                        |d, t| d.opacity(t).top(px((1. - t) * 5.)),
                    )
                    .into_any_element()
            } else {
                content.into_any_element()
            },
            &self.reader_scroll,
        )
        .w_full()
        // The hovered link's address, over the bottom left (desktop).
        .children(self.link_status())
        .into_any_element()
    }
}

const OPEN_FADE: Duration = Duration::from_millis(220);

impl MailApp {
    /// Locked messages use the same toolbar, scrolling region and pane sizing
    /// as readable mail. Keeping the shell shared prevents layout drift.
    /// What a delivery report says of each recipient, above its text: who,
    /// what happened, the status code, and the server's words, muted.
    fn delivery_report_card(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        use crate::sync::dsn::Action as Outcome;
        let report = self.delivery_reports.get(&m.id)?.as_ref()?;
        let c = self.colors();
        let rows = report.recipients.iter().take(50).enumerate().map(|(i, r)| {
            let outcome = match r.action {
                Outcome::Failed => t!("reader-failed"),
                Outcome::Delayed => t!("reader-delayed"),
                Outcome::Delivered => t!("reader-delivered"),
                Outcome::Relayed => t!("reader-relayed"),
                Outcome::Expanded => t!("reader-expanded"),
                Outcome::Transferred => t!("reader-transferred"),
                Outcome::Opaque => t!("reader-opaque"),
                Outcome::Other => t!("reader-unknown"),
            };
            let status = r
                .status
                .map(|(class, subject, detail)| format!(" {class}.{subject}.{detail}"))
                .unwrap_or_default();
            div()
                .id(SharedString::from(format!("delivery-report-{i}")))
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_x_2()
                        .child(
                            div()
                                .min_w_0()
                                .font_weight(FontWeight::MEDIUM)
                                .child(r.recipient.clone()),
                        )
                        .child(
                            div()
                                .text_color(rgb(if r.action == Outcome::Failed {
                                    c.danger
                                } else {
                                    c.muted
                                }))
                                .child(format!("{outcome}{status}")),
                        ),
                )
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(r.summary()),
                )
                .when(!r.diagnostic.is_empty(), |d| {
                    d.child(
                        div()
                            .text_size(c.ts(11.))
                            .text_color(rgb(c.muted))
                            .child(r.diagnostic.clone()),
                    )
                })
        });
        Some(
            div()
                .id("delivery-report")
                .debug_selector(|| "delivery-report".into())
                .role(Role::Region)
                .aria_label(t!("reader-delivery-report"))
                .m_3()
                .p_3()
                .flex()
                .flex_col()
                .gap_2()
                .rounded(px(radius_md()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(t!("reader-delivery-report")),
                )
                .children(rows)
                // Sent with tracking: where it is now (MTQP, RFC 3887).
                .children(self.tracking_line(m, Some(&report.tracking_id), cx))
                .into_any_element(),
        )
    }
    fn unlock_panel(&self, account: &str, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let unlocking = self.unlocking.contains(account);
        div()
            .id("unlock-panel")
            .debug_selector(|| "unlock-panel".into())
            .w_full()
            .min_w_0()
            .max_w(px(340.))
            .mx_auto()
            .mt_6()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .child(
                div()
                    .size(px(52.))
                    .flex_shrink_0()
                    .rounded(px(radius_xl()))
                    .bg(rgb(c.soft))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon_el("lock", 22., c.accent)),
            )
            .child(
                div()
                    .w_full()
                    .text_center()
                    .text_size(c.ts(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("reader-this-message-is-encrypted")),
            )
            .child(
                div()
                    .w_full()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .text_center()
                    .child(t!("reader-enter-your-pinal-password-to-read")),
            )
            .child(
                div()
                    .w_full()
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .child(t!("reader-password-or-recovery-key")),
            )
            .child(
                div()
                    .id("unlock-field")
                    .debug_selector(|| "unlock-field".into())
                    .w_full()
                    .min_w_0()
                    .child(
                        field(Input::new(&self.unlock_input), c, unlocking)
                            .disabled(unlocking)
                            .w_full()
                            .h(px(if self.mobile.on {
                                super::mobile::TOUCH
                            } else {
                                39.
                            }))
                            .text_size(c.ts(13.)),
                    ),
            )
            .when_some(self.unlock_errors.get(account), |panel, error| {
                panel.child(
                    div()
                        .id("unlock-error")
                        .debug_selector(|| "unlock-error".into())
                        .w_full()
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.danger))
                        .child(error.clone()),
                )
            })
            .child(
                self.button(
                    "unlock-mail",
                    if unlocking {
                        t!("reader-unlocking")
                    } else {
                        t!("reader-unlock")
                    },
                    "lock",
                    Action::UnlockMail,
                    true,
                    cx,
                )
                .w_full()
                .flex_shrink_0()
                .when(unlocking, |d| d.opacity(0.7)),
            )
            .into_any_element()
    }
}

/// How a banner above the open message is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum BannerStyle {
    /// On a soft fill, with an accent icon: about the message itself (its
    /// sign-in code hidden).
    Filled,
    /// Filled in a hue of its own, for what has a color elsewhere too
    /// (snoozed in violet, as the list marks it).
    Hued(Hue),
    /// Outlined, with a muted icon: something asked of you that can be
    /// set aside (a read receipt, unsubscribing).
    Outlined,
}

impl MailApp {
    /// A banner above the open message: an icon, a line of text and its
    /// actions. Every banner wraps the same way: the text wraps, keeping
    /// room to be read, and past that the actions go below it, together
    /// and on the right, rather than past the reader's edge.
    pub(super) fn banner(
        &self,
        id: &'static str,
        icon: &'static str,
        style: BannerStyle,
        text: impl IntoElement,
        actions: impl IntoIterator<Item = AnyElement>,
    ) -> Stateful<Div> {
        let c = self.colors();
        let icon_color = match style {
            BannerStyle::Filled => c.accent,
            BannerStyle::Hued(hue) => hue.ink(c),
            BannerStyle::Outlined => c.muted,
        };
        div()
            .id(id)
            .debug_selector(move || id.into())
            .mb_4()
            .px_3()
            .py_2()
            .rounded(px(radius_md()))
            .map(|d| match style {
                BannerStyle::Filled => d.bg(rgb(c.soft)),
                BannerStyle::Hued(hue) => d.bg(rgb(hue.tint(c))),
                BannerStyle::Outlined => d.border_1().border_color(rgb(c.border)),
            })
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .text_size(c.ts(12.))
            .child(icon_el(icon, 15., icon_color))
            .child(div().flex_1().min_w(px(160.)).child(text))
            .child(
                div()
                    .debug_selector(move || format!("{id}-actions"))
                    .flex_shrink_0()
                    .ml_auto()
                    .flex()
                    .items_center()
                    .gap_2()
                    .children(actions),
            )
    }
}

/// A centered spinner where the body will appear.
fn loading_body(c: Colors) -> AnyElement {
    div()
        .id("body-loading")
        .debug_selector(|| "body-loading".into())
        .w_full()
        .h(px(160.))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_3()
        .child(spinner(24., c.muted))
        .child(
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(t!("reader-loading-message")),
        )
        .into_any_element()
}

impl MailApp {
    /// "to me ▾": opens the message's details.
    fn details_toggle(&self, m: &Mail, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let open = self.details_open;
        div()
            .id("message-details-toggle")
            .debug_selector(|| "message-details-toggle".into())
            .flex()
            .items_center()
            .gap_1()
            .min_w_0()
            .max_w_full()
            .px_1()
            .ml(px(-4.))
            .rounded(px(radius_xs()))
            .cursor_pointer()
            .text_size(c.ts(11.))
            .text_color(rgb(c.muted))
            .hover(move |s| s.bg(rgb(c.raised)).text_color(rgb(c.text)))
            .child(div().min_w_0().truncate().child(self.recipients_line(m)))
            .child(div().flex_shrink_0().child(icon_el(
                if open { "chevron-up" } else { "chevron-down" },
                12.,
                c.muted,
            )))
            .tooltip(move |w, cx| {
                Tooltip::new(if open {
                    t!("reader-hide-details")
                } else {
                    t!("reader-show-details")
                })
                .build(w, cx)
            })
            .on_click(cx.listener(|this, _, w, cx| this.handle(Action::ToggleDetails, w, cx)))
            .into_any_element()
    }

    /// A header's addresses, each with its own right-click menu: copying
    /// it, and for a sender's (`sender`), writing to it and finding its mail.
    fn address_list(
        &self,
        key: &'static str,
        list: &str,
        sender: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let parsed = crate::sync::smtp::recipients(list)
            .ok()
            .filter(|a| !a.is_empty());
        let Some(addresses) = parsed else {
            // Unreadable as addresses: shown as written.
            return div()
                .min_w_0()
                .overflow_hidden()
                .text_color(rgb(c.text))
                .child(list.to_owned())
                .into_any_element();
        };
        let last = addresses.len() - 1;
        div()
            .debug_selector(move || format!("details-{key}"))
            .min_w_0()
            .flex()
            .flex_wrap()
            .gap_x_1()
            .text_color(rgb(c.text))
            .children(addresses.into_iter().enumerate().map(|(i, (name, email))| {
                let shown = super::name_and_address(name.as_deref(), &email);
                div()
                    .id(SharedString::from(format!("details-{key}-{i}")))
                    .debug_selector(move || format!("details-{key}-{i}"))
                    .min_w_0()
                    .overflow_hidden()
                    .child(if i < last { format!("{shown},") } else { shown })
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            let from = sender.then_some(email.as_str());
                            let entries = address_entries(name.as_deref(), &email, from);
                            this.open_menu(e.position, entries, cx)
                        }),
                    )
            }))
            .into_any_element()
    }

    /// The mailing list a message came through (RFC 2919 List-Id, RFC 2369
    /// headers): its name, then a link for each of its addresses: Reply to
    /// list (List-Post), and its help, subscribing, owner and archive. An
    /// email address writes a message in Picacho; a web one opens as the
    /// email's links do. Each can be copied from its right-click menu.
    /// Mail an archive keeps (Archived-At, RFC 5064) links to its copy there.
    /// None for mail from no list and in no archive.
    fn mailing_list_row(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        use crate::manage::list_headers::{ListLinkKind, MOST_LINKS, is_mailto, post_address};
        let c = self.colors();
        // Mail kept before links were bounded may hold more.
        let links = &m.list_links()[..m.list_links().len().min(MOST_LINKS)];
        if m.list_id().is_empty() && links.is_empty() && m.archived_at().is_empty() {
            return None;
        }
        let chip = |id: SharedString, label: String, icon: &'static str, tip: String| {
            div()
                .id(id.clone())
                .debug_selector(move || id.to_string())
                .role(Role::Link)
                .aria_label(label.clone())
                .flex()
                .items_center()
                .gap_1()
                .h(px(22.))
                .px_2()
                .rounded(px(radius_xs()))
                .border_1()
                .border_color(rgb(c.border))
                .cursor_pointer()
                .text_color(rgb(c.text))
                .hover(move |s| s.bg(rgb(c.raised)))
                .child(icon_el(icon, 12., c.muted))
                .child(label)
                .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
        };
        let mut chips: Vec<AnyElement> = Vec::new();
        if post_address(links).is_some() {
            chips.push(
                chip(
                    "list-reply".into(),
                    t!("reader-reply-list-2").to_owned(),
                    "reply-list",
                    t!("reader-reply-list").trim_start_matches('@').to_owned(),
                )
                .on_click({
                    let id = m.id.clone();
                    cx.listener(move |this, _, w, cx| {
                        this.handle(
                            Action::ReplyTo(id.clone(), super::compose::REPLY_LIST),
                            w,
                            cx,
                        )
                    })
                })
                .into_any_element(),
            );
        }
        let mut shown: Vec<(SharedString, String, String)> = Vec::new();
        if !m.archived_at().is_empty() {
            shown.push((
                "list-archived-at".into(),
                t!("reader-view-in-archive").to_owned(),
                m.archived_at().to_owned(),
            ));
        }
        for (i, link) in links.iter().enumerate() {
            let kind = link.kind;
            if kind == ListLinkKind::Unsubscribe {
                continue;
            }
            let mail = is_mailto(&link.uri);
            // A kind given both ways says which each is.
            let twice = links
                .iter()
                .filter(|l| l.kind == kind)
                .any(|l| is_mailto(&l.uri) != mail);
            let label = match (twice, mail) {
                (false, _) => kind.label().to_owned(),
                (true, true) => t!("reader-list-by-email", kind = kind.label()),
                (true, false) => t!("reader-list-on-the-web", kind = kind.label()),
            };
            shown.push((format!("list-link-{i}").into(), label, link.uri.clone()));
        }
        for (id, label, uri) in shown {
            let icon = if is_mailto(&uri) { "mail" } else { "external" };
            // Where it goes, before it's followed.
            chips.push(
                chip(id, label, icon, uri.clone())
                    .on_click({
                        let uri = uri.clone();
                        cx.listener(move |this, _, w, cx| {
                            this.handle(Action::OpenEmailLink(uri.clone()), w, cx)
                        })
                    })
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            let copied = if is_mailto(&uri) {
                                uri[7..].split('?').next().unwrap_or_default().to_owned()
                            } else {
                                uri.clone()
                            };
                            let entries = vec![entry(
                                t!("ui-copy-address"),
                                "copy",
                                Action::CopyText(crate::manage::subscriptions::percent_decoded(
                                    &copied,
                                )),
                            )];
                            this.open_menu(e.position, entries, cx)
                        }),
                    )
                    .into_any_element(),
            );
        }
        Some(
            div()
                .id("details-list")
                .debug_selector(|| "details-list".into())
                .role(Role::Group)
                .aria_label(t!("reader-mailing-list"))
                .min_w_0()
                .flex()
                .flex_col()
                .gap_1()
                .when(!m.list_id().is_empty(), |d| {
                    d.child(
                        div()
                            .min_w_0()
                            .overflow_hidden()
                            .text_color(rgb(c.text))
                            .child(m.list_id().to_owned()),
                    )
                })
                .when(!chips.is_empty(), |d| {
                    d.child(div().flex().flex_wrap().gap_1().children(chips))
                })
                .into_any_element(),
        )
    }

    fn details_panel(&self, m: &Mail, cx: &Context<Self>) -> AnyElement {
        use crate::sync::mime::Security;
        let c = self.colors();
        let info = self.details.as_ref().filter(|d| d.id == m.id);
        let row = |label: &'static str, value: AnyElement| {
            div()
                .flex()
                .gap_3()
                .min_w_0()
                .child(
                    div()
                        .w(px(84.))
                        .flex_shrink_0()
                        .text_align(TextAlign::Right)
                        .text_color(rgb(c.muted))
                        .child(label),
                )
                .child(div().flex_1().min_w_0().child(value))
        };
        let text = |value: String| {
            div()
                .min_w_0()
                .overflow_hidden()
                .text_color(rgb(c.text))
                .child(value)
                .into_any_element()
        };
        let mut panel = div()
            .id("message-details")
            .role(Role::Group)
            .aria_label(t!("reader-message-details"))
            .debug_selector(|| "message-details".into())
            .mb_5()
            .p_4()
            .rounded(px(radius_sm()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.bg))
            .shadow_sm()
            .flex()
            .flex_col()
            .gap(px(7.))
            .text_size(c.ts(12.));
        let mask = self.mask_for(m);
        let masked = |v: &str| match &mask {
            Some(k) => k.apply(v).into_owned(),
            None => v.to_owned(),
        };
        let sender = match &mask {
            Some(k) if k.sent => k.sender(),
            _ => m.sender.to_string(),
        };
        let from_email = masked(&m.from);
        let from = if sender != m.from && !sender.is_empty() {
            masked(&format!("{} <{}>", sender, m.from))
        } else {
            from_email.clone()
        };
        let from = div()
            .id("details-from")
            .debug_selector(|| "details-from".into())
            .min_w_0()
            .overflow_hidden()
            .text_color(rgb(c.text))
            .child(from)
            .on_mouse_down(MouseButton::Right, {
                let real = m.from.clone();
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    let entries = address_entries(Some(&sender), &from_email, Some(&real));
                    this.open_menu(e.position, entries, cx)
                })
            })
            .into_any_element();
        let details = info
            .and_then(|i| i.result.as_ref())
            .and_then(|r| r.as_ref().ok());
        let header = |value: Option<&String>| value.filter(|v| !v.trim().is_empty()).cloned();
        let mut panel_rows: Vec<AnyElement> = vec![row("from:", from).into_any_element()];
        if let Some(v) = header(details.map(|d| &d.details.reply_to)) {
            let list = self.address_list("reply-to", &masked(&v), true, cx);
            panel_rows.push(row("reply-to:", list).into_any_element());
        }
        // Recipients a mailbox kept to its aliases wrote to through a
        // reverse alias show as the contacts themselves.
        let recipients = |v: &str| match &mask {
            Some(k) => k.recipients(v),
            None => v.to_owned(),
        };
        let to = self.address_list("to", &recipients(&m.to), false, cx);
        panel_rows.push(row("to:", to).into_any_element());
        if let Some(v) = header(details.map(|d| &d.details.cc)) {
            let cc = self.address_list("cc", &recipients(&v), false, cx);
            panel_rows.push(row("cc:", cc).into_any_element());
        }
        panel_rows.push(row("date:", text(date_full(m.date))).into_any_element());
        // RFC 10080: when its sender says it loses its validity.
        if m.expires() > 0 {
            panel_rows.push(row("expires:", text(date_full(m.expires()))).into_any_element());
        }
        let history = details.map_or(&[][..], |d| &d.details.label_history);
        for (i, (label, value)) in self
            .sender_field_details(m, history)
            .into_iter()
            .enumerate()
        {
            let value = div()
                .debug_selector(move || format!("details-sender-field-{i}"))
                .child(text(masked(&value)))
                .into_any_element();
            panel_rows.push(row(label, value).into_any_element());
        }
        if let Some(list) = self.mailing_list_row(m, cx) {
            panel_rows.push(row("list:", list).into_any_element());
        }
        panel_rows.push(
            row(
                "subject:",
                text(self.hide_codes(m, &m.subject).into_owned()),
            )
            .into_any_element(),
        );
        // TutaCrypt's own check of who encrypted it (Tuta's mail).
        // One that proves nothing either way isn't mentioned.
        let said = m.encryption_auth().and_then(|auth| {
            use crate::manage::model::EncryptionAuth;
            Some(match auth {
                EncryptionAuth::Verified => ("lock", 0x1e8e3e, t!("reader-tuta-sender-verified")),
                EncryptionAuth::VerifiedByYou => {
                    ("lock", 0x1e8e3e, t!("reader-tuta-sender-verified-by-you"))
                }
                EncryptionAuth::Failed => ("warning", c.danger, t!("reader-tuta-sender-failed")),
                EncryptionAuth::Downgraded => {
                    ("warning", c.warning, t!("reader-tuta-sender-downgraded"))
                }
                EncryptionAuth::NotProven => return None,
            })
        });
        if let Some((icon, color, said)) = said {
            panel_rows.push(
                row(
                    "sender:",
                    div()
                        .id("tuta-sender-check")
                        .debug_selector(|| "tuta-sender-check".into())
                        .flex()
                        .items_center()
                        .gap_1()
                        .child(icon_el(icon, 13., color))
                        .child(div().min_w_0().text_color(rgb(c.text)).child(said))
                        .into_any_element(),
                )
                .into_any_element(),
            );
        }
        match info.and_then(|i| i.result.as_ref()) {
            None => panel_rows.push(
                row(
                    "",
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_color(rgb(c.muted))
                        .child(spinner(13., c.muted))
                        .child(t!("reader-checking-the-sender"))
                        .into_any_element(),
                )
                .into_any_element(),
            ),
            Some(Err(e)) => panel_rows.push(
                row(
                    "",
                    div()
                        .text_color(rgb(c.muted))
                        .child(e.clone())
                        .into_any_element(),
                )
                .into_any_element(),
            ),
            Some(Ok(original)) => {
                let d = &original.details;
                if let Some(domain) = &d.mailed_by {
                    panel_rows.push(
                        row("mailed-by:", text(links::shown_domain(domain))).into_any_element(),
                    );
                }
                if !d.signed_by.is_empty() {
                    let signers: Vec<String> =
                        d.signed_by.iter().map(|d| links::shown_domain(d)).collect();
                    panel_rows.push(row("signed-by:", text(signers.join(", "))).into_any_element());
                }
                let (icon, color) = match d.security {
                    Security::EndToEnd | Security::Tls => ("lock", 0x1e8e3e),
                    Security::Plain => ("warning", c.danger),
                    Security::Undecrypted | Security::Unknown => ("info", c.muted),
                };
                panel_rows.push(
                    row(
                        "security:",
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .child(icon_el(icon, 13., color))
                            .child(
                                div()
                                    .min_w_0()
                                    .text_color(rgb(c.text))
                                    .child(d.security.label()),
                            )
                            .into_any_element(),
                    )
                    .into_any_element(),
                );
                if let Some(signature) = &d.signature {
                    let (icon, color) = if d.signature_good {
                        ("lock", 0x1e8e3e)
                    } else {
                        ("warning", c.danger)
                    };
                    panel_rows.push(
                        row(
                            "signature:",
                            div()
                                .id("openpgp-signature")
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(icon_el(icon, 13., color))
                                .child(
                                    div()
                                        .min_w_0()
                                        .text_color(rgb(c.text))
                                        .child(signature.clone()),
                                )
                                .into_any_element(),
                        )
                        .into_any_element(),
                    );
                }
                if !d.signers.is_empty() {
                    panel_rows
                        .push(row("signers:", self.signer_list(&d.signers)).into_any_element());
                }
                // RFC 4141 §8: parts a server converted on the way.
                for (i, conversion) in d.conversions.iter().take(10).enumerate() {
                    let was = if conversion.previous.is_empty() {
                        t!("reader-converted-another-form").to_owned()
                    } else {
                        conversion.previous.clone()
                    };
                    let line = t!(
                        "reader-converted-by",
                        by = if conversion.by.is_empty() {
                            t!("reader-converted-a-server").to_owned()
                        } else {
                            conversion.by.clone()
                        },
                        date = conversion.date.clone(),
                        was = was,
                        now = conversion.now.clone(),
                        known = match (conversion.date.is_empty(), conversion.now.is_empty()) {
                            (false, false) => "both",
                            (false, true) => "date",
                            (true, false) => "now",
                            (true, true) => "neither",
                        }
                    );
                    panel_rows.push(
                        row(
                            "converted:",
                            div()
                                .id(SharedString::from(format!("conversion-{i}")))
                                .debug_selector(move || format!("conversion-{i}"))
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(icon_el("info", 13., c.muted))
                                .child(div().min_w_0().text_color(rgb(c.text)).child(line))
                                .into_any_element(),
                        )
                        .into_any_element(),
                    );
                }
                // RFC 9219: the JMAP server's own check of the S/MIME
                // signature, where it checks them.
                if !m.smime_status().is_empty() {
                    let mut lines = m.smime_status().lines();
                    let status = lines.next().unwrap_or_default().trim();
                    let problems: Vec<&str> = lines.collect();
                    let good = status.ends_with("/verified");
                    let (icon, color) = if good {
                        ("lock", 0x1e8e3e)
                    } else if status.ends_with("/failed") {
                        ("warning", c.danger)
                    } else {
                        ("info", c.muted)
                    };
                    let text = match status {
                        "signed/verified" | "encrypted+signed/verified" => {
                            t!("reader-the-server-verified-the-signature")
                        }
                        "signed/failed" | "encrypted+signed/failed" => {
                            t!("reader-the-server-found-the-signature-isnt-valid")
                        }
                        "signed" => t!("reader-signed-the-server-hasnt-checked-it"),
                        _ => t!("reader-the-server-couldnt-check-the-signature"),
                    };
                    let mut text = if problems.is_empty() {
                        text.to_owned()
                    } else {
                        format!("{text} {}", problems.join("; "))
                    };
                    // RFC 9219 §4.1: what it said when the message arrived,
                    // where that differs, and when it last checked.
                    let (at_delivery, checked) = m.smime_at_delivery();
                    if !at_delivery.is_empty() && at_delivery != status {
                        let then = if at_delivery.ends_with("/verified") {
                            t!("reader-smime-state-verified")
                        } else if at_delivery.ends_with("/failed") {
                            t!("reader-smime-state-not-valid")
                        } else {
                            t!("reader-smime-state-not-checked")
                        };
                        text.push(' ');
                        text.push_str(&t!("reader-smime-when-it-arrived", status = then));
                    }
                    if let Some(at) =
                        chrono::DateTime::from_timestamp(checked, 0).filter(|_| checked > 0)
                    {
                        let date = at
                            .with_timezone(&chrono::Local)
                            .local(t!("dates-month-day-time"));
                        text.push(' ');
                        text.push_str(&t!("reader-smime-checked-at", date = date));
                    }
                    panel_rows.push(
                        row(
                            t!("reader-server-check"),
                            div()
                                .id("smime-server-status")
                                .debug_selector(|| "smime-server-status".into())
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(icon_el(icon, 13., color))
                                .child(div().min_w_0().text_color(rgb(c.text)).child(text))
                                .into_any_element(),
                        )
                        .into_any_element(),
                    );
                }
                // RFC 5280 §6.3, RFC 6960: what Check sender found of the
                // BIMI: what Check sender found of the sender's logo.
                if let Some((line, good)) = &d.brand {
                    let (icon, color) = if *good {
                        ("check", 0x1e8e3e)
                    } else {
                        ("info", c.muted)
                    };
                    panel_rows.push(
                        row(
                            "brand:",
                            div()
                                .id("bimi-brand")
                                .debug_selector(|| "bimi-brand".into())
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(icon_el(icon, 13., color))
                                .child(div().min_w_0().text_color(rgb(c.text)).child(line.clone()))
                                .into_any_element(),
                        )
                        .into_any_element(),
                    );
                }
                // S/MIME signers' revocation.
                if let Some((line, good)) = &d.revocation {
                    let (icon, color) = if *good {
                        ("lock", 0x1e8e3e)
                    } else {
                        ("warning", c.danger)
                    };
                    panel_rows.push(
                        row(
                            "revocation:",
                            div()
                                .id("smime-revocation")
                                .debug_selector(|| "smime-revocation".into())
                                .flex()
                                .items_center()
                                .gap_1()
                                .child(icon_el(icon, 13., color))
                                .child(div().min_w_0().text_color(rgb(c.text)).child(line.clone()))
                                .into_any_element(),
                        )
                        .into_any_element(),
                    );
                }
                let checks: Vec<(&str, &Option<String>)> =
                    vec![("SPF", &d.spf), ("DKIM", &d.dkim), ("DMARC", &d.dmarc)];
                if !d.checked {
                    let checking = self.sender_checking.as_deref() == Some(m.id.as_str());
                    panel_rows.push(
                        row(
                            "verified:",
                            if checking {
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .text_color(rgb(c.muted))
                                    .child(spinner(13., c.muted))
                                    .child(t!("reader-checking-the-sender"))
                                    .into_any_element()
                            } else {
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        self.button(
                                            "check-sender",
                                            t!("reader-check-sender"),
                                            "",
                                            Action::CheckSender,
                                            false,
                                            cx,
                                        )
                                        .when(!self.mobile.on, |d| {
                                            d.h(px(24.)).text_size(c.ts(11.5))
                                        })
                                        .border_1()
                                        .border_color(rgb(c.border)),
                                    )
                                    .child(
                                        // Wraps within the panel rather than
                                        // widening it (a phone's width).
                                        div()
                                            .w_full()
                                            .min_w_0()
                                            .text_color(rgb(c.muted))
                                            .child(t!("reader-looks-up-spf-dkim-and-dmarc")),
                                    )
                                    .into_any_element()
                            },
                        )
                        .into_any_element(),
                    );
                } else if !checks.iter().any(|(_, v)| v.is_some()) {
                    panel_rows.push(
                        row(
                            "verified:",
                            text(t!("reader-couldnt-check-the-sender-no-dns").into()),
                        )
                        .into_any_element(),
                    );
                }
                if checks.iter().any(|(_, v)| v.is_some()) {
                    panel_rows.push(
                        row(
                            "verified:",
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_1()
                                .children(
                                    checks
                                        .into_iter()
                                        .filter_map(|(name, v)| v.as_ref().map(|v| (name, v)))
                                        .map(|(name, v)| verdict_chip(name, v, c)),
                                )
                                .into_any_element(),
                        )
                        .into_any_element(),
                    );
                }
            }
        }
        panel = panel.children(panel_rows);
        panel
            .child(
                div()
                    .mt_2()
                    .pt_3()
                    .border_t_1()
                    .border_color(rgb(c.border))
                    .flex()
                    .justify_end()
                    .child(
                        self.button(
                            "show-original",
                            t!("reader-show-raw"),
                            "code",
                            Action::ShowOriginal,
                            false,
                            cx,
                        )
                        .h(px(30.))
                        .text_size(c.ts(12.))
                        .border_1()
                        .border_color(rgb(c.border)),
                    ),
            )
            .map(|panel| {
                if self
                    .details_at
                    .is_some_and(|t| t.elapsed() < Duration::from_millis(160))
                {
                    panel
                        .with_animation(
                            ("details-in", self.details_anim),
                            Animation::new(Duration::from_millis(160))
                                .with_easing(|t| 1. - (1. - t).powi(3)),
                            |d, t| d.opacity(t),
                        )
                        .into_any_element()
                } else {
                    panel.into_any_element()
                }
            })
    }

    /// One row above the body: the email's light or dark colors on the
    /// left; formatted or plain text, and remote images, on the right. It
    /// never wraps: the reader is at least as wide as the row, and a narrow
    /// window's full-width reader shows icons instead of labels.
    fn rendering_controls(
        &self,
        m: &Mail,
        options: ReadingOptions,
        narrow: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let showing_html = options.html && m.html.is_some();
        let dark = self.email_dark(options);
        // A phone's controls are a touch target tall, their icons larger.
        let (bar_h, seg_h, seg_w, icon) = if self.mobile.on {
            let t = super::mobile::TOUCH;
            (t, t - 6., t - 6., 18.)
        } else {
            (32., 26., 30., 13.)
        };
        let segment = |id: &'static str,
                       label: &'static str,
                       tip: &'static str,
                       icon_name: &'static str,
                       on: bool,
                       action: Action| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .role(Role::RadioButton)
                .aria_label(tip)
                .aria_selected(on)
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .h(px(seg_h))
                .when(label.is_empty() || narrow, |d| {
                    d.w(px(seg_w)).justify_center()
                })
                .when(!label.is_empty() && !narrow, |d| d.px(px(10.)))
                .flex_shrink_0()
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(radius_sm()))
                .text_size(c.ts(12.))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .when(on, |d| {
                    d.bg(rgb(c.raised)).text_color(rgb(c.text)).shadow_sm()
                })
                .when(!on, |d| {
                    d.text_color(rgb(c.muted))
                        .hover(move |s| s.text_color(rgb(c.text)))
                })
                .child(icon_el(icon_name, icon, if on { c.text } else { c.muted }))
                .when(!label.is_empty() && !narrow, |d| d.child(label))
                .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
                .on_click(cx.listener(move |this, _, w, cx| {
                    if !on {
                        this.handle(action.clone(), w, cx)
                    }
                }))
        };
        let group = |id: &'static str| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .role(Role::RadioGroup)
                .h(px(bar_h))
                .px(px(2.))
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(2.))
                .rounded(px(radius_md()))
                .border_1()
                .border_color(rgb(c.border))
        };
        let mut row = div()
            .id("email-rendering-controls")
            .debug_selector(|| "email-rendering-controls".into())
            .flex()
            .items_center()
            .gap_2()
            .mb_5()
            .child(
                group("toggle-email-theme")
                    .child(segment(
                        "email-light",
                        "",
                        t!("reader-light-email"),
                        "sun",
                        !dark,
                        Action::ToggleEmailTheme,
                    ))
                    .child(segment(
                        "email-dark",
                        "",
                        t!("reader-dark-email"),
                        "moon",
                        dark,
                        Action::ToggleEmailTheme,
                    )),
            )
            .child(div().flex_1());
        if m.html.is_some() {
            row = row.child(
                group("toggle-email-html")
                    .child(segment(
                        "show-formatted",
                        t!("reader-formatted"),
                        t!("reader-show-the-senders-formatting"),
                        "formatted",
                        showing_html,
                        Action::ShowHtml(true),
                    ))
                    .child(segment(
                        "show-plain",
                        t!("reader-plain-text"),
                        t!("reader-show-the-plain-text-version"),
                        "text",
                        !showing_html,
                        Action::ShowHtml(false),
                    )),
            );
        }
        if showing_html {
            let allowed = !options.block_remote;
            // The open-tracking pixels not loaded, quietly: a shield and
            // how many, the services by name in its tooltip.
            let trackers = self.html_view.read(cx).blocked_trackers();
            if trackers.count > 0 {
                let tip = SharedString::from(trackers_blocked_text(trackers));
                row = row.child(
                    div()
                        .id("email-trackers-blocked")
                        .debug_selector(|| "email-trackers-blocked".into())
                        .role(Role::Status)
                        .aria_label(tip.clone())
                        .h(px(bar_h))
                        .flex_shrink_0()
                        .px(px(6.))
                        .flex()
                        .items_center()
                        .gap(px(4.))
                        .text_size(c.ts(12.))
                        .text_color(rgb(c.muted))
                        .child(icon_el("shield", icon, c.muted))
                        .child(fmt_count(trackers.count))
                        .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx)),
                );
            }
            row = row.child(
                div()
                    .id("toggle-email-remote")
                    .debug_selector(|| "toggle-email-remote".into())
                    .role(Role::Switch)
                    .aria_label(t!("reader-remote-images"))
                    .aria_toggled(if allowed {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .h(px(bar_h))
                    .flex_shrink_0()
                    .pl(px(10.))
                    .pr(px(6.))
                    .flex()
                    .items_center()
                    .gap_2()
                    .rounded(px(radius_md()))
                    .border_1()
                    .border_color(rgb(c.border))
                    .cursor_pointer()
                    .text_size(c.ts(12.))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(rgb(c.text))
                    .hover(move |s| s.bg(rgb(c.raised)))
                    .tooltip(move |w, cx| {
                        Tooltip::new(if allowed {
                            t!("reader-remote-images-and-styles-load-from")
                        } else {
                            t!("reader-remote-images-are-blocked-so-senders")
                        })
                        .build(w, cx)
                    })
                    .child(icon_el(
                        if allowed { "image" } else { "image-off" },
                        icon + 1.,
                        if allowed { c.accent } else { c.muted },
                    ))
                    .when(!narrow, |d| d.child(t!("reader-remote-images")))
                    .child(switch_track(
                        allowed,
                        (28., 16.),
                        self.switch_slide("toggle-email-remote"),
                        c,
                    ))
                    .on_click(
                        cx.listener(|this, _, w, cx| this.handle(Action::ToggleRemote, w, cx)),
                    ),
            );
            // Whose mail loads it from now on: this sender's, or their
            // domain's (Settings → Reading lists them).
            if crate::manage::reading::sender_entries(&m.from).is_some() {
                let tip = t!("reader-remote-content-for-this-sender");
                row = row.child(
                    div()
                        .id("remote-senders")
                        .debug_selector(|| "remote-senders".into())
                        .role(Role::Button)
                        .aria_label(tip)
                        .h(px(bar_h))
                        .w(px(seg_w))
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius_md()))
                        .border_1()
                        .border_color(rgb(c.border))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.raised)))
                        .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
                        .child(icon_el("chevron-down", icon, c.muted))
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.handle(Action::RemoteSendersMenu, w, cx)
                        })),
                );
            }
        }
        row.into_any_element()
    }

    /// How wide `rendering_controls` is with its labels, from the widths of
    /// its words and the sizes of its controls (both larger on a phone).
    fn rendering_controls_width(
        &self,
        m: &Mail,
        options: ReadingOptions,
        window: &Window,
        cx: &App,
    ) -> f32 {
        let c = self.colors();
        let (seg_w, icon) = if self.mobile.on {
            (super::mobile::TOUCH - 6., 18.)
        } else {
            (30., 13.)
        };
        let label = |text: &str| super::text_width(window, text, c.ts(12.), FontWeight::MEDIUM);
        // A group's border (1 each side) and padding (2 each side).
        let group = 2. + 4.;
        // The light and dark switch, then the space before the rest.
        let mut width = group + 2. * seg_w + 2.;
        let labelled = |text: &str| 10. + icon + 6. + label(text) + 10.;
        if m.html.is_some() {
            width += 8.
                + 8.
                + group
                + labelled(t!("reader-formatted"))
                + 2.
                + labelled(t!("reader-plain-text"));
        }
        if options.html && m.html.is_some() {
            width +=
                8. + 2. + 10. + icon + 1. + 8. + label(t!("reader-remote-images")) + 8. + 28. + 6.;
            // The trackers not loaded: a shield and a count.
            let trackers = self.html_view.read(cx).blocked_trackers().count;
            if trackers > 0 {
                width += 8. + 6. + icon + 4. + label(&fmt_count(trackers)) + 6.;
            }
            // The menu of whose remote content loads.
            if crate::manage::reading::sender_entries(&m.from).is_some() {
                width += 8. + seg_w;
            }
        }
        // A pixel more, so rounding never pushes the row past its column.
        width + 1.
    }

    /// Quiet links at the very bottom of a message to its headers, HTML
    /// and whole source.
    fn source_links(&self, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let mut row = div()
            .id("message-source-links")
            .debug_selector(|| "message-source-links".into())
            .mt_6()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .text_size(c.ts(12.))
            .text_color(rgb(c.muted));
        for (i, view) in SourceView::ALL.into_iter().enumerate() {
            if i > 0 {
                row = row.child("·");
            }
            let label = match view {
                SourceView::Headers => t!("reader-view-headers"),
                SourceView::Html => t!("reader-view-html"),
                SourceView::Original => t!("reader-view-raw"),
            };
            row = row.child(self.link(
                &format!("view-source-{}", view.label().to_lowercase()),
                label,
                Action::ShowSource(view),
                cx,
            ));
        }
        div().child(row)
    }

    pub(super) fn original_modal(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let info = self
            .details
            .as_ref()
            .filter(|d| Some(&d.id) == self.selected.as_ref());
        let body: AnyElement = match info.and_then(|i| i.result.as_ref()) {
            None => div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .child(spinner(24., c.muted))
                .into_any_element(),
            Some(Err(e)) => div()
                .flex_1()
                .min_w_0()
                .p_5()
                .text_size(c.ts(13.))
                .text_color(rgb(c.danger))
                .child(e.clone())
                .into_any_element(),
            Some(Ok(original)) => {
                let d = &original.details;
                let fact = |label: &'static str, value: String| {
                    div()
                        .flex()
                        .gap_3()
                        .min_w_0()
                        .child(
                            div()
                                .w(px(if self.mobile.on { 86. } else { 110. }))
                                .flex_shrink_0()
                                .text_color(rgb(c.muted))
                                .child(label),
                        )
                        .child(div().flex_1().min_w_0().truncate().child(value))
                };
                let checked = d.checked;
                let verdict = |v: &Option<String>, domain: Option<&String>| match (v, domain) {
                    (Some(v), _) if v == crate::sync::auth::UNVERIFIABLE => {
                        t!("reader-couldnt-verify-the-signing-key-may").into()
                    }
                    (Some(v), Some(d)) => {
                        t!(
                            "reader-with-domain",
                            to_uppercase = v.to_uppercase(),
                            d = links::shown_domain(d)
                        )
                    }
                    (Some(v), None) => v.to_uppercase(),
                    (None, _) if !checked => t!("reader-not-checked-use-check-sender-in").into(),
                    (None, _) => t!("reader-not-recorded").into(),
                };
                let view = self.source_view;
                let shown = original.view(view);
                let lines = shown.map(|(_, l)| l.clone()).unwrap_or_default();
                let mono = c;
                let phone = self.mobile.on;
                // Switches between the message's headers, HTML and source.
                let mut tabs = div()
                    .flex()
                    .gap_1()
                    .ml_auto()
                    // A phone gives the tabs a row of their own, split evenly.
                    .when(self.mobile.on, |d| d.w_full().ml_0());
                for v in SourceView::ALL {
                    let on = v == view;
                    tabs = tabs.child(
                        div()
                            .id(SharedString::from(format!(
                                "source-tab-{}",
                                v.label().to_lowercase()
                            )))
                            .debug_selector(move || {
                                format!("source-tab-{}", v.label().to_lowercase())
                            })
                            .px_2()
                            .h(px(if self.mobile.on {
                                super::mobile::TOUCH
                            } else {
                                30.
                            }))
                            .when(self.mobile.on, |d| d.flex_1().justify_center())
                            .flex()
                            .items_center()
                            .rounded(px(radius_sm()))
                            .cursor_pointer()
                            .text_size(c.ts(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(rgb(if on { c.text } else { c.muted }))
                            .when(on, |d| d.bg(rgb(c.soft)))
                            .hover(move |s| s.bg(rgb(c.soft)))
                            .child(v.label())
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.handle(Action::ShowSource(v), w, cx)
                            })),
                    );
                }
                div()
                    .id("original-body")
                    .debug_selector(|| "original-body".into())
                    .flex_1()
                    .min_h_0()
                    // Never wider than the dialog, however long a line is.
                    .min_w_0()
                    .w_full()
                    .max_w_full()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex_shrink_0()
                            .id("original-facts")
                            .debug_selector(|| "original-facts".into())
                            .w_full()
                            .min_w_0()
                            .px(px(if self.mobile.on {
                                super::mobile::GUTTER
                            } else {
                                20.
                            }))
                            .py_4()
                            .flex()
                            .flex_col()
                            .gap(px(5.))
                            .text_size(px(if self.mobile.on { 14. } else { 12. }))
                            .border_b_1()
                            .border_color(rgb(c.border))
                            .child(fact(t!("reader-message-id"), d.message_id.clone()))
                            .child(fact(t!("reader-created-at"), d.date.clone()))
                            .child(fact(t!("reader-from-2"), d.from.clone()))
                            .when(!d.sender.is_empty(), |e| {
                                e.child(fact(t!("reader-sent-by"), d.sender.clone()))
                            })
                            .child(fact(t!("reader-to"), d.to.clone()))
                            .child(fact(t!("reader-subject"), d.subject.clone()))
                            .child(fact("SPF", verdict(&d.spf, d.mailed_by.as_ref())))
                            .child(fact("DKIM", verdict(&d.dkim, d.signed_by.first())))
                            .child(fact(
                                "DMARC",
                                match &d.dmarc_policy {
                                    Some(p) if p != "none" => t!(
                                        "reader-domain-asks-to-failures",
                                        verdict = verdict(&d.dmarc, None),
                                        p = p
                                    ),
                                    _ => verdict(&d.dmarc, None),
                                },
                            ))
                            .when_some(d.arc.clone(), |e, arc| e.child(fact("ARC", arc)))
                            .when(d.partly_signed, |e| {
                                e.child(fact(
                                    t!("reader-note"),
                                    t!("reader-only-the-start-of-the-message").into(),
                                ))
                            })
                            .child(fact(t!("reader-security"), d.security.label().into()))
                            .child(
                                div()
                                    .mt_2()
                                    .flex()
                                    .flex_wrap()
                                    .gap_2()
                                    .child(
                                        self.button(
                                            "copy-original",
                                            t!("reader-copy-to-clipboard"),
                                            "copy",
                                            Action::CopyOriginal,
                                            false,
                                            cx,
                                        )
                                        .when(!self.mobile.on, |d| {
                                            d.h(px(30.)).text_size(c.ts(12.))
                                        })
                                        .border_1()
                                        .border_color(rgb(c.border)),
                                    )
                                    .child(
                                        self.button(
                                            "save-original",
                                            t!("reader-download-raw"),
                                            "download",
                                            Action::SaveOriginal,
                                            false,
                                            cx,
                                        )
                                        .when(!self.mobile.on, |d| {
                                            d.h(px(30.)).text_size(c.ts(12.))
                                        })
                                        .border_1()
                                        .border_color(rgb(c.border)),
                                    )
                                    .child(tabs),
                            ),
                    )
                    .when(shown.is_none(), |d| {
                        d.child(
                            div()
                                .p_5()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(t!("reader-this-message-has-no-html-part")),
                        )
                    })
                    .when(shown.is_some(), |d| {
                        d.child(
                            div()
                                .id("original-source")
                                .debug_selector(|| "original-source".into())
                                .flex_1()
                                .min_h_0()
                                .min_w_0()
                                // The list measures its lines; laid over this
                                // area, it can't widen the dialog to fit them.
                                .relative()
                                .bg(rgb(c.bg))
                                .child(
                                    uniform_list(
                                        "original-lines",
                                        lines.len(),
                                        move |range, _, _| {
                                            range
                                                .map(|i| {
                                                    div()
                                                        .h(px(17.))
                                                        .px_5()
                                                        .whitespace_nowrap()
                                                        .overflow_hidden()
                                                        // Phones resolve no monospace
                                                        // family; GPUI panics on a
                                                        // font it can't find. A theme's
                                                        // is used only when installed.
                                                        .when_some(
                                                            theme::mono_font().or_else(|| {
                                                                (!phone).then(|| "Menlo".into())
                                                            }),
                                                            |d, f| d.font_family(f),
                                                        )
                                                        .text_size(c.ts(11.5))
                                                        .text_color(rgb(mono.text))
                                                        .child(lines[i].clone())
                                                })
                                                .collect()
                                        },
                                    )
                                    .track_scroll(&self.original_scroll)
                                    // A phone pans long lines sideways rather
                                    // than cutting them off.
                                    .when(self.mobile.on, |list| {
                                        list.with_horizontal_sizing_behavior(
                                            ListHorizontalSizingBehavior::Unconstrained,
                                        )
                                    })
                                    .absolute()
                                    .inset_0()
                                    .py_3(),
                                ),
                        )
                    })
                    .into_any_element()
            }
        };
        div()
            .id("original-message")
            .debug_selector(|| "original-message".into())
            .flex_1()
            .min_h_0()
            .flex()
            .flex_col()
            .child(body)
            .into_any_element()
    }
}

impl MailApp {
    /// The replies the reply model suggests (Settings → Local AI) as chips
    /// under a message, each starting a reply with it written in. None for
    /// mail one doesn't answer (drafts, one's own sent mail) or when there
    /// is nothing to suggest.
    pub(super) fn smart_reply_chips(&self, m: &Mail, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let c = self.colors();
        if matches!(m.folder, Folder::Drafts | Folder::Sent) {
            return None;
        }
        let smart = self.smart_replies_for(m, cx);
        if smart.replies.is_empty() {
            return None;
        }
        Some(
            div()
                .id("smart-replies")
                .role(Role::Group)
                .aria_label(t!("reader-suggested-replies"))
                .debug_selector(|| "smart-replies".into())
                .mt_3()
                .flex()
                .flex_wrap()
                .gap_2()
                .children(smart.replies.iter().enumerate().map(|(i, s)| {
                    let intent = s.intent.to_owned();
                    let menu = intent.clone();
                    let selector = format!("smart-reply-{i}");
                    div()
                        .id(SharedString::from(selector.clone()))
                        .debug_selector(move || selector)
                        .flex()
                        .items_center()
                        .gap(px(5.))
                        .px(px(12.))
                        .py(px(5.))
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(c.soft))
                        .bg(rgb(c.soft))
                        .text_size(c.ts(12.5))
                        .cursor_pointer()
                        .hover(move |d| d.bg(rgb(c.surface)))
                        .max_w_full()
                        .child(icon_el("sparkle", 12., c.accent))
                        .child(div().min_w_0().truncate().child(s.text.to_owned()))
                        .tooltip(|w, cx| {
                            Tooltip::new(t!("reader-suggested-by-local-ai-right-click"))
                                .build(w, cx)
                        })
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.handle(Action::SmartReply(intent.clone()), w, cx)
                        }))
                        .on_mouse_down(
                            MouseButton::Right,
                            cx.listener(move |this, _: &MouseDownEvent, w, cx| {
                                cx.stop_propagation();
                                this.handle(Action::SmartReplyMenu(menu.clone()), w, cx)
                            }),
                        )
                })),
        )
    }
}

/// A pass/fail chip for an authentication result.
fn verdict_chip(name: &str, verdict: &str, c: Colors) -> AnyElement {
    let (fg, bg) = match verdict {
        "pass" => (0x1e8e3e, 0x1e8e3e),
        "fail" | "softfail" | "permerror" => (c.danger, c.danger),
        _ => (c.muted, c.muted),
    };
    div()
        .px(px(7.))
        .py(px(1.))
        .rounded_full()
        .text_size(c.ts(10.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(fg))
        .bg(rgba((bg << 8) | 0x1f))
        .child(if verdict == crate::sync::auth::UNVERIFIABLE {
            t!("reader-couldnt-verify-key-may-have-changed", name = name)
        } else {
            format!("{name} {verdict}")
        })
        .into_any_element()
}

impl MailApp {
    /// The open message's conversation in the loaded list, oldest first,
    /// including the message itself. The server's thread ids decide where
    /// both messages have one (Gmail's X-GM-THRID, OBJECTID's THREADID, or
    /// IMAP THREAD within a mailbox); otherwise messages join by
    /// References, or by subject when at least one is a reply (so
    /// newsletters that reuse a subject stay apart).
    pub(super) fn thread(&self, m: &Mail) -> Rc<Vec<usize>> {
        if let Some((id, revision, rows)) = &*self.thread_cache.borrow()
            && id == &m.id
            && *revision == self.list_revision
        {
            return rows.clone();
        }
        let rows = self.listed_conversation(m);
        let rows = Rc::new(rows);
        *self.thread_cache.borrow_mut() = Some((m.id.clone(), self.list_revision, rows.clone()));
        rows
    }

    /// The open message's conversation as a tree of who replied to whom
    /// (`thread::reply_tree`), worked out once per message and list.
    pub(super) fn thread_tree(&self, m: &Mail) -> Rc<Vec<super::thread::TreeRow>> {
        if let Some((id, revision, tree)) = &*self.tree_cache.borrow()
            && id == &m.id
            && *revision == self.list_revision
        {
            return tree.clone();
        }
        let rows = self.thread(m);
        let tree = Rc::new(crate::manage::conversation::reply_tree_of(
            self.messages.entries(),
            &rows,
        ));
        *self.tree_cache.borrow_mut() = Some((m.id.clone(), self.list_revision, tree.clone()));
        tree
    }

    /// Cards for the conversation's other messages, before or after `m`.
    /// A long history folds its middle behind a "more" row. As a tree
    /// (Settings → Reading), the whole conversation is listed above `m`,
    /// each reply indented under what it answers, `m` marked.
    fn thread_cards(&self, m: &Mail, before: bool, cx: &Context<Self>) -> Vec<AnyElement> {
        let c = self.colors();
        let rows = self.thread(m);
        if rows.len() < 2 || (self.thread_tree && !before) {
            return vec![];
        }
        let position = rows
            .iter()
            .position(|&i| self.messages.id(i) == m.id)
            .unwrap_or(rows.len());
        let side: Vec<usize> = if before {
            rows[..position.min(rows.len())].to_vec()
        } else {
            rows.get(position + 1..)
                .map(<[usize]>::to_vec)
                .unwrap_or_default()
        };
        let mut out = vec![];
        if before {
            let tree = self.thread_tree;
            out.push(
                div()
                    .id("thread-label")
                    .debug_selector(|| "thread-label".into())
                    .mb_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(11.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(c.muted))
                    .child(icon_el("thread", 13., c.muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(t!("reader-conversation-messages", count = rows.len())),
                    )
                    .child(
                        div()
                            .id("thread-tree-toggle")
                            .debug_selector(|| "thread-tree-toggle".into())
                            .flex_shrink_0()
                            .h(px(if c.touch { 30. } else { 22. }))
                            .px_2()
                            .flex()
                            .items_center()
                            .gap_1()
                            .rounded(px(radius_sm()))
                            .cursor_pointer()
                            .font_weight(FontWeight::MEDIUM)
                            .hover(move |s| s.bg(rgb(c.raised)).text_color(rgb(c.text)))
                            .child(icon_el(
                                if tree { "list" } else { "list-tree" },
                                13.,
                                c.muted,
                            ))
                            .child(if tree {
                                t!("reader-thread-show-by-date")
                            } else {
                                t!("reader-thread-show-as-tree")
                            })
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.handle(Action::SetThreadTree(!tree), w, cx)
                            })),
                    )
                    .into_any_element(),
            );
        }
        let own: Vec<String> = self.accounts.iter().map(|a| a.email.clone()).collect();
        // A message's card; `reading` for the open message in the tree.
        let card = |index: usize, reading: bool| {
            // A conversation's rows are held while it's read.
            let Some(x) = self.messages.row(index) else {
                return div().id(("thread-missing", index));
            };
            let id = x.id.clone();
            let to = super::thread::short_names(&self.unreversed(x, &x.to), &own);
            div()
                .id(SharedString::from(format!("thread-{}", x.id)))
                .debug_selector(move || {
                    if reading {
                        "thread-current".into()
                    } else {
                        "thread-card".into()
                    }
                })
                .flex_1()
                .min_w_0()
                .mb_2()
                .px_3()
                .py(px(9.))
                .flex()
                .items_center()
                .gap_3()
                .rounded(px(radius_md()))
                .border_1()
                .when(reading, |d| d.border_color(rgb(c.accent)).bg(rgb(c.soft)))
                .when(!reading, |d| {
                    d.border_color(rgb(c.border))
                        .bg(rgb(c.bg))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.raised)))
                })
                .child(sender_picture(
                    &x.initials(),
                    self.sender_mark(x, cx),
                    28.,
                    person_index(&x.from),
                    c,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .min_w_0()
                                .child(
                                    div()
                                        // A long name ends in an ellipsis,
                                        // leaving the date its room.
                                        .min_w_0()
                                        .max_w(relative(0.75))
                                        .truncate()
                                        .text_size(c.ts(13.))
                                        .font_weight(if x.unread {
                                            FontWeight::BOLD
                                        } else {
                                            FontWeight::SEMIBOLD
                                        })
                                        .child(x.sender.clone()),
                                )
                                .when(!to.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .text_size(c.ts(11.))
                                            .text_color(rgb(c.muted))
                                            .child(t!("reader-to-2", to = to.join(", "))),
                                    )
                                }),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(if reading {
                                    t!("reader-thread-reading").to_owned()
                                } else {
                                    super::preview(&self.hide_codes(x, &x.snippet))
                                }),
                        ),
                )
                .children(self.sender_field_marks(x, 13.))
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(date_short(x.date)),
                )
                .when(!reading, |d| {
                    d.on_click(cx.listener(move |this, _, w, cx| {
                        this.handle(Action::Select(id.clone()), w, cx)
                    }))
                })
        };
        let more = |hidden: usize| {
            div()
                .id("thread-more")
                .debug_selector(|| "thread-more".into())
                .flex_1()
                .mb_2()
                .h(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius_md()))
                .border_1()
                .border_dashed()
                .border_color(rgb(c.border))
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.raised)).text_color(rgb(c.text)))
                .child(t!("reader-more-messages", hidden = hidden))
                .on_click(cx.listener(|this, _, w, cx| this.handle(Action::ExpandThread, w, cx)))
        };
        if self.thread_tree {
            let current = rows.get(position).copied().unwrap_or(usize::MAX);
            let tree = self.thread_tree(m);
            // Indented by depth, up to `MAX_INDENT` levels: deeper replies
            // line up at the deepest, the depth said in their branch mark.
            const MAX_INDENT: usize = 6;
            let step = if c.touch { 12. } else { 18. };
            let indented = |depth: usize, el: AnyElement| {
                let shown = depth.min(MAX_INDENT);
                div()
                    .flex()
                    .items_start()
                    .pl(px(shown.saturating_sub(1) as f32 * step))
                    .when(depth > 0, |d| {
                        d.child(
                            div()
                                .w(px(step))
                                .flex_shrink_0()
                                .pt(px(14.))
                                .flex()
                                .flex_col()
                                .items_center()
                                .child(icon_el("corner-down-right", 12., c.muted))
                                .when(depth > MAX_INDENT, |d| {
                                    d.child(
                                        div()
                                            .text_size(c.ts(9.))
                                            .text_color(rgb(c.muted))
                                            .child(depth.to_string()),
                                    )
                                }),
                        )
                    })
                    .child(el)
                    .into_any_element()
            };
            for item in super::thread::fold_tree(&tree, current, self.thread_open) {
                out.push(match item {
                    super::thread::TreeItem::Message(r) => indented(
                        r.depth,
                        card(r.index, r.index == current).into_any_element(),
                    ),
                    super::thread::TreeItem::More { hidden, depth } => {
                        indented(depth, more(hidden).into_any_element())
                    }
                });
            }
        } else if before && side.len() > 4 && !self.thread_open {
            out.push(div().flex().child(card(side[0], false)).into_any_element());
            let hidden = side.len() - 3;
            out.push(div().flex().child(more(hidden)).into_any_element());
            out.extend(
                side[side.len() - 2..]
                    .iter()
                    .map(|i| div().flex().child(card(*i, false)).into_any_element()),
            );
        } else {
            out.extend(
                side.iter()
                    .map(|i| div().flex().child(card(*i, false)).into_any_element()),
            );
        }
        if before {
            out.push(
                div()
                    .h(px(1.))
                    .bg(rgb(c.border))
                    .mt_2()
                    .mb_5()
                    .into_any_element(),
            );
        }
        out
    }

    /// "to Ana, Bo, me · cc Cy +2": who received the message, briefly.
    fn recipients_line(&self, m: &Mail) -> String {
        let own: Vec<String> = self.accounts.iter().map(|a| a.email.clone()).collect();
        let brief = |names: Vec<String>, keep: usize| {
            if names.len() > keep {
                format!("{} +{}", names[..keep].join(", "), names.len() - keep)
            } else {
                names.join(", ")
            }
        };
        let to = super::thread::short_names(&self.unreversed(m, &m.to), &own);
        let cc = super::thread::short_names(&self.unreversed(m, m.cc()), &own);
        match (to.is_empty(), cc.is_empty()) {
            (true, true) => t!("reader-to-undisclosed-recipients").to_string(),
            (true, false) => t!("reader-cc-only", cc = brief(cc, 2)),
            (false, true) => t!("reader-to-2", to = brief(to, 3)),
            (false, false) => t!("reader-to-cc", to = brief(to, 3), cc = brief(cc, 2)),
        }
    }

    /// The open HTML email with its quoted history hidden, if it has one.
    /// Worked out once per message.
    fn html_without_quotes(&self, m: &Mail, html: &str) -> Option<Rc<String>> {
        // The body can arrive after the message opens: key by its length too,
        // and by whether it is the translation.
        let key = format!(
            "{}:{}:{}",
            m.id,
            html.len(),
            self.translated_html(m).is_some()
        );
        if let Some((k, hidden)) = &*self.quote_cache.borrow()
            && k == &key
        {
            return hidden.clone();
        }
        let hidden = super::thread::hide_html_quotes(html).map(Rc::new);
        *self.quote_cache.borrow_mut() = Some((key, hidden.clone()));
        hidden
    }

    /// What the open plain body is shown with: the message, its quotes,
    /// links, alias, text (or translation) and hidden codes. Keys the
    /// plain body's caches.
    fn plain_key(&self, m: &Mail) -> String {
        let mask = self.mask_for(m);
        let codes = self.hidden_codes(m);
        let translated = self.translated_body(m);
        format!(
            "{}:{}:{}:{}:{}:{}:{}",
            m.id,
            self.quotes_open,
            self.clean_links,
            mask.as_ref().map_or("", |k| k.alias.as_str()),
            m.body.as_ref().map_or(0, String::len),
            translated.as_ref().map_or(0, |t| t.len() + 1),
            codes.join("\u{1}")
        )
    }

    /// The plain body as the reader's Markdown, without the quoted history
    /// unless it is open; and whether there is quoted history.
    pub(super) fn plain_body(&self, m: &Mail) -> (SharedString, bool) {
        let key = self.plain_key(m);
        if let Some((k, text, quoted)) = &*self.plain_cache.borrow()
            && k == &key
        {
            return (text.clone(), *quoted);
        }
        let mask = self.mask_for(m);
        let codes = self.hidden_codes(m);
        // Its translation, while shown.
        let translated = self.translated_body(m);
        let body = translated
            .map(|t| (*t).clone())
            .or_else(|| m.body.clone().into())
            .unwrap_or_else(|| t!("reader-this-message-has-no-text-body").into());
        let (written, quoted) = super::thread::split_quoted(&body);
        let shown = if self.quotes_open {
            body.as_str()
        } else {
            written
        };
        let shown = match &mask {
            Some(k) => k.apply(shown),
            None => shown.into(),
        };
        let shown: std::borrow::Cow<str> = if codes.is_empty() {
            shown
        } else {
            crate::manage::local_ai::otp::mask(&shown, &codes)
                .into_owned()
                .into()
        };
        let shown = if self.clean_links {
            crate::manage::tracking::clean_text(&shown)
                .into_owned()
                .into()
        } else {
            shown
        };
        let text = SharedString::from(plain_markdown(&shown));
        // A patch in it (`git send-email`'s, or hunks a review quotes),
        // read once with the text it's shown as.
        let patch = super::patch_view::prepare(&shown).map(Rc::new);
        *self.patch_cache.borrow_mut() = Some((key.clone(), patch));
        *self.plain_cache.borrow_mut() = Some((key, text.clone(), quoted.is_some()));
        (text, quoted.is_some())
    }

    /// The patch in the open plain body, as `plain_body` shows it, ready
    /// to draw; `None` when it has none.
    pub(super) fn plain_patch(&self, m: &Mail) -> Option<Rc<super::patch_view::PatchBody>> {
        let key = self.plain_key(m);
        let cached = |this: &Self| {
            this.patch_cache
                .borrow()
                .as_ref()
                .filter(|(k, _)| *k == key)
                .map(|(_, p)| p.clone())
        };
        if let Some(found) = cached(self) {
            return found;
        }
        self.plain_body(m);
        cached(self).flatten()
    }

    /// Plain text (as the reader's Markdown) drawn as the reader draws a
    /// plain email: selectable, its links opened as the email's own are.
    fn plain_text_view(
        &self,
        id: SharedString,
        markdown: SharedString,
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let view = gpui_component::text::TextView::markdown(id, markdown.clone())
            .selectable(true)
            // Its links open as the email's own do (warned of on a phone).
            .on_link_click({
                let app = cx.weak_entity();
                move |url, _, _, cx| {
                    let url = url.to_string();
                    let _ = app.update(cx, |this, cx| this.open_email_link(url, cx));
                }
            })
            // TextView fills its parent's height by default; in the
            // scrolling reader that is the visible area, so long mail was
            // cut off.
            .h_auto()
            .text_size(c.ts(14.))
            .line_height(relative(1.8))
            .into_any_element();
        copying_plain_text(markdown, view).into_any_element()
    }

    /// A plain email with a patch in it: its words as plain text, its
    /// diffs colored, each hunk with Quote in Reply and Copy.
    fn patch_body(
        &self,
        m: &Mail,
        patch: &super::patch_view::PatchBody,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let c = self.colors();
        let id = format!(
            "patch-{}-{}-{}",
            m.id,
            self.quotes_open,
            self.translated_body(m).is_some()
        );
        let prose = |block: usize, markdown: SharedString| {
            self.plain_text_view(SharedString::from(format!("{id}-{block}")), markdown, cx)
        };
        let hunk_tools = |hunk: usize| -> Option<AnyElement> {
            let tool =
                |name: &'static str, icon: &'static str, tip: &'static str, action: Action| {
                    div()
                        .id((name, hunk))
                        .debug_selector(move || format!("{name}-{hunk}"))
                        .flex_shrink_0()
                        .size(px(if c.touch { 30. } else { 18. }))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(radius_sm()))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.border)))
                        .child(icon_el(icon, 12., c.muted))
                        .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
                        .on_click(cx.listener(move |this, _, w, cx| {
                            cx.stop_propagation();
                            this.handle(action.clone(), w, cx)
                        }))
                };
            Some(
                div()
                    .flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .pr_1()
                    .child(tool(
                        "quote-hunk",
                        "message-square-quote",
                        t!("reader-quote-hunk"),
                        Action::QuoteHunk(hunk),
                    ))
                    .child(tool(
                        "copy-hunk",
                        "copy",
                        t!("reader-copy-hunk"),
                        Action::CopyHunk(hunk),
                    ))
                    .into_any_element(),
            )
        };
        let more = |left: usize| {
            div()
                .id("patch-more")
                .debug_selector(|| "patch-more".into())
                .mb_2()
                .h(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius_md()))
                .border_1()
                .border_dashed()
                .border_color(rgb(c.border))
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.raised)).text_color(rgb(c.text)))
                .child(t!("reader-patch-more-lines", count = left))
                .on_click(cx.listener(|this, _, w, cx| this.handle(Action::ExpandPatch, w, cx)))
                .into_any_element()
        };
        super::patch_view::draw(
            patch,
            &super::patch_view::Drawing {
                colors: c,
                mono: theme::mono_font().or_else(|| (!self.mobile.on).then(|| "Menlo".into())),
                id: id.clone(),
                open: self.patch_open,
                prose: &prose,
                hunk_tools: &hunk_tools,
                more: &more,
            },
        )
    }

    /// Answers the open message quoting just hunk `hunk` of its patch,
    /// with its file's header, to comment under it as reviews of patches
    /// do; a reply already open to it gets the quote where its writer
    /// writes.
    pub(super) fn quote_hunk(&mut self, hunk: usize, w: &mut Window, cx: &mut Context<Self>) {
        let Some(m) = self.selected_mail() else {
            return;
        };
        let Some(body) = self.plain_patch(&m) else {
            return;
        };
        if body.patch.hunks.get(hunk).is_none() {
            return;
        }
        let excerpt = super::compose::Excerpt {
            plain: body.patch.quote_plain(&body.text, hunk),
            markdown: body.patch.quote_markdown(&body.text, hunk),
        };
        self.reply_quoting(m, excerpt, None, w, cx);
    }

    /// The "•••" pill that shows or hides a reply's quoted history.
    fn quotes_toggle(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let open = self.quotes_open;
        div()
            .id("toggle-quotes")
            .debug_selector(|| "toggle-quotes".into())
            .mt_3()
            .h(px(24.))
            .px_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(radius_sm()))
            .bg(rgb(c.raised))
            .border_1()
            .border_color(rgb(c.border))
            .text_size(c.ts(11.))
            .text_color(rgb(c.muted))
            .cursor_pointer()
            .hover(move |s| s.text_color(rgb(c.text)))
            .child(div().font_weight(FontWeight::BOLD).child("•••"))
            .child(if open {
                t!("reader-hide-quoted-text")
            } else {
                t!("reader-show-quoted-text")
            })
            .on_click(cx.listener(|this, _, w, cx| this.handle(Action::ToggleQuotes, w, cx)))
            .into_any_element()
    }
}

impl MailApp {
    /// A message's labels, each removable and in its color; choosing one
    /// shows the mail that has it, right-clicking it offers its colors.
    fn label_chips(&self, m: &Mail, cx: &Context<Self>) -> Option<Stateful<Div>> {
        m.shown_labels().next()?;
        let c = self.colors();
        let mut row = div()
            .id("reader-labels")
            .debug_selector(|| "reader-labels".into())
            .flex()
            .flex_wrap()
            .gap_1();
        for (i, label) in m.shown_labels().enumerate() {
            let shown = self.shown_label(&m.account, label).into_owned();
            let name = label_colors::label_name(&shown).into_owned();
            let color = self.labels.color_of(&shown);
            let (bg, fg, dot) = self.chip_colors(color);
            let search = Action::SearchFor(search_term("label", &shown));
            let colors = Action::Labels(label_colors::LabelAction::ColorMenu(shown));
            let remove = Action::Apply(vec![m.id.clone()], Change::Label(label.to_string(), false));
            row = row.child(
                div()
                    .id(("reader-label", i))
                    .debug_selector(move || format!("reader-label-{i}"))
                    .max_w_full()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_1()
                    .pl_2()
                    .pr_1()
                    .h(px(22.))
                    .rounded_full()
                    .bg(rgb(if dot.is_some() { bg } else { c.soft }))
                    .text_size(c.ts(11.))
                    .text_color(rgb(if dot.is_some() { fg } else { c.accent }))
                    .cursor_pointer()
                    .child(icon_el("tag", 11., dot.unwrap_or(c.accent)))
                    .child(div().min_w_0().truncate().child(name.clone()))
                    .tooltip(move |w, cx| {
                        Tooltip::new(t!("reader-show-mail-labeled", shown = name)).build(w, cx)
                    })
                    .on_click(cx.listener(move |this, _, w, cx| this.handle(search.clone(), w, cx)))
                    .on_mouse_down(
                        MouseButton::Right,
                        cx.listener(move |this, _, w, cx| {
                            cx.stop_propagation();
                            this.handle(colors.clone(), w, cx)
                        }),
                    )
                    .child(
                        div()
                            .id(("reader-label-remove", i))
                            .size(px(16.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .hover(move |s| s.bg(rgb(c.border)))
                            .child(icon_el("close", 9., c.muted))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                cx.stop_propagation();
                                this.handle(remove.clone(), w, cx)
                            })),
                    ),
            );
        }
        Some(row)
    }
}
