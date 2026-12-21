//! Toolbars as laid out (`manage::toolbar`): the reader's buttons drawn in
//! the order chosen, each only where it applies to the open message, and
//! Settings → Appearance → Toolbars, which adds, removes and reorders them.
use super::*;
use crate::manage::toolbar::{Bar, Labels, Tool};

#[derive(Clone, Debug, PartialEq)]
pub(super) enum ToolbarAction {
    /// Lists what can be added to a toolbar.
    AddMenu(Bar),
    Add(Bar, Tool),
    /// Takes the tool at this place off a toolbar.
    Remove(Bar, usize),
    /// Moves the tool at this place by so many places.
    Shift(Bar, usize, isize),
    /// Lays a toolbar out as Picacho's default.
    Reset(Bar),
    SetLabels(Labels),
    /// The open message's whole menu (a toolbar's More button).
    More(String),
}

impl MailApp {
    pub(super) fn toolbar_action(
        &mut self,
        action: ToolbarAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            ToolbarAction::AddMenu(bar) => {
                let entries: Vec<Entry> = self
                    .toolbars
                    .addable(bar)
                    .into_iter()
                    // A phone without the system's printing can't print
                    // from its bar.
                    .filter(|t| {
                        *t != Tool::Print
                            || bar != Bar::MobileReader
                            || crate::display::html::print::printing_available()
                    })
                    .map(|t| {
                        entry(
                            t.label(),
                            t.icon(),
                            Action::Toolbar(ToolbarAction::Add(bar, t)),
                        )
                    })
                    .collect();
                if !entries.is_empty() {
                    self.open_menu_here(entries, w, cx);
                }
                return;
            }
            ToolbarAction::Add(bar, tool) => {
                if !self.toolbars.add(bar, tool) {
                    self.notice(t!("toolbar-full"), true, cx);
                    return;
                }
            }
            ToolbarAction::Remove(bar, i) => self.toolbars.remove(bar, i),
            ToolbarAction::Shift(bar, i, by) => self.toolbars.shift(bar, i, by),
            ToolbarAction::Reset(bar) => self.toolbars.reset(bar),
            ToolbarAction::SetLabels(labels) => self.toolbars.labels = labels,
            ToolbarAction::More(id) => {
                let mut entries = self.mail_entries(&id);
                entries.push(Entry::Separator);
                entries.push(entry(
                    t!("mobile-reader-message-details"),
                    "info",
                    Action::ToggleDetails,
                ));
                entries.push(entry(t!("ui-show-raw"), "code", Action::ShowOriginal));
                entries.push(entry(
                    t!("ui-text-encoding"),
                    "languages",
                    Action::CharsetMenu,
                ));
                if self
                    .selected_mail()
                    .is_some_and(|m| m.languages().len() > 1)
                {
                    entries.push(entry(
                        t!("ui-message-language"),
                        "languages",
                        Action::LanguageMenu,
                    ));
                }
                self.open_menu_here(entries, w, cx);
                return;
            }
        }
        self.toolbars.save(&self.backend.store);
        cx.notify();
    }

    /// The reader toolbar's buttons for `m`, as laid out; `compact` while
    /// the window is narrow (Reply, Reply all and Forward lose their names,
    /// unless names are always shown).
    pub(super) fn reader_tools(
        &self,
        m: &Mail,
        compact: bool,
        cx: &Context<Self>,
    ) -> Vec<AnyElement> {
        let c = self.colors();
        let labels = self.toolbars.labels;
        // A button: its name always (`IconsAndText`), never (`IconsOnly`),
        // or (`Auto`) for the few `named` while there's room. `tip` is its
        // tooltip without a name beside it, with `shortcut`'s keys.
        let button = |id: &'static str,
                      tool: Tool,
                      text: &str,
                      tip: &str,
                      shortcut: Option<&str>,
                      named: bool,
                      action: Action| {
            let show_text = match labels {
                Labels::IconsAndText => true,
                Labels::IconsOnly => false,
                Labels::Auto => named && !compact,
            };
            let label: String = if show_text {
                text.to_owned()
            } else {
                let tip = format!("@{}", tip.trim_start_matches('@'));
                match shortcut {
                    Some(name) => shortcuts::tip(&tip, name, cx),
                    None => tip,
                }
            };
            self.button(id, &label, tool.icon(), action, false, cx)
                .into_any_element()
        };
        let pop = self
            .account_of(m)
            .is_some_and(|a| a.provider == Provider::Pop3);
        let mut out = Vec::new();
        for tool in self.toolbars.tools(Bar::Reader) {
            let el = match tool {
                Tool::Reply => Some(button(
                    "reply",
                    tool,
                    t!("reader-reply"),
                    t!("reader-reply"),
                    Some("reply"),
                    true,
                    Action::Reply(false),
                )),
                Tool::ReplyAll => Some(button(
                    "reply-all",
                    tool,
                    t!("reader-reply-all-2"),
                    t!("reader-reply-all"),
                    Some("reply-all"),
                    true,
                    Action::Reply(true),
                )),
                // Mail from a mailing list that takes posts by mail.
                Tool::ReplyList => crate::manage::list_headers::post_address(m.list_links())
                    .is_some()
                    .then(|| {
                        button(
                            "reply-list",
                            tool,
                            tool.label(),
                            t!("reader-reply-list"),
                            Some("reply-list"),
                            false,
                            Action::ReplyTo(m.id.clone(), super::compose::REPLY_LIST),
                        )
                    }),
                Tool::Forward => Some(button(
                    "forward",
                    tool,
                    t!("reader-forward"),
                    t!("reader-forward"),
                    Some("forward"),
                    true,
                    Action::Forward,
                )),
                // A draft was sent to nobody: nothing to redirect.
                Tool::Redirect => (m.folder != Folder::Drafts).then(|| {
                    button(
                        "redirect",
                        tool,
                        tool.label(),
                        t!("toolbar-tool-redirect"),
                        Some("redirect"),
                        false,
                        Action::Redirect(m.id.clone()),
                    )
                }),
                // A draft opens as itself.
                Tool::EditAsNew => (m.folder != Folder::Drafts).then(|| {
                    button(
                        "edit-as-new",
                        tool,
                        tool.label(),
                        t!("toolbar-tool-edit-as-new"),
                        Some("edit-as-new"),
                        false,
                        Action::ReplyTo(m.id.clone(), super::compose::EDIT_AS_NEW),
                    )
                }),
                Tool::Print => Some(button(
                    "print",
                    tool,
                    tool.label(),
                    t!("toolbar-tool-print"),
                    Some("print"),
                    false,
                    Action::Tools(super::tools::ToolAction::Print(m.id.clone())),
                )),
                Tool::OpenWindow => Some(button(
                    "open-window",
                    tool,
                    tool.label(),
                    t!("reader-open-in-new-window"),
                    Some("open-in-window"),
                    false,
                    Action::OpenWindow(m.id.clone()),
                )),
                // Archived mail has nowhere to be archived to.
                Tool::Archive => (m.folder != Folder::Archive).then(|| {
                    button(
                        "archive",
                        tool,
                        tool.label(),
                        t!("reader-archive-message"),
                        Some("archive"),
                        false,
                        Action::Move(Folder::Archive),
                    )
                }),
                Tool::Snooze => {
                    (!pop && !matches!(m.folder, Folder::Drafts | Folder::Sent)).then(|| {
                        button(
                            "snooze",
                            tool,
                            tool.label(),
                            t!("reader-snooze-until"),
                            None,
                            false,
                            Action::SnoozeMenu(vec![m.id.clone()]),
                        )
                    })
                }
                // Sent mail: be reminded if nobody replies.
                Tool::FollowUp => (m.folder == Folder::Sent && !m.message_id.trim().is_empty())
                    .then(|| {
                        button(
                            "follow-up",
                            tool,
                            tool.label(),
                            t!("reader-remind-me-if-no-reply"),
                            None,
                            false,
                            Action::FollowUpMenu(m.id.clone()),
                        )
                    }),
                Tool::AddToTasks => Some(button(
                    "add-to-tasks",
                    tool,
                    tool.label(),
                    t!("tasks-add-to-tasks-button"),
                    None,
                    false,
                    Action::Tasks(super::tasks::TaskAction::FromMail(m.id.clone(), None)),
                )),
                Tool::ToggleRead => Some(button(
                    "read",
                    tool,
                    tool.label(),
                    t!("reader-mark-read-unread"),
                    Some("toggle-read"),
                    false,
                    Action::Read(m.id.clone()),
                )),
                // In the Trash or Spam, as the message's menu does: delete
                // it for good (after asking) rather than move it where it is.
                Tool::Trash if matches!(m.folder, Folder::Trash | Folder::Junk) => Some(button(
                    "delete-forever",
                    tool,
                    t!("reader-delete-permanently").trim_start_matches('@'),
                    t!("reader-delete-permanently"),
                    None,
                    false,
                    Action::DeleteForever(vec![m.id.clone()]),
                )),
                Tool::Trash => Some(button(
                    "trash",
                    tool,
                    tool.label(),
                    t!("reader-move-to-trash-2"),
                    Some("delete"),
                    false,
                    Action::Move(Folder::Trash),
                )),
                // In Spam: back to the inbox.
                Tool::Spam if m.folder == Folder::Junk => Some(button(
                    "not-spam",
                    tool,
                    t!("toolbar-not-spam"),
                    t!("toolbar-not-spam"),
                    None,
                    false,
                    Action::Move(Folder::Inbox),
                )),
                Tool::Spam => Some(button(
                    "spam",
                    tool,
                    tool.label(),
                    t!("reader-move-to-spam"),
                    Some("move-to-spam"),
                    false,
                    Action::Move(Folder::Junk),
                )),
                Tool::MoveToFolder => self
                    .move_folder_entry("", MoveTarget::Mail(vec![m.id.clone()]))
                    .is_some()
                    .then(|| {
                        button(
                            "move-to-folder",
                            tool,
                            tool.label(),
                            t!("reader-move-to-folder"),
                            None,
                            false,
                            Action::MoveMenu(MoveTarget::Mail(vec![m.id.clone()])),
                        )
                    }),
                Tool::Star => Some(button(
                    "star",
                    tool,
                    if m.starred {
                        t!("reader-unstar")
                    } else {
                        t!("reader-star")
                    },
                    if m.starred {
                        t!("reader-unstar")
                    } else {
                        t!("reader-star")
                    },
                    Some("toggle-star"),
                    false,
                    Action::Star(m.id.clone()),
                )),
                Tool::ShowOriginal => Some(button(
                    "show-original",
                    tool,
                    tool.label(),
                    t!("ui-show-raw"),
                    None,
                    false,
                    Action::ShowOriginal,
                )),
                // Read Aloud, or Pause and Resume while this message is read.
                Tool::ReadAloud => {
                    let (label, icon) = self.read_aloud_tool(&m.id);
                    let show_text = match labels {
                        Labels::IconsAndText => true,
                        Labels::IconsOnly | Labels::Auto => false,
                    };
                    let shown = if show_text {
                        label.to_owned()
                    } else {
                        shortcuts::tip(
                            &format!("@{}", label.trim_start_matches('@')),
                            "read-aloud",
                            cx,
                        )
                    };
                    Some(
                        self.button(
                            "read-aloud",
                            &shown,
                            icon,
                            Action::ReadAloud(super::read_aloud::ReadAloudAction::Message(
                                m.id.clone(),
                            )),
                            false,
                            cx,
                        )
                        .into_any_element(),
                    )
                }
                Tool::More => Some(button(
                    "reader-more",
                    tool,
                    tool.label(),
                    t!("toolbar-tool-more"),
                    None,
                    false,
                    Action::Toolbar(ToolbarAction::More(m.id.clone())),
                )),
                Tool::Spacer => Some(div().flex_1().into_any_element()),
                Tool::Separator => Some(
                    div()
                        .w(px(1.))
                        .h(px(20.))
                        .mx_1()
                        .flex_shrink_0()
                        .bg(rgb(c.border))
                        .into_any_element(),
                ),
                Tool::Unknown => None,
            };
            out.extend(el);
        }
        out
    }

    /// Settings → Appearance → Toolbars: the toolbar this device shows (the
    /// window's reader toolbar, or a phone's bar below the message), as it
    /// looks, then each of its tools to move or take off, what to add, and
    /// (on a desktop) whether buttons show their names.
    pub(super) fn toolbar_rows(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let bar = if self.mobile.on {
            Bar::MobileReader
        } else {
            Bar::Reader
        };
        let tools = self.toolbars.tools(bar);
        let act = |a: ToolbarAction| Action::Toolbar(a);
        let key = bar.key();

        // How it looks.
        let preview = div()
            .id(SharedString::from(format!("toolbar-preview-{key}")))
            .debug_selector(move || format!("toolbar-preview-{key}"))
            .role(Role::Toolbar)
            .aria_label(bar.label())
            .w_full()
            .min_w_0()
            .h(px(44.))
            .px_2()
            .flex()
            .items_center()
            .gap_1()
            .overflow_hidden()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.surface))
            .when(bar == Bar::MobileReader, |d| d.justify_around())
            .children(tools.iter().map(|t| {
                match t {
                    Tool::Spacer => div().flex_1().into_any_element(),
                    Tool::Separator => div()
                        .w(px(1.))
                        .h(px(18.))
                        .mx_1()
                        .flex_shrink_0()
                        .bg(rgb(c.border))
                        .into_any_element(),
                    t => {
                        let named = match self.toolbars.labels {
                            Labels::IconsAndText => bar == Bar::Reader,
                            Labels::Auto => {
                                bar == Bar::Reader
                                    && matches!(t, Tool::Reply | Tool::ReplyAll | Tool::Forward)
                            }
                            Labels::IconsOnly => false,
                        };
                        div()
                            .h(px(30.))
                            .px_2()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(icon_el(t.icon(), 15., c.muted))
                            .when(named, |d| d.child(t.label()))
                            .into_any_element()
                    }
                }
            }));

        let mut rows = Rows::new()
            .row(self.setting_label(bar.label(), t!("toolbar-caption")))
            .row(preview);
        let last = tools.len().saturating_sub(1);
        for (i, tool) in tools.iter().enumerate() {
            let selector = format!("toolbar-{key}-{i}");
            let small =
                |id: String, tip: &'static str, icon: &'static str, action, enabled: bool| {
                    self.button(id, &format!("@{tip}"), icon, action, false, cx)
                        .h(px(28.))
                        .w(px(28.))
                        .when(!enabled, |d| d.opacity(0.35))
                };
            rows = rows.row(
                div()
                    .id(SharedString::from(selector.clone()))
                    .debug_selector(move || selector)
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(icon_el(tool.icon(), 16., c.muted))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(13.))
                            .child(tool.label()),
                    )
                    .child(small(
                        format!("toolbar-{key}-{i}-earlier"),
                        t!("toolbar-move-earlier"),
                        "arrow-up",
                        act(ToolbarAction::Shift(bar, i, -1)),
                        i > 0,
                    ))
                    .child(small(
                        format!("toolbar-{key}-{i}-later"),
                        t!("toolbar-move-later"),
                        "arrow-down",
                        act(ToolbarAction::Shift(bar, i, 1)),
                        i < last,
                    ))
                    .child(small(
                        format!("toolbar-{key}-{i}-remove"),
                        t!("toolbar-remove"),
                        "x",
                        act(ToolbarAction::Remove(bar, i)),
                        true,
                    )),
            );
        }
        if tools.is_empty() {
            rows = rows.row(
                div()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(t!("toolbar-empty")),
            );
        }
        let full = tools.len() >= bar.most();
        rows = rows.row(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .when(!full && !self.toolbars.addable(bar).is_empty(), |d| {
                    d.child(self.button(
                        SharedString::from(format!("toolbar-{key}-add")),
                        t!("toolbar-add"),
                        "plus",
                        act(ToolbarAction::AddMenu(bar)),
                        false,
                        cx,
                    ))
                })
                .when(full, |d| {
                    d.child(
                        div()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("toolbar-full")),
                    )
                })
                .child(div().flex_1())
                .when(!self.toolbars.is_default(bar), |d| {
                    d.child(self.button(
                        SharedString::from(format!("toolbar-{key}-reset")),
                        t!("toolbar-reset"),
                        "rotate-ccw",
                        act(ToolbarAction::Reset(bar)),
                        false,
                        cx,
                    ))
                }),
        );
        if bar == Bar::Reader {
            let labels = self
                .segmented(
                    "toolbar-labels",
                    Labels::ALL
                        .iter()
                        .map(|l| {
                            (
                                l.label().to_owned(),
                                act(ToolbarAction::SetLabels(*l)),
                                self.toolbars.labels == *l,
                            )
                        })
                        .collect(),
                    cx,
                )
                .max_w(px(420.));
            rows =
                rows.row(self.setting(t!("toolbar-labels"), t!("toolbar-labels-caption"), labels));
        }
        rows
    }
}
