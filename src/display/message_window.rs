//! An email in a window of its own, opened from the list or the reader.
//! It reads like the reader; replies open in compose windows.
//!
//! A phone has one window: there the message (an email file opened in
//! Picacho, say) covers the screen inside it, `embedded`, its bars the
//! phone's own (src/display-mobile/files.rs).
use super::*;

/// The root view of a message window.
pub(super) struct MessageWindow {
    mail: Mail,
    app: WeakEntity<MailApp>,
    /// The main window, where the app's composers are created.
    main: AnyWindowHandle,
    html: Entity<HtmlView>,
    colors: Colors,
    options: ReadingOptions,
    app_dark: bool,
    own: Vec<String>,
    loading: bool,
    quotes_open: bool,
    scroll: ScrollHandle,
    focus: FocusHandle,
    /// The link under the pointer, shown at the bottom left.
    hovered: Option<String>,
    /// The HTML as shown (quotes hidden, alias and codes masked), with what
    /// it was made from: made again on every frame, it was the whole body
    /// read and copied several times over for each move of the pointer.
    shown_html: Option<(u64, Rc<String>, bool)>,
    /// The plain text as shown (Markdown, quotes split off, codes hidden),
    /// made once for what it's shown with, as `shown_html`.
    shown_text: Option<(u64, SharedString, bool)>,
    /// The patch in the plain text as shown, ready to draw, made with
    /// `shown_text`.
    shown_patch: Option<Rc<super::patch_view::PatchBody>>,
    /// The patch is shown whole, not just its first lines.
    patch_open: bool,
    /// Shown inside the main window (a phone's), not in a window of its
    /// own: only the message is drawn, and replies, links and closing go
    /// through the app, in that window.
    embedded: bool,
    _links: Subscription,
    _reveals: Subscription,
}

impl MessageWindow {
    #[allow(clippy::too_many_arguments)]
    fn new(
        mail: Mail,
        app: WeakEntity<MailApp>,
        main: AnyWindowHandle,
        colors: Colors,
        options: ReadingOptions,
        app_dark: bool,
        own: Vec<String>,
        embedded: bool,
        cx: &mut Context<Self>,
    ) -> Self {
        let loading = mail.body.is_none() && mail.html.is_none();
        let html = cx.new(HtmlView::new);
        // A desktop window: links open at once, as the reader's do there.
        let links = cx.subscribe(&html, |this, _, link: &HtmlLink, cx| match link {
            HtmlLink::Hovered(url) => {
                this.hovered = url.clone();
                cx.notify();
            }
            // On a phone, as the reader's: after the link warning, with
            // email links written here.
            HtmlLink::Opened(url) if this.embedded => {
                let html = this.mail.html.clone();
                if let Some(app) = this.app.upgrade() {
                    app.update(cx, |app, cx| {
                        app.open_email_link_from(url.clone(), html.as_deref(), cx);
                        // A link to another message opens it in the reader,
                        // beneath: the file gives way to it.
                        if app
                            .pending_link
                            .as_deref()
                            .is_some_and(|l| l.starts_with("open:"))
                        {
                            app.mobile.mail_file = None;
                            cx.notify();
                        }
                    });
                }
            }
            HtmlLink::Opened(url) => {
                let url = if this.clean_links(cx) {
                    crate::manage::tracking::clean_url(url).unwrap_or_else(|| url.clone())
                } else {
                    url.clone()
                };
                if let Some(parsed) = crate::display::html::openable_url(&url) {
                    // A link with a known trick (a lookalike name, plain
                    // http…) gets the main window's warning, as the
                    // reader's does, unless its site is trusted there.
                    // So does one whose text names another site.
                    let html = this.mail.html.clone();
                    let says = html
                        .as_deref()
                        .is_some_and(|html| super::links::shown_elsewhere(html, &parsed).is_some());
                    // An email link writes a message in Picacho, as the
                    // main window's do (`open_email_link_from`), never
                    // handed to whatever the system opens `mailto:` with.
                    let mail = parsed.scheme() == "mailto";
                    if (mail || says || !super::links::link_dangers(&parsed).is_empty())
                        && let Some(app) = this.app.upgrade()
                    {
                        app.update(cx, |app, cx| {
                            app.open_email_link_from(url, html.as_deref(), cx)
                        });
                        let _ = this.main.update(cx, |_, w, _| w.activate_window());
                    } else {
                        cx.open_url(parsed.as_str());
                    }
                }
            }
        });
        // A `#` link's target, or what Tab focused.
        let reveals = cx.subscribe(&html, |this, _, reveal: &HtmlReveal, cx| {
            crate::display::html::scroll_to_reveal(&this.scroll, reveal);
            cx.notify();
        });
        Self {
            mail,
            app,
            main,
            html,
            colors,
            options,
            app_dark,
            own,
            loading,
            quotes_open: false,
            scroll: ScrollHandle::new(),
            focus: cx.focus_handle(),
            hovered: None,
            shown_html: None,
            shown_text: None,
            shown_patch: None,
            patch_open: false,
            embedded,
            _links: links,
            _reveals: reveals,
        }
    }

    /// Whether links lose their tracking, as set in the app's Settings.
    fn clean_links(&self, cx: &App) -> bool {
        self.app
            .upgrade()
            .is_none_or(|app| app.read(cx).clean_links)
    }

    /// What isn't loaded as a tracker, as in the app's reader.
    fn tracker_policy(&self, cx: &App) -> Arc<crate::manage::spy_pixels::TrackerPolicy> {
        self.app
            .upgrade()
            .map_or_else(crate::manage::spy_pixels::built_in, |app| {
                app.read(cx).tracker_policy()
            })
    }

    /// The message shown.
    pub(super) fn mail(&self) -> &Mail {
        &self.mail
    }

    /// Whether its remote images are blocked.
    pub(super) fn remote_blocked(&self) -> bool {
        self.options.block_remote
    }

    /// Loads its remote images, or blocks them again.
    pub(super) fn toggle_remote(&mut self, cx: &mut Context<Self>) {
        self.options.block_remote = !self.options.block_remote;
        self.html.update(cx, |v, cx| v.clear(cx));
        cx.notify();
    }

    fn reply(&self, mode: u8, cx: &mut Context<Self>) {
        let (app, mail) = (self.app.clone(), self.mail.clone());
        let _ = self.main.update(cx, move |_, w, cx| {
            let _ = app.update(cx, |app, cx| {
                app.compose_reply(mode, Some(mail), Some(Placement::Window), w, cx)
            });
        });
    }

    /// The plain text's patch drawn as a diff (`patch_view`), its words as
    /// `text_view` draws them; each hunk can be quoted in a reply (in a
    /// window, as this window's replies open) or copied.
    fn patch_body(
        &self,
        patch: &Rc<super::patch_view::PatchBody>,
        id: &str,
        text_view: &dyn Fn(SharedString, SharedString) -> AnyElement,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let c = self.colors;
        let prose = |block: usize, markdown: SharedString| {
            text_view(SharedString::from(format!("{id}-{block}")), markdown)
        };
        let hunk_tools = |hunk: usize| -> Option<AnyElement> {
            let tool = |name: &'static str, icon: &'static str, tip: &'static str, quote: bool| {
                let patch = patch.clone();
                div()
                    .id((name, hunk))
                    .debug_selector(move || format!("w-{name}-{hunk}"))
                    .flex_shrink_0()
                    .size(px(18.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius_sm()))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.border)))
                    .child(icon_el(icon, 12., c.muted))
                    .tooltip(move |w, cx| Tooltip::new(tip).build(w, cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        if quote {
                            this.quote_hunk(&patch, hunk, cx);
                        } else {
                            let text = patch.hunk_text(hunk);
                            cx.write_to_clipboard(ClipboardItem::new_string(text));
                        }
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
                        true,
                    ))
                    .child(tool("copy-hunk", "copy", t!("reader-copy-hunk"), false))
                    .into_any_element(),
            )
        };
        let more = |left: usize| {
            div()
                .id("w-patch-more")
                .debug_selector(|| "w-patch-more".into())
                .mb_2()
                .h(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius_md()))
                .border_1()
                .border_dashed()
                .border_color(rgb(c.border))
                .text_size(px(12.))
                .text_color(rgb(c.muted))
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.raised)).text_color(rgb(c.text)))
                .child(t!("reader-patch-more-lines", count = left))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.patch_open = true;
                    cx.notify();
                }))
                .into_any_element()
        };
        let phone = self.embedded || c.touch;
        super::patch_view::draw(
            patch,
            &super::patch_view::Drawing {
                colors: c,
                mono: theme::mono_font().or_else(|| (!phone).then(|| "Menlo".into())),
                id: format!("w-{id}"),
                open: self.patch_open,
                prose: &prose,
                hunk_tools: &hunk_tools,
                more: &more,
            },
        )
    }

    /// Answers the message quoting hunk `hunk` of its patch, in a compose
    /// window as this window's replies are.
    fn quote_hunk(
        &self,
        patch: &super::patch_view::PatchBody,
        hunk: usize,
        cx: &mut Context<Self>,
    ) {
        let excerpt = super::compose::Excerpt {
            plain: patch.patch.quote_plain(&patch.text, hunk),
            markdown: patch.patch.quote_markdown(&patch.text, hunk),
        };
        let (app, mail) = (self.app.clone(), self.mail.clone());
        let placement = (!self.embedded).then_some(Placement::Window);
        let _ = self.main.update(cx, move |_, w, cx| {
            let _ = app.update(cx, |app, cx| {
                app.reply_quoting(mail, excerpt, placement, w, cx)
            });
        });
    }

    /// A shield and how many open-tracking pixels the email asked for and
    /// didn't get (the services by name in its tooltip), when it asked for
    /// any: quietly, as the reader shows them.
    fn trackers_indicator(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let c = self.colors;
        let trackers = self.html.read(cx).blocked_trackers();
        if self.mail.html.is_none() || trackers.count == 0 {
            return None;
        }
        let tip = SharedString::from(super::trackers_blocked_text(trackers));
        Some(
            div()
                .id("w-trackers-blocked")
                .debug_selector(|| "w-trackers-blocked".into())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .role(Role::Status)
                .aria_label(tip.clone())
                .h(px(28.))
                .px_2()
                .flex()
                .items_center()
                .gap_1()
                .text_size(px(12.))
                .text_color(rgb(c.muted))
                .child(icon_el("shield", 15., c.muted))
                .child(super::fmt_count(trackers.count))
                .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx)),
        )
    }

    fn button(
        &self,
        id: &'static str,
        label: &'static str,
        icon: &'static str,
        cx: &Context<Self>,
        click: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> Stateful<Div> {
        let c = self.colors;
        div()
            .id(id)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .h(px(28.))
            .px_2()
            .flex()
            .items_center()
            .gap_2()
            .rounded(px(radius_sm()))
            .cursor_pointer()
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(rgb(c.muted))
            .hover(move |s| s.bg(rgb(c.raised)).text_color(rgb(c.text)))
            .child(icon_el(icon, 15., c.muted))
            .when(!label.is_empty(), |d| d.child(label))
            .on_click(cx.listener(move |this, _, w, cx| click(this, w, cx)))
    }
}

impl Render for MessageWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let c = self.colors;
        if super::applock::covered(cx) {
            // Inside the main window, its own lock covers it.
            if self.embedded {
                return div().into_any_element();
            }
            return super::applock::cover(c, window);
        }
        let m = &self.mail;
        // Sign-in codes found by Local AI are hidden here too.
        let codes = self
            .app
            .upgrade()
            .map(|app| app.read(cx).hidden_codes(m))
            .unwrap_or_default();
        let subject = crate::manage::local_ai::otp::mask(&m.subject, &codes).into_owned();
        if !self.embedded {
            super::window::set_title(window, &subject);
        }
        // A mailbox kept to its aliases shows the alias used in its place.
        let mask = self.app.upgrade().and_then(|app| app.read(cx).mask_for(m));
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
        let dark = self.options.theme.is_dark(self.app_dark);
        // Reverse aliases a mailbox kept to its aliases wrote to show as
        // the contacts they forward to.
        let unreversed = |list: &str| match &mask {
            Some(k) => crate::manage::forwarding::unreverse(list, &k.contacts).into_owned(),
            None => list.to_owned(),
        };
        let author = super::reader::sender_fields::author_text(m).map(|said| match &mask {
            Some(k) => k.apply(&said).into_owned(),
            None => said,
        });
        let to = super::thread::short_names(&unreversed(&m.to), &self.own);
        let cc = super::thread::short_names(&unreversed(m.cc()), &self.own);
        // A sender who could pass for someone else, as the reader warns.
        let (impersonation, code, stale, unchecked, unsigned, signatures) = self
            .app
            .upgrade()
            .map(|app| {
                let app = app.read(cx);
                (
                    app.sender_impersonation(m)
                        .map(|found| super::impersonation::describe(&found)),
                    app.device_code_warning(m),
                    app.sender_checks.stale(&app.control.vips),
                    app.device_code_unchecked(m),
                    app.signed_documents_unchecked(m),
                    (0..m.attachments().len())
                        .map(|i| app.document_signature_lines(m, i))
                        .collect::<Vec<_>>(),
                )
            })
            .unwrap_or_default();
        if unsigned {
            let (app, m) = (self.app.clone(), m.clone());
            cx.defer(move |cx| {
                let _ = app.update(cx, |app, cx| app.check_signed_documents(&m, cx));
            });
        }
        if unchecked {
            let (app, m) = (self.app.clone(), m.clone());
            cx.defer(move |cx| {
                let _ = app.update(cx, |app, cx| app.check_device_code(&m, cx));
            });
        }
        if stale {
            let app = self.app.clone();
            cx.defer(move |cx| {
                let _ = app.update(cx, |app, cx| app.read_familiar(cx));
            });
        }
        let mut body = div().flex().flex_col();
        let mut has_quotes = false;
        if self.loading {
            body = body.child(
                div()
                    .h(px(160.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(spinner(22., c.muted)),
            );
        } else if self.options.html
            && let Some(html) = m.html.as_ref()
        {
            let key = {
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                // The window's message is fixed (its HTML with it): what it
                // is shown with is what can change. The length too, should it
                // be filled in (downloaded) later.
                (
                    html.len(),
                    &m.id,
                    self.quotes_open,
                    codes.as_slice(),
                    mask.is_some(),
                )
                    .hash(&mut h);
                h.finish()
            };
            if self.shown_html.as_ref().is_none_or(|(k, ..)| *k != key) {
                let hidden = super::thread::hide_html_quotes(html);
                let quotes = hidden.is_some();
                let shown = match &hidden {
                    Some(h) if !self.quotes_open => h.as_str(),
                    _ => html.as_str(),
                };
                let masked = mask.as_ref().map(|k| k.apply(shown));
                let shown = masked.as_deref().unwrap_or(shown);
                let shown =
                    Rc::new(crate::manage::local_ai::otp::mask_html(shown, &codes).into_owned());
                self.shown_html = Some((key, shown, quotes));
            }
            let (_, shown, quotes) = self.shown_html.as_ref().expect("made above");
            has_quotes = *quotes;
            let shown = shown.clone();
            let blocked = self.options.block_remote;
            let clean = self.clean_links(cx);
            let policy = self.tracker_policy(cx);
            self.html.update(cx, |view, cx| {
                view.set_tracker_policy(&policy, cx);
                view.set_content(&shown, &m.inline, &m.account, blocked, dark, clean, cx)
            });
            body = body.child(self.html.clone());
        } else {
            // Shown as text now (or never as HTML): the HTML document, its
            // worker and its pictures go.
            if self.html.read(cx).has_document() {
                self.html.update(cx, |view, cx| {
                    view.clear(cx);
                    view.release(window);
                });
                self.shown_html = None;
            }
            let text = m.body.as_deref().unwrap_or_default();
            let clean = self.clean_links(cx);
            let key = {
                use std::hash::{Hash, Hasher};
                let mut h = std::collections::hash_map::DefaultHasher::new();
                (
                    text.len(),
                    &m.id,
                    self.quotes_open,
                    codes.as_slice(),
                    mask.is_some(),
                    clean,
                )
                    .hash(&mut h);
                h.finish()
            };
            if self.shown_text.as_ref().is_none_or(|(k, ..)| *k != key) {
                let (written, quoted) = super::thread::split_quoted(text);
                let shown = if self.quotes_open { text } else { written };
                let masked = mask.as_ref().map(|k| k.apply(shown));
                let shown = masked.as_deref().unwrap_or(shown);
                let shown = crate::manage::local_ai::otp::mask(shown, &codes);
                let shown = shown.as_ref();
                let cleaned = if clean {
                    crate::manage::tracking::clean_text(shown)
                } else {
                    shown.into()
                };
                let markdown = plain_markdown(&cleaned);
                self.shown_patch = super::patch_view::prepare(&cleaned).map(Rc::new);
                self.shown_text = Some((key, markdown.into(), quoted.is_some()));
            }
            let (_, markdown, quoted) = self.shown_text.as_ref().expect("made above");
            has_quotes = *quoted;
            let id = format!("window-body-{}-{}", m.id, self.quotes_open);
            let text_view = |id: SharedString, markdown: SharedString| {
                let view = gpui_component::text::TextView::markdown(id, markdown.clone())
                    .selectable(true)
                    .h_auto()
                    .text_size(px(14.))
                    .line_height(relative(1.8))
                    .into_any_element();
                copying_plain_text(markdown, view).into_any_element()
            };
            match self.shown_patch.clone() {
                Some(patch) => {
                    body = body.children(self.patch_body(&patch, &id, &text_view, cx));
                }
                None => {
                    body = body.child(text_view(id.into(), markdown.clone()));
                }
            }
        }
        if has_quotes {
            let open = self.quotes_open;
            body = body.child(
                div().flex().mt_3().child(
                    div()
                        .id("window-quotes")
                        .h(px(24.))
                        .px_2()
                        .flex()
                        .items_center()
                        .gap_2()
                        .rounded(px(radius_sm()))
                        .bg(rgb(c.raised))
                        .border_1()
                        .border_color(rgb(c.border))
                        .text_size(px(11.))
                        .text_color(rgb(c.muted))
                        .cursor_pointer()
                        .child("•••")
                        .child(if open {
                            t!("message-window-hide-quoted-text")
                        } else {
                            t!("message-window-show-quoted-text")
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.quotes_open = !this.quotes_open;
                            this.html.update(cx, |v, cx| v.clear(cx));
                            cx.notify();
                        })),
                ),
            );
        }
        let attachments = m.attachments().iter().enumerate().map(|(i, a)| {
            let signatures = signatures.get(i).into_iter().flatten();
            let row = div()
                .mt_2()
                .px_3()
                .py_2()
                .flex()
                .items_center()
                .gap_2()
                .rounded(px(radius_sm()))
                .border_1()
                .border_color(rgb(c.border))
                .text_size(px(12.))
                .child(icon_el("paperclip", 14., c.muted))
                .child(format!("{}  ·  {}", a.name, human_size(a.size as u64)));
            // Signed PDFs and XML: whose, as the reader says it.
            let signatures = signatures.map(|(text, color)| {
                div()
                    .mt_1()
                    .px_3()
                    .text_size(px(11.))
                    .text_color(rgb(*color))
                    .child(text.clone())
            });
            div().child(row).children(signatures.collect::<Vec<_>>())
        });
        let content = panes::scroll_frame(
            div()
                .id("message-window-content")
                .track_scroll(&self.scroll)
                .flex_1()
                .min_w_0()
                .min_h_0()
                .overflow_y_scroll()
                .when(self.embedded, |d| d.px_4().pt_4())
                .when(!self.embedded, |d| d.px_8().pt_6())
                .pb_10()
                .children(super::reader::sender_fields::security_label_banner(m, c))
                .child(
                    div()
                        .mb_5()
                        .text_size(px(22.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(subject.clone()),
                )
                .child(
                    div()
                        .mb_6()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child({
                            let app = self.app.upgrade();
                            let app = app.as_ref().map(|app| app.read(cx));
                            sender_picture(
                                &m.initials(),
                                app.and_then(|app| app.known_sender_mark(m)),
                                40.,
                                person_index(&m.from),
                                c,
                            )
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap_1()
                                .child(
                                    div()
                                        .flex()
                                        .flex_wrap()
                                        .gap_x_2()
                                        .items_center()
                                        .child(
                                            div()
                                                .min_w_0()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_size(px(13.))
                                                .child(sender),
                                        )
                                        .child(
                                            div()
                                                .min_w_0()
                                                .max_w_full()
                                                .truncate()
                                                .text_size(px(11.))
                                                .text_color(rgb(c.muted))
                                                .child(format!("<{from}>")),
                                        ),
                                )
                                .children(super::reader::sender_fields::author_line(author, c))
                                .child(div().text_size(px(11.)).text_color(rgb(c.muted)).child(
                                    if cc.is_empty() {
                                        t!("message-window-to", to = to.join(", "))
                                    } else {
                                        t!(
                                            "message-window-to-cc",
                                            to = to.join(", "),
                                            cc = cc.join(", ")
                                        )
                                    },
                                )),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(c.muted))
                                .child(date_full(m.date)),
                        ),
                )
                .children(
                    [
                        ("message-window-device-code", code),
                        ("message-window-impersonation", impersonation),
                    ]
                    .into_iter()
                    .filter_map(|(id, text)| {
                        let text = text?;
                        Some(
                            div()
                                .id(id)
                                .debug_selector(move || id.into())
                                .mb_4()
                                .px_3()
                                .py_2()
                                .rounded(px(radius_md()))
                                .bg(rgb(c.soft))
                                .flex()
                                .items_center()
                                .gap_2()
                                .text_size(px(12.))
                                .child(icon_el("warning", 15., c.accent))
                                .child(div().flex_1().min_w_0().child(text)),
                        )
                    }),
                )
                .child(body)
                .children(attachments),
            &self.scroll,
        )
        .children(
            self.hovered
                .as_deref()
                .map(|url| super::links::link_status_pill(url, c)),
        );
        // On a phone, the phone's bars are around it (src/display-mobile/files.rs).
        if self.embedded {
            return div()
                .id("message-file")
                .debug_selector(|| "message-file".into())
                .size_full()
                .flex()
                .flex_col()
                .bg(rgb(c.surface))
                .text_color(rgb(c.text))
                .font_family(theme::ui_font())
                .text_size(px(14.))
                .children(
                    self.trackers_indicator(cx)
                        .map(|indicator| div().flex().justify_end().px_4().pt_2().child(indicator)),
                )
                .child(content)
                .into_any_element();
        }
        let toolbar = super::window::detached_bar("message-titlebar", c)
            .child(icon_el("mail", 15., c.muted))
            .child(
                div()
                    .flex_1()
                    .min_w(px(60.))
                    .truncate()
                    .text_size(px(13.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(subject.clone()),
            )
            .child(self.button(
                "w-reply",
                t!("message-window-reply"),
                "reply",
                cx,
                |t, _, cx| t.reply(1, cx),
            ))
            .child(self.button(
                "w-reply-all",
                t!("message-window-reply-all"),
                "reply-all",
                cx,
                |t, _, cx| t.reply(2, cx),
            ))
            // Mail from a mailing list that takes posts by mail.
            .when(
                crate::manage::list_headers::post_address(m.list_links()).is_some(),
                |d| {
                    d.child(self.button(
                        "w-reply-list",
                        t!("message-window-reply-list"),
                        "reply-list",
                        cx,
                        |t, _, cx| t.reply(super::compose::REPLY_LIST, cx),
                    ))
                },
            )
            .child(self.button(
                "w-forward",
                t!("message-window-forward"),
                "forward",
                cx,
                |t, _, cx| t.reply(3, cx),
            ))
            .child(self.button(
                "w-edit-as-new",
                t!("message-window-edit-as-new"),
                "compose",
                cx,
                |t, _, cx| t.reply(super::compose::EDIT_AS_NEW, cx),
            ))
            .when(m.html.is_some(), |d| {
                let blocked = self.options.block_remote;
                // The open-tracking pixels not loaded, as the reader shows them.
                d.children(self.trackers_indicator(cx)).child(self.button(
                    "w-remote",
                    if blocked {
                        t!("message-window-load-images")
                    } else {
                        t!("message-window-block-images")
                    },
                    if blocked { "image-off" } else { "image" },
                    cx,
                    |t, _, cx| t.toggle_remote(cx),
                ))
            });
        let toolbar =
            super::window::detached_titlebar(toolbar, c, |_, w, _| w.remove_window(), window, cx);
        div()
            .id("message-window")
            .key_context("Detached")
            .track_focus(&self.focus)
            .map(|d| super::window::window_frame(d, c, window))
            .map(|d| super::window::detached_insets(d, window))
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(c.surface))
            .text_color(rgb(c.text))
            .font_family(theme::ui_font())
            .text_size(px(14.))
            .on_action(cx.listener(|_, _: &CloseWindow, w, _| w.remove_window()))
            .on_action(cx.listener(|_, _: &Close, w, _| w.remove_window()))
            .child(toolbar)
            .child(content)
            .children(super::announce::live_regions(window, cx))
            .into_any_element()
    }
}

/// A message window opened in a scene of its own (an iPad's), though the
/// mail window shows the phone presentation, which shows messages inside
/// itself (`MailApp::show_mail_window_in`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SceneWindow {
    /// The scene the system restored, which the window opens for.
    pub(super) token: Option<u64>,
}

impl MailApp {
    /// Whether a message or a message being written may open in a window
    /// of its own: on a computer, and on an iPad (each window a scene),
    /// not on a phone.
    pub(super) fn has_windows(&self) -> bool {
        !self.mobile.on || crate::display::scenes::supported()
    }

    /// Opens a message in a window of its own, reading its body first if
    /// the list has only its headers.
    pub(super) fn open_message_window(
        &mut self,
        id: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A phone shows one screen: the message opens in the reader.
        if !self.has_windows() {
            self.handle(Action::Select(id), w, cx);
            return;
        }
        // An iPad's mail window shows messages inside itself, as a phone's:
        // a window of its own is a scene.
        let scene = self.mobile.on.then(SceneWindow::default);
        let Some(mail) = self.messages.find(&id).filter(|m| !m.pending).cloned() else {
            return;
        };
        self.learn_contacts(&mail, cx);
        if mail.body.is_some() {
            self.show_mail_window_in(mail.into(), scene, w, cx);
            return;
        }
        // Read (and decrypted, if it must be) in the background: not on
        // the window's thread, which a large or encrypted one would stall.
        let backend = self.backend.clone();
        cx.spawn_in(w, async move |this, cx| {
            let mail = cx
                .background_executor()
                .spawn(async move {
                    backend
                        .store
                        .message(&id)
                        .ok()
                        .flatten()
                        .filter(|m| m.body.is_some())
                        .map(|full| {
                            backend
                                .with_readable(vec![Mail {
                                    unread: mail.unread,
                                    starred: mail.starred,
                                    folder: mail.folder,
                                    ..full
                                }])
                                .remove(0)
                        })
                        .unwrap_or(mail.into())
                })
                .await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.show_mail_window_in(mail, scene, w, cx);
            });
        })
        .detach();
    }

    /// Opens the windows of scenes the system restored (an iPad's, after
    /// Picacho was ended): each showed a message, which opens in a window
    /// for its scene again, or a draft, which opens in a composer of its
    /// own; or the scene goes (the message or draft is gone).
    #[cfg_attr(not(any(target_os = "ios", test)), allow(dead_code))]
    pub(super) fn open_restored_scenes(
        &mut self,
        requests: Vec<crate::display::scenes::Request>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use crate::display::scenes::{self, SceneLink};
        for request in requests {
            let token = request.token;
            let link =
                SceneLink::parse(&request.link).filter(|_| !self.onboarding && self.has_windows());
            match link {
                Some(SceneLink::Message { account, id })
                    if self.accounts.iter().any(|a| a.id == account) =>
                {
                    self.open_restored_message(account, id, token, w, cx)
                }
                Some(SceneLink::Draft { account, id }) => {
                    self.open_restored_draft(account, id, token, w, cx)
                }
                _ => scenes::failed(token),
            }
        }
    }

    /// Opens message `id` of `account` for restored scene `token`, read
    /// (and decrypted) off the window's thread, as when it was opened.
    fn open_restored_message(
        &mut self,
        account: String,
        id: String,
        token: u64,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let backend = self.backend.clone();
        cx.spawn_in(w, async move |this, cx| {
            let mail = cx
                .background_executor()
                .spawn(async move {
                    let mail = backend
                        .store
                        .message(&id)
                        .ok()
                        .flatten()
                        .filter(|m| m.account == account && !m.pending)?;
                    backend.with_readable(vec![mail]).into_iter().next()
                })
                .await;
            let shown = this.update_in(cx, |this, w, cx| match mail {
                Some(mail) => {
                    let scene = SceneWindow { token: Some(token) };
                    this.show_mail_window_in(mail, Some(scene), w, cx)
                }
                None => false,
            });
            if !shown.unwrap_or(false) {
                crate::display::scenes::failed(token);
            }
        })
        .detach();
    }

    /// Opens draft `id` in a composer of its own for restored scene
    /// `token`, read off the window's thread: one of an account here (the
    /// one it was saved from then, `_account`, or another since), not one
    /// being sent, nor one open already.
    fn open_restored_draft(
        &mut self,
        _account: String,
        id: String,
        token: u64,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let backend = self.backend.clone();
        cx.spawn_in(w, async move |this, cx| {
            let draft = cx
                .background_executor()
                .spawn(async move {
                    // With what was saved just before.
                    super::composer::wait_for_draft_writes(None);
                    backend.store.draft(&id).ok().flatten()
                })
                .await;
            let shown = this.update_in(cx, |this, w, cx| {
                let Some(draft) = draft.filter(|d| this.accounts.iter().any(|a| a.id == d.account))
                else {
                    return false;
                };
                let busy = this.scheduled_sending.contains(&draft.id)
                    || this.backend.sending_scheduled(&draft.id)
                    || this
                        .composers
                        .iter()
                        .any(|c| c.read(cx).draft.id == draft.id);
                if busy {
                    return false;
                }
                // Remembered for this scene once its window is open
                // (`open_composer` remembered it for none).
                let then: super::compose::ComposerMade = Box::new(move |_, composer, _, cx| {
                    let window = composer.and_then(|c| c.read(cx).window);
                    match window {
                        Some(window) => {
                            let link = crate::display::scenes::link_of(window.window_id());
                            crate::display::scenes::remember(window.window_id(), Some(token), link);
                        }
                        None => crate::display::scenes::failed(token),
                    }
                });
                this.open_composer_then(draft, Placement::Window, None, then, w, cx);
                true
            });
            if !shown.unwrap_or(false) {
                crate::display::scenes::failed(token);
            }
        })
        .detach();
    }

    /// Opens an email file (.eml or Outlook .msg) in a message window of its
    /// own, as when one is opened from the system's file manager.
    pub(super) fn open_eml_file(
        &mut self,
        path: &std::path::Path,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Read and parsed off the UI thread: an email file can be large, and
        // an Outlook .msg is converted first.
        let path = path.to_path_buf();
        cx.spawn_in(w, async move |this, cx| {
            let file = path.clone();
            let parsed = cx
                .background_executor()
                .spawn(async move {
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        read_email_file(&file)
                    }))
                    .unwrap_or_else(|_| {
                        Err(anyhow::anyhow!(t!(
                            "ui-something-went-wrong-while-doing-this"
                        )))
                    })
                })
                .await;
            let _ = this.update_in(cx, |this, w, cx| match parsed {
                Ok(mut mail) => {
                    mail.unread = false;
                    this.show_mail_window(mail, w, cx);
                }
                Err(e) => this.notice(
                    t!(
                        "message-window-couldnt-open",
                        path = path.display(),
                        e = format!("{:#}", e)
                    ),
                    true,
                    cx,
                ),
            });
        })
        .detach();
    }

    pub(super) fn show_mail_window(&mut self, mail: Mail, w: &mut Window, cx: &mut Context<Self>) {
        self.show_mail_window_in(mail, None, w, cx);
    }

    /// Shows `mail` as `show_mail_window` does, or, for a `scene`, in a
    /// window of its own though the mail window shows the phone
    /// presentation (an iPad's scenes), which the system may restore.
    /// Returns whether it is shown, or (a window) opens once this update is
    /// over.
    pub(super) fn show_mail_window_in(
        &mut self,
        mail: Mail,
        scene: Option<SceneWindow>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let id = mail.id.clone();
        let options = self.reading_options(&mail);
        let (app, main, colors, dark) = (
            cx.weak_entity(),
            w.window_handle(),
            self.colors(),
            self.dark,
        );
        let own: Vec<String> = self.accounts.iter().map(|a| a.email.clone()).collect();
        // Read also for the images the HTML shows from the message itself.
        let needs_body = mail.body.is_none() && mail.html.is_none() || mail.lacks_inline_parts();
        let account = self.account_of(&mail);
        let unread = mail.unread;
        // A phone has one window: the message covers the screen in it,
        // over whatever was shown, until closed (src/display-mobile/files.rs).
        if self.mobile.on && scene.is_none() {
            let view = cx.new(|cx| {
                MessageWindow::new(
                    mail.clone(),
                    app,
                    main,
                    colors,
                    options,
                    dark,
                    own,
                    true,
                    cx,
                )
            });
            self.mobile.mail_file = Some(view.clone());
            self.menu = None;
            cx.notify();
            if unread {
                self.apply(vec![id], Change::Read(true), cx);
            }
            if let Some(a) = account
                && needs_body
            {
                self.fill_mail_window(view, a, mail, cx);
            }
            return true;
        }
        // What would show it again, should the system restore its scene: a
        // message kept here (not an email file opened).
        let link = scene
            .filter(|_| account.is_some() && !id.is_empty())
            .map(|_| {
                crate::display::scenes::SceneLink::Message {
                    account: mail.account.to_string(),
                    id: id.clone(),
                }
                .to_link()
            });
        let bounds = Bounds::centered(None, size(px(880.), px(780.)), cx);
        // Locked (a scene restored behind the lock), no subject shows in
        // the system's window lists until unlocked.
        let title = if super::applock::covered(cx) {
            SharedString::from("Picacho")
        } else {
            SharedString::from(self.hide_codes(&mail, &mail.subject).into_owned())
        };
        // Once this update is over: the window draws as it opens, and draws
        // from this view (the codes to hide, the aliases to mask).
        let this = cx.weak_entity();
        cx.defer(move |cx| {
            let made: Rc<std::cell::RefCell<Option<Entity<MessageWindow>>>> = Rc::default();
            let out = made.clone();
            let opened = cx.open_window(window::detached_options(title, bounds), {
                let mail = mail.clone();
                move |window, cx| {
                    let view = cx.new(|cx| {
                        MessageWindow::new(mail, app, main, colors, options, dark, own, false, cx)
                    });
                    {
                        let focus = view.read(cx).focus.clone();
                        focus.focus(window, cx);
                    }
                    window::detached_opened(window);
                    *out.borrow_mut() = Some(view.clone());
                    cx.new(|cx| Root::new(view, window, cx))
                }
            });
            cx.spawn(async move |cx| {
                let opened = opened.await;
                cx.update(|cx| {
                    let handle = match opened {
                        Ok(handle) => AnyWindowHandle::from(handle),
                        Err(e) => {
                            if let Some(token) = scene.and_then(|s| s.token) {
                                crate::display::scenes::failed(token);
                            }
                            let _ =
                                this.update(cx, |this, cx| this.notice(format!("{e:#}"), true, cx));
                            return;
                        }
                    };
                    if let Some(scene) = scene {
                        crate::display::scenes::remember(handle.window_id(), scene.token, link);
                    }
                    let view = made.borrow_mut().take();
                    let _ = this.update(cx, |this, cx| {
                        if unread {
                            this.apply(vec![id], Change::Read(true), cx);
                        }
                        if let (Some(view), Some(a)) = (view, account)
                            && needs_body
                        {
                            this.fill_mail_window(view, a, mail, cx);
                        }
                    });
                })
            })
            .detach();
        });
        true
    }

    /// Reads `mail`'s body (and inline images) into the message window
    /// `view`, which says it's loading meanwhile.
    fn fill_mail_window(
        &mut self,
        view: Entity<MessageWindow>,
        a: Account,
        mail: Mail,
        cx: &mut Context<Self>,
    ) {
        let view = view.downgrade();
        self.task(
            cx,
            move |b| b.read(&a, &mail),
            move |_, result, cx| {
                let _ = view.update(cx, |v, cx| {
                    if let Ok(full) = result {
                        v.mail = full;
                    }
                    v.loading = false;
                    cx.notify();
                });
            },
        );
    }
}

/// The largest email file opened, and the largest a converted Outlook
/// .msg may become: the largest message the cache reads back.
const MAX_EMAIL_FILE: u64 = crate::manage::store::MAX_SOURCE;
/// The largest Outlook .msg file opened: converting one reads its streams,
/// perhaps several times over, before the message is written.
const MAX_MSG_FILE: u64 = 64 * 1024 * 1024;

/// An email file (.eml, or Outlook's .msg converted) read as a message.
/// Its size is checked before it is read, on the file opened (not its
/// name, which could be another file by then), and it is read no further
/// than the limit, however it grows meanwhile.
fn read_email_file(path: &std::path::Path) -> anyhow::Result<Mail> {
    use std::io::Read as _;
    let named_msg = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("msg"));
    // Only a regular file: opening a FIFO or a device named .eml would wait
    // (or read) forever. Checked again on the file opened.
    anyhow::ensure!(
        crate::sys::fs::metadata(path)?.is_file(),
        t!("message-window-not-an-email-file")
    );
    let file = crate::sys::fs::File::open(path)?;
    let limit = if named_msg {
        MAX_MSG_FILE
    } else {
        MAX_EMAIL_FILE
    };
    let meta = file.metadata()?;
    anyhow::ensure!(meta.is_file(), t!("message-window-not-an-email-file"));
    let size = meta.len();
    anyhow::ensure!(size <= limit, t!("message-window-the-file-is-too-large"));
    let mut raw = Vec::with_capacity(size as usize);
    file.take(limit + 1).read_to_end(&mut raw)?;
    anyhow::ensure!(
        raw.len() as u64 <= limit,
        t!("message-window-the-file-is-too-large")
    );
    let raw = if crate::sync::msg::is_msg(&raw) || named_msg {
        anyhow::ensure!(
            raw.len() as u64 <= MAX_MSG_FILE,
            t!("message-window-the-file-is-too-large")
        );
        crate::sync::msg::to_eml_within(&raw, MAX_EMAIL_FILE as usize)?
    } else {
        raw
    };
    let mut account = Account::new(Provider::Imap);
    account.id = String::new();
    let id = format!("file:{}", path.display());
    crate::sync::mime::parse_message(&raw, &account, &id, Folder::Inbox, "", 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    /// iOS takes what the other systems take: `mailto:` links, as a mail
    /// app that may be the default, and .eml and .msg files, copied no
    /// larger than they open here.
    #[test]
    fn ios_takes_mail_links_and_email_files() {
        const PROJECT: &str = include_str!("../../packaging/ios/project.yml");
        const ENTITLEMENTS: &str = include_str!("../../packaging/ios/Picacho.entitlements");
        const MAIN: &str = include_str!("../../packaging/ios/main.m");
        const DOCUMENTS: &str = include_str!("../../packaging/ios/Documents.swift");
        assert!(PROJECT.contains("CFBundleURLSchemes: [mailto]"));
        assert!(PROJECT.contains("com.apple.developer.mail-client: true"));
        assert!(ENTITLEMENTS.contains("<key>com.apple.developer.mail-client</key>\n    <true/>"));
        for kind in [
            "public.email-message",
            "com.apple.mail.email",
            "com.microsoft.outlook.msg",
        ] {
            assert!(PROJECT.contains(&format!("- {kind}\n")), "{kind}");
        }
        assert!(PROJECT.contains("UTTypeIdentifier: com.microsoft.outlook.msg"));
        assert!(PROJECT.contains("public.filename-extension: [msg]"));
        for source in ["- Documents.swift", "- DefaultMailApp.swift"] {
            assert!(PROJECT.contains(source), "{source}");
        }
        for call in ["picacho_ios_open_document", "picacho_ios_open_url"] {
            assert!(MAIN.contains(call), "{call}");
        }
        let mib = |n: u64| format!("Int64 = {} * 1024 * 1024", n / (1024 * 1024));
        assert!(DOCUMENTS.contains(&format!("mostEml: {}", mib(MAX_EMAIL_FILE))));
        assert!(DOCUMENTS.contains(&format!("mostMsg: {}", mib(MAX_MSG_FILE))));
    }

    /// An email file larger than may be opened is refused by its size,
    /// before it is read (sparse files here, so nothing is written); one
    /// within it opens.
    #[test]
    fn email_files_are_refused_by_size_before_being_read() -> anyhow::Result<()> {
        let dir = crate::sys::temp_dir().join(format!("picacho-eml-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir)?;
        let huge = dir.join("huge.eml");
        crate::sys::fs::File::create(&huge)?.set_len(MAX_EMAIL_FILE + 1)?;
        let err = read_email_file(&huge).unwrap_err();
        assert_eq!(err.to_string(), t!("message-window-the-file-is-too-large"));
        let msg = dir.join("large.msg");
        crate::sys::fs::File::create(&msg)?.set_len(MAX_MSG_FILE + 1)?;
        assert_eq!(
            read_email_file(&msg).unwrap_err().to_string(),
            t!("message-window-the-file-is-too-large")
        );
        let small = dir.join("small.eml");
        crate::sys::fs::write(
            &small,
            b"From: ana@example.com\r\nSubject: Hello\r\n\r\nHi\r\n",
        )?;
        assert_eq!(read_email_file(&small)?.subject, "Hello");
        // A folder named like an email file isn't one.
        let folder = dir.join("folder.eml");
        crate::sys::fs::create_dir_all(&folder)?;
        assert_eq!(
            read_email_file(&folder).unwrap_err().to_string(),
            t!("message-window-not-an-email-file")
        );
        crate::sys::fs::remove_dir_all(dir)?;
        Ok(())
    }
}
