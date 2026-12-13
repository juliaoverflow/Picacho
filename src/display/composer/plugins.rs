//! Plugins' buttons in the composer's toolbar (`manage::plugins`): the
//! buttons of the plugins allowed (`plugins::ComposerButtons`, kept by the
//! app), each handing the plugin the draft where it reads drafts, and
//! writing what it answers into the draft where it may.
use super::*;
use crate::display::ui::plugins::{ComposerButtons, open_web};
use crate::manage::plugins::{self, ComposeEdit};

impl Composer {
    /// The plugins' buttons, for the toolbar.
    pub(super) fn plugin_buttons(&self, cx: &Context<Self>) -> Vec<Stateful<Div>> {
        let Some(buttons) = cx.try_global::<ComposerButtons>() else {
            return Vec::new();
        };
        let c = self.colors;
        let running = self.plugin_running.clone();
        buttons
            .0
            .iter()
            .map(|(plugin, button)| {
                let id = format!("plugin-{plugin}-{}", button.id);
                let busy = running.as_deref() == Some(id.as_str());
                let label = button.label.clone();
                let (plugin, button_id) = (plugin.clone(), button.id.clone());
                div()
                    .id(SharedString::from(id.clone()))
                    .debug_selector(move || format!("compose-{id}"))
                    .role(Role::Button)
                    .aria_label(label.clone())
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                    .size(px(if self.mobile {
                        super::mobile::TOUCH
                    } else {
                        28.
                    }))
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(radius_sm()))
                    .cursor_pointer()
                    .when(busy, |d| d.bg(rgb(c.soft)).opacity(0.6))
                    .hover(move |s| s.bg(rgb(c.border)))
                    .active(|s| s.opacity(0.7))
                    .child(icon_el(
                        button.icon(),
                        if self.mobile { 20. } else { 15. },
                        c.muted,
                    ))
                    .tooltip(move |w, cx| Tooltip::new(label.clone()).build(w, cx))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, w, cx| {
                        cx.stop_propagation();
                        this.run_plugin_button(plugin.clone(), button_id.clone(), w, cx);
                    }))
            })
            .collect()
    }

    /// Asks plugin `plugin` about its button `button` with the draft, off
    /// the window's thread, and writes in what it answers.
    pub(in crate::display::ui) fn run_plugin_button(
        &mut self,
        plugin: String,
        button: String,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.plugin_running.is_some() {
            return;
        }
        let draft = self.snapshot(cx);
        let Some(account) = self
            .accounts
            .iter()
            .find(|a| a.id == draft.account)
            .cloned()
        else {
            return;
        };
        let info = plugins::DraftInfo {
            from: account.email.clone(),
            to: draft.to,
            cc: draft.cc,
            subject: draft.subject,
            text: draft.body,
        };
        self.plugin_running = Some(format!("plugin-{plugin}-{button}"));
        self.plugin_notice = None;
        self.error = None;
        let backend = self.backend.clone();
        let plugin_id = plugin.clone();
        let task = cx.background_executor().spawn(async move {
            plugins::run(
                &backend,
                &plugin,
                plugins::Event::Compose {
                    account,
                    button,
                    draft: info,
                },
            )
        });
        cx.spawn_in(w, async move |this, cx| {
            let result = task.await;
            let _ = this.update_in(cx, |this, w, cx| {
                this.plugin_running = None;
                match result {
                    Ok(response) => {
                        for edit in response.compose {
                            this.apply_plugin_edit(edit, w, cx);
                        }
                        if let Some(url) = &response.open {
                            open_web(url, cx);
                        }
                        if let Some(notice) = response.notice {
                            this.plugin_notice = Some(notice);
                        }
                        if !response.ask.is_empty() {
                            cx.emit(ComposerEvent::PluginAsk(plugin_id.clone(), response.ask));
                        }
                    }
                    Err(e) => this.error = Some(format!("{e:#}")),
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn apply_plugin_edit(&mut self, edit: ComposeEdit, w: &mut Window, cx: &mut Context<Self>) {
        let append = |field: &Entity<InputState>, address: &str, w: &mut Window, cx: &mut App| {
            let now = field
                .read(cx)
                .value()
                .trim()
                .trim_end_matches(',')
                .to_owned();
            let next = if now.is_empty() {
                address.to_owned()
            } else {
                format!("{now}, {address}")
            };
            field.update(cx, |f, cx| f.set_value(next, w, cx));
        };
        match edit {
            ComposeEdit::Insert { text } => {
                let text = if self.editing_source() {
                    text.replace('&', "&amp;")
                        .replace('<', "&lt;")
                        .replace('>', "&gt;")
                } else {
                    text
                };
                self.type_at_caret(&text, w, cx);
            }
            ComposeEdit::SetSubject { subject } => {
                self.subject.update(cx, |f, cx| f.set_value(subject, w, cx));
            }
            ComposeEdit::AddTo { address } => {
                let field = self.recipients[TO].clone();
                append(&field, &address, w, cx);
            }
            ComposeEdit::AddCc { address } => {
                self.show_cc = true;
                let field = self.recipients[CC].clone();
                append(&field, &address, w, cx);
            }
        }
        self.schedule_rules(w, cx);
    }
}
