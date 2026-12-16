//! The Summary's overview (`summary.rs`): what an inbox (or All
//! Accounts) adds up to, at a glance. A greeting with the day; a row of
//! counts (unread mail, what needs you, replies waited on, parcels on the
//! way, what was spent this month, mail snoozed), each opening where it's
//! found; then the widgets, in two columns where there's room: the Daily
//! digest (`digest.rs`), Coming Up (the calendar's next events and the
//! snoozed mail coming back), Waiting for Replies (`follow_up.rs`), Inbox
//! Activity (mail received each of the last two weeks' days and who sent
//! most), Packages and Receipts.
//!
//! Everything shown is what this device already has: the calendar as last
//! synced, the store's Inbox rows (`Store::inbox_activity`), the follow-ups
//! and snoozes kept here. Nothing is fetched to draw it; Activity and
//! Coming Up are read off the window's thread with the parcels and
//! receipts (`load_summary`).
use super::*;
use crate::manage::backend::{FollowUp, Snoozed};
use crate::manage::receipts;
use crate::manage::store::ActivityRow;
use crate::manage::widgets::WidgetEvent;
use chrono::{NaiveDate, TimeZone, Timelike};

/// Days the activity chart shows, today the last.
pub(super) const ACTIVITY_DAYS: usize = 14;
/// Senders Activity names at most.
const TOP_SENDERS: usize = 4;
/// Events Coming Up lists at most.
const AGENDA_SHOWN: usize = 4;
/// Snoozed messages Coming Up lists at most.
const SNOOZED_SHOWN: usize = 3;
/// Snoozed mail coming back within this many days is listed in Coming Up.
const SNOOZED_DAYS: i64 = 7;
/// Follow-ups Waiting for Replies lists at most.
const WAITING_SHOWN: usize = 4;
/// The content's width from which the widgets make two columns.
const TWO_COLUMNS: f32 = 960.;

/// What the overview reads off the window's thread, with the parcels and
/// receipts.
#[derive(Clone, Debug, Default)]
pub(super) struct Overview {
    pub(super) activity: Option<Activity>,
    /// The calendar's next occurrences (`widgets::calendar_agenda`).
    pub(super) agenda: Vec<WidgetEvent>,
    /// A calendar is set up.
    pub(super) calendar: bool,
}

/// What came to the Inbox lately.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Activity {
    /// Messages received each day, oldest first, the last today's.
    pub(super) days: Vec<usize>,
    /// The first of `days`' days.
    pub(super) first: NaiveDate,
    /// The last seven days', and the seven before's.
    pub(super) this_week: usize,
    pub(super) last_week: usize,
    /// Who sent most these two weeks, most first: their name, how many,
    /// and their address.
    pub(super) senders: Vec<(String, usize, String)>,
}

/// Activity of `rows` (any order), of the `ACTIVITY_DAYS` up to `today`,
/// local days by `day_of`.
pub(super) fn activity(
    rows: &[ActivityRow],
    today: NaiveDate,
    day_of: impl Fn(i64) -> Option<NaiveDate>,
) -> Activity {
    let first = today
        .checked_sub_days(chrono::Days::new(ACTIVITY_DAYS as u64 - 1))
        .unwrap_or(today);
    let mut days = vec![0usize; ACTIVITY_DAYS];
    let mut senders: HashMap<String, (String, usize, String)> = HashMap::new();
    for row in rows {
        let Some(day) = day_of(row.date) else {
            continue;
        };
        let Ok(at) = usize::try_from((day - first).num_days()) else {
            continue;
        };
        if at >= ACTIVITY_DAYS {
            continue;
        }
        days[at] += 1;
        let (key, name) = sender_of(row);
        if key.is_empty() {
            continue;
        }
        let entry = senders.entry(key.clone()).or_insert_with(|| (name, 0, key));
        entry.1 += 1;
    }
    let half = ACTIVITY_DAYS - 7;
    let this_week = days[half..].iter().sum();
    let last_week = days[half.saturating_sub(7)..half].iter().sum();
    let mut senders: Vec<(String, usize, String)> = senders.into_values().collect();
    senders.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    senders.truncate(TOP_SENDERS);
    Activity {
        days,
        first,
        this_week,
        last_week,
        senders,
    }
}

/// Who sent `row`: the address (lowercase) it's counted by, and the name
/// it's shown by (the address's part before the "@" without one).
fn sender_of(row: &ActivityRow) -> (String, String) {
    let from = row.from.trim();
    let address = match (from.rfind('<'), from.rfind('>')) {
        (Some(a), Some(b)) if a < b => &from[a + 1..b],
        _ => from,
    }
    .trim()
    .to_lowercase();
    let name = row.sender.trim().trim_matches('"').trim();
    let name = if name.is_empty() || name.contains('@') {
        address.split('@').next().unwrap_or_default().to_owned()
    } else {
        name.to_owned()
    };
    let key = if address.is_empty() {
        name.to_lowercase()
    } else {
        address
    };
    (key, name)
}

/// Reads what the overview shows of `accounts`: their Inbox's activity and
/// the calendar's next events. Off the window's thread.
pub(super) fn read(b: &Backend, accounts: &[String], now: i64) -> Overview {
    let today = chrono::Local::now().date_naive();
    let since = today
        .checked_sub_days(chrono::Days::new(ACTIVITY_DAYS as u64))
        .and_then(|d| d.and_hms_opt(0, 0, 0))
        .and_then(|d| chrono::Local.from_local_datetime(&d).earliest())
        .map_or(now - (ACTIVITY_DAYS as i64 + 1) * 86_400, |d| d.timestamp());
    let mut rows = Vec::new();
    for a in accounts {
        match b.store.inbox_activity(a, since) {
            Ok(mut found) => rows.append(&mut found),
            Err(e) => eprintln!("Picacho: couldn't read the Inbox's activity: {e:#}"),
        }
    }
    let activity = activity(&rows, today, |t| {
        chrono::Local
            .timestamp_opt(t, 0)
            .single()
            .map(|d| d.date_naive())
    });
    // The calendars the Calendar view shows.
    let hidden: HashSet<String> = b
        .store
        .preference(super::calendar_views::HIDDEN_CALENDARS)
        .and_then(|j| serde_json::from_str(&j).ok())
        .unwrap_or_default();
    let (calendar, agenda) =
        crate::manage::widgets::calendar_agenda(&b.store, now, |href| !hidden.contains(href));
    Overview {
        activity: Some(activity),
        agenda,
        calendar,
    }
}

/// Where a link of the briefing stands in for its text while a sentence
/// is put together (`Brief::sentence`): private-use characters no
/// translation writes.
const MARKS: [char; 3] = ['\u{F8F0}', '\u{F8F1}', '\u{F8F2}'];

/// How a link of the briefing reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tone {
    Plain,
    /// Something late: in the danger color.
    Late,
}

/// The overview's briefing: a few sentences about the inbox, with the
/// facts in them links to where they're found.
#[derive(Clone, Default)]
pub(super) struct Brief {
    pub(super) text: String,
    /// Each link's place in `text`, where it leads, and how it reads.
    pub(super) links: Vec<(std::ops::Range<usize>, Action, Tone)>,
}

impl Brief {
    /// Adds a sentence: `template` as a translation wrote it, `MARKS` in
    /// place of each of `links`' text.
    fn sentence(&mut self, template: String, links: Vec<(String, Action, Tone)>) {
        if !self.text.is_empty() {
            self.text.push(' ');
        }
        let mut rest = template.as_str();
        loop {
            let next = rest
                .char_indices()
                .find_map(|(i, c)| MARKS.iter().position(|m| *m == c).map(|n| (i, n)));
            let Some((at, n)) = next else {
                self.text.push_str(rest);
                break;
            };
            self.text.push_str(&rest[..at]);
            if let Some((label, action, tone)) = links.get(n) {
                let start = self.text.len();
                self.text.push_str(label);
                self.links
                    .push((start..self.text.len(), action.clone(), *tone));
            }
            rest = &rest[at + MARKS[n].len_utf8()..];
        }
    }
}

fn mark(n: usize) -> String {
    MARKS[n].to_string()
}

/// The greeting for `hour` (local, 0–23).
fn greeting(hour: u32) -> &'static str {
    match hour {
        5..=11 => t!("overview-good-morning"),
        12..=17 => t!("overview-good-afternoon"),
        _ => t!("overview-good-evening"),
    }
}

impl MailApp {
    /// The accounts the open Summary covers.
    fn overview_accounts(&self) -> Vec<&Account> {
        let id = self.account.as_deref().unwrap_or_default();
        self.accounts
            .iter()
            .filter(|a| id == fwd::ALL_MAIL || a.id == id)
            .collect()
    }

    /// The overview's heading: a greeting, and the day with the inbox.
    pub(super) fn overview_heading(&self, title: &str) -> Div {
        use crate::i18n::dates::Local as _;
        let c = self.colors();
        let now = chrono::Local::now();
        let day = now.date_naive().local(t!("dates-long-weekday-month-day"));
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .child(
                div()
                    .id("overview-greeting")
                    .debug_selector(|| "overview-greeting".into())
                    .text_size(c.ts(19.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(greeting(now.hour())),
            )
            .child(
                div()
                    .id("summary-account")
                    .debug_selector(|| "summary-account".into())
                    .min_w_0()
                    .truncate()
                    .text_size(c.ts(12.5))
                    .text_color(rgb(c.muted))
                    .child(if title.is_empty() {
                        day
                    } else {
                        format!("{day} · {title}")
                    }),
            )
    }

    /// The Summary's overview: its counts, then its widgets.
    pub(super) fn summary_overview(
        &self,
        single: bool,
        all: bool,
        cx: &Context<Self>,
    ) -> AnyElement {
        let content = self.window_width.get() - self.sidebar_shown.get();
        let two = !single && content >= TWO_COLUMNS;
        let column = || div().flex_1().min_w_0().flex().flex_col().gap_4();
        let digest = self.summarizing.on.then(|| self.digest_widget(true, cx));
        let coming = self.coming_up_widget(cx);
        let waiting = self.waiting_widget(cx);
        let activity = self.activity_widget();
        let packages = self.packages_widget(true, all, cx);
        let receipts = self.receipts_widget(true, all, cx);
        let trips = self.trips_widget(true, all, cx);
        // Left the digest, what's coming (trips among it, while one is
        // ahead) and waited on; right the inbox's activity and what it
        // found. A column left short (nothing coming, nothing waited on)
        // takes from the other's top, so neither stands empty beside a long
        // one. With no trip ahead, the Trips widget goes last, under the
        // shorter column.
        let ahead = self.upcoming_trips(false).next().is_some();
        let mut left: Vec<AnyElement> = [digest, coming].into_iter().flatten().collect();
        let mut trips = Some(trips);
        if ahead {
            left.extend(trips.take());
        }
        left.extend(waiting);
        let mut right: Vec<AnyElement> = activity.into_iter().collect();
        right.push(packages);
        right.push(receipts);
        let widgets = if two {
            while left.len() + 1 < right.len() {
                left.push(right.remove(0));
            }
            if left.len() <= right.len() {
                left.extend(trips);
            } else {
                right.extend(trips);
            }
            div()
                .flex()
                .items_start()
                .gap_4()
                .child(column().children(left))
                .child(column().children(right))
        } else {
            column().children(left).children(right).children(trips)
        };
        div()
            .id("summary-overview")
            .debug_selector(|| "summary-overview".into())
            .w_full()
            .max_w(px(1180.))
            .flex()
            .flex_col()
            .gap_4()
            .child(self.overview_brief_text(cx))
            .child(widgets)
            .into_any_element()
    }

    /// The briefing: what the inbox holds, in a few sentences, each fact
    /// a link to where it's found; what there's nothing to say about is
    /// left out.
    pub(super) fn overview_brief(&self) -> Brief {
        let mut brief = Brief::default();
        let id = self.account.clone().unwrap_or_default();
        let accounts = self.overview_accounts();
        let inbox = Mailbox::from(Folder::Inbox).key();
        let unread: usize = accounts
            .iter()
            .filter_map(|a| self.unread.get(&(a.id.clone(), inbox.clone())))
            .sum();
        let open_inbox = Action::OpenMailbox(id.clone(), Folder::Inbox.into());
        // What the latest digest says needs you.
        let needs = self
            .summarizing
            .on
            .then(|| self.digest_scopes())
            .flatten()
            .and_then(|(_, scopes)| {
                self.digests
                    .latest(&scopes)
                    .and_then(|k| k.digest.as_ref())
                    .map(|d| d.needs_you.len())
            })
            .unwrap_or(0);
        let (waiting, overdue) = self.waiting_counts(&id);
        let on_way: Vec<&crate::manage::parcels::Tracked> = self
            .listed_parcels(false)
            .filter(|t| !t.finished() && !summary::quiet(t))
            .collect();
        let snoozed = self.overview_snoozed();
        let next_event = self.summary_overview.agenda.first();
        // The next trip, when it starts within a fortnight (or is under way).
        let today = chrono::Local::now().date_naive();
        let trip_soon = self.upcoming_trips(false).next().and_then(|trip| {
            let (first, _) = trip.days();
            let first = first.filter(|d| (*d - today).num_days() <= 14)?;
            Some((trip, first))
        });
        let quiet = unread == 0
            && needs == 0
            && waiting == 0
            && on_way.is_empty()
            && snoozed.is_empty()
            && next_event.is_none()
            && trip_soon.is_none();

        // The inbox, and what needs you.
        let unread_link = (
            t!("overview-brief-unread", count = unread),
            open_inbox.clone(),
            Tone::Plain,
        );
        let needs_link = (
            t!("overview-brief-needs", count = needs),
            Action::SummaryDigest(true),
            Tone::Plain,
        );
        match (unread > 0, needs > 0) {
            (true, true) => brief.sentence(
                t!(
                    "overview-brief-inbox-and-needs",
                    count = unread,
                    unread = mark(0),
                    needs = mark(1)
                ),
                vec![unread_link, needs_link],
            ),
            (true, false) => brief.sentence(
                t!("overview-brief-inbox", count = unread, unread = mark(0)),
                vec![unread_link],
            ),
            (false, true) => brief.sentence(
                t!("overview-brief-read-but-needs", needs = mark(0)),
                vec![needs_link],
            ),
            (false, false) if quiet => {
                brief.sentence(t!("overview-brief-all-quiet").to_owned(), Vec::new())
            }
            (false, false) => brief.sentence(
                t!("overview-brief-all-read", inbox = mark(0)),
                vec![(
                    t!("overview-brief-inbox-word").to_owned(),
                    open_inbox,
                    Tone::Plain,
                )],
            ),
        }
        // Replies waited on.
        if waiting > 0 {
            let open = Action::OpenWaiting(id.clone());
            let waiting_link = (
                t!("overview-brief-replies", count = waiting),
                open.clone(),
                Tone::Plain,
            );
            if overdue > 0 {
                brief.sentence(
                    t!(
                        "overview-brief-waiting-overdue",
                        replies = mark(0),
                        overdue = mark(1)
                    ),
                    vec![
                        waiting_link,
                        (
                            t!("overview-brief-overdue", count = overdue, all = waiting),
                            open,
                            Tone::Late,
                        ),
                    ],
                );
            } else {
                brief.sentence(
                    t!("overview-brief-waiting", replies = mark(0)),
                    vec![waiting_link],
                );
            }
        }
        // What's next on the calendar.
        if let Some(e) = next_event {
            let when = event_when(e);
            brief.sentence(
                t!("overview-brief-next-event", event = mark(0)),
                vec![(
                    t!("overview-brief-event", title = e.title.clone(), when = when),
                    Action::Calendar(calendar_views::CalAction::Open(
                        calendar_views::AppView::Calendar,
                    )),
                    Tone::Plain,
                )],
            );
        }
        // Parcels on the way: when the first comes, where it says.
        if !on_way.is_empty() {
            let link = (
                t!("overview-brief-packages", count = on_way.len()),
                Action::SummaryPackages(true),
                Tone::Plain,
            );
            // The soonest date any says, today's or later.
            let today = chrono::Local::now().date_naive();
            let arrival = on_way
                .iter()
                .filter_map(|t| t.parcel.expected_arrival.as_deref()?.get(..10))
                .filter_map(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").ok())
                .filter(|d| *d >= today)
                .min()
                .map(|d| day_phrase(d, today));
            match arrival {
                Some(when) => brief.sentence(
                    t!(
                        "overview-brief-on-the-way-due",
                        count = on_way.len(),
                        packages = mark(0),
                        when = when
                    ),
                    vec![link],
                ),
                None => brief.sentence(
                    t!(
                        "overview-brief-on-the-way",
                        count = on_way.len(),
                        packages = mark(0)
                    ),
                    vec![link],
                ),
            }
        }
        // The next trip.
        if let Some((trip, first)) = trip_soon {
            let link = match trip.destination() {
                Some(place) => t!("overview-brief-trip-to", place = place),
                None => t!("overview-brief-next-trip").to_owned(),
            };
            let template = if first <= today {
                t!("overview-brief-trip-under-way", trip = mark(0))
            } else {
                t!(
                    "overview-brief-trip-starts",
                    trip = mark(0),
                    when = day_phrase(first, today)
                )
            };
            brief.sentence(
                template,
                vec![(link, Action::SummaryTrips(true), Tone::Plain)],
            );
        }
        // Mail snoozed, coming back.
        if let Some((account, first)) = snoozed.first() {
            brief.sentence(
                t!(
                    "overview-brief-snoozed",
                    count = snoozed.len(),
                    snoozed = mark(0),
                    when = when_phrase(first.until)
                ),
                vec![(
                    t!("overview-brief-snoozed-link", count = snoozed.len()),
                    Action::OpenMailbox(account.clone(), Mailbox::Remote(first.folder.clone())),
                    Tone::Plain,
                )],
            );
        }
        // What was spent this month.
        let month = receipts_month_start(chrono::Utc::now().timestamp());
        let this_month: Vec<&receipts::Listed> = self
            .listed_receipts(false)
            .filter(|l| l.date >= month)
            .collect();
        let spent = receipts::totals(this_month.iter().copied());
        if !spent.is_empty() {
            brief.sentence(
                t!(
                    "overview-brief-spent",
                    amount = mark(0),
                    count = this_month.len()
                ),
                vec![(
                    super::receipts::show_totals(&spent),
                    Action::SummaryReceipts(true),
                    Tone::Plain,
                )],
            );
        }
        brief
    }

    /// The briefing as the overview shows it: easy-to-read prose, its facts
    /// set off in the text's own color and underlined, each opening where
    /// it's found.
    fn overview_brief_text(&self, cx: &Context<Self>) -> AnyElement {
        let c = self.colors();
        let Brief { text, links } = self.overview_brief();
        let underline = |color: u32| {
            let mut line: Hsla = rgb(color).into();
            line.a = 0.3;
            UnderlineStyle {
                thickness: px(1.),
                color: Some(line),
                wavy: false,
            }
        };
        let highlights: Vec<(std::ops::Range<usize>, HighlightStyle)> = links
            .iter()
            .map(|(range, _, tone)| {
                let color = match tone {
                    Tone::Plain => c.text,
                    Tone::Late => c.danger,
                };
                (
                    range.clone(),
                    HighlightStyle {
                        color: Some(rgb(color).into()),
                        font_weight: Some(FontWeight::MEDIUM),
                        underline: Some(underline(match tone {
                            Tone::Plain => c.accent,
                            Tone::Late => c.danger,
                        })),
                        ..Default::default()
                    },
                )
            })
            .collect();
        let ranges: Vec<std::ops::Range<usize>> = links.iter().map(|(r, _, _)| r.clone()).collect();
        let actions: Vec<Action> = links.into_iter().map(|(_, a, _)| a).collect();
        let view = cx.entity().downgrade();
        let styled = StyledText::new(SharedString::from(text.clone())).with_highlights(highlights);
        div()
            .id("overview-brief")
            .debug_selector(|| "overview-brief".into())
            .role(Role::Paragraph)
            .aria_label(text)
            .max_w(px(760.))
            .text_size(c.ts(16.))
            .line_height(relative(1.6))
            .text_color(rgb(c.muted))
            .child(
                InteractiveText::new("overview-brief-text", styled).on_click(
                    ranges,
                    move |i, w, cx| {
                        if let Some(action) = actions.get(i).cloned() {
                            let _ = view.update(cx, |this, cx| this.handle(action, w, cx));
                        }
                    },
                ),
            )
            .into_any_element()
    }

    /// A widget of the overview: its card, and a heading of its icon,
    /// title and what it counts.
    pub(super) fn overview_card(
        &self,
        id: &'static str,
        icon: &'static str,
        hue: Hue,
        title: &str,
        meta: Option<String>,
    ) -> Stateful<Div> {
        let c = self.colors();
        div()
            .id(id)
            .debug_selector(move || id.into())
            .w_full()
            .flex()
            .flex_col()
            .rounded(px(radius_md()))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.surface))
            .child(
                div()
                    .px_3()
                    .py_2()
                    .flex()
                    .items_center()
                    .gap_2()
                    .border_b_1()
                    .border_color(rgb(c.border))
                    .child(icon_el(icon, 15., hue.ink(c)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title.to_owned()),
                    )
                    .children(meta.map(|m| {
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(m)
                    })),
            )
    }

    /// A widget's footer: what it says, and its link.
    fn overview_footer(
        &self,
        note: Option<String>,
        link: (&'static str, &'static str, Action),
        cx: &Context<Self>,
    ) -> Div {
        let c = self.colors();
        let (id, label, action) = link;
        div()
            .px_3()
            .py_2()
            .border_t_1()
            .border_color(rgb(c.border))
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(c.ts(11.5))
                    .text_color(rgb(c.muted))
                    .children(note),
            )
            .child(self.summary_link(id, label, action, cx))
    }

    /// The snoozed mail of the open Summary's accounts coming back within
    /// `SNOOZED_DAYS`, soonest first, with its account.
    fn overview_snoozed(&self) -> Vec<(String, &Snoozed)> {
        let until = chrono::Utc::now().timestamp() + SNOOZED_DAYS * 86_400;
        let mut list: Vec<(String, &Snoozed)> = self
            .overview_accounts()
            .into_iter()
            .filter_map(|a| Some((a.id.clone(), self.snoozed.get(&a.id)?)))
            .flat_map(|(a, list)| list.iter().map(move |s| (a.clone(), s)))
            .filter(|(_, s)| s.until <= until)
            .collect();
        list.sort_by_key(|(_, s)| s.until);
        list
    }

    /// Coming Up: the calendar's next events (today, tomorrow and after,
    /// each day once) and the snoozed mail coming back. None without a
    /// calendar or anything snoozed.
    fn coming_up_widget(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let ov = &self.summary_overview;
        let events: Vec<&WidgetEvent> = ov.agenda.iter().take(AGENDA_SHOWN).collect();
        let snoozed = self.overview_snoozed();
        if !ov.calendar && snoozed.is_empty() {
            return None;
        }
        let mut body = div().py_1().flex().flex_col();
        let today = chrono::Local::now().date_naive();
        let mut last_day: Option<NaiveDate> = None;
        if ov.calendar && events.is_empty() {
            body = body.child(
                div()
                    .id("overview-agenda-empty")
                    .debug_selector(|| "overview-agenda-empty".into())
                    .px_3()
                    .py_3()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(c.ts(12.))
                    .text_color(rgb(c.muted))
                    .child(icon_el("calendar-check", 16., c.border))
                    .child(t!("overview-nothing-scheduled")),
            );
        }
        for (i, e) in events.iter().enumerate() {
            let day = event_day(e);
            if last_day != Some(day) {
                last_day = Some(day);
                body = body.child(self.overview_subhead(day_name(day, today)));
            }
            let color = super::calendar_views::parse_color(&e.calendar_color)
                .unwrap_or(super::calendar_views::first_calendar_color(c));
            let time = if e.all_day {
                t!("overview-all-day").to_owned()
            } else {
                chrono::Local
                    .timestamp_opt(e.start, 0)
                    .single()
                    .map(|t| super::summarize::time_label(t.time()))
                    .unwrap_or_default()
            };
            body = body.child(
                div()
                    .id(SharedString::from(format!("overview-event-{i}")))
                    .debug_selector(move || format!("overview-event-{i}"))
                    .px_3()
                    .py(px(6.))
                    .flex()
                    .items_center()
                    .gap_3()
                    .cursor_pointer()
                    .hover(move |s| s.bg(rgb(c.soft)))
                    .child(
                        div()
                            .w(px(64.))
                            .flex_shrink_0()
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(time),
                    )
                    .child(
                        div()
                            .w(px(3.))
                            .h(px(30.))
                            .flex_shrink_0()
                            .rounded_full()
                            .bg(rgb(color)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(div().truncate().text_size(c.ts(13.)).child(e.title.clone()))
                            .when(!e.location.is_empty() || !e.calendar_name.is_empty(), |d| {
                                let detail = [e.location.as_str(), e.calendar_name.as_str()]
                                    .into_iter()
                                    .filter(|s| !s.is_empty())
                                    .collect::<Vec<_>>()
                                    .join(" · ");
                                d.child(
                                    div()
                                        .truncate()
                                        .text_size(c.ts(11.5))
                                        .text_color(rgb(c.muted))
                                        .child(detail),
                                )
                            }),
                    )
                    // Its video meeting, joined without opening the Calendar.
                    .when(!e.join_url.is_empty(), |d| {
                        d.child(self.join_chip(
                            format!("overview-event-join-{i}"),
                            e.join_url.clone(),
                            crate::sync::ical::meeting::join_label(&e.join_service),
                            cx,
                        ))
                    })
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.handle(
                            Action::Calendar(calendar_views::CalAction::Open(
                                calendar_views::AppView::Calendar,
                            )),
                            w,
                            cx,
                        )
                    })),
            );
        }
        if !snoozed.is_empty() {
            body = body.child(self.overview_subhead(t!("overview-back-soon").to_owned()));
            for (i, (account, s)) in snoozed.iter().take(SNOOZED_SHOWN).enumerate() {
                let open = Action::OpenMailbox(account.clone(), Mailbox::Remote(s.folder.clone()));
                body = body.child(
                    div()
                        .id(SharedString::from(format!("overview-snoozed-{i}")))
                        .debug_selector(move || format!("overview-snoozed-{i}"))
                        .px_3()
                        .py(px(6.))
                        .flex()
                        .items_center()
                        .gap_3()
                        .cursor_pointer()
                        .hover(move |s| s.bg(rgb(c.soft)))
                        .child(
                            div()
                                .w(px(64.))
                                .flex_shrink_0()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(when_label(s.until)),
                        )
                        .child(
                            div()
                                .w(px(3.))
                                .h(px(30.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(icon_el("clock", 13., c.muted)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(c.ts(13.))
                                        .child(s.subject.clone()),
                                )
                                .child(
                                    div()
                                        .truncate()
                                        .text_size(c.ts(11.5))
                                        .text_color(rgb(c.muted))
                                        .child(s.sender.clone()),
                                ),
                        )
                        .on_click(
                            cx.listener(move |this, _, w, cx| this.handle(open.clone(), w, cx)),
                        ),
                );
            }
        }
        let card = self
            .overview_card(
                "overview-coming-up",
                "calendar",
                Hue::Red,
                t!("overview-coming-up"),
                None,
            )
            .child(body)
            .when(ov.calendar, |d| {
                d.child(self.overview_footer(
                    None,
                    (
                        "overview-open-calendar",
                        t!("overview-open-calendar"),
                        Action::Calendar(calendar_views::CalAction::Open(
                            calendar_views::AppView::Calendar,
                        )),
                    ),
                    cx,
                ))
            });
        Some(card.into_any_element())
    }

    /// A small heading inside a widget: "Today", "Back soon".
    fn overview_subhead(&self, text: String) -> Div {
        let c = self.colors();
        div()
            .px_3()
            .pt_2()
            .pb_1()
            .text_size(c.ts(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(c.muted))
            .child(text)
    }

    /// Waiting for Replies: the sent mail waited on, overdue first. None
    /// while nothing is.
    fn waiting_widget(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let c = self.colors();
        let id = self.account.clone().unwrap_or_default();
        let now = chrono::Utc::now().timestamp();
        let mut list: Vec<&FollowUp> = self
            .overview_accounts()
            .into_iter()
            .filter_map(|a| self.follow_ups.get(&a.id))
            .flatten()
            .collect();
        if list.is_empty() {
            return None;
        }
        list.sort_by_key(|f| (!f.overdue(now), f.due));
        let (all, overdue) = self.waiting_counts(&id);
        let rows = list.iter().take(WAITING_SHOWN).enumerate().map(|(i, f)| {
            let late = f.overdue(now);
            let to = recipient_name(&f.to);
            let sent = sent_label(f.sent, now);
            div()
                .id(SharedString::from(format!("overview-waiting-{i}")))
                .debug_selector(move || format!("overview-waiting-{i}"))
                .px_3()
                .py(px(7.))
                .flex()
                .items_center()
                .gap_3()
                .cursor_pointer()
                .when(i > 0, |d| d.border_t_1().border_color(rgb(c.border)))
                .hover(move |s| s.bg(rgb(c.soft)))
                .child(sender_picture(
                    &crate::manage::model::initials(&to),
                    crate::manage::sender_pictures::sender_address(&f.to)
                        .and_then(|address| self.address_mark(&address)),
                    28.,
                    person_index(&to),
                    c,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(div().truncate().text_size(c.ts(13.)).child(
                            if f.subject.trim().is_empty() {
                                t!("notify-no-subject").to_owned()
                            } else {
                                f.subject.clone()
                            },
                        ))
                        .child(
                            div()
                                .truncate()
                                .text_size(c.ts(11.5))
                                .text_color(rgb(c.muted))
                                .child(t!("overview-to-sent", to = to, sent = sent)),
                        ),
                )
                .child(if late {
                    div()
                        .flex_shrink_0()
                        .px(px(8.))
                        .h(px(20.))
                        .flex()
                        .items_center()
                        .rounded_full()
                        .bg(rgb(c.bg))
                        .border_1()
                        .border_color(rgb(c.danger))
                        .text_size(c.ts(11.))
                        .text_color(rgb(c.danger))
                        .child(t!("overview-overdue-tag"))
                } else {
                    div()
                        .flex_shrink_0()
                        .text_size(c.ts(11.5))
                        .text_color(rgb(c.muted))
                        .child(t!("overview-remind", when = when_label(f.due)))
                })
                .on_click({
                    let id = id.clone();
                    cx.listener(move |this, _, w, cx| {
                        this.handle(Action::OpenWaiting(id.clone()), w, cx)
                    })
                })
        });
        let meta = if overdue > 0 {
            t!(
                "overview-waiting-meta-overdue",
                count = all,
                overdue = overdue
            )
        } else {
            t!("overview-waiting-meta", count = all)
        };
        Some(
            self.overview_card(
                "overview-waiting",
                "waiting",
                Hue::Blue,
                t!("overview-waiting-for-replies"),
                Some(meta),
            )
            .child(div().flex().flex_col().children(rows))
            .child(self.overview_footer(
                (all > WAITING_SHOWN).then(|| t!("overview-more", count = all - WAITING_SHOWN)),
                (
                    "overview-open-waiting",
                    t!("overview-open-waiting"),
                    Action::OpenWaiting(id.clone()),
                ),
                cx,
            ))
            .into_any_element(),
        )
    }

    /// Inbox Activity: mail received each of the last two weeks' days, the
    /// week against the one before, and who sent most.
    fn activity_widget(&self) -> Option<AnyElement> {
        let c = self.colors();
        let a = self.summary_overview.activity.as_ref()?;
        let most = a.days.iter().copied().max().unwrap_or(0).max(1);
        let today = a.days.len().saturating_sub(1);
        let chart_h = 72.;
        let bars = a.days.iter().enumerate().map(|(i, &n)| {
            let day = a
                .first
                .checked_add_days(chrono::Days::new(i as u64))
                .unwrap_or(a.first);
            let tip = t!(
                "overview-day-count",
                day = {
                    use crate::i18n::dates::Local as _;
                    day.local(t!("dates-weekday-month-day"))
                },
                count = n
            );
            let h = if n == 0 {
                2.
            } else {
                (n as f32 / most as f32 * chart_h).max(4.)
            };
            div()
                .id(SharedString::from(format!("overview-bar-{i}")))
                .debug_selector(move || format!("overview-bar-{i}"))
                .flex_1()
                .h_full()
                .flex()
                .flex_col()
                .justify_end()
                .items_center()
                .tooltip(move |w, cx| Tooltip::new(tip.clone()).build(w, cx))
                .child(
                    div()
                        .w_full()
                        .max_w(px(18.))
                        .h(px(h))
                        .rounded_t(px(3.))
                        .bg(rgb(if i == today { c.accent } else { c.soft }))
                        .when(n == 0, |d| d.bg(rgb(c.border))),
                )
        });
        let change = trend(a.this_week, a.last_week);
        let mut card = self
            .overview_card(
                "overview-activity",
                "chart-column",
                Hue::Indigo,
                t!("overview-inbox-activity"),
                Some(t!("overview-last-two-weeks").to_owned()),
            )
            .child(
                div()
                    .px_3()
                    .pt_3()
                    .flex()
                    .items_end()
                    .gap_2()
                    .child(
                        div()
                            .id("overview-activity-week")
                            .debug_selector(|| "overview-activity-week".into())
                            .text_size(c.ts(20.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(fmt_count(a.this_week)),
                    )
                    .child(
                        div()
                            .pb(px(3.))
                            .text_size(c.ts(12.))
                            .text_color(rgb(c.muted))
                            .child(t!("overview-this-week", count = a.this_week)),
                    )
                    .child(div().flex_1())
                    .children(change.map(|(up, pct)| {
                        div()
                            .id("overview-activity-trend")
                            .debug_selector(|| "overview-activity-trend".into())
                            .mb(px(3.))
                            .px(px(8.))
                            .h(px(20.))
                            .flex()
                            .items_center()
                            .gap_1()
                            .rounded_full()
                            .bg(rgb(c.bg))
                            .border_1()
                            .border_color(rgb(c.border))
                            .text_size(c.ts(11.))
                            .text_color(rgb(c.muted))
                            .child(icon_el(
                                if up { "trending-up" } else { "trending-down" },
                                12.,
                                c.muted,
                            ))
                            .child(t!("overview-vs-last-week", percent = pct))
                    })),
            )
            .child(
                div()
                    .relative()
                    .px_3()
                    .pt_3()
                    .h(px(chart_h + 12.))
                    .flex()
                    .items_end()
                    .gap(px(4.))
                    .children(bars)
                    // Nothing came: said, over the empty chart.
                    .when(a.days.iter().all(|&n| n == 0), |d| {
                        d.child(
                            div()
                                .id("overview-activity-none")
                                .debug_selector(|| "overview-activity-none".into())
                                .absolute()
                                .inset_0()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(c.ts(12.))
                                .text_color(rgb(c.muted))
                                .child(t!("overview-no-mail-lately")),
                        )
                    }),
            )
            .child({
                use crate::i18n::dates::Local as _;
                div()
                    .px_3()
                    .pt_1()
                    .pb_2()
                    .flex()
                    .text_size(c.ts(10.5))
                    .text_color(rgb(c.muted))
                    .child(div().flex_1().child(a.first.local(t!("dates-month-day"))))
                    .child(t!("summarize-digest-named-today"))
            });
        if !a.senders.is_empty() {
            let top = a.senders.first().map_or(1, |s| s.1).max(1);
            card = card.child(
                div()
                    .border_t_1()
                    .border_color(rgb(c.border))
                    .pb_2()
                    .child(self.overview_subhead(t!("overview-top-senders").to_owned()))
                    .children(a.senders.iter().enumerate().map(|(i, (name, n, address))| {
                        let share = *n as f32 / top as f32;
                        div()
                            .id(SharedString::from(format!("overview-sender-{i}")))
                            .debug_selector(move || format!("overview-sender-{i}"))
                            .px_3()
                            .py(px(5.))
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(sender_picture(
                                &crate::manage::model::initials(name),
                                self.address_mark(address),
                                24.,
                                person_index(name),
                                c,
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(3.))
                                    .child(
                                        div().truncate().text_size(c.ts(12.5)).child(name.clone()),
                                    )
                                    .child(
                                        div()
                                            .h(px(4.))
                                            .w_full()
                                            .rounded_full()
                                            .bg(rgb(c.border))
                                            .child(
                                                div()
                                                    .h_full()
                                                    .w(relative(share))
                                                    .rounded_full()
                                                    .bg(rgb(c.accent))
                                                    .opacity(0.7),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .w(px(28.))
                                    .flex_shrink_0()
                                    .flex()
                                    .justify_end()
                                    .text_size(c.ts(12.))
                                    .text_color(rgb(c.muted))
                                    .child(fmt_count(*n)),
                            )
                    })),
            );
        }
        Some(card.into_any_element())
    }
}

/// The week's change against the one before: up or down, and by how many
/// percent; none without a week before to compare with.
pub(super) fn trend(this_week: usize, last_week: usize) -> Option<(bool, u32)> {
    if last_week == 0 {
        return None;
    }
    let change = (this_week as f64 - last_week as f64) / last_week as f64 * 100.;
    Some((change >= 0., change.abs().round().min(999.) as u32))
}

/// The local day an event falls on (an all-day event's own date).
fn event_day(e: &WidgetEvent) -> NaiveDate {
    if e.all_day {
        chrono::DateTime::from_timestamp(e.start, 0)
            .map(|t| t.date_naive())
            .unwrap_or_default()
    } else {
        chrono::Local
            .timestamp_opt(e.start, 0)
            .single()
            .map(|t| t.date_naive())
            .unwrap_or_default()
    }
}

/// A day as Coming Up heads it: Today, Tomorrow, or its weekday and date.
fn day_name(day: NaiveDate, today: NaiveDate) -> String {
    use crate::i18n::dates::Local as _;
    if day <= today {
        t!("summarize-digest-named-today").to_owned()
    } else if today.succ_opt() == Some(day) {
        t!("overview-tomorrow").to_owned()
    } else {
        day.local(t!("dates-weekday-month-day"))
    }
}

/// When something comes (back): a time today, "Tomorrow", else a weekday
/// and date.
fn when_label(at: i64) -> String {
    use crate::i18n::dates::Local as _;
    let Some(t) = chrono::Local.timestamp_opt(at, 0).single() else {
        return String::new();
    };
    let today = chrono::Local::now().date_naive();
    let day = t.date_naive();
    if day == today {
        super::summarize::time_label(t.time())
    } else if today.succ_opt() == Some(day) {
        t!("overview-tomorrow").to_owned()
    } else if (day - today).num_days() < 7 && day > today {
        day.local("%a")
    } else {
        day.local(t!("dates-month-day"))
    }
}

/// How long ago something was sent: "today", "yesterday", "3 days ago".
fn sent_label(sent: i64, now: i64) -> String {
    let days = (now - sent).max(0) / 86_400;
    match days {
        0 => t!("follow-up-sent-today").to_owned(),
        1 => t!("follow-up-sent-yesterday").to_owned(),
        n => t!("follow-up-sent-days-ago", count = n),
    }
}

/// Who mail went to, as a name: the To field's first name, else its
/// address.
fn recipient_name(to: &str) -> String {
    let first = to.split(',').next().unwrap_or_default().trim();
    let name = first
        .split('<')
        .next()
        .unwrap_or_default()
        .trim()
        .trim_matches('"')
        .trim();
    if !name.is_empty() {
        return name.to_owned();
    }
    first.trim_matches(|c| c == '<' || c == '>').to_owned()
}

/// When an event is, as the briefing says it: "at 11:00 PM", "tomorrow at
/// 12:30 PM", "on Thu, Dec 3 at 9:00 AM", "today", "tomorrow".
fn event_when(e: &WidgetEvent) -> String {
    use crate::i18n::dates::Local as _;
    let today = chrono::Local::now().date_naive();
    let day = event_day(e);
    let time = chrono::Local
        .timestamp_opt(e.start, 0)
        .single()
        .map(|t| super::summarize::time_label(t.time()))
        .unwrap_or_default();
    let date = day.local(t!("dates-weekday-month-day"));
    match (e.all_day, (day - today).num_days()) {
        (true, d) if d <= 0 => t!("overview-brief-when-today").to_owned(),
        (true, 1) => t!("overview-brief-when-tomorrow").to_owned(),
        (true, _) => t!("overview-brief-when-on", date = date),
        (false, d) if d <= 0 => t!("overview-brief-when-at", time = time),
        (false, 1) => t!("overview-brief-when-tomorrow-at", time = time),
        (false, _) => t!("overview-brief-when-on-at", date = date, time = time),
    }
}

/// A day as the briefing says it: "today", "tomorrow", "Thursday" within
/// the week, else "Dec 12".
fn day_phrase(day: NaiveDate, today: NaiveDate) -> String {
    use crate::i18n::dates::Local as _;
    match (day - today).num_days() {
        d if d <= 0 => t!("overview-brief-when-today").to_owned(),
        1 => t!("overview-brief-when-tomorrow").to_owned(),
        2..=6 => day.local("%A"),
        _ => day.local(t!("dates-month-day")),
    }
}

/// When snoozed mail comes back, as the briefing says it: "at 3:00 PM",
/// "tomorrow", "on Thursday".
fn when_phrase(at: i64) -> String {
    use crate::i18n::dates::Local as _;
    let Some(t) = chrono::Local.timestamp_opt(at, 0).single() else {
        return String::new();
    };
    let today = chrono::Local::now().date_naive();
    let day = t.date_naive();
    match (day - today).num_days() {
        d if d <= 0 => t!(
            "overview-brief-when-at",
            time = super::summarize::time_label(t.time())
        ),
        1 => t!("overview-brief-when-tomorrow").to_owned(),
        2..=6 => t!("overview-brief-when-on", date = day.local("%A")),
        _ => t!(
            "overview-brief-when-on",
            date = day.local(t!("dates-month-day"))
        ),
    }
}

/// The start of `t`'s month, local time.
fn receipts_month_start(t: i64) -> i64 {
    super::receipts::month_start(t)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    fn row(date: i64, sender: &str, from: &str) -> ActivityRow {
        ActivityRow {
            date,
            sender: sender.into(),
            from: from.into(),
            unread: false,
        }
    }

    #[test]
    fn activity_counts_each_day_and_who_sent_most() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        // Dates are days since `today` here: 0 is today.
        let day_of = |t: i64| today.checked_add_signed(chrono::Duration::days(t));
        let rows = vec![
            row(0, "Ana", "Ana <ana@example.com>"),
            row(0, "Ana Lopez", "ANA@example.com"),
            row(-1, "", "news@paper.example"),
            row(-1, "Ana", "ana@example.com"),
            row(-8, "Bo", "bo@example.com"),
            row(-13, "Bo", "bo@example.com"),
            // Too old, and tomorrow: not counted.
            row(-14, "Old", "old@example.com"),
            row(1, "Future", "f@example.com"),
        ];
        let a = activity(&rows, today, day_of);
        assert_eq!(a.days.len(), ACTIVITY_DAYS);
        assert_eq!(a.first, NaiveDate::from_ymd_opt(2026, 11, 18).unwrap());
        assert_eq!(a.days[13], 2, "today");
        assert_eq!(a.days[12], 2, "yesterday");
        assert_eq!(a.days[5], 1);
        assert_eq!(a.days[0], 1);
        assert_eq!((a.this_week, a.last_week), (4, 2));
        // By address, whatever the name or case; named as first seen.
        assert_eq!((a.senders[0].0.as_str(), a.senders[0].1), ("Ana", 3));
        assert_eq!((a.senders[1].0.as_str(), a.senders[1].1), ("Bo", 2));
        assert_eq!(
            (a.senders[2].0.as_str(), a.senders[2].1),
            ("news", 1),
            "no name: the address's"
        );
        assert!(a.senders.len() <= TOP_SENDERS);
    }

    #[test]
    fn a_sentence_puts_its_links_where_its_translation_does() {
        let mut b = Brief::default();
        b.sentence(
            format!("{} then {}.", mark(1), mark(0)),
            vec![
                ("first".into(), Action::SummaryDigest(true), Tone::Plain),
                ("second".into(), Action::SummaryPackages(true), Tone::Late),
            ],
        );
        b.sentence("Café: ok.".into(), Vec::new());
        assert_eq!(b.text, "second then first. Café: ok.");
        let ranges: Vec<&str> = b.links.iter().map(|(r, _, _)| &b.text[r.clone()]).collect();
        assert_eq!(ranges, ["second", "first"]);
        assert_eq!(b.links[0].2, Tone::Late);
        // A link a translation leaves out is simply not there.
        let mut b = Brief::default();
        b.sentence(
            "Nothing.".into(),
            vec![("x".into(), Action::SummaryDigest(true), Tone::Plain)],
        );
        assert!(b.links.is_empty());
    }

    #[test]
    fn days_read_as_people_say_them() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 1).unwrap();
        let day = |d: u32| NaiveDate::from_ymd_opt(2026, 12, d).unwrap();
        assert_eq!(day_phrase(today, today), "today");
        assert_eq!(day_phrase(day(2), today), "tomorrow");
        assert_eq!(day_phrase(day(3), today), "Thursday");
        assert_eq!(day_phrase(day(20), today), "Dec 20");
    }

    #[test]
    fn the_weeks_trend_needs_a_week_to_compare_with() {
        assert_eq!(trend(10, 0), None);
        assert_eq!(trend(15, 10), Some((true, 50)));
        assert_eq!(trend(5, 10), Some((false, 50)));
        assert_eq!(trend(10, 10), Some((true, 0)));
    }

    #[test]
    fn recipients_are_named() {
        assert_eq!(
            recipient_name("Alex Morgan <alex@studio.design>"),
            "Alex Morgan"
        );
        assert_eq!(recipient_name("\"Ana\" <ana@x>, bo@y"), "Ana");
        assert_eq!(
            recipient_name("billing@client.example"),
            "billing@client.example"
        );
        assert_eq!(recipient_name("<b@x>"), "b@x");
    }

    #[test]
    fn greetings_follow_the_hour() {
        assert_eq!(greeting(6), t!("overview-good-morning"));
        assert_eq!(greeting(13), t!("overview-good-afternoon"));
        assert_eq!(greeting(21), t!("overview-good-evening"));
        assert_eq!(greeting(2), t!("overview-good-evening"));
    }
}
