//! A Proton calendar's public links (Settings → Calendar, a calendar's
//! Links): addresses that serve it as a calendar feed to whoever has them,
//! with busy times only or every event's details. Each is listed with its
//! label, to copy, label again or delete; a new one is made with the access
//! and label chosen. The addresses are secrets: they're shown and copied,
//! never written to the log.
//!
//! And the calendars other Proton users share with your Proton accounts,
//! waiting to be accepted or declined (Settings → Calendar, read when the
//! page opens).
use super::*;
use crate::sync::proton::PublicLink;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum PublicLinksAction {
    /// Opens (or closes) calendar (href, name)'s links.
    Open(String, String),
    Close,
    /// The access the next link gives: every event, or busy times alone.
    Full(bool),
    Create,
    /// Deletes a link (its id).
    Delete(String),
    /// Labels a link (its id) as written in the label field.
    Label(String),
    /// Accepts (true) or declines a calendar shared with you: (calendar
    /// source, invitation id).
    Answer(String, String, bool),
}

pub(super) struct PublicLinksUi {
    /// The calendar whose links are open: (href, name).
    open: Option<(String, String)>,
    /// Its links; `None` while read.
    links: Option<Vec<PublicLink>>,
    full: bool,
    busy: bool,
    error: Option<String>,
    pub(super) purpose: LazyInput,
    /// Calendars shared with your Proton accounts, waiting: (calendar
    /// source, invitation); `None` until read.
    pub(super) invitations: Option<Vec<(String, crate::sync::proton::SharedInvitation)>>,
    answering: bool,
}

impl Default for PublicLinksUi {
    fn default() -> Self {
        Self {
            open: None,
            links: None,
            full: false,
            busy: false,
            error: None,
            purpose: LazyInput::new(|| t!("public-links-purpose-hint").into(), false),
            invitations: None,
            answering: false,
        }
    }
}

impl PublicLinksUi {
    pub(super) fn inputs(&self) -> [&LazyInput; 1] {
        [&self.purpose]
    }
}

/// What a job does before the links are read again.
enum Change {
    Create { full: bool, purpose: String },
    Delete(String),
    Label { id: String, purpose: String },
}

impl MailApp {
    pub(super) fn public_links_action(
        &mut self,
        action: PublicLinksAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use PublicLinksAction as A;
        let p = &mut self.public_links;
        match action {
            A::Open(href, name) => {
                if p.open.as_ref().is_some_and(|(h, _)| *h == href) {
                    p.open = None;
                } else {
                    p.open = Some((href, name));
                    p.links = None;
                    p.error = None;
                    p.full = false;
                    p.busy = false;
                    self.public_links_job(cx, None);
                }
            }
            A::Close => p.open = None,
            A::Full(full) => p.full = full,
            A::Create => {
                let purpose = p.purpose.text(cx);
                let full = p.full;
                p.purpose.update(w, cx, |s, w, cx| s.set_value("", w, cx));
                self.public_links_job(cx, Some(Change::Create { full, purpose }));
            }
            A::Delete(id) => self.public_links_job(cx, Some(Change::Delete(id))),
            A::Answer(source, id, accept) => self.answer_shared_calendar(source, id, accept, cx),
            A::Label(id) => {
                let purpose = p.purpose.text(cx);
                p.purpose.update(w, cx, |s, w, cx| s.set_value("", w, cx));
                self.public_links_job(cx, Some(Change::Label { id, purpose }));
            }
        }
        cx.notify();
    }

    /// Reads the calendars shared with your Proton accounts, where a
    /// calendar source is a Proton account's.
    pub(super) fn load_shared_calendars(&mut self, cx: &mut Context<Self>) {
        if !self.backend.has_proton_calendars() {
            self.public_links.invitations = None;
            return;
        }
        self.task(
            cx,
            |b| Ok(b.proton_calendar_invitations()),
            |this, result, cx| {
                if let Ok(list) = result {
                    this.public_links.invitations = Some(list);
                    cx.notify();
                }
            },
        );
    }

    fn answer_shared_calendar(
        &mut self,
        source: String,
        id: String,
        accept: bool,
        cx: &mut Context<Self>,
    ) {
        if self.public_links.answering {
            return;
        }
        self.public_links.answering = true;
        self.task(
            cx,
            move |b| {
                let verified = b.answer_proton_calendar_invitation(&source, &id, accept)?;
                Ok((verified, b.proton_calendar_invitations()))
            },
            move |this, result, cx| {
                this.public_links.answering = false;
                match result {
                    Ok((verified, list)) => {
                        this.public_links.invitations = Some(list);
                        let said = match (accept, verified) {
                            (false, _) => t!("public-links-declined"),
                            (true, Some(true)) => t!("public-links-accepted-verified"),
                            (true, _) => t!("public-links-accepted-unverified"),
                        };
                        this.notice(said, false, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Settings → Calendar: calendars shared with you, to accept or
    /// decline; none shown while there are none.
    pub(super) fn shared_calendars_group(&self, cx: &Context<Self>) -> Option<Div> {
        let list = self
            .public_links
            .invitations
            .as_ref()
            .filter(|l| !l.is_empty())?;
        let mut rows = Rows::new();
        for (i, (source, inv)) in list.iter().enumerate() {
            let access = if inv.writes {
                t!("public-links-shared-writes")
            } else {
                t!("public-links-shared-reads")
            };
            let caption = t!(
                "public-links-shared-from",
                from = inv.from.clone(),
                to = inv.to.clone(),
                access = access
            );
            let controls = div()
                .flex()
                .gap_2()
                .child(self.button(
                    SharedString::from(format!("shared-calendar-accept-{i}")),
                    t!("public-links-accept"),
                    "check",
                    Action::PublicLinks(PublicLinksAction::Answer(
                        source.clone(),
                        inv.id.clone(),
                        true,
                    )),
                    true,
                    cx,
                ))
                .child(self.button(
                    SharedString::from(format!("shared-calendar-decline-{i}")),
                    t!("public-links-decline"),
                    "close",
                    Action::PublicLinks(PublicLinksAction::Answer(
                        source.clone(),
                        inv.id.clone(),
                        false,
                    )),
                    false,
                    cx,
                ))
                .when(self.public_links.answering, |d| d.opacity(0.6));
            let name = if inv.name.is_empty() {
                t!("public-links-shared-calendar").to_owned()
            } else {
                inv.name.clone()
            };
            rows = rows.row(self.setting_row(&name, &caption, controls));
        }
        Some(self.settings_group(t!("public-links-shared-with-you"), rows))
    }

    /// Reads the open calendar's links, after making or deleting one.
    fn public_links_job(&mut self, cx: &mut Context<Self>, change: Option<Change>) {
        let p = &mut self.public_links;
        let Some((href, _)) = p.open.clone() else {
            return;
        };
        if p.busy {
            return;
        }
        p.busy = true;
        p.error = None;
        let made = matches!(change, Some(Change::Create { .. }));
        let job_href = href.clone();
        self.task(
            cx,
            move |b| {
                match change {
                    Some(Change::Create { full, purpose }) => {
                        b.create_public_link(&job_href, full, &purpose)?;
                    }
                    Some(Change::Delete(id)) => b.delete_public_link(&job_href, &id)?,
                    Some(Change::Label { id, purpose }) => {
                        b.set_public_link_purpose(&job_href, &id, &purpose)?
                    }
                    None => {}
                }
                b.public_links(&job_href)
            },
            move |this, result, cx| {
                let p = &mut this.public_links;
                if p.open.as_ref().is_none_or(|(h, _)| *h != href) {
                    return;
                }
                p.busy = false;
                match result {
                    Ok(links) => {
                        p.links = Some(links);
                        if made {
                            this.notice(t!("public-links-made"), false, cx);
                        }
                    }
                    Err(e) => p.error = Some(format!("{e:#}")),
                }
                cx.notify();
            },
        );
    }

    /// The links of calendar `href`, under it, while open.
    pub(super) fn public_links_panel(&self, href: &str, cx: &Context<Self>) -> Option<AnyElement> {
        let p = &self.public_links;
        let (_, name) = p.open.as_ref().filter(|(h, _)| h == href)?;
        let c = self.colors();
        let act = |a: PublicLinksAction| Action::PublicLinks(a);
        let muted = |text: &str| {
            div()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        let mut panel = div()
            .id("public-links-panel")
            .role(Role::Group)
            .aria_label(t!("public-links-of", name = name.clone()))
            .flex()
            .flex_col()
            .gap_3()
            .p_3()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.bg))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(t!("public-links-of", name = name.clone())),
                    )
                    .child(self.button(
                        "public-links-close",
                        t!("sharing-done"),
                        "close",
                        act(PublicLinksAction::Close),
                        false,
                        cx,
                    )),
            )
            .child(muted(t!("public-links-about")))
            .child(
                div()
                    .id("public-link-purpose")
                    .w(px(220.))
                    .max_w_full()
                    .child(field(Input::new(p.purpose.shown(cx)), c, p.busy)),
            );
        match &p.links {
            None if p.busy => panel = panel.child(muted(t!("sharing-reading"))),
            None => {}
            Some(links) if links.is_empty() => panel = panel.child(muted(t!("public-links-none"))),
            Some(links) => {
                for (i, l) in links.iter().enumerate() {
                    let access = if l.full {
                        t!("public-links-full")
                    } else {
                        t!("public-links-busy")
                    };
                    let title = if l.purpose.is_empty() {
                        access.to_owned()
                    } else {
                        format!("{} · {access}", l.purpose)
                    };
                    panel = panel.child(
                        div()
                            .id(SharedString::from(format!("public-link-{i}")))
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(160.))
                                    .flex()
                                    .flex_col()
                                    .child(div().text_size(c.ts(13.)).truncate().child(title))
                                    .child(
                                        div()
                                            .text_size(c.ts(11.5))
                                            .text_color(rgb(c.muted))
                                            .truncate()
                                            .child(match &l.url {
                                                Some(url) => url.clone(),
                                                None => t!("public-links-unreadable").to_owned(),
                                            }),
                                    ),
                            )
                            .when_some(l.url.clone(), |d, url| {
                                d.child(self.button(
                                    SharedString::from(format!("public-link-copy-{i}")),
                                    t!("public-links-copy"),
                                    "copy",
                                    Action::CopyText(url),
                                    false,
                                    cx,
                                ))
                            })
                            .child(self.button(
                                SharedString::from(format!("public-link-label-{i}")),
                                t!("public-links-label"),
                                "pencil",
                                act(PublicLinksAction::Label(l.id.clone())),
                                false,
                                cx,
                            ))
                            .child(
                                self.button(
                                    SharedString::from(format!("public-link-delete-{i}")),
                                    t!("public-links-delete"),
                                    "trash",
                                    Self::ask(
                                        t!("public-links-delete-title"),
                                        t!("public-links-delete-body").into(),
                                        t!("public-links-delete"),
                                        act(PublicLinksAction::Delete(l.id.clone())),
                                    ),
                                    false,
                                    cx,
                                )
                                .text_color(rgb(c.danger)),
                            ),
                    );
                }
            }
        }
        let room = p
            .links
            .as_ref()
            .is_none_or(|l| l.len() < crate::sync::proton::MAX_LINKS);
        if room {
            panel = panel
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(muted(t!("public-links-shows")))
                        .child(
                            self.segmented(
                                "public-link-access",
                                vec![
                                    (
                                        t!("public-links-busy").to_owned(),
                                        act(PublicLinksAction::Full(false)),
                                        !p.full,
                                    ),
                                    (
                                        t!("public-links-full").to_owned(),
                                        act(PublicLinksAction::Full(true)),
                                        p.full,
                                    ),
                                ],
                                cx,
                            )
                            .w_auto(),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(self.button(
                            "public-link-make",
                            t!("public-links-make"),
                            "plus",
                            act(PublicLinksAction::Create),
                            true,
                            cx,
                        )),
                );
        }
        if let Some(e) = &p.error {
            panel = panel.child(
                div()
                    .id("public-links-error")
                    .debug_selector(|| "public-links-error".into())
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.danger))
                    .child(e.clone()),
            );
        }
        Some(panel.when(p.busy, |d| d.opacity(0.7)).into_any_element())
    }
}
