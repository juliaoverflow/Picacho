//! A message's own sending options, chosen in the composer's More menu:
//! read and delivery receipts for this message (in place of its account's
//! settings), headers of the sender's own (`X-…`), and writing its HTML by
//! hand (Edit HTML).
use super::*;
use crate::manage::custom_headers;

/// The custom headers' editor, while open: `Name: value`, one a line.
pub(super) struct HeadersEditor {
    pub(super) input: Entity<TextareaState>,
    /// Why what's written can't be sent, if it can't.
    pub(super) error: Option<String>,
    _subscription: Subscription,
}

impl Composer {
    /// Whether the formatted editor is where the message is written: it is
    /// formatted and its HTML isn't being written by hand.
    pub(super) fn rich_on(&self) -> bool {
        self.draft.formatted && !self.draft.html_source
    }

    /// Whether the message's HTML is being written by hand (in the body's
    /// text field).
    pub(super) fn editing_source(&self) -> bool {
        self.draft.formatted && self.draft.html_source
    }

    /// The account the message is sent from.
    fn sending_account(&self) -> Option<&Account> {
        self.accounts.iter().find(|a| a.id == self.draft.account)
    }

    /// Whether a read receipt is asked for: as chosen for this message,
    /// else as its account says.
    pub(in crate::display::ui) fn asks_read_receipt(&self) -> bool {
        match self.sending_account() {
            Some(a) => self.draft.asks_read_receipt(a),
            None => self.draft.read_receipt.unwrap_or(false),
        }
    }

    /// Whether delivery reports are asked for: as chosen for this message,
    /// else as its account says.
    pub(in crate::display::ui) fn asks_delivery_receipt(&self) -> bool {
        match self.sending_account() {
            Some(a) => self.draft.asks_delivery_receipt(a),
            None => self.draft.delivery_receipt.unwrap_or(false),
        }
    }

    /// Asks for a read receipt with this message, or stops asking. Back
    /// at what its account says, it follows the account again.
    pub(in crate::display::ui) fn toggle_read_receipt(&mut self, cx: &mut Context<Self>) {
        let on = !self.asks_read_receipt();
        let default = self.sending_account().is_some_and(|a| a.read_receipts);
        self.draft.read_receipt = (on != default).then_some(on);
        self.changed(cx);
    }

    /// Asks for delivery reports for this message, or stops asking. Back
    /// at what its account says, it follows the account again.
    pub(in crate::display::ui) fn toggle_delivery_receipt(&mut self, cx: &mut Context<Self>) {
        let on = !self.asks_delivery_receipt();
        let default = self.sending_account().is_some_and(|a| a.delivery_receipts);
        self.draft.delivery_receipt = (on != default).then_some(on);
        self.changed(cx);
    }

    // Writing the HTML by hand.

    /// Edits the message's HTML by hand (`on`), or goes back to the
    /// formatted editor, which reads it as well as it can: what it can't
    /// show (scripts, some layouts) is simplified or left out from then on.
    pub(in crate::display::ui) fn set_html_source(
        &mut self,
        on: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if on == self.editing_source() || self.sending {
            return;
        }
        if on {
            // Formatted first: the HTML is the formatted editor's.
            if !self.draft.formatted {
                self.set_formatted(true, window, cx);
            }
            let html = self.rich.read(cx).html();
            self.close_find(window, cx);
            self.paste = None;
            self.rich_paste = None;
            self.link_input = None;
            self.draft.html_source = true;
            self.body.update(cx, |s, cx| {
                s.set_text(html, window, cx);
                s.focus(window, cx);
            });
        } else {
            let html = self.body.read(cx).value().to_string();
            self.close_find(window, cx);
            let doc = rhtml::parse(&html, true);
            let plain = doc.to_plain();
            self.draft.html_source = false;
            self.rich.update(cx, |r, cx| {
                r.set_doc(doc, cx);
                r.focus(window, cx);
            });
            self.body.update(cx, |s, cx| s.set_text(plain, window, cx));
            self.paste = None;
        }
        self.preview = false;
        self.refresh_source_files(cx);
        self.changed(cx);
    }

    /// Reads which of the draft's files the hand-written HTML shows, after
    /// it changed (the attachments list leaves those out).
    pub(super) fn refresh_source_files(&mut self, cx: &App) {
        self.source_files = if self.editing_source() {
            rhtml::source_file_images(&self.body.read(cx).value())
        } else {
            vec![]
        };
    }

    /// Hand-written HTML as the preview shows it: without pictures from
    /// elsewhere, whose servers would learn the draft was looked at (as a
    /// pasted newsletter's tracking pictures would), or scripts. Made once
    /// for each version of the HTML.
    pub(in crate::display::ui) fn source_preview(&self, cx: &App) -> SharedString {
        use std::hash::{Hash as _, Hasher as _};
        let body = self.body.read(cx).value();
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        body.hash(&mut hasher);
        let hash = hasher.finish();
        let mut cached = self.source_preview.borrow_mut();
        if cached.0 != hash || cached.1.is_empty() {
            let html = rhtml::rewrite_source(&body, true, &|src| {
                let lower = src.trim().to_ascii_lowercase();
                if lower.starts_with("data:") || lower.starts_with("cid:") {
                    rhtml::SourceImage::Keep
                } else {
                    rhtml::SourceImage::Alt
                }
            });
            *cached = (hash, html.into());
        }
        cached.1.clone()
    }

    /// Pictures dropped or pasted on hand-written HTML: an `<img>` for each
    /// where the caret is, showing the draft's file by name.
    pub(super) fn place_source_pictures(
        &mut self,
        pictures: &[std::path::PathBuf],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let tags: String = pictures
            .iter()
            .filter_map(|p| p.file_name())
            .map(|name| {
                format!(
                    "<img src=\"file:{}\" alt=\"\">",
                    escape_attribute(&name.to_string_lossy())
                )
            })
            .collect();
        if !tags.is_empty() {
            self.type_at_caret(&tags, window, cx);
        }
    }

    /// The note above hand-written HTML: what going back to the editor does.
    pub(super) fn source_notice(&self, cx: &Context<Self>) -> Option<Div> {
        if !self.editing_source() {
            return None;
        }
        let c = self.colors;
        Some(
            div()
                .flex_shrink_0()
                .px_3()
                .py_1()
                .flex()
                .items_center()
                .gap_2()
                .border_b_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .text_size(px(11.))
                .text_color(rgb(c.muted))
                .child(icon_el("code", 14., c.muted))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(t!("composer-html-source-notice")),
                )
                .child(
                    div()
                        .id("compose-html-source-done")
                        .debug_selector(|| "compose-html-source-done".into())
                        .role(Role::Button)
                        .aria_label(t!("composer-html-source-back"))
                        .flex_shrink_0()
                        .h(px(24.))
                        .px_2()
                        .flex()
                        .items_center()
                        .rounded(px(radius_sm()))
                        .border_1()
                        .border_color(rgb(c.border))
                        .text_color(rgb(c.text))
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.soft)))
                        .child(t!("composer-html-source-back"))
                        .on_click(cx.listener(|t, _, w, cx| t.set_html_source(false, w, cx))),
                ),
        )
    }

    // Custom headers.

    /// Opens the custom headers' editor, with the message's headers.
    pub(in crate::display::ui) fn open_headers(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(editor) = &self.headers {
            let input = editor.input.clone();
            input.update(cx, |s, cx| s.focus(window, cx));
            return;
        }
        let input = cx.new(|cx| {
            TextareaState::new(window, cx).placeholder(t!("composer-custom-headers-placeholder"))
        });
        let text = custom_headers::to_lines(&self.draft.headers);
        input.update(cx, |s, cx| {
            s.set_text(text, window, cx);
            s.focus(window, cx);
        });
        let subscription = cx.subscribe(&input, |this, _, e, cx| {
            if matches!(e, InputEvent::Change) {
                this.headers_changed(cx);
            }
        });
        self.headers = Some(HeadersEditor {
            input,
            error: None,
            _subscription: subscription,
        });
        cx.notify();
    }

    /// Closes the custom headers' editor. What it holds that can't be sent
    /// isn't kept: the message keeps the headers last written right.
    pub(in crate::display::ui) fn close_headers(&mut self, cx: &mut Context<Self>) {
        if self.headers.take().is_some() {
            cx.notify();
        }
    }

    /// The editor's text changed: the message takes its headers when they
    /// can be sent, and the editor says why when they can't.
    fn headers_changed(&mut self, cx: &mut Context<Self>) {
        let Some(editor) = &mut self.headers else {
            return;
        };
        let text = editor.input.read(cx).value().to_string();
        match custom_headers::parse_lines(&text) {
            Ok(headers) => {
                editor.error = None;
                if headers != self.draft.headers {
                    self.draft.headers = headers;
                    self.changed(cx);
                }
            }
            Err(e) => editor.error = Some(format!("{e:#}")),
        }
        cx.notify();
    }

    /// Why the message's custom headers can't be sent, if the editor holds
    /// some that can't.
    pub(super) fn headers_problem(&self) -> Option<String> {
        self.headers.as_ref().and_then(|e| e.error.clone())
    }

    /// The custom headers' editor while open; otherwise, while the
    /// message has some, a line naming them that opens it.
    pub(super) fn headers_bar(&self, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let c = self.colors;
        let Some(editor) = &self.headers else {
            if self.draft.headers.is_empty() {
                return None;
            }
            let names: Vec<&str> = self.draft.headers.iter().map(|h| h.name.as_str()).collect();
            return Some(
                div()
                    .id("compose-headers-summary")
                    .debug_selector(|| "compose-headers-summary".into())
                    .role(Role::Button)
                    .aria_label(t!("composer-custom-headers"))
                    .flex_shrink_0()
                    .px_4()
                    .py_1()
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .text_size(px(12.))
                    .text_color(rgb(c.muted))
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.soft)))
                    .child(icon_el("list", 13., c.muted))
                    .child(div().min_w_0().truncate().child(t!(
                        "composer-custom-headers-summary",
                        names = names.join(", ")
                    )))
                    .on_click(cx.listener(|t, _, w, cx| t.open_headers(w, cx))),
            );
        };
        let mono = theme::mono_font().unwrap_or_else(|| "monospace".into());
        let mut bar = div()
            .id("compose-headers")
            .debug_selector(|| "compose-headers".into())
            .flex_shrink_0()
            .px_3()
            .py_1()
            .flex()
            .flex_col()
            .gap_1()
            .border_b_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .capture_action(
                cx.listener(|this, _: &gpui_component::input::Escape, _, cx| {
                    this.close_headers(cx);
                    cx.stop_propagation();
                }),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(icon_el("list", 14., c.muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(12.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(t!("composer-custom-headers")),
                    )
                    .child(self.icon_button(
                        "headers-close",
                        "close",
                        t!("composer-custom-headers-close"),
                        false,
                        cx,
                        |t, _, cx| t.close_headers(cx),
                    )),
            )
            .child(
                div()
                    .h(px(if self.mobile { 110. } else { 76. }))
                    .px_2()
                    .py_1()
                    .rounded(px(radius_sm()))
                    .border_1()
                    .border_color(rgb(if editor.error.is_some() {
                        c.danger
                    } else {
                        c.border
                    }))
                    .bg(rgb(c.surface))
                    .font_family(mono)
                    .child(
                        Textarea::new(&editor.input)
                            .appearance(false)
                            .disabled(self.sending)
                            .h_full()
                            .text_size(px(if self.mobile { 15. } else { 12. })),
                    ),
            );
        bar = bar.child(
            div()
                .text_size(px(11.))
                .text_color(rgb(if editor.error.is_some() {
                    c.danger
                } else {
                    c.muted
                }))
                .child(match &editor.error {
                    Some(e) => e.clone(),
                    None => t!("composer-custom-headers-caption").to_owned(),
                }),
        );
        Some(bar)
    }
}

/// `text` as an HTML attribute's value (in double quotes).
fn escape_attribute(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '"' => out.push_str("&quot;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            ch => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
impl Composer {
    /// Types `text` into the custom headers' editor, opening it first.
    pub(in crate::display::ui) fn type_headers(
        &mut self,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.open_headers(window, cx);
        let input = self.headers.as_ref().expect("open").input.clone();
        input.update(cx, |s, cx| s.set_text(text.to_owned(), window, cx));
    }
    pub(in crate::display::ui) fn headers_error(&self) -> Option<String> {
        self.headers_problem()
    }
    pub(in crate::display::ui) fn source_files_for_test(&self) -> Vec<String> {
        self.source_files.clone()
    }
}
