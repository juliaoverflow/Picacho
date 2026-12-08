//! Inbox control in the window (see `manage::inbox_control`): the VIP mark
//! beside a sender, the inbox's VIPs and Screener views (`Lens`) with the
//! Screener's Approve / Block / Category decisions, their sidebar links,
//! the message menu's entries, which new mail is announced, scheduled
//! delivery (mail held from the inbox until its time, `manage::delivery`,
//! with Deliver now above the list), and Settings → Inbox Control (VIPs,
//! the Screener, notifications, quiet hours and delivery).
use super::*;
use crate::manage::categories::Category;
use crate::manage::inbox_control::{EVERY_DAY, NotifyMode, QuietWindow, WEEKDAYS, WEEKEND};
use crate::manage::sounds::{Builtin, Sound};

/// How the inbox is looked at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Lens {
    /// The inbox, without what waits in the Screener.
    #[default]
    Inbox,
    /// Only VIPs' mail.
    Vips,
    /// Only first-time senders' mail, waiting for a decision.
    Screener,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum ControlAction {
    /// Shows the inbox through a lens, or whole again.
    Lens(Lens),
    /// Makes a message's sender a VIP, or no longer one (its id).
    ToggleVip(String),
    /// Adds the address or @domain typed in Settings as a VIP.
    AddVip,
    RemoveVip(String),
    /// Lets these messages' senders into the inbox (none: the sender the
    /// Screener shows).
    Approve(Vec<String>),
    /// Blocks these messages' senders: their mail goes to Trash.
    Block(Vec<String>),
    /// Lists the categories to route these messages' senders to.
    RouteMenu(Vec<String>),
    /// Approves these messages' senders and sorts them into a category.
    Route(Vec<String>, Category),
    ToggleScreener,
    ForgetApproval(String),
    SetMode(NotifyMode),
    ToggleSilent(Category),
    ToggleQuiet,
    ToggleVipsBreak,
    /// Adds the quiet window typed in Settings.
    AddWindow,
    RemoveWindow(usize),
    /// Turns a window's day (0 = Monday) on or off.
    ToggleDay(usize, u32),
    /// The days a new window starts on.
    NewDays(u8),
    /// Pauses notifications for this many minutes (0: until tomorrow
    /// morning).
    Pause(i64),
    Resume,
    /// Lists the sounds to choose from for an account (its id), or for
    /// every notification (`None`).
    SoundMenu(Option<String>),
    /// Chooses the sound for an account, or every notification; `None`
    /// gives an account the default sound again.
    SetSound(Option<String>, Option<Sound>),
    /// Asks for a sound file for an account, or every notification.
    ChooseSoundFile(Option<String>),
    /// Plays the sound an account, or every notification, makes.
    PreviewSound(Option<String>),
    /// Turns scheduled delivery on or off.
    ToggleDelivery,
    /// Adds the delivery time typed in Settings.
    AddDeliveryTime,
    /// Takes a delivery time (minutes after midnight) away.
    RemoveDeliveryTime(u16),
    /// Turns deliveries on a day (0 = Monday) on or off.
    ToggleDeliveryDay(u32),
    /// Delivers on these days.
    DeliveryDays(u8),
    /// Lets VIPs' mail through at once, or holds it too.
    ToggleDeliveryVips,
    /// Delivers what waits now.
    DeliverNow,
}

/// Settings' fields for inbox control.
pub(super) struct ControlUi {
    pub(super) vip: Entity<InputState>,
    pub(super) quiet_start: Entity<InputState>,
    pub(super) quiet_end: Entity<InputState>,
    pub(super) new_days: u8,
    /// A delivery time to add.
    pub(super) delivery_time: Entity<InputState>,
}
impl ControlUi {
    pub(super) fn new(window: &mut Window, cx: &mut App) -> Self {
        let quiet_start = input(t!("inbox-control-starts-placeholder"), false, window, cx);
        let quiet_end = input(t!("inbox-control-ends-placeholder"), false, window, cx);
        let delivery_time = input(t!("inbox-control-delivery-placeholder"), false, window, cx);
        Self {
            vip: input(t!("inbox-control-vip-placeholder"), false, window, cx),
            quiet_start,
            quiet_end,
            new_days: EVERY_DAY,
            delivery_time,
        }
    }
}

/// The days of the week, Monday first, as a quiet window's buttons name
/// them.
pub(super) fn day_names() -> [&'static str; 7] {
    [
        t!("inbox-control-day-mon"),
        t!("inbox-control-day-tue"),
        t!("inbox-control-day-wed"),
        t!("inbox-control-day-thu"),
        t!("inbox-control-day-fri"),
        t!("inbox-control-day-sat"),
        t!("inbox-control-day-sun"),
    ]
}

/// A window's days in words: every day, weekdays, weekends, or each.
pub(super) fn days_text(days: u8) -> String {
    match days & EVERY_DAY {
        EVERY_DAY => t!("inbox-control-every-day").into(),
        WEEKDAYS => t!("inbox-control-weekdays").into(),
        WEEKEND => t!("inbox-control-weekends").into(),
        0 => t!("inbox-control-no-days").into(),
        d => {
            let names = day_names();
            (0..7)
                .filter(|i| d & (1 << i) != 0)
                .map(|i| names[i])
                .collect::<Vec<_>>()
                .join(" ")
        }
    }
}

impl MailApp {
    fn save_control(&mut self, cx: &mut Context<Self>) {
        self.control.save(&self.backend.store);
        // A change to delivery may deliver mail, which filters the list.
        if !self.delivery_tick(cx) {
            self.filter(cx);
        }
        // The next delivery may be at another time now (iOS schedules its
        // announcement ahead).
        if cfg!(target_os = "ios") {
            let backend = self.backend.clone();
            cx.background_executor()
                .spawn(async move { crate::manage::delivery::reschedule(&backend) })
                .detach();
        }
        cx.notify();
    }

    /// Whether `m` waits for its delivery (`manage::delivery`): left out
    /// of the inbox, and not announced until it's delivered. Lists work it
    /// out once for all their rows (`InboxControl::holding`).
    #[cfg(test)]
    pub(super) fn held(&self, m: &Mail) -> bool {
        self.control.holds(m, &chrono::Local::now())
    }

    /// Notes the new inbox mail delivery holds among `arrived`, to be
    /// announced when it's delivered; off the window's thread.
    pub(super) fn hold_arrivals(&mut self, arrived: &[Mail], cx: &mut Context<Self>) {
        let now = chrono::Local::now();
        let Some(holding) = self.control.holding(&now) else {
            return;
        };
        let held: Vec<Mail> = arrived
            .iter()
            .filter(|m| self.control.holds_with(&holding, m))
            .map(|m| Mail {
                body: crate::manage::model::OptText::NONE,
                html: crate::manage::model::OptText::NONE,
                ..m.clone()
            })
            .collect();
        if held.is_empty() {
            return;
        }
        let backend = self.backend.clone();
        let at = now.timestamp();
        cx.background_executor()
            .spawn(async move {
                crate::manage::delivery::note_held(&backend.store, &held, at);
                crate::manage::delivery::reschedule(&backend);
            })
            .detach();
    }

    /// Looks for a delivery that came (or delivery turned on or off, or
    /// mail delivered by hand): the list and the counts change, and what
    /// was held is announced while Picacho isn't in front. Returns whether
    /// anything changed (the list is filtered then).
    pub(super) fn delivery_tick(&mut self, cx: &mut Context<Self>) -> bool {
        let from = self.control.holding(&chrono::Local::now()).map(|h| h.after);
        if from == self.delivery_from {
            return false;
        }
        self.delivery_from = from;
        self.filter(cx);
        self.refresh_counts(cx);
        cx.notify();
        // Once the window retires, the background monitor announces.
        if self.retired {
            return true;
        }
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let delivered = cx
                .background_executor()
                .spawn(async move {
                    let delivered =
                        crate::manage::delivery::deliver_due(&backend, &chrono::Local::now());
                    crate::manage::delivery::reschedule(&backend);
                    delivered
                })
                .await;
            let _ = this.update(cx, |this, _| {
                // In front, it's seen as it surfaces.
                if this.active || this.retired {
                    return;
                }
                for (a, mail) in delivered {
                    let fresh: Vec<&Mail> = mail.iter().collect();
                    this.announce_new_mail(&a, &fresh);
                }
            });
        })
        .detach();
        true
    }

    /// The next delivery's time, as `13:00`, or `Mon 09:00` when it's on
    /// another day; `None` while delivery is off.
    pub(super) fn next_delivery_text(&self) -> Option<String> {
        let now = chrono::Local::now();
        let next = self.control.delivery.next_scheduled(&now)?;
        let time = next.format("%H:%M").to_string();
        if next.date_naive() == now.date_naive() {
            return Some(time);
        }
        let day = chrono::Datelike::weekday(&next).num_days_from_monday() as usize;
        Some(format!("{} {time}", day_names()[day]))
    }

    /// Whether `m` waits in the Screener. Nothing does until who is known
    /// has been read (everyone would be new).
    pub(super) fn screened(&self, m: &Mail) -> bool {
        self.control.screener.enabled
            && !m.pending
            && self.sorting.known_ready()
            && self
                .control
                .screens(m, &self.sorting.sorter.known, self.sorting.prefs())
    }

    /// Whether the open list is an inbox the lenses apply to: not
    /// searched, nor results, subscriptions or a summary in its place.
    pub(super) fn lens_applies(&self) -> bool {
        self.folder == Folder::Inbox
            && self.local_results.is_none()
            && !self.subs_open
            && !self.summary_open
    }

    /// After the list is filtered: keeps the lens's rows (VIPs', or the
    /// Screener's), or leaves out the Screener's from the inbox.
    pub(super) fn keep_lens(&mut self, searching: bool) {
        self.screened_waiting = 0;
        self.held_waiting = 0;
        // Mail waiting for its delivery, worked out once for the whole
        // list: out of every list but a search typed (`hides_held`).
        let holding = self
            .control
            .holding(&chrono::Local::now())
            .filter(|_| self.hides_held(searching));
        let listed = &self.messages;
        let entries = listed.entries();
        if !self.lens_applies() {
            if let Some(h) = &holding {
                let held = |&i: &usize| super::held(h, &entries[i], listed.verdict(i));
                self.held_waiting = self.visible.iter().filter(|i| held(i)).count();
                if self.held_waiting > 0 {
                    self.visible.retain(|i| !held(i));
                }
            }
            return;
        }
        // The inbox: out of its lenses unless searched (below), counted
        // for the bar above it either way.
        let holding = self.control.holding(&chrono::Local::now());
        let held = |i: usize| {
            holding
                .as_ref()
                .is_some_and(|h| super::held(h, &entries[i], listed.verdict(i)))
        };
        if holding.is_some() {
            self.held_waiting = (0..entries.len())
                .filter(|&i| held(i) && listed.verdict(i).admitted())
                .count();
        }
        let screening = self.control.screener.enabled && self.sorting.known_ready();
        if screening {
            self.screened_waiting = (0..entries.len())
                .filter(|&i| !held(i) && listed.verdict(i).screened())
                .count();
        }
        if searching {
            return;
        }
        let lens = self.lens;
        let mut visible = std::mem::take(&mut self.visible);
        if holding.is_some() {
            visible.retain(|&i| !held(i));
        }
        match lens {
            Lens::Vips => visible.retain(|&i| listed.verdict(i).vip()),
            Lens::Screener => visible.retain(|&i| listed.verdict(i).screened()),
            Lens::Inbox if screening => visible.retain(|&i| !listed.verdict(i).screened()),
            Lens::Inbox => {}
        }
        self.visible = visible;
    }

    /// Whether the open list leaves out mail waiting for its delivery:
    /// the inbox, All Mail and Starred (unless searched), and saved
    /// searches and virtual folders, which list as their folders would.
    /// A search typed (in a folder, or every account's mail) finds it: it
    /// was asked for. Subscriptions, summaries and Waiting For list other
    /// things.
    pub(super) fn hides_held(&self, searching: bool) -> bool {
        if self.subs_open || self.summary_open || self.waiting_open {
            return false;
        }
        match &self.local_results {
            Some(results) => results.saved.is_some(),
            None => {
                !searching && matches!(self.folder, Folder::Inbox | Folder::All | Folder::Starred)
            }
        }
    }

    /// The tab new mail like `m` shows under, as far as announcing it
    /// goes; looked at closely (a code is Primary, which a quick look
    /// can't tell).
    pub(super) fn announced_tab(&self, m: &Mail) -> Category {
        let sorter = &self.sorting.sorter;
        let prefs = &sorter.prefs;
        if !prefs.sorting() {
            return Category::Primary;
        }
        let ai = sorter.model();
        let content = sorter
            .content(m)
            .filter(|c| c.complete)
            .unwrap_or_else(|| crate::manage::categories::Content::of_with(m, ai.as_deref()));
        prefs.fold(crate::manage::categories::decide(
            m,
            content,
            prefs,
            &sorter.known,
        ))
    }

    /// Whether new mail `m` is announced: to an account the workspace on
    /// lets speak up, not filed away or silenced by a rule, not waiting in
    /// the Screener, and as the notification settings and quiet hours say.
    /// Mail in a watched conversation is announced as a VIP's is, whatever
    /// rules, the Screener and the notification mode say.
    pub(super) fn announces(&self, m: &Mail) -> bool {
        if !self.workspace_announces(&m.account) {
            return false;
        }
        if self.org.forces(m) {
            // Unless it waits for its delivery: announced then.
            let now = chrono::Local::now();
            return !self.control.holds(m, &now) && self.control.announces_forced(&now);
        }
        let category = |m: &Mail| self.announced_tab(m);
        let facts = crate::manage::organize::Facts {
            category: Some(&category),
            header: None,
        };
        !self.org.silenced_with(m, &facts)
            && self.control.announces(
                m,
                self.screened(m),
                || self.announced_tab(m),
                &chrono::Local::now(),
            )
    }

    /// The mark beside a VIP's name in the list.
    pub(super) fn vip_mark(&self, m: &Mail, size: f32) -> Option<AnyElement> {
        if m.pending || !self.control.is_vip(&m.from) {
            return None;
        }
        let c = self.colors();
        let selector = format!("vip-mark-{}", m.id);
        Some(
            div()
                .id(SharedString::from(selector.clone()))
                .debug_selector(move || selector)
                .flex_shrink_0()
                .role(Role::Image)
                .aria_label(t!("inbox-control-vip"))
                .child(icon_el("vip", size, c.accent))
                .tooltip(|w, cx| Tooltip::new(t!("inbox-control-vip")).build(w, cx))
                .into_any_element(),
        )
    }

    /// The message menu's entries: VIP, and the Screener's decisions for
    /// mail waiting in it.
    pub(super) fn control_entries(&self, m: &Mail) -> Vec<Entry> {
        if m.from.trim().is_empty() || self.folder == Folder::Drafts {
            return vec![];
        }
        let ids = vec![m.id.clone()];
        let mut entries = vec![
            Entry::Separator,
            entry(
                if self.control.is_vip(&m.from) {
                    t!("inbox-control-remove-from-vips")
                } else {
                    t!("inbox-control-add-to-vips")
                },
                "vip",
                Action::Control(ControlAction::ToggleVip(m.id.clone())),
            ),
        ];
        if self.screened(m) {
            entries.push(entry(
                t!("inbox-control-approve-sender"),
                "check",
                Action::Control(ControlAction::Approve(ids.clone())),
            ));
            if self.sorting.prefs().sorting() {
                entries.push(entry(
                    t!("inbox-control-route-to-category"),
                    "inboxes",
                    Action::Control(ControlAction::RouteMenu(ids.clone())),
                ));
            }
            entries.push(danger(
                t!("inbox-control-block-sender"),
                "ban",
                Action::Control(ControlAction::Block(ids)),
            ));
        }
        entries
    }

    /// The senders of these messages (none: the Screener's current one),
    /// lowercase, each once.
    fn control_senders(&self, ids: &[String]) -> Vec<String> {
        let mut seen = HashSet::new();
        let chosen: HashSet<&str> = ids.iter().map(String::as_str).collect();
        let senders: Vec<&str> = if ids.is_empty() {
            self.screener_current()
                .into_iter()
                .map(|m| m.from.as_str())
                .collect()
        } else {
            self.messages
                .entries()
                .iter()
                .filter(|m| chosen.contains(&*m.id))
                .map(|m| m.from.as_str())
                .collect()
        };
        senders
            .into_iter()
            .map(|m| m.trim().to_lowercase())
            .filter(|f| !f.is_empty() && seen.insert(f.clone()))
            .collect()
    }

    /// The message whose sender the Screener asks about: the one open, if
    /// it waits there, else the first listed.
    fn screener_current(&self) -> Option<&Mail> {
        let open = self
            .selected
            .as_ref()
            .and_then(|id| self.messages.find(id))
            .map(|m| &**m)
            .filter(|m| self.screened(m));
        open.or_else(|| {
            self.visible
                .iter()
                .filter_map(|&i| self.messages.row(i))
                .map(|m| &**m)
                .find(|m| self.screened(m))
        })
    }

    /// Opens the inbox (every account's, where the sidebar shows them
    /// together) through `lens`.
    fn open_lens(&mut self, lens: Lens, w: &mut Window, cx: &mut Context<Self>) {
        if lens == Lens::Inbox {
            self.lens = Lens::Inbox;
            self.filter(cx);
            cx.notify();
            return;
        }
        if !self.lens_applies() || self.search_open {
            let account = if self.shows_all_mail() && self.accounts.len() > 1 {
                Some(ALL_MAIL.to_owned())
            } else {
                self.account
                    .clone()
                    .filter(|a| a != ALL_MAIL)
                    .or_else(|| self.first_account())
            };
            if account.is_none() {
                return;
            }
            self.open_mailbox(account, Folder::Inbox.into(), w, cx);
        }
        self.lens = lens;
        self.selection.clear();
        self.filter(cx);
        self.scroll_list_to_top();
        cx.notify();
    }

    pub(super) fn control_action(
        &mut self,
        action: ControlAction,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let now = chrono::Utc::now().timestamp();
        match action {
            ControlAction::Lens(lens) => self.open_lens(lens, w, cx),
            ControlAction::ToggleVip(id) => {
                let Some(from) = self.messages.find(&id).map(|m| m.from.clone()) else {
                    return;
                };
                match self.control.toggle_vip(&from) {
                    Some(true) => {
                        self.notice(t!("inbox-control-now-a-vip", from = from), false, cx)
                    }
                    Some(false) => {
                        self.notice(t!("inbox-control-no-longer-a-vip", from = from), false, cx)
                    }
                    None => return,
                }
                self.save_control(cx);
            }
            ControlAction::AddVip => {
                let text = Self::value(&self.control_ui.vip, cx);
                if self.control.is_vip(&text) && !text.trim().starts_with('@') {
                    Self::set(&self.control_ui.vip, "", w, cx);
                    return;
                }
                match self.control.toggle_vip(&text) {
                    Some(_) => {
                        Self::set(&self.control_ui.vip, "", w, cx);
                        self.save_control(cx);
                    }
                    None => self.notice(t!("organize-type-an-address-or-and-a"), true, cx),
                }
            }
            ControlAction::RemoveVip(address) => {
                self.control.vips.retain(|v| *v != address);
                self.save_control(cx);
            }
            ControlAction::Approve(ids) => {
                let senders = self.control_senders(&ids);
                if senders.is_empty() {
                    return;
                }
                for s in &senders {
                    self.control.approve(s);
                }
                let text = match senders.as_slice() {
                    [one] => t!("inbox-control-approved", from = one),
                    _ => t!("inbox-control-approved-several", count = senders.len()),
                };
                self.notice(text, false, cx);
                self.save_control(cx);
            }
            ControlAction::Block(ids) => {
                let senders = self.control_senders(&ids);
                if senders.is_empty() {
                    return;
                }
                for s in &senders {
                    if !self.org.is_blocked(s) {
                        self.org.blocked.push(s.clone());
                    }
                }
                self.org.save(&self.backend.store);
                let gone: Vec<String> = self
                    .messages
                    .entries()
                    .iter()
                    .filter(|m| {
                        senders.contains(&m.from.trim().to_lowercase()) && m.folder != Folder::Trash
                    })
                    .map(|m| m.id.to_string())
                    .collect();
                let text = match senders.as_slice() {
                    [one] => t!("organize-blocked-their-mail-goes-to-trash", from = one),
                    _ => t!("inbox-control-blocked-several", count = senders.len()),
                };
                self.notice(text, false, cx);
                if !gone.is_empty() {
                    self.apply(gone, Change::Move(Folder::Trash), cx);
                }
                self.filter(cx);
                cx.notify();
            }
            ControlAction::RouteMenu(ids) => {
                let entries: Vec<Entry> = self
                    .sorting
                    .prefs()
                    .tabs()
                    .into_iter()
                    .map(|c| {
                        entry(
                            t!("categories-move-to", category = c.label()),
                            c.icon(),
                            Action::Control(ControlAction::Route(ids.clone(), c)),
                        )
                    })
                    .collect();
                if !entries.is_empty() {
                    self.open_menu_here(entries, w, cx);
                }
            }
            ControlAction::Route(ids, category) => {
                let ids = if ids.is_empty() {
                    self.screener_current()
                        .map(|m| vec![m.id.clone()])
                        .unwrap_or_default()
                } else {
                    ids
                };
                let senders = self.control_senders(&ids);
                if senders.is_empty() {
                    return;
                }
                for s in &senders {
                    self.control.approve(s);
                }
                self.control.save(&self.backend.store);
                // Sorted there from now on, as moving them to a tab does.
                self.cat_action(categories::CatAction::MoveSenders(ids, category), w, cx);
                self.filter(cx);
                cx.notify();
            }
            ControlAction::ToggleScreener => {
                let on = !self.control.screener.enabled;
                self.control.set_screening(on, now);
                if on {
                    self.load_known(cx);
                } else if self.lens == Lens::Screener {
                    self.lens = Lens::Inbox;
                }
                self.save_control(cx);
            }
            ControlAction::ForgetApproval(address) => {
                self.control.forget_approval(&address);
                self.save_control(cx);
            }
            ControlAction::SetMode(mode) => {
                self.control.notifications.mode = mode;
                self.save_control(cx);
            }
            ControlAction::ToggleSilent(category) => {
                self.control.toggle_silent(category);
                self.save_control(cx);
            }
            ControlAction::ToggleQuiet => {
                let q = &mut self.control.notifications.quiet;
                q.enabled = !q.enabled;
                if q.enabled && q.windows.is_empty() {
                    q.windows.push(QuietWindow::default());
                }
                self.save_control(cx);
            }
            ControlAction::ToggleVipsBreak => {
                let q = &mut self.control.notifications.quiet;
                q.vips_break_through = !q.vips_break_through;
                self.save_control(cx);
            }
            ControlAction::AddWindow => {
                let start =
                    QuietWindow::parse_clock(&Self::value(&self.control_ui.quiet_start, cx));
                let end = QuietWindow::parse_clock(&Self::value(&self.control_ui.quiet_end, cx));
                let (Some(start), Some(end)) = (start, end) else {
                    self.notice(t!("inbox-control-enter-times-like"), true, cx);
                    return;
                };
                if self.control_ui.new_days == 0 {
                    self.notice(t!("inbox-control-choose-a-day"), true, cx);
                    return;
                }
                let q = &mut self.control.notifications.quiet;
                q.windows.push(QuietWindow {
                    days: self.control_ui.new_days,
                    start,
                    end: end % (24 * 60),
                });
                q.enabled = true;
                Self::set(&self.control_ui.quiet_start, "", w, cx);
                Self::set(&self.control_ui.quiet_end, "", w, cx);
                self.save_control(cx);
            }
            ControlAction::RemoveWindow(i) => {
                let q = &mut self.control.notifications.quiet;
                if i < q.windows.len() {
                    q.windows.remove(i);
                    self.save_control(cx);
                }
            }
            ControlAction::ToggleDay(i, day) => {
                if let Some(window) = self.control.notifications.quiet.windows.get_mut(i)
                    && day < 7
                {
                    window.days ^= 1 << day;
                    self.save_control(cx);
                }
            }
            ControlAction::NewDays(days) => {
                self.control_ui.new_days = days;
                cx.notify();
            }
            ControlAction::Pause(minutes) => {
                let until = if minutes > 0 {
                    now + minutes * 60
                } else {
                    // Until 8 in the morning, here: today's before it, else
                    // tomorrow's.
                    let local = chrono::Local::now();
                    let day = if chrono::Timelike::hour(&local) < 8 {
                        local.date_naive()
                    } else {
                        local.date_naive() + chrono::Days::new(1)
                    };
                    day.and_hms_opt(8, 0, 0)
                        .and_then(|t| t.and_local_timezone(chrono::Local).earliest())
                        .map_or(now + 12 * 3600, |t| t.timestamp())
                };
                self.control.notifications.quiet.paused_until = until;
                let at = chrono::DateTime::from_timestamp(until, 0)
                    .map(|t| t.with_timezone(&chrono::Local).format("%H:%M").to_string())
                    .unwrap_or_default();
                self.notice(t!("inbox-control-paused-until", time = at), false, cx);
                self.save_control(cx);
            }
            ControlAction::Resume => {
                self.control.notifications.quiet.paused_until = 0;
                self.save_control(cx);
            }
            ControlAction::SoundMenu(account) => {
                let entries = self.sound_entries(account.as_deref());
                self.open_menu_here(entries, w, cx);
            }
            ControlAction::SetSound(account, sound) => self.set_sound(account, sound, cx),
            ControlAction::ChooseSoundFile(account) => self.choose_sound_file(account, cx),
            ControlAction::PreviewSound(account) => {
                let sound = self
                    .control
                    .notifications
                    .sounds
                    .for_account(account.as_deref());
                crate::manage::sounds::play(&sound, true);
            }
            ControlAction::ToggleDelivery => {
                let d = &mut self.control.delivery;
                d.set_enabled(!d.enabled, now);
                self.save_control(cx);
            }
            ControlAction::AddDeliveryTime => {
                let typed = Self::value(&self.control_ui.delivery_time, cx);
                let Some(minute) = QuietWindow::parse_clock(&typed) else {
                    self.notice(t!("inbox-control-enter-a-time-like"), true, cx);
                    return;
                };
                let d = &mut self.control.delivery;
                let minute = minute % (24 * 60);
                if !d.times.contains(&minute) && !d.add_time(minute) {
                    self.notice(
                        t!(
                            "inbox-control-too-many-delivery-times",
                            count = crate::manage::delivery::MAX_TIMES
                        ),
                        true,
                        cx,
                    );
                    return;
                }
                Self::set(&self.control_ui.delivery_time, "", w, cx);
                self.save_control(cx);
            }
            ControlAction::RemoveDeliveryTime(minute) => {
                self.control.delivery.remove_time(minute);
                self.save_control(cx);
            }
            ControlAction::ToggleDeliveryDay(day) => {
                if day < 7 {
                    self.control.delivery.days ^= 1 << day;
                    self.save_control(cx);
                }
            }
            ControlAction::DeliveryDays(days) => {
                self.control.delivery.days = days & EVERY_DAY;
                self.save_control(cx);
            }
            ControlAction::ToggleDeliveryVips => {
                let d = &mut self.control.delivery;
                d.vips_immediate = !d.vips_immediate;
                self.save_control(cx);
            }
            ControlAction::DeliverNow => {
                if !self.control.delivery.active() {
                    return;
                }
                let waiting = self.held_waiting;
                // Everything shown waiting, though dated a little ahead of
                // this computer's clock; what arrives later waits.
                let holding = self.control.holding(&chrono::Local::now());
                let control = &self.control;
                let latest = self
                    .messages
                    .entries()
                    .iter()
                    .filter(|m| {
                        holding.is_some_and(|h| {
                            crate::manage::inbox_control::InboxControl::holds_parts(
                                &h,
                                m.folder,
                                m.pending(),
                                m.date,
                                || control.is_vip(&m.from),
                            )
                        })
                    })
                    .map(|m| m.date)
                    .max()
                    .unwrap_or(now);
                self.control.delivery.deliver_now(now.max(latest));
                if waiting > 0 {
                    self.notice(t!("inbox-control-delivered", count = waiting), false, cx);
                }
                self.save_control(cx);
            }
        }
    }

    /// Saves the sound chosen for `account` (or every notification), and
    /// plays it.
    fn set_sound(&mut self, account: Option<String>, sound: Option<Sound>, cx: &mut Context<Self>) {
        let sounds = &mut self.control.notifications.sounds;
        match &account {
            Some(id) => sounds.set_account(id, sound),
            None => sounds.default = sound.unwrap_or_default(),
        }
        // Accounts removed since keep no sound.
        let accounts = &self.accounts;
        sounds.retain_accounts(|id| accounts.iter().any(|a| a.id == id));
        let now = sounds.for_account(account.as_deref());
        crate::manage::sounds::play(&now, true);
        self.save_control(cx);
    }

    /// Asks for a sound file, copies it into the sounds folder and makes it
    /// `account`'s sound (or every notification's).
    fn choose_sound_file(&mut self, account: Option<String>, cx: &mut Context<Self>) {
        let picker = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("sounds-choose").into()),
        });
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = picker.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                this.task(
                    cx,
                    move |b| {
                        crate::manage::sounds::adopt(
                            &path,
                            &crate::manage::sounds::dir_for(&b.store.path),
                        )
                    },
                    move |this, result, cx| match result {
                        Ok(copy) => this.set_sound(account, Some(Sound::File(copy)), cx),
                        Err(e) => this.notice(format!("{e:#}"), true, cx),
                    },
                );
            });
        })
        .detach();
    }

    /// The sounds to choose from for `account` (or every notification),
    /// the chosen one checked.
    fn sound_entries(&self, account: Option<&str>) -> Vec<Entry> {
        let sounds = &self.control.notifications.sounds;
        let chosen = match account {
            Some(id) => sounds.accounts.get(id).cloned(),
            None => Some(sounds.default.clone()),
        };
        let owner = account.map(str::to_owned);
        let set =
            |sound: Option<Sound>| Action::Control(ControlAction::SetSound(owner.clone(), sound));
        let mut entries = Vec::new();
        if account.is_some() {
            entries.push(checked(
                t!("sounds-same-as-default", sound = sounds.default.label()),
                chosen.is_none(),
                set(None),
            ));
            entries.push(Entry::Separator);
        }
        for sound in [Sound::System, Sound::Silent] {
            entries.push(checked(
                sound.label(),
                chosen.as_ref() == Some(&sound),
                set(Some(sound.clone())),
            ));
        }
        entries.push(Entry::Separator);
        for b in Builtin::ALL {
            let sound = Sound::Builtin(b);
            entries.push(checked(
                sound.label(),
                chosen.as_ref() == Some(&sound),
                set(Some(sound.clone())),
            ));
        }
        // Files chosen before, for this or any other account, then a new one.
        let mut files: Vec<Sound> = std::iter::once(&sounds.default)
            .chain(sounds.accounts.values())
            .filter(|s| matches!(s, Sound::File(_)))
            .cloned()
            .collect();
        files.sort_by_key(|s| s.label());
        files.dedup();
        if !files.is_empty() {
            entries.push(Entry::Separator);
        }
        for sound in files {
            entries.push(checked(
                sound.label(),
                chosen.as_ref() == Some(&sound),
                set(Some(sound.clone())),
            ));
        }
        entries.push(Entry::Separator);
        entries.push(entry(
            t!("sounds-choose-file"),
            "music",
            Action::Control(ControlAction::ChooseSoundFile(owner.clone())),
        ));
        entries
    }

    /// A button naming the sound of `account` (or every notification) that
    /// lists the others, with one that plays it beside it.
    pub(super) fn sound_picker(&self, account: Option<&str>, cx: &Context<Self>) -> Div {
        let sounds = &self.control.notifications.sounds;
        let (label, sound) = match account.map(|id| sounds.accounts.get(id)) {
            Some(None) => (
                t!("sounds-same-as-default", sound = sounds.default.label()),
                sounds.default.clone(),
            ),
            Some(Some(s)) => (s.label(), s.clone()),
            None => (sounds.default.label(), sounds.default.clone()),
        };
        let key = account.unwrap_or("default");
        let owner = account.map(str::to_owned);
        div()
            .flex()
            .items_center()
            .gap_1()
            .child(
                self.button(
                    SharedString::from(format!("sound-{key}")),
                    &label,
                    if sound == Sound::Silent {
                        "volume-x"
                    } else {
                        "volume-2"
                    },
                    Action::Control(ControlAction::SoundMenu(owner.clone())),
                    false,
                    cx,
                )
                .max_w(px(260.))
                .overflow_hidden(),
            )
            .when(sound.played_here(), |d| {
                d.child(self.button(
                    SharedString::from(format!("sound-play-{key}")),
                    &format!("@{}", t!("sounds-play")),
                    "play",
                    Action::Control(ControlAction::PreviewSound(owner)),
                    false,
                    cx,
                ))
            })
    }

    /// Links to the inbox's VIPs and Screener under the sidebar's
    /// mailboxes, while there are VIPs or the Screener is on.
    pub(super) fn control_sidebar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.control.vips.is_empty() && !self.control.screener.enabled {
            return None;
        }
        let c = self.colors();
        let item = |id: &'static str,
                    label: &'static str,
                    icon: &'static str,
                    active: bool,
                    count: usize,
                    action: Action| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .role(Role::Link)
                .aria_label(label)
                .aria_selected(active)
                .h(px(30.))
                .px_2()
                .rounded(px(radius_sm()))
                .flex()
                .items_center()
                .gap_2()
                .cursor_pointer()
                .text_size(c.ts(13.))
                .when(active, |d| d.bg(rgb(c.soft)))
                .hover(move |s| s.bg(rgb(c.surface)))
                .text_color(rgb(if active { c.text } else { c.muted }))
                .child(div().size(px(12.)))
                .child(icon_el(icon, 15., if active { c.accent } else { c.muted }))
                .child(div().flex_1().min_w_0().truncate().child(label))
                .when(count > 0, |d| {
                    d.child(
                        div()
                            .px(px(6.))
                            .h(px(18.))
                            .flex()
                            .items_center()
                            .rounded_full()
                            .bg(rgb(c.soft))
                            .text_size(c.ts(11.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.accent))
                            .child(fmt_count(count)),
                    )
                })
                .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
        };
        // A lens's link: shows the inbox through it, or whole again.
        let lens_item = |id: &'static str,
                         label: &'static str,
                         icon: &'static str,
                         lens: Lens,
                         count: usize| {
            let active = self.lens == lens && self.lens_applies();
            let to = if active { Lens::Inbox } else { lens };
            item(
                id,
                label,
                icon,
                active,
                count,
                Action::Control(ControlAction::Lens(to)),
            )
        };
        let mut list = div().flex().flex_col().gap(px(1.)).mt_3().child(
            div()
                .px_2()
                .pb_1()
                .text_size(c.ts(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(c.muted))
                .child(t!("inbox-control-inbox-control")),
        );
        if !self.control.vips.is_empty() {
            list = list.child(lens_item(
                "sidebar-vips",
                t!("inbox-control-vips"),
                "vip",
                Lens::Vips,
                0,
            ));
        }
        if self.control.screener.enabled {
            let waiting = if self.lens_applies() {
                self.screened_waiting
            } else {
                0
            };
            list = list.child(lens_item(
                "sidebar-screener",
                t!("inbox-control-screener"),
                "screener",
                Lens::Screener,
                waiting,
            ));
        }
        Some(list.into_any_element())
    }

    /// The bar above the inbox's list: what a lens shows (and the way back),
    /// the Screener's decision about the sender it shows, or how many new
    /// senders wait there.
    pub(super) fn lens_bar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        // All Mail, Starred and saved searches: only what waits for its
        // delivery, where they leave it out (`keep_lens`).
        if !self.lens_applies() {
            return self.delivery_bar(cx);
        }
        if !Self::value(&self.search, cx).trim().is_empty() {
            return None;
        }
        let c = self.colors();
        let act = |a: ControlAction| Action::Control(a);
        let bar = |id: &'static str| {
            div()
                .id(id)
                .debug_selector(move || id.into())
                .mt_2()
                .px_3()
                .py_2()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .rounded(px(radius_md()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .text_size(c.ts(12.))
        };
        let small = |el: Stateful<Div>| el.h(px(28.)).px_2().text_size(c.ts(12.));
        let back = small(self.button(
            "lens-back",
            t!("inbox-control-back-to-inbox"),
            "",
            act(ControlAction::Lens(Lens::Inbox)),
            false,
            cx,
        ));
        match self.lens {
            Lens::Inbox => {
                let mut bars: Vec<AnyElement> = Vec::new();
                // Mail waiting for its delivery, and the way to have it now.
                bars.extend(self.delivery_bar(cx));
                if self.screened_waiting > 0 {
                    bars.push(
                        bar("screener-waiting")
                            .child(icon_el("screener", 14., c.accent))
                            .child(div().flex_1().min_w_0().text_color(rgb(c.text)).child(t!(
                                "inbox-control-waiting-in-screener",
                                count = self.screened_waiting
                            )))
                            .child(small(self.button(
                                "screener-review",
                                t!("inbox-control-review"),
                                "",
                                act(ControlAction::Lens(Lens::Screener)),
                                true,
                                cx,
                            )))
                            .into_any_element(),
                    );
                }
                match bars.len() {
                    0 => None,
                    1 => bars.pop(),
                    _ => Some(div().flex().flex_col().children(bars).into_any_element()),
                }
            }
            Lens::Vips => Some(
                bar("vips-bar")
                    .child(icon_el("vip", 14., c.accent))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_color(rgb(c.text))
                            .child(t!("inbox-control-vips-about")),
                    )
                    .child(back)
                    .into_any_element(),
            ),
            Lens::Screener => {
                let mut b = bar("screener-bar").child(icon_el("screener", 14., c.accent));
                match self.screener_current() {
                    None => {
                        b = b.child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_color(rgb(c.muted))
                                .child(t!("inbox-control-screener-empty")),
                        );
                    }
                    Some(m) => {
                        let from = m.from.trim().to_lowercase();
                        let count = self
                            .visible
                            .iter()
                            .filter(|&&i| {
                                self.messages.entries()[i]
                                    .from
                                    .trim()
                                    .eq_ignore_ascii_case(&from)
                            })
                            .count();
                        let name = if m.sender.trim().is_empty()
                            || m.sender.trim().eq_ignore_ascii_case(&from)
                        {
                            from.clone()
                        } else {
                            format!("{} <{from}>", m.sender.trim())
                        };
                        b = b
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(160.))
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .truncate()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(c.text))
                                            .child(name),
                                    )
                                    .child(div().text_color(rgb(c.muted)).child(t!(
                                        "inbox-control-first-time-sender",
                                        count = count
                                    ))),
                            )
                            .child(small(self.button(
                                "screener-approve",
                                t!("inbox-control-approve"),
                                "check",
                                act(ControlAction::Approve(vec![m.id.clone()])),
                                true,
                                cx,
                            )))
                            .when(self.sorting.prefs().sorting(), |d| {
                                d.child(small(self.button(
                                    "screener-route",
                                    t!("inbox-control-category"),
                                    "inboxes",
                                    act(ControlAction::RouteMenu(vec![m.id.clone()])),
                                    false,
                                    cx,
                                )))
                            })
                            .child(small(self.button(
                                "screener-block",
                                t!("inbox-control-block"),
                                "ban",
                                act(ControlAction::Block(vec![m.id.clone()])),
                                false,
                                cx,
                            )));
                    }
                }
                Some(b.child(back).into_any_element())
            }
        }
    }

    /// The bar saying how much of the list waits for its delivery, and
    /// until when, with Deliver now; `None` while nothing is left out.
    fn delivery_bar(&self, cx: &Context<Self>) -> Option<AnyElement> {
        if self.held_waiting == 0 {
            return None;
        }
        let c = self.colors();
        let text = match self.next_delivery_text() {
            Some(time) => t!(
                "inbox-control-waiting-for-delivery",
                count = self.held_waiting,
                time = time
            ),
            None => t!(
                "inbox-control-waiting-for-delivery-now",
                count = self.held_waiting
            ),
        };
        Some(
            div()
                .id("delivery-waiting")
                .debug_selector(|| "delivery-waiting".into())
                .role(Role::Status)
                .mt_2()
                .px_3()
                .py_2()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .rounded(px(radius_md()))
                .border_1()
                .border_color(rgb(c.border))
                .bg(rgb(c.raised))
                .text_size(c.ts(12.))
                .child(icon_el("clock", 14., c.accent))
                .child(div().flex_1().min_w_0().text_color(rgb(c.text)).child(text))
                .child(
                    self.button(
                        "deliver-now",
                        t!("inbox-control-deliver-now"),
                        "mail",
                        Action::Control(ControlAction::DeliverNow),
                        true,
                        cx,
                    )
                    .h(px(28.))
                    .px_2()
                    .text_size(c.ts(12.)),
                )
                .into_any_element(),
        )
    }

    /// Settings → Inbox Control.
    pub(super) fn inbox_control_page(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let control = &self.control;
        let act = |a: ControlAction| Action::Control(a);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let row = |id: String, text: String, trailing: AnyElement| {
            div()
                .id(SharedString::from(id.clone()))
                .debug_selector(move || id)
                .flex()
                .items_center()
                .gap_3()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(c.ts(13.))
                        .child(text),
                )
                .child(trailing)
        };

        // VIPs.
        let mut vips = Rows::new().row(small(t!("inbox-control-vips-caption").into()));
        for (i, v) in control.vips.iter().enumerate() {
            vips = vips.row(row(
                format!("vip-row-{i}"),
                v.clone(),
                self.button(
                    format!("remove-vip-{i}"),
                    t!("inbox-control-remove"),
                    "",
                    act(ControlAction::RemoveVip(v.clone())),
                    false,
                    cx,
                )
                .into_any_element(),
            ));
        }
        vips = vips.row(
            div()
                .flex()
                .gap_2()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .child(field(Input::new(&self.control_ui.vip), c, false)),
                )
                .child(self.button(
                    "add-vip",
                    t!("inbox-control-add-vip"),
                    "vip",
                    act(ControlAction::AddVip),
                    true,
                    cx,
                )),
        );

        // The Screener.
        let mut screener = Rows::new().row(self.switch_setting(
            t!("inbox-control-screen-new-senders"),
            t!("inbox-control-screen-new-senders-caption"),
            "screener-on".into(),
            control.screener.enabled,
            act(ControlAction::ToggleScreener),
            cx,
        ));
        if control.screener.enabled {
            if control.screener.approved.is_empty() {
                screener = screener.row(small(t!("inbox-control-none-approved").into()));
            }
            for (i, a) in control.screener.approved.iter().enumerate() {
                screener = screener.row(row(
                    format!("approved-row-{i}"),
                    t!("inbox-control-approved-sender", from = a),
                    self.button(
                        format!("forget-approved-{i}"),
                        t!("inbox-control-forget"),
                        "",
                        act(ControlAction::ForgetApproval(a.clone())),
                        false,
                        cx,
                    )
                    .into_any_element(),
                ));
            }
        }

        // Notifications.
        let modes = self
            .segmented(
                "notify-mode",
                NotifyMode::ALL
                    .iter()
                    .map(|m| {
                        (
                            m.label().to_owned(),
                            act(ControlAction::SetMode(*m)),
                            control.notifications.mode == *m,
                        )
                    })
                    .collect(),
                cx,
            )
            .max_w(px(460.));
        let mut notifications = Rows::new().row(self.setting(
            t!("inbox-control-alert-for"),
            t!("inbox-control-alert-for-caption"),
            modes,
        ));
        // What they sound like: every notification, then any account that
        // makes a sound of its own. Phones leave it to the system.
        if !cfg!(any(target_os = "android", target_os = "ios")) {
            notifications = notifications.row(self.setting_row(
                t!("sounds-sound"),
                t!("sounds-sound-caption"),
                self.sound_picker(None, cx),
            ));
            if self.accounts.len() > 1 {
                for a in &self.accounts {
                    notifications = notifications.row(self.setting_row(
                        &a.email,
                        "",
                        self.sound_picker(Some(&a.id), cx),
                    ));
                }
            }
        }
        let sorting = self.sorting.prefs().sorting();
        let parent = if sorting {
            t!("inbox-control-alert-for")
        } else {
            t!("categories-sort-the-inbox")
        };
        let everything = control.notifications.mode == NotifyMode::Everything;
        notifications = self.shown_with(
            notifications,
            everything && sorting,
            parent,
            |mut notifications| {
                for category in self.sorting.prefs().tabs() {
                    notifications = notifications.row(self.switch_setting(
                        &t!("inbox-control-alert-category", category = category.label()),
                        "",
                        format!("notify-category-{}", category.key()),
                        !control.notifications.silent.contains(&category),
                        act(ControlAction::ToggleSilent(category)),
                        cx,
                    ));
                }
                notifications
            },
        );

        // Quiet hours.
        let quiet = &control.notifications.quiet;
        let mut hours = Rows::new().row(self.switch_setting(
            t!("inbox-control-quiet-hours"),
            t!("inbox-control-quiet-hours-caption"),
            "quiet-on".into(),
            quiet.enabled,
            act(ControlAction::ToggleQuiet),
            cx,
        ));
        hours = self.shown_with(
            hours,
            quiet.enabled,
            t!("inbox-control-quiet-hours"),
            |mut hours| {
                for (i, window) in quiet.windows.iter().enumerate() {
                    let days = self.day_picker(
                        &format!("quiet-{i}"),
                        |d| window.on(d),
                        move |d| act(ControlAction::ToggleDay(i, d)),
                        cx,
                    );
                    let selector = format!("quiet-row-{i}");
                    hours = hours.row(
                        div()
                            .id(SharedString::from(selector.clone()))
                            .debug_selector(move || selector)
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(160.))
                                    .flex()
                                    .flex_col()
                                    .child(div().text_size(c.ts(13.)).child(t!(
                                        "inbox-control-window",
                                        start = QuietWindow::clock(window.start),
                                        end = QuietWindow::clock(window.end)
                                    )))
                                    .child(small(days_text(window.days))),
                            )
                            .child(days)
                            .child(self.button(
                                format!("remove-quiet-{i}"),
                                t!("inbox-control-remove"),
                                "",
                                act(ControlAction::RemoveWindow(i)),
                                false,
                                cx,
                            )),
                    );
                }
                let presets = self
                    .segmented(
                        "quiet-new-days",
                        [
                            (t!("inbox-control-every-day"), EVERY_DAY),
                            (t!("inbox-control-weekdays"), WEEKDAYS),
                            (t!("inbox-control-weekends"), WEEKEND),
                        ]
                        .into_iter()
                        .map(|(label, days)| {
                            (
                                label.to_owned(),
                                act(ControlAction::NewDays(days)),
                                self.control_ui.new_days == days,
                            )
                        })
                        .collect(),
                        cx,
                    )
                    .max_w(px(360.));
                hours = hours.row(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(small(t!("inbox-control-add-quiet-time").into()))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .items_center()
                                .child(div().w(px(110.)).child(field(
                                    Input::new(&self.control_ui.quiet_start),
                                    c,
                                    false,
                                )))
                                .child(small("–".into()))
                                .child(div().w(px(110.)).child(field(
                                    Input::new(&self.control_ui.quiet_end),
                                    c,
                                    false,
                                )))
                                .child(presets)
                                .child(self.button(
                                    "add-quiet",
                                    t!("inbox-control-add"),
                                    "plus",
                                    act(ControlAction::AddWindow),
                                    true,
                                    cx,
                                )),
                        ),
                );
                hours = hours.row(self.switch_setting(
                    t!("inbox-control-vips-break-through"),
                    t!("inbox-control-vips-break-through-caption"),
                    "quiet-vips".into(),
                    quiet.vips_break_through,
                    act(ControlAction::ToggleVipsBreak),
                    cx,
                ));
                hours
            },
        );
        let now = chrono::Utc::now().timestamp();
        let pause = if quiet.paused(now) {
            let at = chrono::DateTime::from_timestamp(quiet.paused_until, 0)
                .map(|t| t.with_timezone(&chrono::Local).format("%H:%M").to_string())
                .unwrap_or_default();
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(c.ts(13.))
                        .child(t!("inbox-control-paused-until", time = at)),
                )
                .child(self.button(
                    "quiet-resume",
                    t!("inbox-control-resume"),
                    "",
                    act(ControlAction::Resume),
                    true,
                    cx,
                ))
        } else {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(c.ts(13.))
                        .child(t!("inbox-control-pause-notifications")),
                )
                .child(self.button(
                    "quiet-pause-hour",
                    t!("inbox-control-for-an-hour"),
                    "",
                    act(ControlAction::Pause(60)),
                    false,
                    cx,
                ))
                .child(self.button(
                    "quiet-pause-morning",
                    t!("inbox-control-until-tomorrow"),
                    "",
                    act(ControlAction::Pause(0)),
                    false,
                    cx,
                ))
        };
        hours = hours.row(pause);

        self.settings_column()
            .child(self.settings_group(t!("inbox-control-vips"), vips))
            .child(self.settings_group(t!("inbox-control-screener"), screener))
            .child(self.settings_group(t!("inbox-control-notifications"), notifications))
            .child(self.settings_group(t!("inbox-control-quiet-hours"), hours))
            .child(self.settings_group(t!("inbox-control-delivery"), self.delivery_rows(cx)))
            .into_any_element()
    }

    /// A button for each day of the week, Monday first, each on or off as
    /// `on` says, `toggle` turning it; their selectors `{prefix}-day-{d}`.
    fn day_picker(
        &self,
        prefix: &str,
        on: impl Fn(u32) -> bool,
        toggle: impl Fn(u32) -> Action,
        cx: &Context<Self>,
    ) -> Div {
        let c = self.colors();
        let names = day_names();
        div().flex().gap_1().children((0..7u32).map(|d| {
            let on = on(d);
            let selector = format!("{prefix}-day-{d}");
            let action = toggle(d);
            div()
                .id(SharedString::from(selector.clone()))
                .debug_selector(move || selector)
                .role(Role::CheckBox)
                .aria_label(names[d as usize])
                .aria_toggled(if on { Toggled::True } else { Toggled::False })
                .size(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .cursor_pointer()
                .text_size(c.ts(11.))
                .font_weight(FontWeight::SEMIBOLD)
                .bg(rgb(if on { c.accent } else { c.surface }))
                .text_color(rgb(if on { c.on_accent } else { c.muted }))
                .child(names[d as usize].chars().next().unwrap_or(' ').to_string())
                .tooltip(move |w, cx| Tooltip::new(names[d as usize]).build(w, cx))
                .on_click(cx.listener(move |this, _, w, cx| this.handle(action.clone(), w, cx)))
        }))
    }

    /// Settings → Inbox Control → Delivery: on or off, its times and
    /// days, VIPs, and the next delivery with Deliver now.
    fn delivery_rows(&self, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let delivery = &self.control.delivery;
        let act = |a: ControlAction| Action::Control(a);
        let small = |t: String| div().text_size(c.ts(12.)).text_color(rgb(c.muted)).child(t);
        let rows = Rows::new().row(self.switch_setting(
            t!("inbox-control-scheduled-delivery"),
            t!("inbox-control-scheduled-delivery-caption"),
            "delivery-on".into(),
            delivery.enabled,
            act(ControlAction::ToggleDelivery),
            cx,
        ));
        self.shown_with(
            rows,
            delivery.enabled,
            t!("inbox-control-scheduled-delivery"),
            |mut rows| {
                // The times, each with the way to take it away.
                let times = div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(delivery.times.iter().map(|&t| {
                        let clock = QuietWindow::clock(t);
                        let selector = format!("delivery-time-{t}");
                        let remove = SharedString::from(t!(
                            "inbox-control-remove-delivery-time",
                            time = clock.clone()
                        ));
                        div()
                            .id(SharedString::from(selector.clone()))
                            .debug_selector(move || selector)
                            .role(Role::Button)
                            .aria_label(remove.clone())
                            .h(px(28.))
                            .pl_3()
                            .pr_2()
                            .flex()
                            .items_center()
                            .gap_1()
                            .rounded_full()
                            .cursor_pointer()
                            .border_1()
                            .border_color(rgb(c.border))
                            .bg(rgb(c.surface))
                            .hover(move |s| s.bg(rgb(c.soft)))
                            .text_size(c.ts(13.))
                            .child(clock)
                            .child(icon_el("close", 12., c.muted))
                            .tooltip(move |w, cx| Tooltip::new(remove.clone()).build(w, cx))
                            .on_click(cx.listener(move |this, _, w, cx| {
                                this.handle(act(ControlAction::RemoveDeliveryTime(t)), w, cx)
                            }))
                    }));
                rows = rows.row(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(small(t!("inbox-control-delivery-times").into()))
                        .when(delivery.times.is_empty(), |d| {
                            d.child(small(t!("inbox-control-no-delivery-times").into()))
                        })
                        .child(times)
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .items_center()
                                .child(div().w(px(110.)).child(field(
                                    Input::new(&self.control_ui.delivery_time),
                                    c,
                                    false,
                                )))
                                .child(self.button(
                                    "add-delivery-time",
                                    t!("inbox-control-add-delivery-time"),
                                    "plus",
                                    act(ControlAction::AddDeliveryTime),
                                    true,
                                    cx,
                                )),
                        ),
                );
                // The days.
                let presets = self
                    .segmented(
                        "delivery-days",
                        [
                            (t!("inbox-control-every-day"), EVERY_DAY),
                            (t!("inbox-control-weekdays"), WEEKDAYS),
                        ]
                        .into_iter()
                        .map(|(label, days)| {
                            (
                                label.to_owned(),
                                act(ControlAction::DeliveryDays(days)),
                                delivery.days == days,
                            )
                        })
                        .collect(),
                        cx,
                    )
                    .max_w(px(260.));
                rows = rows.row(
                    div()
                        .id("delivery-days-row")
                        .debug_selector(|| "delivery-days-row".into())
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .flex_1()
                                .min_w(px(160.))
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .text_size(c.ts(13.))
                                        .child(t!("inbox-control-delivery-days")),
                                )
                                .child(small(days_text(delivery.days))),
                        )
                        .child(self.day_picker(
                            "delivery",
                            |d| delivery.on(d),
                            move |d| act(ControlAction::ToggleDeliveryDay(d)),
                            cx,
                        ))
                        .child(presets),
                );
                rows = rows.row(self.switch_setting(
                    t!("inbox-control-deliver-vips-at-once"),
                    t!("inbox-control-deliver-vips-at-once-caption"),
                    "delivery-vips".into(),
                    delivery.vips_immediate,
                    act(ControlAction::ToggleDeliveryVips),
                    cx,
                ));
                // When the next one is, and the way to have it now.
                let next = match self.next_delivery_text() {
                    Some(time) => t!("inbox-control-next-delivery", time = time),
                    None => t!("inbox-control-no-delivery-scheduled").to_owned(),
                };
                rows.row(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(div().text_size(c.ts(13.)).child(next))
                                .when(self.held_waiting > 0, |d| {
                                    d.child(small(t!(
                                        "inbox-control-waiting-count",
                                        count = self.held_waiting
                                    )))
                                }),
                        )
                        .child(self.button(
                            "settings-deliver-now",
                            t!("inbox-control-deliver-now"),
                            "mail",
                            act(ControlAction::DeliverNow),
                            false,
                            cx,
                        )),
                )
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    #[test]
    fn days_in_words() {
        assert_eq!(days_text(EVERY_DAY), "Every day");
        assert_eq!(days_text(WEEKEND), "Weekends");
        assert_eq!(days_text(0b101), "Mon Wed");
    }

    #[test]
    fn a_new_control_is_quiet_by_default() {
        let c = crate::manage::inbox_control::InboxControl::default();
        assert!(!c.screener.enabled && c.vips.is_empty() && !c.notifications.quiet.enabled);
    }
}
