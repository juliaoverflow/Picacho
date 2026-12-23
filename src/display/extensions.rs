//! Extensions in the window (`manage::rule_effects::extensions`): Settings
//! → Rules & Layout lists those installed, what each is given and may do,
//! and allows each on this computer; the rule form offers them as Send to
//! Extension; a message's menu sends it to an allowed one at once.
//!
//! What's installed is read off the window's thread (`load_extensions`) as
//! the page opens, at start and after allowing one, and kept in `ExtView`
//! for drawing: nothing is read from disk while drawing.
use super::*;
use crate::manage::rule_effects::extensions::{self, Extension, Read, Write, confine};

/// What's known of the extensions installed, as last read.
#[derive(Default)]
pub(super) struct ExtView {
    pub(super) installed: Vec<Extension>,
    /// Folders whose manifest couldn't be read, with why.
    problems: Vec<(String, String)>,
    /// The ids of those allowed on this computer as their manifests say now.
    allowed: HashSet<String>,
    /// Read at least once.
    pub(super) loaded: bool,
    /// Where they're installed.
    dir: std::path::PathBuf,
    /// Messages being handed to an extension from a menu.
    running: usize,
    /// What confining extensions does on this computer.
    confinement: confine::Confinement,
}

impl ExtView {
    /// Whether the extension `id` is installed and allowed, as last read.
    pub(super) fn allowed(&self, id: &str) -> bool {
        self.allowed.contains(id)
    }
    /// The installed extension `id`'s name, else the id itself.
    pub(super) fn name_of(&self, id: &str) -> String {
        self.installed
            .iter()
            .find(|e| e.id == id)
            .map_or_else(|| id.to_owned(), |e| e.name.clone())
    }
}

/// What the extensions' settings and menus do.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum ExtAction {
    /// Reads what's installed again.
    Refresh,
    /// Allows an extension on this computer (as its manifest says now), or
    /// stops allowing it.
    Allow(String, bool),
    /// Shows the extensions' folder in the file manager (made if missing).
    Reveal,
    /// Hands these messages (ids) to an extension (its id), now.
    Send(Vec<String>, String),
}

/// A permission's words.
fn read_label(r: Read) -> &'static str {
    match r {
        Read::Text => t!("organize-extensions-reads-text"),
        Read::Source => t!("organize-extensions-reads-source"),
    }
}
fn write_label(w: Write) -> &'static str {
    match w {
        Write::Mark => t!("organize-extensions-writes-mark"),
        Write::Star => t!("organize-extensions-writes-star"),
        Write::Label => t!("organize-extensions-writes-label"),
        Write::Note => t!("organize-extensions-writes-note"),
    }
}

/// What an extension is given and may do, in words.
pub(super) fn permissions(e: &Extension) -> String {
    let reads: Vec<&str> = std::iter::once(t!("organize-extensions-reads-envelope"))
        .chain(e.read.iter().map(|r| read_label(*r)))
        .collect();
    let writes: Vec<&str> = e.write.iter().map(|w| write_label(*w)).collect();
    let mut out = if writes.is_empty() {
        t!(
            "organize-extensions-permissions-read-only",
            reads = reads.join(", ")
        )
    } else {
        t!(
            "organize-extensions-permissions",
            reads = reads.join(", "),
            writes = writes.join(", ")
        )
    };
    if e.network {
        out.push(' ');
        out.push_str(t!("organize-extensions-uses-network"));
    }
    if !e.writes_to.is_empty() {
        let places: Vec<String> = e
            .writes_to
            .iter()
            .map(|p| p.display().to_string())
            .collect();
        out.push(' ');
        out.push_str(&t!(
            "organize-extensions-writes-to",
            places = places.join(", ")
        ));
    }
    out
}

impl MailApp {
    /// Reads the extensions installed and which are allowed, off the
    /// window's thread.
    pub(super) fn load_extensions(&mut self, cx: &mut Context<Self>) {
        if !extensions::AVAILABLE {
            return;
        }
        self.task(
            cx,
            |b| {
                let dir = extensions::dir_for(&b.store);
                let (installed, problems) = extensions::installed(&dir);
                let allowed: HashSet<String> = installed
                    .iter()
                    .filter(|e| extensions::approved(&b.store, e))
                    .map(|e| e.id.clone())
                    .collect();
                Ok((dir, installed, problems, allowed, confine::available()))
            },
            |this, result, cx| {
                if let Ok((dir, installed, problems, allowed, confinement)) = result {
                    let view = &mut this.ext_view;
                    view.confinement = confinement;
                    view.dir = dir;
                    view.installed = installed;
                    view.problems = problems;
                    view.allowed = allowed;
                    view.loaded = true;
                    // The rule form's choice, while it's one installed.
                    let chosen = &this.org_ui.extension;
                    if !this.ext_view.installed.iter().any(|e| &e.id == chosen) {
                        this.org_ui.extension = this
                            .ext_view
                            .installed
                            .first()
                            .map(|e| e.id.clone())
                            .unwrap_or_default();
                    }
                }
                cx.notify();
            },
        );
    }

    pub(super) fn extension_action(
        &mut self,
        action: ExtAction,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            ExtAction::Refresh => self.load_extensions(cx),
            ExtAction::Allow(id, on) => {
                self.task(
                    cx,
                    move |b| {
                        if on {
                            extensions::approve(&b.store, [id.as_str()]);
                        } else {
                            extensions::revoke(&b.store, &id);
                        }
                        Ok(())
                    },
                    |this, _, cx| this.load_extensions(cx),
                );
            }
            ExtAction::Reveal => {
                self.task(
                    cx,
                    |b| {
                        let dir = extensions::dir_for(&b.store);
                        if crate::sys::fs::symlink_metadata(&dir).is_err() {
                            crate::manage::paths::create_private(&dir)?;
                        }
                        Ok(dir)
                    },
                    |this, result, cx| match result {
                        Ok(dir) => cx.reveal_path(&dir),
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            }
            ExtAction::Send(ids, id) => self.send_to_extension(ids, id, cx),
        }
        cx.notify();
    }

    /// Hands messages to the extension `id`, one after another, and does
    /// what its answers may do; says what it answered, or why it failed.
    fn send_to_extension(&mut self, ids: Vec<String>, id: String, cx: &mut Context<Self>) {
        if self.wait_for_rows(&ids, cx, {
            let (ids, id) = (ids.clone(), id.clone());
            move |this, cx| this.send_to_extension(ids, id, cx)
        }) {
            return;
        }
        let groups = self.mail_by_account(&ids);
        if groups.is_empty() {
            return;
        }
        let name = self.ext_view.name_of(&id);
        self.ext_view.running += 1;
        self.status = t!("organize-extensions-sending", name = name.clone());
        self.error = false;
        self.task(
            cx,
            move |b| {
                let e = extensions::find(&extensions::dir_for(&b.store), &id)?;
                anyhow::ensure!(
                    extensions::approved(&b.store, &e),
                    t!("rule-effects-extension-not-allowed", name = e.name.clone())
                );
                let mut last_log = None;
                let mut refused = 0;
                let mut done = 0;
                for (a, mails) in groups {
                    for m in mails {
                        let direction = if m.folder == Folder::Sent {
                            "sent"
                        } else {
                            "incoming"
                        };
                        let reply = extensions::invoke(
                            &b,
                            &e,
                            &a,
                            &m,
                            extensions::Trigger::Menu,
                            direction,
                            None,
                            None,
                        )?;
                        extensions::apply(&b, &a, &m, &reply)?;
                        refused += reply.refused;
                        last_log = reply.log.or(last_log);
                        done += 1;
                    }
                }
                Ok((e.name, done, refused, last_log))
            },
            |this, result, cx| {
                this.ext_view.running = this.ext_view.running.saturating_sub(1);
                match result {
                    Ok((name, done, refused, log)) => {
                        let mut text = match log {
                            Some(log) => t!("organize-extensions-answered", name = name, log = log),
                            None => t!("organize-extensions-sent", name = name, count = done),
                        };
                        if refused > 0 {
                            text.push(' ');
                            text.push_str(&t!("organize-extensions-refused", count = refused));
                        }
                        this.notice(text, false, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                this.reload_cached(cx);
                this.refresh_counts(cx);
            },
        );
    }

    /// A message menu's Send to entries: one for each extension allowed
    /// here, as last read.
    pub(super) fn extension_entries(&self, ids: &[String]) -> Vec<Entry> {
        if !extensions::AVAILABLE || ids.is_empty() {
            return Vec::new();
        }
        self.ext_view
            .installed
            .iter()
            .filter(|e| self.ext_view.allowed(&e.id))
            .map(|e| {
                entry(
                    t!("organize-extensions-send-to", name = e.name.clone()),
                    "external-link",
                    Action::Extension(ExtAction::Send(ids.to_vec(), e.id.clone())),
                )
            })
            .collect()
    }

    /// Settings → Rules & Layout's Extensions: each installed with what it's
    /// given and may do and whether it's allowed here, those that can't be
    /// read and why, and where to put them.
    pub(super) fn extension_settings(&self, cx: &Context<Self>) -> Div {
        if !extensions::AVAILABLE {
            return div();
        }
        let c = self.colors();
        let act = Action::Extension;
        let view = &self.ext_view;
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let mut rows = Rows::new();
        for (i, e) in view.installed.iter().enumerate() {
            let allowed = view.allowed(&e.id);
            let mut caption = e.description.clone();
            if !caption.is_empty() {
                caption.push(' ');
            }
            caption.push_str(&permissions(e));
            rows = rows.row(
                div()
                    .id(SharedString::from(format!("extension-row-{i}")))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(self.setting_row(
                        &e.name,
                        &caption,
                        self.switch(
                            format!("extension-allowed-{i}"),
                            allowed,
                            act(ExtAction::Allow(e.id.clone(), !allowed)),
                            cx,
                        ),
                    ))
                    .when(!allowed, |d| {
                        d.child(small(t!("organize-extensions-not-allowed").to_owned()))
                    }),
            );
        }
        for (i, (id, why)) in view.problems.iter().enumerate() {
            rows = rows.row(
                div()
                    .id(SharedString::from(format!("extension-problem-{i}")))
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(format!("{id}: {why}")),
            );
        }
        let mut intro = if view.installed.is_empty() && view.problems.is_empty() {
            t!("organize-extensions-none", path = view.dir.display())
        } else {
            t!("organize-extensions-intro", path = view.dir.display())
        };
        intro.push(' ');
        intro.push_str(match view.confinement {
            confine::Confinement {
                files: true,
                network: true,
            } => t!("organize-extensions-confined"),
            confine::Confinement { files: true, .. } => t!("organize-extensions-confined-files"),
            _ => t!("organize-extensions-not-confined"),
        });
        rows = rows.row(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(div().flex_1().min_w(px(220.)).child(small(intro)))
                .when(!self.mobile.on, |d| {
                    d.child(self.button(
                        "extensions-reveal",
                        t!("organize-extensions-show-folder"),
                        "folder-open",
                        act(ExtAction::Reveal),
                        false,
                        cx,
                    ))
                })
                .child(self.button(
                    "extensions-refresh",
                    t!("ui-refresh"),
                    "refresh",
                    act(ExtAction::Refresh),
                    false,
                    cx,
                )),
        );
        self.settings_group(t!("organize-extensions-title"), rows)
    }
}

#[cfg(all(test, unix))]
#[path = "extensions_tests.rs"]
mod tests;
