//! The reader's contact panel: a collapsible drawer beside the open
//! message with the other person of it (who sent it, or whom you sent it
//! to): their contact card, their latest mail, the attachments of that
//! mail, and the events with them ahead, together. It sits beside the
//! email where the reader has room, and over its right edge where it
//! doesn't. What it lists is read off the window's thread
//! (`manage::attachments::Person`), from the workspace's accounts,
//! address books and calendars. What the sender's signature says of them
//! (`manage::signature_contact`) is offered as a one-click Add Contact or
//! Update Contact, or reviewed in the contact editor first.
use super::*;
use crate::manage::attachments::{self as lib, Item, Person};
use crate::manage::signature_contact::{self as signature, Suggestion};

/// The panel's width.
pub(super) const PANEL_WIDTH: f32 = 300.;
/// The reader's least width with the panel beside the email; narrower, it
/// covers the email's right edge.
const BESIDE: f32 = PANEL_WIDTH + 540.;
/// The preference keeping whether the panel is open ("1") or not.
const PREFERENCE: &str = "contact_panel";
/// How long a message stays selected before its person is read: arrowing
/// through the list reads only the message it stops at.
const SETTLE: Duration = Duration::from_millis(150);
/// The people whose signature's suggestion was dismissed, remembered
/// until Picacho quits, at most.
const DISMISSED: usize = 512;

/// The panel's state.
pub(super) struct ContactPanel {
    pub(super) open: bool,
    /// What it shows, for which message (its id).
    person: Option<Person>,
    for_message: String,
    /// The message whose person is being read.
    loading: Option<String>,
    /// The message last read with its text shown: one whose text arrives
    /// after it was read is read once more, for its signature.
    text_for: String,
    /// Addresses (lowercase) whose signature's suggestion was dismissed.
    dismissed: HashSet<String>,
    /// A suggestion is being saved.
    applying: bool,
    /// Raised for each reading, and to forget them: a reading whose number
    /// is no longer this one stops (the background checks it between its
    /// steps), and what it found is dropped.
    generation: Arc<std::sync::atomic::AtomicU64>,
}

impl ContactPanel {
    pub(super) fn new(store: &crate::manage::store::Store) -> Self {
        Self {
            open: store.preference(PREFERENCE).as_deref() == Some("1"),
            person: None,
            for_message: String::new(),
            loading: None,
            text_for: String::new(),
            dismissed: HashSet::new(),
            applying: false,
            generation: Default::default(),
        }
    }
}

/// What the panel does.
#[derive(Clone)]
pub(super) enum PanelAction {
    /// Opens or closes the panel.
    Toggle,
    /// Opens the Calendar on the day an event starts (its start).
    OpenEvent(i64),
    /// Opens their card for editing in Contacts (its UID), or a new card
    /// with their name and address.
    EditContact(String),
    AddContact(String, String),
    /// Opens an attachment of theirs with its app.
    OpenAttachment(Item),
    /// Adds the contact their signature suggests, or updates their card
    /// with it, at once.
    ApplySignature,
    /// Opens what their signature suggests in the contact editor first.
    ReviewSignature,
    /// Hides their signature's suggestion until Picacho quits.
    DismissSignature,
}

impl MailApp {
    pub(super) fn panel_action(
        &mut self,
        action: PanelAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match action {
            PanelAction::Toggle => {
                self.contact_panel.open = !self.contact_panel.open;
                self.backend.store.set_preference_soon(
                    PREFERENCE,
                    if self.contact_panel.open { "1" } else { "0" },
                );
            }
            PanelAction::OpenEvent(start) => {
                use calendar_views::{AppView, CalAction};
                self.cal_action(CalAction::Open(AppView::Calendar), w, cx);
                if let Some(day) = chrono::DateTime::from_timestamp(start, 0) {
                    self.cal_action(
                        CalAction::OpenDay(day.with_timezone(&chrono::Local).date_naive()),
                        w,
                        cx,
                    );
                }
            }
            // Edited in a panel over the message, which stays.
            PanelAction::EditContact(uid) => {
                // Their card is read again once the message shows again.
                self.forget_contact_panel();
                self.handle(Action::EditContact(uid), w, cx);
            }
            PanelAction::AddContact(name, address) => {
                self.forget_contact_panel();
                self.handle(Action::NewContact, w, cx);
                Self::set(&self.contact_name, name, w, cx);
                self.contact_emails.set_values([address], w, cx);
            }
            PanelAction::OpenAttachment(item) => self.library_open_file(item, false, cx),
            PanelAction::ApplySignature => self.apply_signature(cx),
            PanelAction::ReviewSignature => {
                let Some(s) = self.panel_suggestion().cloned() else {
                    return;
                };
                self.menu = None;
                self.forget_contact_panel();
                // Their card as it is now, with what the signature adds; a
                // card gone meanwhile makes a new one.
                let card = s
                    .uid
                    .as_ref()
                    .and_then(|uid| self.backend.contacts().into_iter().find(|c| &c.uid == uid))
                    .unwrap_or_default();
                self.edit_contact(Some(s.apply(card)), w, cx);
            }
            PanelAction::DismissSignature => {
                if let Some(address) = self.panel_suggestion().map(|s| s.address.clone()) {
                    let dismissed = &mut self.contact_panel.dismissed;
                    if dismissed.len() >= DISMISSED {
                        dismissed.clear();
                    }
                    dismissed.insert(address);
                }
            }
        }
        cx.notify();
    }

    /// The suggestion from the signature of the person the panel shows,
    /// unless it was dismissed.
    fn panel_suggestion(&self) -> Option<&Suggestion> {
        let panel = &self.contact_panel;
        panel
            .person
            .as_ref()?
            .suggestion
            .as_ref()
            .filter(|s| !panel.dismissed.contains(&s.address))
    }

    /// Saves what the signature suggests, off the window's thread, then
    /// reads the person again (their card now has it).
    fn apply_signature(&mut self, cx: &mut Context<Self>) {
        if self.contact_panel.applying {
            return;
        }
        let Some(s) = self.panel_suggestion().cloned() else {
            return;
        };
        self.contact_panel.applying = true;
        self.task(
            cx,
            move |b| {
                let card = b.apply_signature(&s)?;
                let name = if card.name.is_empty() {
                    s.address.clone()
                } else {
                    card.name
                };
                Ok((s.updates(), name))
            },
            |this, result, cx| {
                this.contact_panel.applying = false;
                // Suggestions are gathered again with the new card.
                this.contacts_cache.borrow_mut().take();
                this.forget_contact_panel();
                match result {
                    Ok((updated, name)) => {
                        let done = if updated {
                            t!("contact-panel-signature-updated", name = name)
                        } else {
                            t!("contact-panel-signature-added", name = name)
                        };
                        this.notice(done, false, cx);
                    }
                    Err(e) => this.notice(format!("{e:#}"), true, cx),
                }
                cx.notify();
            },
        );
    }

    /// Has the panel read the open message's person again when it next shows.
    fn forget_contact_panel(&mut self) {
        self.contact_panel.for_message.clear();
        self.contact_panel.loading = None;
        self.contact_panel
            .generation
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// Whether the panel shows beside the reader now (on a desktop, open,
    /// with the reader beside the list rather than alone in the window).
    pub(super) fn shows_contact_panel(&self, single: bool) -> bool {
        self.contact_panel.open && !self.mobile.on && !single
    }

    /// Whether the panel neither shows the person of the message `id` nor
    /// is reading them, or read them before the message's text was here
    /// (`has_text`: it is now), so its signature wasn't read.
    pub(super) fn contact_panel_stale(&self, id: &str, has_text: bool) -> bool {
        let panel = &self.contact_panel;
        (panel.for_message != id && panel.loading.as_deref() != Some(id))
            || (has_text && panel.text_for != id)
    }

    /// Has the person of `m` (shown with its text where `has_text`) read
    /// after this frame, unless they are already: for the panel, or for the
    /// signature's banner where the panel can't show. Called while drawing,
    /// so only what tells who the other person is is copied, never the text.
    pub(super) fn request_contact_panel(&self, m: &Mail, has_text: bool, cx: &mut Context<Self>) {
        if !self.contact_panel_stale(&m.id, has_text) {
            return;
        }
        let m = Mail {
            id: m.id.clone(),
            account: m.account.clone(),
            folder: m.folder,
            from: m.from.clone(),
            sender: m.sender.clone(),
            to: m.to.clone(),
            ..Mail::default()
        };
        let view = cx.entity().downgrade();
        cx.defer(move |cx| {
            let _ = view.update(cx, |this, cx| this.ensure_contact_panel(&m, has_text, cx));
        });
    }

    /// Whether the signature's suggestion shows as a banner over the email
    /// (`signature_banner`) rather than in the panel: on a phone, which has
    /// no panel, and on a desktop where the panel is open but the reader
    /// is alone in the window (`single`), leaving it no room.
    pub(super) fn signature_in_banner(&self, single: bool) -> bool {
        self.mobile.on || (self.contact_panel.open && single)
    }

    /// Reads the person of `m` (whose text is here where `has_text`) for
    /// the panel, unless it shows them already or is reading them.
    pub(super) fn ensure_contact_panel(
        &mut self,
        m: &Mail,
        has_text: bool,
        cx: &mut Context<Self>,
    ) {
        if !self.contact_panel_stale(&m.id, has_text) {
            return;
        }
        if has_text {
            self.contact_panel.text_for = m.id.clone();
        }
        let own: HashSet<String> = self
            .accounts
            .iter()
            .flat_map(|a| {
                std::iter::once(a.email.clone()).chain(a.identities.iter().map(|i| i.email.clone()))
            })
            .map(|e| e.trim().to_lowercase())
            .collect();
        // Only a message they sent has their signature.
        let theirs = {
            let from = m.from.trim().to_lowercase();
            m.folder != Folder::Sent && !from.is_empty() && !own.contains(&from)
        };
        let Some((name, address)) = lib::counterpart(m, &own) else {
            self.contact_panel.person = None;
            self.contact_panel.for_message = m.id.clone();
            self.contact_panel.loading = None;
            return;
        };
        // The person already shown (another message of theirs): kept
        // while they are read again.
        if self
            .contact_panel
            .person
            .as_ref()
            .is_some_and(|p| p.address != address)
        {
            self.contact_panel.person = None;
        }
        use std::sync::atomic::Ordering::Relaxed;
        let current = self.contact_panel.generation.clone();
        let generation = current.fetch_add(1, Relaxed) + 1;
        self.contact_panel.loading = Some(m.id.clone());
        let accounts: Vec<String> = self
            .workspace_accounts()
            .into_iter()
            .map(|a| a.id)
            .collect();
        let workspace = self.workspace().cloned();
        let open = m.id.clone();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SETTLE).await;
            let _ = this.update(cx, move |this, cx| {
                if current.load(Relaxed) == generation {
                    // The message as the reader holds it, its text maybe
                    // decrypted or downloaded but not saved: copied once,
                    // after it has stayed selected, and only where it has
                    // their signature. It stays in memory.
                    let shown = this
                        .selected_ref()
                        .filter(|s| {
                            theirs && s.id == open && (s.body.is_some() || s.html.is_some())
                        })
                        .cloned();
                    this.read_contact_panel(
                        generation,
                        current,
                        (name, address),
                        accounts,
                        workspace,
                        (open, theirs, shown),
                        cx,
                    );
                }
            });
        })
        .detach();
    }

    /// Reads the person `who` (name, address) of the message `open` (sent
    /// by them where `theirs`) for the panel, in the background, unless
    /// reading `generation` is overtaken first.
    #[allow(clippy::too_many_arguments)]
    fn read_contact_panel(
        &mut self,
        generation: u64,
        current: Arc<std::sync::atomic::AtomicU64>,
        (name, address): (String, String),
        accounts: Vec<String>,
        workspace: Option<crate::manage::workspaces::Workspace>,
        (open, theirs, shown): (String, bool, Option<Mail>),
        cx: &mut Context<Self>,
    ) {
        use std::sync::atomic::Ordering::Relaxed;
        let latest = current.clone();
        self.task(
            cx,
            move |b| {
                // Another message selected meanwhile: what's found is dropped.
                let overtaken = || current.load(Relaxed) != generation;
                anyhow::ensure!(!overtaken(), "overtaken");
                let cards = match workspace.as_ref().filter(|w| w.contacts.is_some()) {
                    Some(w) => b.contacts_in(|id| w.shows_contacts(id)),
                    None => b.contacts(),
                };
                let mut card = lib::card_for(&cards, &address).cloned();
                drop(cards);
                if let Some(card) = card.as_mut() {
                    crate::sync::carddav::upgrade(card);
                }
                anyhow::ensure!(!overtaken(), "overtaken");
                let mail = b
                    .store
                    .mail_with(&address, &accounts, lib::PANEL_RECENT * 6)?;
                let last_written = b.store.last_written_to(&address, &accounts)?;
                anyhow::ensure!(!overtaken(), "overtaken");
                let now = chrono::Utc::now().timestamp();
                let until = now + lib::PANEL_EVENT_DAYS * 86_400;
                let agenda = match workspace.as_ref().filter(|w| w.calendars.is_some()) {
                    Some(w) => b.agenda_in(now, until, |c| w.shows_calendar(c)),
                    None => b.agenda(now, until),
                };
                let events = lib::events_with(agenda, &address, lib::PANEL_EVENTS);
                // Their signature: in the message open where they sent it,
                // else in their latest mail.
                let opened = if theirs { open.as_str() } else { "" };
                let suggestion = signature::suggestion_for(
                    &b,
                    opened,
                    shown,
                    (&name, &address),
                    card.as_ref(),
                    &mail,
                    overtaken,
                );
                anyhow::ensure!(!overtaken(), "overtaken");
                let mut person = Person::from_mail(address, name, card, mail, &open, events);
                person.suggestion = suggestion;
                person.last_written = last_written;
                Ok(person)
            },
            move |this, result, cx| {
                if latest.load(Relaxed) != generation {
                    return;
                }
                let panel = &mut this.contact_panel;
                panel.for_message = panel.loading.take().unwrap_or_default();
                match result {
                    Ok(person) => panel.person = Some(person),
                    Err(e) => {
                        panel.person = None;
                        this.notice(format!("{e:#}"), true, cx);
                    }
                }
                cx.notify();
            },
        );
    }

    /// The reader's button that opens or closes the panel.
    pub(super) fn contact_panel_toggle(&self, cx: &Context<Self>) -> Stateful<Div> {
        let open = self.contact_panel.open;
        let label = if open {
            t!("contact-panel-hide")
        } else {
            t!("contact-panel-show")
        };
        self.button(
            "contact-panel-toggle",
            &shortcuts::tip(label, "toggle-contact-panel", cx),
            if open {
                "panel-right-close"
            } else {
                "panel-right-open"
            },
            Action::ContactPanel(PanelAction::Toggle),
            false,
            cx,
        )
        .aria_expanded(open)
    }

    /// The panel beside (or, in a narrow reader, over) the email `m`; the
    /// reader is `width` wide.
    pub(super) fn contact_panel(&self, m: &Mail, width: f32, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let over = width < BESIDE;
        let loading = self.contact_panel.loading.as_deref() == Some(m.id.as_str());
        let person = self
            .contact_panel
            .person
            .as_ref()
            .filter(|_| self.contact_panel.for_message == m.id || loading);
        let content: AnyElement = match person {
            Some(p) => self.panel_person(p, cx).into_any_element(),
            None if loading || self.contact_panel.for_message != m.id => div()
                .flex()
                .justify_center()
                .py_8()
                .child(spinner(18., c.muted))
                .into_any_element(),
            None => div()
                .py_6()
                .text_size(px(12.))
                .text_color(rgb(c.muted))
                .child(t!("contact-panel-nobody"))
                .into_any_element(),
        };
        div()
            .id("contact-panel")
            .debug_selector(|| "contact-panel".into())
            .role(Role::Complementary)
            .aria_label(t!("contact-panel-contact"))
            .w(px(PANEL_WIDTH))
            .flex_shrink_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(rgb(c.surface))
            .border_l_1()
            .border_color(rgb(c.border))
            .when(over, |d| {
                d.absolute().top_0().right_0().bottom_0().shadow_lg()
            })
            // The email underneath mustn't take presses meant for the panel.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .h(px(44.))
                    .flex_shrink_0()
                    .pl_4()
                    .pr_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(12.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.muted))
                            .child(t!("contact-panel-contact")),
                    )
                    .when(loading && person.is_some(), |d| {
                        d.child(spinner(12., c.muted))
                    })
                    .child(
                        self.button(
                            "contact-panel-close",
                            t!("contact-panel-hide"),
                            "panel-right-close",
                            Action::ContactPanel(PanelAction::Toggle),
                            false,
                            cx,
                        )
                        .h(px(30.)),
                    ),
            )
            .child(
                div()
                    .id("contact-panel-scroll")
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_4()
                    .pb_6()
                    .child(content),
            )
            .into_any_element()
    }

    fn panel_person(&self, p: &Person, cx: &Context<Self>) -> Div {
        let c = self.colors();
        let label = |text: &'static str| {
            div()
                .mt_5()
                .mb_1()
                .text_size(px(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(c.muted))
                .child(text.to_uppercase())
        };
        let row = |id: String, action: Action| {
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id.clone())
                .role(Role::Button)
                .px_2()
                .py(px(6.))
                .mx(px(-8.))
                .rounded(px(radius_sm()))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .hover(move |s| s.bg(rgb(c.raised)))
                .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
        };
        let empty = |text: &'static str| {
            div()
                .py_1()
                .text_size(px(12.))
                .text_color(rgb(c.muted))
                .child(text)
        };
        let name = if p.name.trim().is_empty() {
            p.address.clone()
        } else {
            p.name.clone()
        };
        let card = p.card.as_ref();
        let facts: Vec<(&'static str, String)> = card
            .map(|card| {
                let mut facts = Vec::new();
                let work = [card.title.trim(), card.role.trim(), card.org.trim()]
                    .into_iter()
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
                    .join(" · ");
                if !work.is_empty() {
                    facts.push(("building", work));
                }
                facts.extend(card.phones.iter().take(2).map(|ph| {
                    // Its labels (cell, work…), as the card files it.
                    let types = card.phone_types_of(ph).replace(',', ", ");
                    if types.is_empty() {
                        ("phone", ph.clone())
                    } else {
                        ("phone", format!("{ph} · {types}"))
                    }
                }));
                facts.extend(
                    card.emails
                        .iter()
                        .filter(|e| !e.eq_ignore_ascii_case(&p.address))
                        .take(2)
                        .map(|e| ("at-sign", e.clone())),
                );
                if !card.birthday.trim().is_empty() {
                    facts.push(("cake", card.birthday.clone()));
                }
                // Their time now, where the card says their zone.
                if let Some(now) = their_time(&card.tz) {
                    facts.push(("clock", t!("contact-panel-their-time", time = now)));
                }
                if !card.keys.is_empty() {
                    facts.push((
                        "lock",
                        t!("contact-panel-keys", count = card.keys.len() as i64),
                    ));
                }
                facts.extend(card.social.iter().take(3).map(|(service, profile)| {
                    ("link", super::contacts::write_social(service, profile))
                }));
                facts
            })
            .unwrap_or_default();
        let compose = Action::ComposeTo(name_and_address(Some(&p.name), &p.address));
        let contact = match card {
            Some(card) => (
                t!("contact-panel-edit-contact"),
                "user-pen",
                PanelAction::EditContact(card.uid.clone()),
            ),
            None => (
                t!("contact-panel-add-contact"),
                "user-plus",
                PanelAction::AddContact(p.name.clone(), p.address.clone()),
            ),
        };
        // A suggestion to add them makes Add to Contacts (an empty editor)
        // its Review.
        let suggestion = self.panel_suggestion().filter(|s| s.address == p.address);
        let adding = card.is_none() && suggestion.is_some();
        let browse = Action::Attachments(super::attachments::LibAction::Open {
            account: ALL_MAIL.into(),
            mailbox: None,
            person: Some(p.address.clone()),
        });
        div()
            .flex()
            .flex_col()
            // Who they are.
            .child(
                div()
                    .pt_4()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(sender_picture(
                        &initials(&name),
                        self.address_mark(&p.address.to_lowercase()),
                        44.,
                        person_index(&name),
                        c,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                div()
                                    .id("contact-panel-name")
                                    .debug_selector(|| "contact-panel-name".into())
                                    .text_size(px(15.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .whitespace_normal()
                                    .child(name.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(11.5))
                                    .text_color(rgb(c.muted))
                                    .truncate()
                                    .child(p.address.clone()),
                            )
                            // How they're referred to (RFC 9554 §3.4).
                            .children(card.filter(|card| !card.pronouns.is_empty()).map(|card| {
                                div()
                                    .id("contact-panel-pronouns")
                                    .debug_selector(|| "contact-panel-pronouns".into())
                                    .text_size(px(11.5))
                                    .text_color(rgb(c.muted))
                                    .truncate()
                                    .child(card.pronouns.join(", "))
                            })),
                    ),
            )
            .children(facts.into_iter().map(|(icon, text)| {
                div()
                    .mt_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(px(12.))
                    .child(icon_el(icon, 13., c.muted))
                    .child(div().min_w_0().truncate().child(text))
            }))
            .child(
                div()
                    .mt_3()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .child(
                        self.button(
                            "contact-panel-email",
                            t!("contact-panel-email"),
                            "compose",
                            compose,
                            false,
                            cx,
                        )
                        .h(px(30.))
                        .text_size(px(12.))
                        .border_1()
                        .border_color(rgb(c.border)),
                    )
                    .when(!adding, |d| {
                        d.child(
                            self.button(
                                "contact-panel-card",
                                contact.0,
                                contact.1,
                                Action::ContactPanel(contact.2),
                                false,
                                cx,
                            )
                            .h(px(30.))
                            .text_size(px(12.))
                            .border_1()
                            .border_color(rgb(c.border)),
                        )
                    }),
            )
            .children(
                crate::manage::backend::relationships::company_domain(&p.address).map(|domain| {
                    div().mt_2().child(self.link(
                        "contact-panel-company",
                        &t!("crm-everyone-at", domain = domain.clone()),
                        Action::Crm(super::relationships::CrmAction::OpenCompany(domain)),
                        cx,
                    ))
                }),
            )
            // What their signature adds.
            .children(suggestion.map(|s| self.signature_suggestion(s, cx)))
            .child(label(t!("crm-keep-in-touch")))
            .child(
                div()
                    .id("contact-panel-last-written")
                    .debug_selector(|| "contact-panel-last-written".into())
                    .mb_1()
                    .text_size(px(12.))
                    .text_color(rgb(c.muted))
                    .child(super::relationships::last_written_text(
                        p.last_written,
                        chrono::Utc::now().timestamp(),
                    )),
            )
            .child(self.cadence_chips("contact-panel-cadence", &p.address, &p.name, cx))
            // Their latest mail.
            .child(label(t!("contact-panel-recent-mail")))
            .when(p.recent.is_empty(), |d| {
                d.child(empty(t!("contact-panel-no-other-mail")))
            })
            .children(p.recent.iter().enumerate().map(|(i, m)| {
                let open =
                    Action::OpenSummaryMail(m.account.to_string(), m.mailbox(), m.id.clone());
                let subject = if m.subject.trim().is_empty() {
                    t!("contact-panel-no-subject").to_owned()
                } else {
                    m.subject.clone()
                };
                row(format!("contact-panel-mail-{i}"), open)
                    .aria_label(subject.clone())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .when(m.unread, |d| d.font_weight(FontWeight::SEMIBOLD))
                                    .truncate()
                                    .child(subject),
                            )
                            .child(
                                div()
                                    .text_size(px(11.))
                                    .text_color(rgb(c.muted))
                                    .truncate()
                                    .child(m.snippet.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_size(px(11.))
                            .text_color(rgb(c.muted))
                            .child(date_short(m.date)),
                    )
            }))
            // What they sent or were sent.
            .child(label(t!("contact-panel-shared-attachments")))
            .when(p.attachments.is_empty(), |d| {
                d.child(empty(t!("contact-panel-no-attachments")))
            })
            .children(p.attachments.iter().enumerate().map(|(i, item)| {
                let a = item.attachment();
                row(
                    format!("contact-panel-attachment-{i}"),
                    Action::ContactPanel(PanelAction::OpenAttachment(item.clone())),
                )
                .aria_label(a.name.clone())
                .child(icon_el(item.kind().icon(), 16., c.muted))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(12.5))
                        .truncate()
                        .child(a.name.clone()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(11.))
                        .text_color(rgb(c.muted))
                        .child(human_size(a.size as u64)),
                )
            }))
            .when(!p.attachments.is_empty(), |d| {
                d.child(div().mt_1().child(self.link(
                    "contact-panel-browse",
                    t!("contact-panel-browse-attachments"),
                    browse,
                    cx,
                )))
            })
            // What is ahead with them.
            .child(label(t!("contact-panel-upcoming-events")))
            .when(p.events.is_empty(), |d| {
                d.child(empty(t!("contact-panel-no-events")))
            })
            .children(p.events.iter().enumerate().map(|(i, e)| {
                let when = event_when(e);
                row(
                    format!("contact-panel-event-{i}"),
                    Action::ContactPanel(PanelAction::OpenEvent(e.start)),
                )
                .aria_label(e.summary.clone())
                .child(icon_el("calendar", 15., c.accent))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(12.5))
                                .truncate()
                                .child(e.summary.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(c.muted))
                                .truncate()
                                .child(when),
                        ),
                )
            }))
    }
}

impl MailApp {
    /// The signature's suggestion over the email, where the panel can't
    /// show it (`signature_in_banner`; `single`: the reader is alone in
    /// the window): what it found on one line, Add Contact or Update
    /// Contact, Review and Dismiss. Has the person read when they aren't.
    pub(super) fn signature_banner(
        &self,
        m: &Mail,
        single: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.signature_in_banner(single) {
            return None;
        }
        self.request_contact_panel(m, m.body.is_some() || m.html.is_some(), cx);
        if self.contact_panel.for_message != m.id {
            return None;
        }
        let s = self.panel_suggestion()?;
        let details = suggestion_rows(s)
            .into_iter()
            .map(|(_, text)| text)
            .collect::<Vec<_>>()
            .join(" · ");
        let (text, label, icon) = if s.updates() {
            (
                t!("contact-panel-signature-banner-newer", details = details),
                t!("contact-panel-signature-update"),
                "user-pen",
            )
        } else {
            (
                t!("contact-panel-signature-banner", details = details),
                t!("contact-panel-signature-add"),
                "user-plus",
            )
        };
        let applying = self.contact_panel.applying;
        Some(
            self.banner(
                "signature-banner",
                "sparkles",
                BannerStyle::Outlined,
                div().whitespace_normal().child(text),
                [
                    self.button(
                        "signature-banner-apply",
                        label,
                        icon,
                        Action::ContactPanel(PanelAction::ApplySignature),
                        false,
                        cx,
                    )
                    .when(applying, |d| d.opacity(0.6))
                    .into_any_element(),
                    self.link(
                        "signature-banner-review",
                        t!("contact-panel-signature-review"),
                        Action::ContactPanel(PanelAction::ReviewSignature),
                        cx,
                    )
                    .into_any_element(),
                    self.link(
                        "signature-banner-dismiss",
                        t!("contact-panel-signature-dismiss").trim_start_matches('@'),
                        Action::ContactPanel(PanelAction::DismissSignature),
                        cx,
                    )
                    .into_any_element(),
                ],
            )
            .into_any_element(),
        )
    }

    /// What the signature `s` adds to the address book or their card:
    /// each thing found, then Add Contact or Update Contact (at once),
    /// Review (in the editor) and Dismiss. Plain text only: nothing in it
    /// is a link.
    fn signature_suggestion(&self, s: &Suggestion, cx: &Context<Self>) -> Stateful<Div> {
        let c = self.colors();
        let rows = suggestion_rows(s);
        let (label, icon) = if s.updates() {
            (t!("contact-panel-signature-update"), "user-pen")
        } else {
            (t!("contact-panel-signature-add"), "user-plus")
        };
        let applying = self.contact_panel.applying;
        div()
            .id("contact-panel-signature")
            .debug_selector(|| "contact-panel-signature".into())
            .role(Role::Group)
            .aria_label(t!("contact-panel-signature-found"))
            .mt_4()
            .p_3()
            .rounded(px(radius_sm()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.raised))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(icon_el("sparkles", 13., c.accent))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.muted))
                            .child(if s.updates() {
                                t!("contact-panel-signature-newer")
                            } else {
                                t!("contact-panel-signature-found")
                            }),
                    )
                    .child(
                        self.button(
                            "contact-panel-signature-dismiss",
                            t!("contact-panel-signature-dismiss"),
                            "x",
                            Action::ContactPanel(PanelAction::DismissSignature),
                            false,
                            cx,
                        )
                        .h(px(24.)),
                    ),
            )
            .children(rows.into_iter().map(|(icon, text)| {
                div()
                    .flex()
                    .items_start()
                    .gap_2()
                    .text_size(px(12.))
                    .child(div().pt(px(2.)).child(icon_el(icon, 13., c.muted)))
                    .child(div().flex_1().min_w_0().whitespace_normal().child(text))
            }))
            .child(
                div()
                    .mt_1()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .child(
                        self.button(
                            "contact-panel-signature-apply",
                            label,
                            icon,
                            Action::ContactPanel(PanelAction::ApplySignature),
                            true,
                            cx,
                        )
                        .h(px(30.))
                        .text_size(px(12.))
                        .when(applying, |d| d.opacity(0.6)),
                    )
                    .child(
                        self.button(
                            "contact-panel-signature-review",
                            t!("contact-panel-signature-review"),
                            "pencil",
                            Action::ContactPanel(PanelAction::ReviewSignature),
                            false,
                            cx,
                        )
                        .h(px(30.))
                        .text_size(px(12.))
                        .border_1()
                        .border_color(rgb(c.border)),
                    ),
            )
    }
}

#[cfg(test)]
impl MailApp {
    pub(super) fn contact_panel_person(&self) -> Option<&Person> {
        self.contact_panel.person.as_ref()
    }

    /// Forgets the suggestions dismissed.
    pub(super) fn contact_panel_undismiss(&mut self) {
        self.contact_panel.dismissed.clear();
    }
}

/// What the suggestion `s` holds, a row each with its icon: the name, the
/// title and organization together, each phone number and address.
fn suggestion_rows(s: &Suggestion) -> Vec<(&'static str, String)> {
    let mut rows: Vec<(&'static str, String)> = Vec::new();
    if let Some(name) = &s.name {
        rows.push(("user", name.clone()));
    }
    let work = [s.title.as_deref(), s.org.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ");
    if !work.is_empty() {
        rows.push(("building", work));
    }
    rows.extend(s.phones.iter().map(|ph| ("phone", ph.clone())));
    rows.extend(s.addresses.iter().map(|a| ("map-pin", a.clone())));
    rows
}

/// When an event is, as the panel lists it: its day, and its time unless
/// it lasts all day.
/// The time now in a card's TZ: a zone's name (`Europe/Stockholm`) or a
/// UTC offset (`+01:00`, `-0500`).
fn their_time(tz: &str) -> Option<String> {
    let tz = tz.trim();
    let now = chrono::Utc::now();
    let pattern = t!("dates-calendar-time");
    if let Ok(zone) = tz.parse::<chrono_tz::Tz>() {
        return Some(now.with_timezone(&zone).local(pattern));
    }
    let (sign, digits) = match tz.as_bytes().first()? {
        b'+' => (1, &tz[1..]),
        b'-' => (-1, &tz[1..]),
        _ => return None,
    };
    let digits: String = digits.chars().filter(|c| *c != ':').collect();
    if digits.len() != 4 && digits.len() != 2 {
        return None;
    }
    let hours: i32 = digits.get(..2)?.parse().ok()?;
    let minutes: i32 = digits
        .get(2..)
        .filter(|m| !m.is_empty())
        .map_or(Some(0), |m| m.parse().ok())?;
    if hours > 14 || minutes > 59 {
        return None;
    }
    let offset = chrono::FixedOffset::east_opt(sign * (hours * 3600 + minutes * 60))?;
    Some(now.with_timezone(&offset).local(pattern))
}

pub(super) fn event_when(e: &crate::sync::ical::Event) -> String {
    use crate::i18n::dates::format;
    let Some(start) = chrono::DateTime::from_timestamp(e.start, 0) else {
        return String::new();
    };
    // All-day events start at midnight UTC of their date.
    if e.all_day {
        format(&start, t!("dates-weekday-month-day"))
    } else {
        format(
            &start.with_timezone(&chrono::Local),
            t!("dates-weekday-month-day-time"),
        )
    }
}
