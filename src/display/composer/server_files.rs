//! Attach from Server Files: the files a JMAP account's server keeps
//! (draft-ietf-jmap-filenode), the newest first, any of them attached as
//! a copy among the draft's own files. Listing and downloading run off
//! the window's thread.
use super::*;
use crate::sync::jmap::ServerFile;

/// The panel, while it's open.
pub(super) struct ServerFilesPanel {
    /// The files listed; `None` while reading them.
    pub(super) files: Option<Vec<ServerFile>>,
    pub(super) error: Option<String>,
    /// Files (by id) being attached.
    pub(super) attaching: Vec<String>,
}

impl Composer {
    /// Whether the draft's account keeps files on its server.
    pub(super) fn offers_server_files(&self) -> bool {
        self.accounts
            .iter()
            .find(|a| a.id == self.draft.account)
            .is_some_and(|a| self.backend.jmap_keeps_files(a))
    }

    /// Opens Attach from Server Files (its files read at once), or closes it.
    pub(super) fn toggle_server_files(&mut self, cx: &mut Context<Self>) {
        if self.server_files.take().is_some() {
            cx.notify();
            return;
        }
        let Some(a) = self
            .accounts
            .iter()
            .find(|a| a.id == self.draft.account)
            .cloned()
        else {
            return;
        };
        self.server_files = Some(ServerFilesPanel {
            files: None,
            error: None,
            attaching: Vec::new(),
        });
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move { backend.jmap_server_files(&a) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(panel) = this.server_files.as_mut() {
                    match found {
                        Ok(files) => panel.files = Some(files),
                        Err(e) => panel.error = Some(format!("{e:#}")),
                    }
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    /// Attaches `file`: copied from the server among the draft's files.
    fn attach_server_file(&mut self, file: ServerFile, cx: &mut Context<Self>) {
        let Some(a) = self
            .accounts
            .iter()
            .find(|a| a.id == self.draft.account)
            .cloned()
        else {
            return;
        };
        let Some(panel) = self.server_files.as_mut() else {
            return;
        };
        if panel.attaching.contains(&file.id) {
            return;
        }
        panel.attaching.push(file.id.clone());
        let (backend, draft) = (self.backend.clone(), self.draft.id.clone());
        cx.spawn(async move |this, cx| {
            let id = file.id.clone();
            let got = cx
                .background_executor()
                .spawn(async move { backend.attach_server_file(&a, &draft, &file) })
                .await;
            let _ = this.update(cx, |this, cx| {
                if let Some(panel) = this.server_files.as_mut() {
                    panel.attaching.retain(|x| *x != id);
                    if let Err(e) = &got {
                        panel.error = Some(format!("{e:#}"));
                    }
                }
                if let Ok(path) = got {
                    this.add_files(vec![path], cx);
                }
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    pub(super) fn server_files_panel(&mut self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let c = self.colors;
        let mobile = self.mobile;
        let panel = self.server_files.as_ref()?;
        let body = match (&panel.files, &panel.error) {
            (_, Some(e)) => div()
                .id("server-files-error")
                .text_size(px(12.))
                .text_color(rgb(c.danger))
                .child(e.clone()),
            (None, None) => div()
                .id("server-files-reading")
                .text_size(px(12.))
                .text_color(rgb(c.muted))
                .child(t!("composer-server-files-reading")),
            (Some(files), None) if files.is_empty() => div()
                .id("server-files-none")
                .text_size(px(12.))
                .text_color(rgb(c.muted))
                .child(t!("composer-server-files-none")),
            (Some(files), None) => {
                let mut list = div()
                    .id("server-files-list")
                    .debug_selector(|| "server-files-list".into())
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .max_h(px(320.))
                    .overflow_y_scroll();
                for (i, f) in files.iter().enumerate() {
                    let busy = panel.attaching.contains(&f.id);
                    let file = f.clone();
                    let id = format!("server-file-{i}");
                    list = list.child(
                        div()
                            .id(SharedString::from(id.clone()))
                            .debug_selector(move || id)
                            .role(Role::Button)
                            .aria_label(t!("composer-server-files-attach", name = f.name.clone()))
                            .focusable()
                            .tab_stop(true)
                            .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                            .min_h(px(if mobile {
                                super::super::mobile::TOUCH
                            } else {
                                28.
                            }))
                            .px_2()
                            .flex()
                            .items_center()
                            .gap_2()
                            .rounded(px(radius_sm()))
                            .cursor_pointer()
                            .text_size(px(12.))
                            .hover(move |s| s.bg(rgb(c.soft)))
                            .when(busy, |d| d.opacity(0.6))
                            .child(icon_el("paperclip", 12., c.muted))
                            .child(div().flex_1().min_w_0().truncate().child(f.name.clone()))
                            .child(
                                div()
                                    .flex_shrink_0()
                                    .text_color(rgb(c.muted))
                                    .child(super::super::human_size(f.size)),
                            )
                            .on_click(cx.listener(move |t, _, _, cx| {
                                t.attach_server_file(file.clone(), cx)
                            })),
                    );
                }
                list
            }
        };
        Some(
            self.popup("server-files-panel", 400., cx, |t, cx| {
                t.server_files = None;
                cx.notify();
            })
            .p_3()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("upload", 15., c.accent))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(14.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(t!("composer-server-files-title")),
                    )
                    .child(self.icon_button(
                        "server-files-close",
                        "close",
                        t!("composer-available-close"),
                        false,
                        cx,
                        |t, _, cx| {
                            t.server_files = None;
                            cx.notify();
                        },
                    )),
            )
            .child(body),
        )
    }
}
