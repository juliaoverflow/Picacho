//! Contacts' Companies and Keep in Touch: a company's page (everyone at a
//! mail domain, the conversations, attachments and meetings with them), and
//! the people kept in touch with, nudged about when they're due. What they
//! show is read off the window's thread (`manage::backend::relationships`).
//! The window nudges while it's open (`keep_in_touch_tick`), the
//! background monitor while it isn't; the store's claim keeps it to one.
use super::*;
use crate::manage::attachments::Item;
use crate::manage::backend::relationships::{self as crm, Cadence, Company, Touch};

/// How often the window looks for people who are due.
const TOUCH_EVERY: Duration = Duration::from_secs(30 * 60);
/// The most companies Contacts lists.
const COMPANIES_SHOWN: usize = 200;

/// What Contacts lists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ContactsTab {
    #[default]
    People,
    Companies,
    KeepInTouch,
}

/// The state of Companies and Keep in Touch.
#[derive(Default)]
pub(super) struct Crm {
    pub(super) tab: ContactsTab,
    /// The company (domain) whose page shows, and it once read.
    pub(super) company: Option<String>,
    company_read: Option<Company>,
    company_generation: u64,
    /// Everyone kept in touch with, as last read or changed here.
    pub(super) cadences: Vec<Cadence>,
    /// Where they stand, as last read.
    touch: Vec<Touch>,
    touch_read: Option<std::time::Instant>,
    touch_reading: bool,
    /// Asked for again while being read: read once more after.
    touch_again: bool,
    /// When the window last looked for people to nudge about.
    nudge_checked: Option<std::time::Instant>,
    /// The list is being read again, for changes made elsewhere.
    cadences_reading: bool,
}

impl Crm {
    pub(super) fn new(backend: &crate::manage::backend::Backend) -> Self {
        Self {
            cadences: backend.keep_in_touch(),
            ..Self::default()
        }
    }

    /// `address`'s cadence in days, if they're kept in touch with.
    pub(super) fn cadence_of(&self, address: &str) -> Option<u32> {
        self.cadences
            .iter()
            .find(|c| c.address.eq_ignore_ascii_case(address.trim()))
            .map(|c| c.days)
    }
}

#[derive(Clone)]
pub(super) enum CrmAction {
    Tab(ContactsTab),
    /// Opens a company's page in Contacts (its domain).
    OpenCompany(String),
    CloseCompany,
    /// Keeps in touch with (address, name) every so many days, or no
    /// longer.
    SetCadence(String, String, Option<u32>),
    Snooze(String),
    /// You were in touch with them outside mail.
    Done(String),
    OpenAttachment(Item),
}

/// A cadence as it reads ("Monthly").
pub(super) fn cadence_label(days: u32) -> String {
    match days {
        7 => t!("crm-cadence-7").to_owned(),
        14 => t!("crm-cadence-14").to_owned(),
        30 => t!("crm-cadence-30").to_owned(),
        90 => t!("crm-cadence-90").to_owned(),
        180 => t!("crm-cadence-180").to_owned(),
        365 => t!("crm-cadence-365").to_owned(),
        days => t!("crm-cadence-other", days = days),
    }
}

/// When you last wrote to them, as it reads.
pub(super) fn last_written_text(last: Option<i64>, now: i64) -> String {
    match last {
        None => t!("crm-never-written").to_owned(),
        Some(at) => t!("crm-last-written", days = ((now - at).max(0) / 86_400)),
    }
}

/// Where someone stands, as it reads, and whether they're due.
fn standing(t: &Touch, now: i64) -> (String, bool) {
    let left = t.days_left(now);
    if t.overdue(now) {
        let late = -left - 1;
        if late <= 0 {
            (t!("crm-due-today").to_owned(), true)
        } else {
            (t!("crm-overdue", days = late), true)
        }
    } else {
        (t!("crm-due-in", days = left + 1), false)
    }
}

impl MailApp {
    pub(super) fn crm_action(&mut self, action: CrmAction, w: &mut Window, cx: &mut Context<Self>) {
        match action {
            CrmAction::Tab(tab) => {
                self.crm.tab = tab;
                self.crm.company = None;
                if tab == ContactsTab::KeepInTouch {
                    self.read_touch(false, cx);
                }
            }
            CrmAction::OpenCompany(domain) => {
                use calendar_views::{AppView, CalAction};
                if self.app_view != Some(AppView::Contacts) {
                    self.cal_action(CalAction::Open(AppView::Contacts), w, cx);
                }
                self.cal.manage = false;
                self.crm.tab = ContactsTab::Companies;
                self.crm.company = Some(domain.trim().trim_start_matches('@').to_lowercase());
                self.crm.company_read = None;
                self.read_company(cx);
            }
            CrmAction::CloseCompany => {
                self.crm.company = None;
                self.crm.company_read = None;
            }
            CrmAction::SetCadence(address, name, days) => {
                self.change_touch(cx, move |b| b.set_keep_in_touch(&address, &name, days));
            }
            CrmAction::Snooze(address) => {
                self.change_touch(cx, move |b| b.snooze_keep_in_touch(&address));
            }
            CrmAction::Done(address) => {
                self.change_touch(cx, move |b| b.touched_keep_in_touch(&address));
            }
            CrmAction::OpenAttachment(item) => self.library_open_file(item, false, cx),
        }
        cx.notify();
    }

    /// Changes who's kept in touch with, then reads where they stand.
    fn change_touch(
        &mut self,
        cx: &mut Context<Self>,
        change: impl FnOnce(&crate::manage::backend::Backend) -> anyhow::Result<()> + Send + 'static,
    ) {
        self.task(
            cx,
            move |b| {
                change(&b)?;
                Ok(b.keep_in_touch())
            },
            |this, result, cx| {
                match result {
                    Ok(cadences) => this.crm.cadences = cadences,
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                this.read_touch(true, cx);
                cx.notify();
            },
        );
    }

    /// Reads where everyone kept in touch with stands, unless it was read
    /// lately (or is being read), or `again`.
    fn read_touch(&mut self, again: bool, cx: &mut Context<Self>) {
        if self.crm.touch_reading {
            self.crm.touch_again |= again;
            return;
        }
        if !again
            && self
                .crm
                .touch_read
                .is_some_and(|t| t.elapsed() < TOUCH_EVERY)
        {
            return;
        }
        self.crm.touch_reading = true;
        self.task(
            cx,
            |b| Ok((b.keep_in_touch_status()?, b.keep_in_touch())),
            |this, result, cx| {
                this.crm.touch_reading = false;
                this.crm.touch_read = Some(std::time::Instant::now());
                match result {
                    Ok((touch, cadences)) => {
                        this.crm.touch = touch;
                        this.crm.cadences = cadences;
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                if std::mem::take(&mut this.crm.touch_again) {
                    this.read_touch(true, cx);
                }
                cx.notify();
            },
        );
    }

    /// Nudges about people kept in touch with who are due, now and then
    /// (from the window's timer): a notice, or a system notification while
    /// the window is out of sight.
    pub(super) fn keep_in_touch_tick(&mut self, cx: &mut Context<Self>) {
        self.reread_cadences(cx);
        if self.crm.touch_reading
            || self.crm.cadences.is_empty()
            || self
                .crm
                .nudge_checked
                .is_some_and(|t| t.elapsed() < TOUCH_EVERY)
        {
            return;
        }
        self.crm.nudge_checked = Some(std::time::Instant::now());
        self.crm.touch_reading = true;
        let now = chrono::Utc::now().timestamp();
        self.task(
            cx,
            move |b| Ok((b.claim_nudges(now)?, b.keep_in_touch())),
            |this, result, cx| {
                this.crm.touch_reading = false;
                this.crm.touch_read = Some(std::time::Instant::now());
                if std::mem::take(&mut this.crm.touch_again) {
                    this.read_touch(true, cx);
                }
                let Ok(((nudged, all), cadences)) = result else {
                    return;
                };
                this.crm.touch = all;
                this.crm.cadences = cadences;
                if let Some(first) = nudged.first()
                    && !this.retired
                {
                    let c = &first.cadence;
                    let name = if c.name.is_empty() {
                        c.address.clone()
                    } else {
                        c.name.clone()
                    };
                    if this.active {
                        let text = if nudged.len() > 1 {
                            t!("notify-keep-in-touch-many", count = nudged.len())
                        } else {
                            t!("notify-keep-in-touch-one", name = name)
                        };
                        this.notice(text, false, cx);
                    } else {
                        crate::display::notify::announce(
                            crate::manage::background::Announcement::KeepInTouch {
                                name: &name,
                                count: nudged.len(),
                            },
                        );
                    }
                }
                cx.notify();
            },
        );
    }

    /// Reads the list again: the background monitor, Settings Sync or
    /// another window may have changed it. Where it did, where everyone
    /// stands is read again too.
    fn reread_cadences(&mut self, cx: &mut Context<Self>) {
        if self.crm.cadences_reading {
            return;
        }
        self.crm.cadences_reading = true;
        self.task(
            cx,
            |b| Ok(b.keep_in_touch()),
            |this, result, cx| {
                this.crm.cadences_reading = false;
                let Ok(cadences) = result else {
                    return;
                };
                if cadences != this.crm.cadences {
                    this.crm.cadences = cadences;
                    // Who's listed, and who's due, may differ now.
                    if this.crm.touch_read.is_some() {
                        this.read_touch(true, cx);
                    }
                    cx.notify();
                }
            },
        );
    }

    /// A keep-in-touch notification was tapped: Contacts' Keep in Touch.
    pub(super) fn open_keep_in_touch(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        use calendar_views::{AppView, CalAction};
        w.activate_window();
        self.menu = None;
        if self.modal == Some(Modal::Settings) {
            self.modal = None;
        }
        self.cal_action(CalAction::Open(AppView::Contacts), w, cx);
        self.crm_action(CrmAction::Tab(ContactsTab::KeepInTouch), w, cx);
        self.read_touch(true, cx);
        if self.mobile.on {
            self.mobile.mailboxes = false;
            self.mobile_pushed(cx);
        }
    }

    /// Reads the company shown, off the window's thread: the workspace's
    /// address books, accounts and calendars.
    fn read_company(&mut self, cx: &mut Context<Self>) {
        let Some(domain) = self.crm.company.clone() else {
            return;
        };
        self.crm.company_generation += 1;
        let generation = self.crm.company_generation;
        let workspace = self.workspace().cloned();
        let cards: Vec<crate::sync::carddav::Card> = self
            .contact_cards()
            .iter()
            .filter(|(source, _)| {
                workspace
                    .as_ref()
                    .filter(|w| w.contacts.is_some())
                    .is_none_or(|w| w.shows_contacts(source))
            })
            .filter(|(_, card)| card.emails.iter().any(|e| crm::at_domain(e, &domain)))
            .map(|(_, card)| card.clone())
            .collect();
        let accounts: Vec<String> = self
            .workspace_accounts()
            .into_iter()
            .map(|a| a.id)
            .collect();
        self.task(
            cx,
            move |b| {
                b.company(&domain, &cards, &accounts, |c| {
                    workspace
                        .as_ref()
                        .filter(|w| w.calendars.is_some())
                        .is_none_or(|w| w.shows_calendar(c))
                })
            },
            move |this, result, cx| {
                if this.crm.company_generation != generation {
                    return;
                }
                match result {
                    Ok(company) => this.crm.company_read = Some(company),
                    Err(e) => {
                        this.crm.company = None;
                        this.notice(format!("{e:#}"), true, cx);
                    }
                }
                cx.notify();
            },
        );
    }

    /// Contacts' choice of People, Companies and Keep in Touch.
    pub(super) fn contacts_tabs(&self, cx: &Context<Self>) -> AnyElement {
        let now = chrono::Utc::now().timestamp();
        let due = self.crm.touch.iter().filter(|t| t.overdue(now)).count();
        let tab = |id: &str, label: String, tab: ContactsTab| {
            self.choice_chip(
                id.to_owned(),
                label,
                String::new(),
                None,
                self.crm.tab == tab,
                Action::Crm(CrmAction::Tab(tab)),
                cx,
            )
        };
        div()
            .id("contacts-tabs")
            .debug_selector(|| "contacts-tabs".into())
            .role(Role::TabList)
            .flex()
            .flex_wrap()
            .gap_2()
            .child(tab(
                "contacts-tab-people",
                t!("crm-people").to_owned(),
                ContactsTab::People,
            ))
            .child(tab(
                "contacts-tab-companies",
                t!("crm-companies").to_owned(),
                ContactsTab::Companies,
            ))
            .child(tab(
                "contacts-tab-keep-in-touch",
                if due > 0 {
                    t!("crm-keep-in-touch-due", count = due)
                } else {
                    t!("crm-keep-in-touch").to_owned()
                },
                ContactsTab::KeepInTouch,
            ))
            .into_any_element()
    }

    /// What Contacts lists under Companies or Keep in Touch, or a
    /// company's page; `None` for People.
    pub(super) fn crm_page(
        &self,
        cards: &[&crate::sync::carddav::Card],
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        if let Some(domain) = &self.crm.company {
            return Some(self.company_page(domain, cx));
        }
        match self.crm.tab {
            ContactsTab::People => None,
            ContactsTab::Companies => Some(self.companies_list(cards, cx)),
            ContactsTab::KeepInTouch => Some(self.touch_list(cx)),
        }
    }

    fn crm_list(&self, id: &'static str, label: &str) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id(id)
            .debug_selector(move || id.into())
            .role(Role::List)
            .aria_label(label.to_owned())
            .rounded(px(radius_lg()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .overflow_hidden()
            .flex()
            .flex_col()
    }

    fn crm_row(&self, id: String, action: Option<Action>, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let selector = id.clone();
        div()
            .id(SharedString::from(id))
            .debug_selector(move || selector)
            .role(Role::ListItem)
            .px_3()
            .py(px(8.))
            .min_h(px(if self.mobile.on {
                super::mobile::TOUCH
            } else {
                0.
            }))
            .flex()
            .items_center()
            .gap_3()
            .when_some(action, |d, action| {
                d.cursor_pointer()
                    .focusable()
                    .tab_stop(true)
                    .focus_visible(move |s| s.border_2().border_color(rgb(c.accent)))
                    .hover(move |s| s.bg(rgb(c.surface)))
                    .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
            })
    }

    fn crm_empty(&self, id: &'static str, icon: &'static str, text: &str) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id(id)
            .debug_selector(move || id.into())
            .py_10()
            .px_6()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .child(
                div()
                    .size(px(44.))
                    .rounded_full()
                    .bg(rgb(c.soft))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon_el(icon, 20., c.accent)),
            )
            .child(
                div()
                    .text_size(c.ts(13.))
                    .text_color(rgb(c.muted))
                    .text_center()
                    .child(text.to_owned()),
            )
    }

    /// The companies of the people listed, found by typing; a domain typed
    /// opens though no one in the address book is there.
    fn companies_list(
        &self,
        cards: &[&crate::sync::carddav::Card],
        cx: &Context<Self>,
    ) -> AnyElement {
        let c = self.colors();
        let filter = self.contact_filter.read(cx).value().trim().to_lowercase();
        let all = crm::companies(cards.iter().copied());
        let shown: Vec<&crm::CompanyRow> = all
            .iter()
            .filter(|r| {
                filter.is_empty()
                    || r.domain.contains(&filter)
                    || r.name.to_lowercase().contains(&filter)
            })
            .take(COMPANIES_SHOWN)
            .collect();
        // A domain typed whole, as `acme.com` or `@acme.com`.
        let typed = filter.trim_start_matches('@');
        let typed = (typed.contains('.')
            && !typed.contains(char::is_whitespace)
            && !shown.iter().any(|r| r.domain == typed))
        .then(|| crm::domain_of(&format!("x@{typed}")))
        .flatten();
        let mut list = self.crm_list("companies-list", t!("crm-companies"));
        if let Some(domain) = typed {
            list = list.child(
                self.crm_row(
                    "company-typed".into(),
                    Some(Action::Crm(CrmAction::OpenCompany(domain.clone()))),
                    cx,
                )
                .aria_label(t!("crm-open-domain", domain = domain.clone()))
                .child(icon_el("globe", 18., c.accent))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(c.ts(13.5))
                        .child(t!("crm-open-domain", domain = domain)),
                ),
            );
        } else if shown.is_empty() {
            list = list.child(self.crm_empty(
                "companies-empty",
                "building",
                if all.is_empty() {
                    t!("crm-no-companies")
                } else {
                    t!("contacts-no-one-matches")
                },
            ));
        }
        for (i, row) in shown.iter().enumerate() {
            let title = if row.name.is_empty() {
                row.domain.clone()
            } else {
                row.name.clone()
            };
            list = list.child(
                self.crm_row(
                    format!("company-{i}"),
                    Some(Action::Crm(CrmAction::OpenCompany(row.domain.clone()))),
                    cx,
                )
                .aria_label(format!("{title}, {}", row.domain))
                .child(
                    div()
                        .size(px(34.))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(rgb(c.soft))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon_el("building", 16., c.accent)),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(
                            div()
                                .text_size(c.ts(13.5))
                                .font_weight(FontWeight::MEDIUM)
                                .truncate()
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(c.ts(11.5))
                                .text_color(rgb(c.muted))
                                .truncate()
                                .child(row.domain.clone()),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.muted))
                        .child(t!("crm-people-count", count = row.people)),
                ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(self.contact_search())
            .child(list)
            .into_any_element()
    }

    /// Everyone kept in touch with, the most overdue first.
    fn touch_list(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let now = chrono::Utc::now().timestamp();
        let mut list = self.crm_list("keep-in-touch-list", t!("crm-keep-in-touch"));
        if self.crm.touch.is_empty() {
            list = list.child(if self.crm.touch_reading {
                div()
                    .flex()
                    .justify_center()
                    .py_8()
                    .child(spinner(18., c.muted))
                    .into_any_element()
            } else {
                self.crm_empty(
                    "keep-in-touch-empty",
                    "clock",
                    t!("crm-keep-in-touch-empty"),
                )
                .into_any_element()
            });
        }
        let all = self.contact_cards();
        let cards: HashMap<&str, &crate::sync::carddav::Card> = all
            .iter()
            .filter(|(_, card)| !card.group)
            .flat_map(|(_, card)| card.emails.iter().map(move |e| (e.trim(), card)))
            .filter(|(e, _)| {
                self.crm
                    .touch
                    .iter()
                    .any(|t| t.cadence.address.eq_ignore_ascii_case(e))
            })
            .collect();
        // Those whose cadence went meanwhile aren't listed.
        let kept = self.crm.touch.iter().filter(|t| {
            self.crm
                .cadences
                .iter()
                .any(|c| c.address == t.cadence.address)
        });
        for (i, t) in kept.enumerate() {
            let address = t.cadence.address.clone();
            let card = cards
                .iter()
                .find(|(e, _)| e.eq_ignore_ascii_case(&address))
                .map(|(_, card)| *card);
            let name = card
                .map(|c| c.name.trim().to_owned())
                .filter(|n| !n.is_empty())
                .or_else(|| Some(t.cadence.name.clone()).filter(|n| !n.is_empty()))
                .unwrap_or_else(|| address.clone());
            let days = self.crm.cadence_of(&address).unwrap_or(t.cadence.days);
            let (state, due) = standing(t, now);
            let detail = format!(
                "{} · {}",
                cadence_label(days),
                last_written_text(t.last_written, now)
            );
            let open = card.map(|card| Action::EditContact(card.uid.clone()));
            let small = |id: String, label: &str, icon: &'static str, action: Action| {
                self.icon_action(id, label, icon, action, cx)
            };
            list = list.child(
                self.crm_row(format!("keep-in-touch-{i}"), None, cx)
                    .aria_label(format!("{name}, {state}"))
                    .child(sender_picture(
                        &initials(&name),
                        self.address_mark(&address.to_lowercase()),
                        34.,
                        person_index(&name),
                        c,
                    ))
                    .child(
                        div()
                            .id(SharedString::from(format!("keep-in-touch-name-{i}")))
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .when_some(open, |d, action| {
                                d.cursor_pointer()
                                    .on_click(cx.listener(move |this, _, w, cx| {
                                        this.handle(action.clone(), w, cx)
                                    }))
                            })
                            .child(
                                div()
                                    .text_size(c.ts(13.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate()
                                    .child(name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(c.ts(11.5))
                                    .text_color(rgb(c.muted))
                                    .truncate()
                                    .child(detail),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(c.ts(11.5))
                            .when(due, |d| {
                                d.text_color(rgb(c.danger)).font_weight(FontWeight::MEDIUM)
                            })
                            .when(!due, |d| d.text_color(rgb(c.muted)))
                            .child(state),
                    )
                    .child(small(
                        format!("keep-in-touch-email-{i}"),
                        t!("contact-panel-email"),
                        "compose",
                        Action::ComposeTo(name_and_address(Some(&name), &address)),
                    ))
                    .when(due, |d| {
                        d.child(small(
                            format!("keep-in-touch-snooze-{i}"),
                            t!("crm-snooze"),
                            "clock",
                            Action::Crm(CrmAction::Snooze(address.clone())),
                        ))
                    })
                    .child(small(
                        format!("keep-in-touch-done-{i}"),
                        t!("crm-done"),
                        "check",
                        Action::Crm(CrmAction::Done(address.clone())),
                    ))
                    .child(small(
                        format!("keep-in-touch-remove-{i}"),
                        t!("crm-stop"),
                        "x",
                        Action::Crm(CrmAction::SetCadence(address.clone(), String::new(), None)),
                    )),
            );
        }
        list.into_any_element()
    }

    /// The choice of how often to keep in touch with `address` (`name`):
    /// the contact panel's and the contact editor's.
    pub(super) fn cadence_chips(
        &self,
        id: &str,
        address: &str,
        name: &str,
        cx: &Context<Self>,
    ) -> Div {
        let current = self.crm.cadence_of(address);
        let chip = |key: String, label: String, days: Option<u32>| {
            self.choice_chip(
                format!("{id}-{key}"),
                label,
                String::new(),
                None,
                current == days,
                Action::Crm(CrmAction::SetCadence(
                    address.to_owned(),
                    name.to_owned(),
                    days,
                )),
                cx,
            )
        };
        let mut row = div()
            .id(SharedString::from(id.to_owned()))
            .role(Role::RadioGroup)
            .aria_label(t!("crm-keep-in-touch"))
            .flex()
            .flex_wrap()
            .gap_1();
        row = row.child(chip("off".into(), t!("crm-off").to_owned(), None));
        for days in crm::CADENCES {
            row = row.child(chip(days.to_string(), cadence_label(days), Some(days)));
        }
        // One set elsewhere that isn't offered here.
        if let Some(days) = current.filter(|d| !crm::CADENCES.contains(d)) {
            row = row.child(chip(days.to_string(), cadence_label(days), Some(days)));
        }
        div().child(row)
    }

    /// A company's page: its people, conversations, attachments and
    /// meetings.
    fn company_page(&self, domain: &str, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let company = self
            .crm
            .company_read
            .as_ref()
            .filter(|company| company.domain == domain);
        let title = company
            .map(|co| co.name.clone())
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| domain.to_owned());
        let label = |text: &str| {
            div()
                .mt_2()
                .text_size(c.ts(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(c.muted))
                .child(text.to_uppercase())
        };
        let empty = |text: &str| {
            div()
                .px_3()
                .py_3()
                .text_size(c.ts(12.))
                .text_color(rgb(c.muted))
                .child(text.to_owned())
        };
        let header = div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().child(self.link(
                "company-back",
                t!("crm-all-companies"),
                Action::Crm(CrmAction::CloseCompany),
                cx,
            )))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        div()
                            .size(px(44.))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(rgb(c.soft))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon_el("building", 20., c.accent)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .id("company-name")
                                    .debug_selector(|| "company-name".into())
                                    .role(Role::Heading)
                                    .text_size(c.ts(18.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .truncate()
                                    .child(title),
                            )
                            .child(
                                div()
                                    .text_size(c.ts(12.))
                                    .text_color(rgb(c.muted))
                                    .child(domain.to_owned()),
                            ),
                    ),
            );
        let Some(co) = company else {
            return div()
                .flex()
                .flex_col()
                .gap_4()
                .child(header)
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .py_8()
                        .child(spinner(18., c.muted)),
                )
                .into_any_element();
        };
        let now = chrono::Utc::now().timestamp();
        let mut people = self.crm_list("company-people", t!("crm-people"));
        if co.people.is_empty() {
            people = people.child(empty(t!("crm-company-no-people")));
        }
        for (i, p) in co.people.iter().enumerate() {
            let name = if p.name.is_empty() {
                p.address.clone()
            } else {
                p.name.clone()
            };
            let open = match &p.card {
                Some(uid) => Action::EditContact(uid.clone()),
                None => Action::ContactPanel(super::contact_panel::PanelAction::AddContact(
                    p.name.clone(),
                    p.address.clone(),
                )),
            };
            let detail = match p.last {
                Some(at) => format!("{} · {}", p.address, date_short(at)),
                None => p.address.clone(),
            };
            let kept = self.crm.cadence_of(&p.address);
            people = people.child(
                self.crm_row(format!("company-person-{i}"), Some(open), cx)
                    .aria_label(format!("{name}, {}", p.address))
                    .child(sender_picture(
                        &initials(&name),
                        self.address_mark(&p.address.to_lowercase()),
                        30.,
                        person_index(&name),
                        c,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(c.ts(13.))
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate()
                                    .child(name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(c.ts(11.5))
                                    .text_color(rgb(c.muted))
                                    .truncate()
                                    .child(detail),
                            ),
                    )
                    .children(kept.map(|days| {
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .gap_1()
                            .text_size(c.ts(11.))
                            .text_color(rgb(c.muted))
                            .child(icon_el("clock", 12., c.muted))
                            .child(cadence_label(days))
                    }))
                    .when(p.card.is_none(), |d| {
                        d.child(
                            div()
                                .flex_shrink_0()
                                .text_size(c.ts(11.))
                                .text_color(rgb(c.accent))
                                .child(t!("contact-panel-add-contact")),
                        )
                    })
                    .child(self.icon_action(
                        format!("company-person-email-{i}"),
                        t!("contact-panel-email"),
                        "compose",
                        Action::ComposeTo(name_and_address(Some(&p.name), &p.address)),
                        cx,
                    )),
            );
        }
        let mut threads = self.crm_list("company-threads", t!("crm-conversations"));
        if co.threads.is_empty() {
            threads = threads.child(empty(t!("crm-company-no-mail")));
        }
        for (i, m) in co.threads.iter().enumerate() {
            let subject = if m.subject.trim().is_empty() {
                t!("contact-panel-no-subject").to_owned()
            } else {
                m.subject.clone()
            };
            let who = if m.sender.trim().is_empty() {
                m.from.clone()
            } else {
                m.sender.clone()
            };
            threads = threads.child(
                self.crm_row(
                    format!("company-thread-{i}"),
                    Some(Action::OpenSummaryMail(
                        m.account.to_string(),
                        m.mailbox(),
                        m.id.clone(),
                    )),
                    cx,
                )
                .aria_label(subject.clone())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(c.ts(13.))
                                .when(m.unread, |d| d.font_weight(FontWeight::SEMIBOLD))
                                .truncate()
                                .child(subject),
                        )
                        .child(
                            div()
                                .text_size(c.ts(11.5))
                                .text_color(rgb(c.muted))
                                .truncate()
                                .child(format!("{who} — {}", m.snippet)),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(date_short(m.date)),
                ),
            );
        }
        let mut files = self.crm_list("company-attachments", t!("attachments-attachments"));
        if co.attachments.is_empty() {
            files = files.child(empty(t!("crm-company-no-attachments")));
        }
        for (i, item) in co.attachments.iter().enumerate() {
            let a = item.attachment();
            files = files.child(
                self.crm_row(
                    format!("company-attachment-{i}"),
                    Some(Action::Crm(CrmAction::OpenAttachment(item.clone()))),
                    cx,
                )
                .aria_label(a.name.clone())
                .child(icon_el(item.kind().icon(), 16., c.muted))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(c.ts(13.))
                        .truncate()
                        .child(a.name.clone()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.muted))
                        .child(human_size(a.size as u64)),
                ),
            );
        }
        let meeting = |list: Stateful<Div>, prefix: &str, events: &[crate::sync::ical::Event]| {
            events.iter().enumerate().fold(list, |list, (i, e)| {
                list.child(
                    self.crm_row(
                        format!("{prefix}-{i}"),
                        Some(Action::ContactPanel(
                            super::contact_panel::PanelAction::OpenEvent(e.start),
                        )),
                        cx,
                    )
                    .aria_label(e.summary.clone())
                    .child(icon_el(
                        "calendar",
                        15.,
                        if e.start >= now { c.accent } else { c.muted },
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(c.ts(13.))
                            .truncate()
                            .child(e.summary.clone()),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(c.ts(11.))
                            .text_color(rgb(c.muted))
                            .child(super::contact_panel::event_when(e)),
                    ),
                )
            })
        };
        let mut meetings = self.crm_list("company-meetings", t!("crm-meetings"));
        if co.upcoming.is_empty() && co.past.is_empty() {
            meetings = meetings.child(empty(t!("crm-company-no-meetings")));
        }
        let meetings = meeting(meetings, "company-meeting", &co.upcoming);
        let meetings = meeting(meetings, "company-past-meeting", &co.past);
        div()
            .id("company-page")
            .debug_selector(|| "company-page".into())
            .flex()
            .flex_col()
            .gap_3()
            .child(header)
            .child(label(t!("crm-people")))
            .child(people)
            .child(label(t!("crm-conversations")))
            .child(threads)
            .child(label(t!("attachments-attachments")))
            .child(files)
            .child(label(t!("crm-meetings")))
            .child(meetings)
            .into_any_element()
    }

    /// The contact editor's Keep in Touch (for its first address, saved
    /// at once) and its companies' pages, for a contact already kept.
    pub(super) fn contact_crm_rows(&self, uid: &str, cx: &Context<Self>) -> Option<Stateful<Div>> {
        if uid.is_empty() {
            return None;
        }
        let c = self.colors();
        let emails = self.contact_emails.values(cx);
        let address = emails
            .iter()
            .map(|e| e.trim().to_lowercase())
            .find(|e| e.contains('@'))?;
        let name = Self::value(&self.contact_name, cx);
        let mut domains: Vec<String> = emails
            .iter()
            .filter_map(|e| crm::company_domain(e))
            .collect();
        domains.dedup();
        Some(
            div()
                .id("contact-keep-in-touch")
                .debug_selector(|| "contact-keep-in-touch".into())
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_size(c.ts(12.))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(rgb(c.muted))
                        .child(t!("crm-keep-in-touch")),
                )
                .child(self.cadence_chips("contact-cadence", &address, name.trim(), cx))
                .children(domains.into_iter().enumerate().map(|(i, domain)| {
                    div().mt_1().child(self.link(
                        &format!("contact-company-{i}"),
                        &t!("crm-everyone-at", domain = domain.clone()),
                        Action::Crm(CrmAction::OpenCompany(domain)),
                        cx,
                    ))
                })),
        )
    }
}
